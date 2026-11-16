//! Transactional single-owner optimization sessions over a JSON-lines protocol.
//! Distributed dispatch additionally needs a version check at its owning store.
use crate::dynamic::CompletedActivity;
use crate::model::{CargoCarry, LockedActivity};
use crate::{Problem, ReplanRequest, Solution, solve};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};
type ActivityKey = (String, String, String);
type DefinitionMap = HashMap<ActivityKey, String>;

struct OnboardCustody {
    vehicle_id: String,
    resources: Vec<String>,
    load: Vec<f64>,
    observed_at_s: f64,
    identity: Value,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Initialize {
        event_id: String,
        revision: u64,
        problem: Box<Problem>,
    },
    Replan {
        event_id: String,
        base_revision: u64,
        request: Box<ReplanRequest>,
    },
    Snapshot,
}

#[derive(Default)]
pub struct Session {
    revision: Option<u64>,
    last_observed_s: Option<f64>,
    unapplied_revision: Option<u64>,
    solution: Option<Solution>,
    history: HashMap<(String, String, String), CompletedActivity>,
    history_definitions: HashMap<(String, String, String), String>,
    exposure_vehicle_distance: HashMap<String, f64>,
    /// Initial custody facts have the same immutability as completed pickups.
    exposure_source_carries: HashMap<String, (String, CargoCarry)>,
    /// Last accepted actual onboard boundary, independently of planned delivery.
    exposure_onboard: HashMap<String, (String, CargoCarry)>,
    onboard_custody: HashMap<String, OnboardCustody>,
    driver_history: HashMap<(String, String), (crate::drivers::CompletedDriverHandover, String)>,
    driver_origins: HashMap<String, String>,
    commitments: HashMap<String, Vec<LockedActivity>>,
    commitment_locations: DefinitionMap,
    accepted: HashMap<String, (u64, String)>,
    accepted_order: VecDeque<String>,
}

/// Freeze completed semantics while allowing future windows and road forecasts
/// to change. Names, rather than array indices, identify resource/location facts.
fn completed_definitions(
    problem: &Problem,
    records: &[CompletedActivity],
) -> Result<DefinitionMap, Vec<String>> {
    let jobs: HashMap<_, _> = problem
        .jobs
        .iter()
        .map(|job| (job.id.as_str(), job))
        .collect();
    let mut result = HashMap::new();
    for record in records {
        let job = jobs
            .get(record.job_id.as_str())
            .ok_or_else(|| vec!["completed job definition removed".into()])?;
        let activity = job
            .activities
            .iter()
            .find(|activity| activity.id == record.activity_id)
            .ok_or_else(|| vec!["completed activity definition removed".into()])?;
        let place = activity
            .places
            .get(record.place_index)
            .ok_or_else(|| vec!["completed place definition removed".into()])?;
        let location = problem
            .locations
            .get(place.location)
            .ok_or_else(|| vec!["completed location definition removed".into()])?;
        let initial: Vec<_> = (0..problem.resources.len())
            .map(|d| job.initial(d))
            .collect();
        let fact = serde_json::to_vec(
            &json!({"resources":problem.resources,"initial_load":initial,
            "kind":activity.kind,"load_change":activity.load_change,"passenger_group":job.passenger_group,
            "location_id":location,"service_s":place.service_s,
            "cargo":job.cargo,"cargo_policy":problem.cargo_policy,
            "cargo_exposure":job.cargo_exposure,
            "transfers":problem.transfers.iter().filter(|transfer| transfer.from_job_id == job.id || transfer.to_job_id == job.id).collect::<Vec<_>>()}),
        )
        .map_err(|e| vec![e.to_string()])?;
        result.insert(
            (
                record.vehicle_id.clone(),
                record.job_id.clone(),
                record.activity_id.clone(),
            ),
            format!("{:x}", Sha256::digest(fact)),
        );
    }
    Ok(result)
}

fn requested_commitments(request: &ReplanRequest) -> HashMap<String, Vec<LockedActivity>> {
    let done: std::collections::HashSet<_> = request
        .completed
        .iter()
        .map(|r| {
            (
                r.vehicle_id.as_str(),
                r.job_id.as_str(),
                r.activity_id.as_str(),
            )
        })
        .collect();
    let mut commitments: HashMap<_, _> = request
        .problem
        .vehicles
        .iter()
        .map(|vehicle| {
            let pending = vehicle
                .locked_prefix
                .iter()
                .filter(|lock| {
                    !done.contains(&(
                        vehicle.id.as_str(),
                        lock.job_id.as_str(),
                        lock.activity_id.as_str(),
                    ))
                })
                .cloned()
                .collect::<Vec<_>>();
            (vehicle.id.clone(), pending)
        })
        .filter(|(_, locks)| !locks.is_empty())
        .collect();
    for prefix in &request.committed_prefixes {
        commitments.insert(prefix.vehicle_id.clone(), prefix.activities.clone());
    }
    commitments.retain(|_, locks| !locks.is_empty());
    commitments
}

/// An array index alone cannot identify a commitment across full-world updates.
/// Freeze the selected location name, while allowing its forecasts to change.
fn commitment_locations(
    problem: &Problem,
    commitments: &HashMap<String, Vec<LockedActivity>>,
) -> Result<DefinitionMap, Vec<String>> {
    let jobs: HashMap<_, _> = problem
        .jobs
        .iter()
        .map(|job| (job.id.as_str(), job))
        .collect();
    let mut result = HashMap::new();
    for (vehicle, locks) in commitments {
        for lock in locks {
            let location = jobs
                .get(lock.job_id.as_str())
                .and_then(|job| {
                    job.activities
                        .iter()
                        .find(|activity| activity.id == lock.activity_id)
                })
                .and_then(|activity| activity.places.get(lock.place_index))
                .and_then(|place| problem.locations.get(place.location))
                .ok_or_else(|| vec!["accepted commitment location definition removed".into()])?;
            result.insert(
                (
                    vehicle.clone(),
                    lock.job_id.clone(),
                    lock.activity_id.clone(),
                ),
                location.clone(),
            );
        }
    }
    Ok(result)
}

impl Session {
    /// Physical identity excludes future routing windows and travel forecasts.
    fn onboard_identity(job: &crate::model::Job) -> Value {
        let cargo = job.cargo.as_ref().map(|cargo| {
            let mut equipment = cargo.required_equipment.clone();
            equipment.sort_unstable();
            json!({"class_id":cargo.class_id,"resource":cargo.resource,
                "required_equipment":equipment,"temperature_c":cargo.temperature_c})
        });
        json!({"passenger_group":job.passenger_group,"cargo":cargo})
    }

    fn initial_custody(problem: &Problem) -> HashMap<String, OnboardCustody> {
        let vehicles: HashMap<_, _> = problem
            .vehicles
            .iter()
            .map(|v| (v.id.as_str(), v))
            .collect();
        problem
            .jobs
            .iter()
            .filter(|job| job.already_onboard)
            .map(|job| {
                let owner = &job
                    .allowed_vehicle_ids
                    .as_ref()
                    .expect("validated onboard owner")[0];
                let vehicle = vehicles
                    .get(owner.as_str())
                    .expect("validated onboard vehicle");
                (
                    job.id.clone(),
                    OnboardCustody {
                        vehicle_id: owner.clone(),
                        resources: problem.resources.clone(),
                        load: (0..problem.resources.len())
                            .map(|d| job.initial(d))
                            .collect(),
                        observed_at_s: vehicle.shift.start_s,
                        identity: Self::onboard_identity(job),
                    },
                )
            })
            .collect()
    }

    fn observed_custody(request: &ReplanRequest) -> HashMap<String, OnboardCustody> {
        let definitions: HashMap<_, _> = request
            .problem
            .jobs
            .iter()
            .map(|job| (job.id.as_str(), job))
            .collect();
        request
            .vehicle_states
            .iter()
            .flat_map(|state| {
                let definitions = &definitions;
                state.onboard.iter().map(move |job| {
                    (
                        job.job_id.clone(),
                        OnboardCustody {
                            vehicle_id: state.vehicle_id.clone(),
                            resources: request.problem.resources.clone(),
                            load: job.load.clone(),
                            observed_at_s: request.now_s,
                            identity: Self::onboard_identity(
                                definitions
                                    .get(job.job_id.as_str())
                                    .expect("validated onboard definition"),
                            ),
                        },
                    )
                })
            })
            .collect()
    }

    fn check_onboard_custody(
        &self,
        request: &ReplanRequest,
        residual: &Problem,
    ) -> Result<(), Vec<String>> {
        let jobs: HashMap<_, _> = request
            .problem
            .jobs
            .iter()
            .map(|job| (job.id.as_str(), job))
            .collect();
        let remaining: HashMap<_, _> = residual
            .jobs
            .iter()
            .map(|job| (job.id.as_str(), job))
            .collect();
        let observed: HashMap<_, _> = request
            .vehicle_states
            .iter()
            .flat_map(|state| {
                state
                    .onboard
                    .iter()
                    .map(move |job| (job.job_id.as_str(), (state.vehicle_id.as_str(), &job.load)))
            })
            .collect();
        let mut additions: HashMap<&str, Vec<_>> = HashMap::new();
        for record in &request.completed {
            let key = (
                record.vehicle_id.clone(),
                record.job_id.clone(),
                record.activity_id.clone(),
            );
            if !self.history.contains_key(&key) {
                additions
                    .entry(record.job_id.as_str())
                    .or_default()
                    .push(record);
            }
        }
        let fail = || {
            vec!["onboard cargo custody/quantity cannot change without matching completed activity facts".into()]
        };
        for (id, previous) in &self.onboard_custody {
            if previous.resources != request.problem.resources {
                return Err(vec![
                    "onboard cargo resource names/order cannot be rewritten".into(),
                ]);
            }
            let job = jobs.get(id.as_str()).ok_or_else(fail)?;
            if Self::onboard_identity(job) != previous.identity {
                return Err(vec!["onboard cargo/passenger identity cannot be rewritten before observed unloading".into()]);
            }
            let mut expected = previous.load.clone();
            for record in additions.get(id.as_str()).into_iter().flatten() {
                if record.vehicle_id != previous.vehicle_id
                    || record.departure_s + crate::model::EPS < previous.observed_at_s
                {
                    return Err(fail());
                }
                let activity = job
                    .activities
                    .iter()
                    .find(|a| a.id == record.activity_id)
                    .ok_or_else(fail)?;
                for (load, change) in expected.iter_mut().zip(&activity.load_change) {
                    *load += change;
                }
                if expected
                    .iter()
                    .any(|x| !x.is_finite() || *x < -crate::model::EPS)
                {
                    return Err(fail());
                }
            }
            if expected.iter().all(|x| x.abs() <= crate::model::EPS) {
                if observed.contains_key(id.as_str()) {
                    return Err(fail());
                }
                continue;
            }
            let (owner, load) = observed.get(id.as_str()).ok_or_else(fail)?;
            let remaining = remaining.get(id.as_str()).ok_or_else(fail)?;
            let same = |actual: &[f64]| {
                actual.len() == expected.len()
                    && actual
                        .iter()
                        .zip(&expected)
                        .all(|(a, b)| (a - b).abs() <= crate::model::EPS)
            };
            if *owner != previous.vehicle_id.as_str()
                || !same(load)
                || !same(&remaining.initial_load)
                || !remaining.already_onboard
                || remaining
                    .allowed_vehicle_ids
                    .as_ref()
                    .is_none_or(|owners| owners.len() != 1 || owners[0] != previous.vehicle_id)
            {
                return Err(fail());
            }
        }
        Ok(())
    }

    fn check_exposure_sources(&self, problem: &Problem) -> Result<(), Vec<String>> {
        let jobs: HashMap<_, _> = problem
            .jobs
            .iter()
            .map(|job| (job.id.as_str(), job))
            .collect();
        for (id, (resource, previous)) in &self.exposure_source_carries {
            let incoming = jobs
                .get(id.as_str())
                .and_then(|job| job.cargo_exposure.as_ref());
            let valid =
                incoming.is_some_and(|exposure| {
                    exposure.resource == *resource
                        && exposure.carry.as_ref().is_some_and(|carry| {
                            carry.vehicle_id == previous.vehicle_id
                                && carry.cohorts.len() == previous.cohorts.len()
                                && carry.cohorts.iter().zip(&previous.cohorts).all(
                                    |(next, before)| {
                                        (next.quantity - before.quantity).abs() <= crate::model::EPS
                                            && (next.loaded_at_s - before.loaded_at_s).abs()
                                                <= crate::model::EPS
                                            && ((next.distance_m - before.distance_m)
                                                - (carry.vehicle_distance_m
                                                    - previous.vehicle_distance_m))
                                                .abs()
                                                <= crate::model::EPS
                                    },
                                )
                        })
                });
            if !valid {
                return Err(vec![
                    "initial onboard cargo cohort origins cannot be removed or rewritten".into(),
                ]);
            }
        }
        Ok(())
    }

    fn check_exposure_continuity(
        &self,
        request: &ReplanRequest,
        residual: &Problem,
    ) -> Result<(), Vec<String>> {
        let jobs: HashMap<_, _> = request
            .problem
            .jobs
            .iter()
            .map(|job| (job.id.as_str(), job))
            .collect();
        let next: HashMap<_, _> = residual
            .jobs
            .iter()
            .filter_map(|job| {
                let exposure = job.cargo_exposure.as_ref()?;
                Some((
                    job.id.as_str(),
                    (exposure.resource.as_str(), exposure.carry.as_ref()),
                ))
            })
            .collect();
        let mut new_records: HashMap<&str, Vec<_>> = HashMap::new();
        for record in &request.completed {
            let key = (
                record.vehicle_id.clone(),
                record.job_id.clone(),
                record.activity_id.clone(),
            );
            if !self.history.contains_key(&key) {
                new_records
                    .entry(record.job_id.as_str())
                    .or_default()
                    .push(record);
            }
        }
        let states: HashMap<_, _> = request
            .vehicle_states
            .iter()
            .map(|state| (state.vehicle_id.as_str(), state))
            .collect();
        for (id, (resource, previous)) in &self.exposure_onboard {
            let job = jobs.get(id.as_str()).ok_or_else(|| {
                vec!["onboard cargo definition removed without completed custody facts".into()]
            })?;
            let state = states
                .get(previous.vehicle_id.as_str())
                .ok_or_else(|| vec!["onboard cargo vehicle observation removed".into()])?;
            let records = new_records
                .get(id.as_str())
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let current = next.get(id.as_str());
            if current.is_some_and(|(name, _)| *name != resource.as_str()) {
                return Err(vec![
                    "onboard cargo exposure resource cannot change custody units".into(),
                ]);
            }
            crate::cargo_exposure::verify_carry_continuity(
                previous,
                resource,
                job,
                records,
                state.distance_consumed_m,
                current.and_then(|(_, carry)| *carry),
                &request.problem,
            )?;
        }
        Ok(())
    }

    fn carries(problem: &Problem) -> HashMap<String, (String, CargoCarry)> {
        problem
            .jobs
            .iter()
            .filter_map(|job| {
                let exposure = job.cargo_exposure.as_ref()?;
                Some((
                    job.id.clone(),
                    (exposure.resource.clone(), exposure.carry.clone()?),
                ))
            })
            .collect()
    }

    fn check_exposure_odometer(&self, request: &ReplanRequest) -> Result<(), Vec<String>> {
        for state in &request.vehicle_states {
            if self
                .exposure_vehicle_distance
                .get(&state.vehicle_id)
                .is_some_and(|last| state.distance_consumed_m + crate::model::EPS < *last)
            {
                return Err(vec![
                    "observed cargo vehicle odometer cannot move backward".into(),
                ]);
            }
        }
        Ok(())
    }

    fn remember_exposure_odometer(&mut self, request: &ReplanRequest) {
        if request
            .problem
            .jobs
            .iter()
            .any(|job| job.cargo_exposure.is_some())
            || !self.exposure_vehicle_distance.is_empty()
        {
            for state in &request.vehicle_states {
                if state.distance_consumed_m.is_finite() && state.distance_consumed_m >= 0. {
                    self.exposure_vehicle_distance
                        .entry(state.vehicle_id.clone())
                        .and_modify(|last| *last = last.max(state.distance_consumed_m))
                        .or_insert(state.distance_consumed_m);
                }
            }
        }
    }

    /// A retained incumbent belongs to its old snapshot after a failed replan.
    pub fn plan_current(&self) -> bool {
        self.revision.is_some() && self.unapplied_revision.is_none()
    }
    pub fn unapplied_revision(&self) -> Option<u64> {
        self.unapplied_revision
    }
    pub fn revision(&self) -> Option<u64> {
        self.revision
    }
    pub fn solution(&self) -> Option<&Solution> {
        self.solution.as_ref()
    }

    pub fn apply(&mut self, command: Command) -> Result<Value, Vec<String>> {
        if matches!(command, Command::Snapshot) {
            return Ok(
                json!({"kind":"snapshot", "revision":self.revision, "solution":self.solution,
                "plan_current":self.plan_current(),"unapplied_revision":self.unapplied_revision,
                "dispatchable":self.plan_current() && self.solution.as_ref().is_some_and(|s|s.dispatchable)}),
            );
        }
        let event_id = match &command {
            Command::Initialize { event_id, .. } | Command::Replan { event_id, .. } => {
                event_id.clone()
            }
            Command::Snapshot => unreachable!(),
        };
        if event_id.trim().is_empty() {
            return Err(vec!["event_id must not be empty".into()]);
        }
        // Bounded payload fingerprints avoid retaining copies of enormous plans.
        let bytes = serde_json::to_vec(&command).map_err(|e| vec![e.to_string()])?;
        let identity = format!("{:x}", Sha256::digest(bytes));
        if let Some((revision, prior)) = self.accepted.get(&event_id) {
            if prior != &identity {
                return Err(vec!["event_id reused with a different payload".into()]);
            }
            return Ok(json!({"kind":"duplicate", "event_id":event_id,
                "original_revision":revision, "current_revision":self.revision}));
        }
        // Planning state commits only after a verified result. Validated physical
        // observations are retained before search, even when that search fails.
        let mut driver_additions = Vec::new();
        let exposure_boundary;
        let exposure_source_additions;
        let initial_custody;
        let mut driver_origins = self.driver_origins.clone();
        let (revision, solution, observed, commitments, locations, reply) = match command {
            Command::Initialize {
                revision, problem, ..
            } => {
                if self.revision.is_some() {
                    return Err(vec!["session is already initialized".into()]);
                }
                let solution = solve(&problem)?;
                initial_custody = Self::initial_custody(&problem);
                exposure_source_additions = Self::carries(&problem);
                exposure_boundary = exposure_source_additions.clone();
                driver_origins = problem
                    .driver_policy
                    .assignments
                    .iter()
                    .map(|a| (a.vehicle_id.clone(), a.initial_driver_id.clone()))
                    .collect();
                let commitments = problem
                    .vehicles
                    .iter()
                    .filter(|v| !v.locked_prefix.is_empty())
                    .map(|v| (v.id.clone(), v.locked_prefix.clone()))
                    .collect();
                let locations = commitment_locations(&problem, &commitments)?;
                let reply = json!({"kind":"initialized", "event_id":event_id,
                    "revision":revision, "solution":solution});
                (revision, solution, None, commitments, locations, reply)
            }
            Command::Replan {
                base_revision,
                mut request,
                ..
            } => {
                if self.revision != Some(base_revision) {
                    return Err(vec![format!(
                        "stale base_revision: expected {:?}",
                        self.revision
                    )]);
                }
                if !request.now_s.is_finite()
                    || request.now_s < 0.
                    || request.revision <= base_revision
                    || self
                        .unapplied_revision
                        .is_some_and(|pending| request.revision < pending)
                    || request
                        .previous_revision
                        .is_some_and(|v| v != base_revision)
                    || self
                        .last_observed_s
                        .is_some_and(|last| request.now_s < last)
                {
                    return Err(vec!["revision or observed time moves backward".into()]);
                }
                let definitions = completed_definitions(&request.problem, &request.completed)?;
                self.check_exposure_sources(&request.problem)?;
                for (vehicle, original) in &self.driver_origins {
                    if request
                        .problem
                        .driver_policy
                        .assignments
                        .iter()
                        .find(|a| &a.vehicle_id == vehicle)
                        .is_none_or(|a| &a.initial_driver_id != original)
                    {
                        return Err(vec!["observed driver origin cannot be replaced; declare a completed handover".into()]);
                    }
                }
                for a in &request.problem.driver_policy.assignments {
                    driver_origins
                        .entry(a.vehicle_id.clone())
                        .or_insert_with(|| a.initial_driver_id.clone());
                }
                let mut incoming_driver = HashMap::new();
                for record in &request.completed_driver_handovers {
                    let fact = crate::drivers::completed_semantics(&request.problem, record)?;
                    let bytes = serde_json::to_vec(&fact).map_err(|e| vec![e.to_string()])?;
                    let definition = format!("{:x}", Sha256::digest(bytes));
                    let key = (record.vehicle_id.clone(), record.handover_id.clone());
                    if incoming_driver
                        .insert(key.clone(), (record.clone(), definition.clone()))
                        .is_some()
                    {
                        return Err(vec!["duplicate completed driver handover".into()]);
                    }
                    driver_additions.push((key, (record.clone(), definition)));
                }
                for (key, prior) in &self.driver_history {
                    if incoming_driver.get(key) != Some(prior) {
                        return Err(vec!["completed driver handover history or semantics cannot be removed or rewritten".into()]);
                    }
                }
                let incoming: HashMap<_, _> = request
                    .completed
                    .iter()
                    .map(|r| {
                        (
                            (
                                r.vehicle_id.as_str(),
                                r.job_id.as_str(),
                                r.activity_id.as_str(),
                            ),
                            r,
                        )
                    })
                    .collect();
                for (key, previous) in &self.history {
                    let actual = incoming.get(&(key.0.as_str(), key.1.as_str(), key.2.as_str()));
                    if actual.is_none_or(|r| {
                        r.place_index != previous.place_index
                            || r.departure_s != previous.departure_s
                            || r.distance_consumed_m != previous.distance_consumed_m
                    }) {
                        return Err(vec![
                            "completed history cannot be removed or rewritten".into(),
                        ]);
                    }
                    if definitions.get(key) != self.history_definitions.get(key) {
                        return Err(vec![
                            "completed activity semantics cannot be rewritten".into(),
                        ]);
                    }
                }
                let commitments = requested_commitments(&request);
                let previous_locations = commitment_locations(&request.problem, &self.commitments)?;
                for (vehicle, locks) in &self.commitments {
                    for lock in locks {
                        let key = (
                            vehicle.clone(),
                            lock.job_id.clone(),
                            lock.activity_id.clone(),
                        );
                        if previous_locations.get(&key) != self.commitment_locations.get(&key) {
                            return Err(vec![
                                "accepted commitment location cannot be silently replaced".into(),
                            ]);
                        }
                        if incoming
                            .get(&(
                                vehicle.as_str(),
                                lock.job_id.as_str(),
                                lock.activity_id.as_str(),
                            ))
                            .is_some_and(|record| record.place_index != lock.place_index)
                        {
                            return Err(vec![
                                "accepted commitments must complete at their selected place".into(),
                            ]);
                        }
                    }
                    let remaining: Vec<_> = locks
                        .iter()
                        .filter(|lock| {
                            !incoming.contains_key(&(
                                vehicle.as_str(),
                                lock.job_id.as_str(),
                                lock.activity_id.as_str(),
                            ))
                        })
                        .cloned()
                        .collect();
                    if !remaining.is_empty()
                        && commitments
                            .get(vehicle)
                            .is_none_or(|next| !next.starts_with(&remaining))
                    {
                        return Err(vec!["accepted commitments cannot be silently removed, reordered or moved to another place".into()]);
                    }
                }
                let locations = commitment_locations(&request.problem, &commitments)?;
                self.check_exposure_odometer(&request)?;
                request.previous_revision = Some(base_revision);
                if request.previous_solution.is_none() {
                    request.previous_solution = self.solution.clone();
                }
                let result = crate::dynamic::replan_with_observation(
                    &request,
                    crate::solver::solve_from_previous,
                    |residual| {
                        self.check_onboard_custody(&request, residual)?;
                        self.check_exposure_continuity(&request, residual)?;
                        // Every source/history guard and canonical physical
                        // preparation check has passed. Search is not evidence
                        // for undoing these actual loading or handover events.
                        for (job, origin) in Self::carries(&request.problem) {
                            self.exposure_source_carries.entry(job).or_insert(origin);
                        }
                        self.exposure_onboard = Self::carries(residual);
                        self.onboard_custody = Self::observed_custody(&request);
                        self.driver_origins = driver_origins.clone();
                        self.driver_history.extend(driver_additions.iter().cloned());
                        for record in &request.completed {
                            let key = (
                                record.vehicle_id.clone(),
                                record.job_id.clone(),
                                record.activity_id.clone(),
                            );
                            self.history_definitions
                                .insert(key.clone(), definitions[&key].clone());
                            self.history.insert(key, record.clone());
                        }
                        self.remember_exposure_odometer(&request);
                        self.last_observed_s = Some(request.now_s);
                        self.unapplied_revision = Some(request.revision);
                        Ok(())
                    },
                )?;
                let revision = result.revision;
                // Observation state was committed by the validated boundary
                // callback. The remaining commit only publishes planning state.
                exposure_boundary = HashMap::new();
                exposure_source_additions = HashMap::new();
                initial_custody = HashMap::new();
                let solution = result.solution.clone();
                let reply = json!({"kind":"replanned", "event_id":event_id, "result":result});
                (
                    revision,
                    solution,
                    Some(request.now_s),
                    commitments,
                    locations,
                    reply,
                )
            }
            Command::Snapshot => unreachable!(),
        };
        self.revision = Some(revision);
        if observed.is_none() {
            for (job, origin) in exposure_source_additions {
                self.exposure_source_carries.entry(job).or_insert(origin);
            }
            self.exposure_onboard = exposure_boundary;
            self.onboard_custody = initial_custody;
            self.driver_origins = driver_origins;
        }
        self.unapplied_revision = None;
        self.solution = Some(solution);
        self.commitments = commitments;
        self.commitment_locations = locations;
        if observed.is_some() {
            self.last_observed_s = observed;
        }
        self.accepted.insert(event_id.clone(), (revision, identity));
        self.accepted_order.push_back(event_id);
        if self.accepted_order.len() > 1024 {
            if let Some(id) = self.accepted_order.pop_front() {
                self.accepted.remove(&id);
            }
        }
        Ok(reply)
    }
}
