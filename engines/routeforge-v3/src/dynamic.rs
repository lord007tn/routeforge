//! Rolling-horizon planning from explicit observations. Historical visits are
//! facts, not candidate stops. The compiler preserves per-job loads and ride
//! clocks while translating the remaining work into the static rich VRP.
use crate::{model::*, solver::solve_from_previous, verify::verify};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

fn schema() -> u32 {
    1
}
fn yes() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplanRequest {
    #[serde(default = "schema")]
    pub schema_version: u32,
    /// An external owner must atomically compare this revision before dispatch.
    pub revision: u64,
    pub previous_revision: Option<u64>,
    pub now_s: f64,
    /// Updated travel, jobs and vehicle definitions. Retain definitions for
    /// activities listed in `completed`; their actual times are never replayed
    /// against today's traffic.
    pub problem: Problem,
    pub previous_solution: Option<Solution>,
    pub vehicle_states: Vec<VehicleState>,
    #[serde(default)]
    pub completed: Vec<CompletedActivity>,
    #[serde(default)]
    pub completed_driver_handovers: Vec<crate::drivers::CompletedDriverHandover>,
    #[serde(default)]
    pub cancelled_job_ids: Vec<String>,
    #[serde(default)]
    pub committed_prefixes: Vec<CommittedPrefix>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VehicleState {
    pub vehicle_id: String,
    /// Explicit observed identity; a prior optimized plan is not evidence that
    /// a declared handover actually occurred.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_driver_id: Option<String>,
    pub location: usize,
    /// All quantities describe this boundary. With onboard load this must equal
    /// request.now_s, so future availability cannot erase onboard waiting fuel.
    /// A mid-road GPS point must be a supplied travel-oracle node.
    pub available_from_s: f64,
    pub fuel_l: Option<f64>,
    #[serde(default)]
    pub distance_consumed_m: f64,
    #[serde(default)]
    pub stops_consumed: usize,
    pub route_started_at_s: Option<f64>,
    #[serde(default)]
    pub visited_locations: Vec<usize>,
    #[serde(default)]
    pub onboard: Vec<OnboardJob>,
    #[serde(default = "yes")]
    pub available: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OnboardJob {
    pub job_id: String,
    pub load: Vec<f64>,
    /// Optional redundant observation; if supplied it must equal the actual
    /// pickup departure in the completed-activity history.
    pub pickup_departure_s: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompletedActivity {
    pub vehicle_id: String,
    pub job_id: String,
    pub activity_id: String,
    pub place_index: usize,
    pub departure_s: f64,
    /// Observed cumulative vehicle-route odometer at this completion. Required
    /// for bounded cargo; never reconstructed from a previous planned route.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance_consumed_m: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommittedPrefix {
    pub vehicle_id: String,
    pub activities: Vec<LockedActivity>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReplanAudit {
    pub completed_activities: usize,
    pub completed_job_ids: Vec<String>,
    pub cancelled_job_ids: Vec<String>,
    pub onboard_job_ids: Vec<String>,
    pub required_job_ids: Vec<String>,
    pub locked_activities: usize,
    pub retained_assignments: usize,
    pub reassigned_jobs: usize,
    pub previously_assigned_now_unassigned: usize,
    pub newly_assigned_jobs: usize,
    /// Changes to the next activity, including route-end edges, after removing
    /// completed/cancelled work from the previous plan.
    pub changed_successors: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplanResult {
    pub schema_version: u32,
    pub source_problem_type: ProblemType,
    pub revision: u64,
    pub previous_revision: Option<u64>,
    pub observed_at_s: f64,
    pub residual_problem: Problem,
    pub solution: Solution,
    pub audit: ReplanAudit,
    #[serde(default)]
    pub timings: ReplanTimings,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplanTimings {
    pub preparation_ms: u128,
    /// Backend call, including its own setup, search and verification if any.
    pub solver_call_ms: u128,
    pub independent_replay_ms: u128,
    pub audit_ms: u128,
    /// Excludes CLI input parsing and output serialization, measured externally.
    pub total_replan_ms: u128,
}

struct Prepared {
    problem: Problem,
    seed: Option<Solution>,
    audit: ReplanAudit,
}
fn error(message: impl Into<String>) -> Vec<String> {
    vec![message.into()]
}
fn finite_nonnegative(x: f64) -> bool {
    x.is_finite() && x >= 0.
}
fn equal_load(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() <= EPS)
}
fn key(job: &str, activity: &str) -> (String, String) {
    (job.into(), activity.into())
}

fn prepare(request: &ReplanRequest) -> Result<Prepared, Vec<String>> {
    request.problem.validate()?;
    if request.schema_version != 1
        || !finite_nonnegative(request.now_s)
        || request
            .previous_revision
            .is_some_and(|r| r >= request.revision)
    {
        return Err(error(
            "invalid replan schema, time or non-increasing revision",
        ));
    }
    let p = &request.problem;
    let dims = p.resources.len();
    let vehicles: HashMap<_, _> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(i, v)| (v.id.as_str(), i))
        .collect();
    let jobs: HashMap<_, _> = p
        .jobs
        .iter()
        .enumerate()
        .map(|(i, j)| (j.id.as_str(), i))
        .collect();
    let mut states = HashMap::new();
    let mut onboard = HashMap::new();
    for state in &request.vehicle_states {
        let Some(&v) = vehicles.get(state.vehicle_id.as_str()) else {
            return Err(error(format!(
                "unknown observed vehicle {}",
                state.vehicle_id
            )));
        };
        if states.insert(v, state).is_some()
            || state.location >= p.locations.len()
            || !finite_nonnegative(state.available_from_s)
            || state.available_from_s + EPS < request.now_s
            || !finite_nonnegative(state.distance_consumed_m)
            || state
                .route_started_at_s
                .is_some_and(|t| !finite_nonnegative(t) || t > request.now_s + EPS)
            || state
                .visited_locations
                .iter()
                .any(|&l| l >= p.locations.len())
        {
            return Err(error(format!(
                "invalid/duplicate vehicle observation {}",
                state.vehicle_id
            )));
        }
        match (&p.vehicles[v].fuel, state.fuel_l) {
            (Some(f), Some(fuel))
                if finite_nonnegative(fuel)
                    && fuel + EPS >= f.reserve_l
                    && fuel <= f.tank_l + EPS => {}
            (None, None) => {}
            _ => {
                return Err(error(format!(
                    "invalid or missing observed fuel {}",
                    state.vehicle_id
                )));
            }
        }
        for cargo in &state.onboard {
            let Some(&j) = jobs.get(cargo.job_id.as_str()) else {
                return Err(error("unknown onboard job"));
            };
            if cargo.load.len() != dims
                || cargo.load.iter().any(|&x| !finite_nonnegative(x))
                || !cargo.load.iter().any(|x| *x > EPS)
                || onboard.insert(j, (v, cargo)).is_some()
                || cargo
                    .pickup_departure_s
                    .is_some_and(|t| !finite_nonnegative(t) || t > request.now_s + EPS)
            {
                return Err(error(format!(
                    "invalid/duplicate onboard load {}",
                    cargo.job_id
                )));
            }
        }
    }
    if states.len() != p.vehicles.len() {
        return Err(error(
            "an explicit observation is required for every vehicle",
        ));
    }
    let mut cancelled = HashSet::new();
    for id in &request.cancelled_job_ids {
        let Some(&j) = jobs.get(id.as_str()) else {
            return Err(error(format!("unknown cancelled job {id}")));
        };
        if !cancelled.insert(j) {
            return Err(error("duplicate cancelled job"));
        }
    }
    let mut completed: HashSet<(usize, usize)> = HashSet::new();
    let mut owners = HashMap::new();
    let mut pickup_departures = HashMap::new();
    let mut history_load: Vec<Vec<f64>> = p
        .jobs
        .iter()
        .map(|j| (0..dims).map(|d| j.initial(d)).collect())
        .collect();
    let mut history_counts = vec![0usize; p.vehicles.len()];
    let mut history_places = vec![HashSet::new(); p.vehicles.len()];
    let mut vehicle_last_time = HashMap::new();
    for record in &request.completed {
        let Some(&j) = jobs.get(record.job_id.as_str()) else {
            return Err(error("unknown completed job"));
        };
        let Some(&v) = vehicles.get(record.vehicle_id.as_str()) else {
            return Err(error("unknown completion vehicle"));
        };
        let job = &p.jobs[j];
        let Some(a) = job
            .activities
            .iter()
            .position(|a| a.id == record.activity_id)
        else {
            return Err(error("unknown completed activity"));
        };
        if !finite_nonnegative(record.departure_s)
            || record.departure_s > request.now_s + EPS
            || record.departure_s > states[&v].available_from_s + EPS
            || vehicle_last_time
                .get(&v)
                .is_some_and(|t| record.departure_s + EPS < *t)
            || record.place_index >= job.activities[a].places.len()
            || !completed.insert((j, a))
            || owners.get(&j).is_some_and(|owner| *owner != v)
            || job
                .edges()
                .iter()
                .filter(|[_, b]| *b == a)
                .any(|[before, _]| !completed.contains(&(j, *before)))
        {
            return Err(error(format!(
                "invalid, duplicate, split or out-of-order history {}:{}",
                job.id, record.activity_id
            )));
        }
        owners.insert(j, v);
        vehicle_last_time.insert(v, record.departure_s);
        history_counts[v] += 1;
        history_places[v].insert(job.activities[a].places[record.place_index].location);
        for (load, change) in history_load[j]
            .iter_mut()
            .zip(&job.activities[a].load_change)
        {
            *load += change;
        }
        if history_load[j].iter().any(|x| *x < -EPS) {
            return Err(error("historical delivery precedes its load"));
        }
        if job.max_ride_time_s.is_some() && job.activities[a].kind == ActivityKind::Pickup {
            pickup_departures.insert(j, record.departure_s);
        }
    }
    for (&j, &(v, cargo)) in &onboard {
        if owners.get(&j).is_some_and(|owner| *owner != v)
            || !equal_load(&cargo.load, &history_load[j])
        {
            return Err(error(format!(
                "observed onboard load/owner disagrees with history {}",
                p.jobs[j].id
            )));
        }
        if cargo.pickup_departure_s.is_some_and(|t| {
            pickup_departures
                .get(&j)
                .is_none_or(|actual| (t - actual).abs() > EPS)
        }) {
            return Err(error(format!(
                "onboard pickup clock disagrees with history {}",
                p.jobs[j].id
            )));
        }
    }
    for (&v, state) in &states {
        let vehicle = &p.vehicles[v];
        if !state.onboard.is_empty() && (state.available_from_s - request.now_s).abs() > EPS {
            return Err(error(
                "onboard availability must equal observed now_s; future projections may not skip onboard idle fuel or ride time",
            ));
        }
        let mut load = vec![0.; dims];
        let mut groups = [0.; 3];
        let mut cargo_occupancy = crate::cargo::Occupancy::new(p, vehicle);
        for cargo in &state.onboard {
            let job_index = jobs[cargo.job_id.as_str()];
            let job = &p.jobs[job_index];
            if !crate::cargo::compatible(vehicle, job) {
                return Err(error(format!(
                    "observed cargo {} is incompatible with vehicle equipment/temperature",
                    job.id
                )));
            }
            cargo_occupancy
                .update(job_index, &cargo.load)
                .map_err(|failure| error(failure.detail))?;
            for (total, value) in load.iter_mut().zip(&cargo.load) {
                *total += value;
            }
            if let Some(seats) = p.seat_dimension() {
                if cargo.load[seats] > EPS {
                    let group = job.passenger_group.unwrap_or(PassengerGroup::Unspecified);
                    if !vehicle.allowed_passenger_groups.contains(&group) {
                        return Err(error("observed passenger is incompatible with the vehicle"));
                    }
                    let driver = state
                        .current_driver_id
                        .as_deref()
                        .and_then(|id| p.driver_policy.drivers.iter().find(|d| d.id == id));
                    if driver.is_some_and(|d| !d.allowed_passenger_groups.contains(&group)) {
                        return Err(error(
                            "observed passenger is incompatible with the current driver",
                        ));
                    }
                    groups[group.index()] += cargo.load[seats];
                }
            }
        }
        if load
            .iter()
            .zip(&vehicle.capacity)
            .any(|(load, cap)| *load > *cap + EPS)
            || (vehicle.no_mixed_passengers && groups.iter().filter(|x| **x > EPS).count() > 1)
        {
            return Err(error(format!(
                "observed vehicle {} already violates capacity/passenger policy",
                vehicle.id
            )));
        }
        if !state.onboard.is_empty() && state.available_from_s + EPS < vehicle.shift.start_s {
            return Err(error(
                "onboard observation predates the vehicle shift; supply state/fuel at its actual availability boundary",
            ));
        }
    }
    let mut exposure_carry = crate::cargo_exposure::prepare_carry(request)?;
    crate::transfers::augment_carry(request, &mut exposure_carry)?;
    let mut residual = p.clone();
    residual.driver_policy = crate::drivers::residual_policy(
        p,
        &request.vehicle_states,
        &request.completed_driver_handovers,
        request.now_s,
    )?;
    // Residual jobs can contain only a delivery from an original DARP pair.
    residual.problem_type = ProblemType::Gvrpmtw;
    let mut required: HashSet<String> = p.required_job_ids.iter().cloned().collect();
    let mut completed_jobs = Vec::new();
    let mut mapping = HashMap::new();
    let mut place_mapping = HashMap::new();
    residual.jobs.clear();
    for (j, job) in p.jobs.iter().enumerate() {
        let remaining: Vec<usize> = (0..job.activities.len())
            .filter(|&a| !completed.contains(&(j, a)))
            .collect();
        let positive = history_load[j].iter().any(|x| *x > EPS);
        if owners.contains_key(&j) && positive && !onboard.contains_key(&j) {
            return Err(error(format!(
                "missing observed onboard load for partially completed {}",
                job.id
            )));
        }
        if remaining.is_empty() {
            if positive || onboard.contains_key(&j) {
                return Err(error("fully completed job retains onboard load"));
            }
            completed_jobs.push(job.id.clone());
            required.remove(&job.id);
            continue;
        }
        if cancelled.contains(&j) {
            if onboard.contains_key(&j) || owners.contains_key(&j) {
                return Err(error(format!(
                    "cannot cancel active/onboard job {}; retain its remaining drop or use an explicit recovery model",
                    job.id
                )));
            }
            if required.contains(&job.id) {
                return Err(error("cannot cancel a required obligation"));
            }
            continue;
        }
        let mut next = job.clone();
        let remap: HashMap<usize, usize> = remaining
            .iter()
            .enumerate()
            .map(|(new, old)| (*old, new))
            .collect();
        next.activities = remaining
            .iter()
            .map(|&a| job.activities[a].clone())
            .collect();
        next.precedence = Some(
            job.edges()
                .into_iter()
                .filter_map(|[a, b]| Some([*remap.get(&a)?, *remap.get(&b)?]))
                .collect(),
        );
        next.initial_load = history_load[j].clone();
        next.already_onboard = onboard.contains_key(&j);
        if let Some(exposure) = &mut next.cargo_exposure {
            exposure.carry = exposure_carry.get(&job.id).cloned();
        }
        if let Some(&owner) = owners.get(&j).or_else(|| onboard.get(&j).map(|(v, _)| v)) {
            if job
                .allowed_vehicle_ids
                .as_ref()
                .is_some_and(|ids| !ids.contains(&p.vehicles[owner].id))
                || job.forbidden_vehicle_ids.contains(&p.vehicles[owner].id)
            {
                return Err(error(format!(
                    "updated eligibility excludes the actual owner of {}",
                    job.id
                )));
            }
            next.allowed_vehicle_ids = Some(vec![p.vehicles[owner].id.clone()]);
            required.insert(job.id.clone());
        }
        if let (Some(&pickup), Some(limit)) = (pickup_departures.get(&j), job.max_ride_time_s) {
            let deadline = pickup + limit;
            if !deadline.is_finite() {
                return Err(error("ride deadline overflow"));
            }
            for activity in &mut next.activities {
                if activity.kind == ActivityKind::Delivery {
                    for place in &mut activity.places {
                        for w in &mut place.windows {
                            w.end_s = w.end_s.min(deadline);
                        }
                        place.windows.retain(|w| w.start_s <= w.end_s);
                    }
                    let retained: Vec<_> = activity
                        .places
                        .drain(..)
                        .enumerate()
                        .filter(|(_, place)| !place.windows.is_empty())
                        .collect();
                    for (new, (old, _)) in retained.iter().enumerate() {
                        place_mapping.insert((job.id.clone(), activity.id.clone(), *old), new);
                    }
                    activity.places = retained.into_iter().map(|(_, place)| place).collect();
                    if activity.places.is_empty() {
                        return Err(error(format!(
                            "onboard ride deadline has no remaining legal delivery window {}",
                            job.id
                        )));
                    }
                }
            }
            next.max_ride_time_s = None;
        }
        let new_index = residual.jobs.len();
        for (new, &old) in remaining.iter().enumerate() {
            mapping.insert(
                key(&job.id, &job.activities[old].id),
                StopRef {
                    job: new_index,
                    activity: new,
                },
            );
            if !(pickup_departures.contains_key(&j)
                && job.max_ride_time_s.is_some()
                && job.activities[old].kind == ActivityKind::Delivery)
            {
                for place in 0..next.activities[new].places.len() {
                    place_mapping.insert(
                        (job.id.clone(), job.activities[old].id.clone(), place),
                        place,
                    );
                }
            }
        }
        residual.jobs.push(next);
    }
    let mut supplied_prefixes = HashMap::new();
    for prefix in &request.committed_prefixes {
        let Some(&v) = vehicles.get(prefix.vehicle_id.as_str()) else {
            return Err(error("unknown committed vehicle"));
        };
        if supplied_prefixes
            .insert(v, prefix.activities.clone())
            .is_some()
        {
            return Err(error("duplicate committed prefix"));
        }
    }
    for (v, vehicle) in residual.vehicles.iter_mut().enumerate() {
        let state = states[&v];
        if state.stops_consumed < history_counts[v]
            || !history_places[v]
                .iter()
                .all(|l| state.visited_locations.contains(l))
        {
            return Err(error(format!(
                "consumed stop/place history is incomplete for {}",
                vehicle.id
            )));
        }
        if state.route_started_at_s.is_none()
            && (state.distance_consumed_m > EPS
                || state.stops_consumed > 0
                || state.location != p.vehicles[v].start)
        {
            return Err(error(format!(
                "departed vehicle {} needs its actual route start time",
                vehicle.id
            )));
        }
        vehicle.depot_loading_allowed = p.vehicles[v].depot_loading_allowed
            && state.route_started_at_s.is_none()
            && state.location == p.vehicles[v].start
            && state.distance_consumed_m <= EPS
            && history_counts[v] == 0;
        vehicle.start = state.location;
        vehicle.shift.start_s = state.available_from_s.max(vehicle.shift.start_s);
        vehicle.fixed_start = true;
        let available = state.available && vehicle.shift.start_s <= vehicle.shift.end_s + EPS;
        if !available {
            vehicle.shift.end_s = vehicle.shift.start_s;
            vehicle.end = state.location;
        }
        vehicle.visited_locations.extend(&state.visited_locations);
        vehicle.visited_locations.sort_unstable();
        vehicle.visited_locations.dedup();
        if let Some(f) = &mut vehicle.fuel {
            f.initial_l = state.fuel_l.expect("fuel validated");
        }
        if let Some(max) = vehicle.max_stops {
            if state.stops_consumed > max {
                return Err(error(format!(
                    "historical stop budget already exceeded {}",
                    vehicle.id
                )));
            }
            vehicle.max_stops = Some(max - state.stops_consumed);
        }
        if let Some(max) = vehicle.max_distance_m {
            if state.distance_consumed_m > max + EPS {
                return Err(error(format!(
                    "historical distance budget already exceeded {}",
                    vehicle.id
                )));
            }
            vehicle.max_distance_m = Some((max - state.distance_consumed_m).max(0.));
        }
        if let Some(max) = vehicle.max_route_duration_s {
            let elapsed = state
                .route_started_at_s
                .map_or(0., |start| vehicle.shift.start_s - start);
            if elapsed > max + EPS {
                return Err(error(format!(
                    "historical duration budget already exceeded {}",
                    vehicle.id
                )));
            }
            vehicle.max_route_duration_s = Some((max - elapsed).max(0.));
        }
        let mut inherited = Vec::new();
        let mut pending_seen = false;
        for activity in &vehicle.locked_prefix {
            if mapping.contains_key(&key(&activity.job_id, &activity.activity_id)) {
                pending_seen = true;
                inherited.push(activity.clone());
            } else {
                let Some(&j) = jobs.get(activity.job_id.as_str()) else {
                    return Err(error("unknown inherited commitment"));
                };
                let done = p.jobs[j]
                    .activities
                    .iter()
                    .position(|a| a.id == activity.activity_id)
                    .is_some_and(|a| completed.contains(&(j, a)));
                if !done || pending_seen {
                    return Err(error("cancelled or out-of-order inherited commitment"));
                }
            }
        }
        let mut prefix = if let Some(explicit) = supplied_prefixes.remove(&v) {
            if !explicit.starts_with(&inherited) {
                return Err(error(
                    "an updated prefix may not silently replace inherited commitments",
                ));
            }
            explicit
        } else {
            inherited
        };
        for locked in &mut prefix {
            let Some(stop) = mapping.get(&key(&locked.job_id, &locked.activity_id)) else {
                return Err(error(
                    "commitment references completed/cancelled/unknown activity",
                ));
            };
            let job = &mut residual.jobs[stop.job];
            let Some(&place) = place_mapping.get(&(
                locked.job_id.clone(),
                locked.activity_id.clone(),
                locked.place_index,
            )) else {
                return Err(error(
                    "committed alternative place has no remaining legal window",
                ));
            };
            locked.place_index = place;
            if job
                .allowed_vehicle_ids
                .as_ref()
                .is_some_and(|ids| !ids.contains(&vehicle.id))
                || job.forbidden_vehicle_ids.contains(&vehicle.id)
            {
                return Err(error(
                    "commitment conflicts with actual owner/vehicle eligibility",
                ));
            }
            job.allowed_vehicle_ids = Some(vec![vehicle.id.clone()]);
            required.insert(job.id.clone());
        }
        vehicle.locked_prefix = prefix;
        if !available {
            vehicle.max_stops = Some(0);
        }
    }
    let residual_ids: HashSet<_> = residual.jobs.iter().map(|j| j.id.as_str()).collect();
    required.retain(|id| residual_ids.contains(id.as_str()));
    residual.required_job_ids = required.into_iter().collect();
    residual.required_job_ids.sort();
    crate::transfers::residual_links(request, &mut residual)?;
    residual.validate()?;
    let seed = request.previous_solution.as_ref().map(|old| {
        let mut seed = old.clone();
        seed.routes = old
            .routes
            .iter()
            .filter(|r| vehicles.contains_key(r.vehicle_id.as_str()))
            .map(|route| {
                let mut route = route.clone();
                route.stops = route
                    .visits
                    .iter()
                    .filter(|v| v.kind == "activity")
                    .filter_map(|v| {
                        mapping
                            .get(&key(v.job_id.as_deref()?, v.activity_id.as_deref()?))
                            .copied()
                    })
                    .collect();
                route
            })
            .filter(|r| !r.stops.is_empty())
            .collect();
        seed
    });
    let mut onboard_ids: Vec<_> = onboard.keys().map(|&j| p.jobs[j].id.clone()).collect();
    onboard_ids.sort();
    completed_jobs.sort();
    let mut cancelled_ids = request.cancelled_job_ids.clone();
    cancelled_ids.sort();
    let audit = ReplanAudit {
        completed_activities: completed.len(),
        completed_job_ids: completed_jobs,
        cancelled_job_ids: cancelled_ids,
        onboard_job_ids: onboard_ids,
        required_job_ids: residual.required_job_ids.clone(),
        locked_activities: residual
            .vehicles
            .iter()
            .map(|v| v.locked_prefix.len())
            .sum(),
        retained_assignments: 0,
        reassigned_jobs: 0,
        previously_assigned_now_unassigned: 0,
        newly_assigned_jobs: 0,
        changed_successors: 0,
    };
    Ok(Prepared {
        problem: residual,
        seed,
        audit,
    })
}

fn assignments(p: &Problem, s: &Solution) -> HashMap<String, String> {
    s.routes
        .iter()
        .flat_map(|r| {
            r.stops.iter().filter_map(|stop| {
                p.jobs
                    .get(stop.job)
                    .map(|j| (j.id.clone(), r.vehicle_id.clone()))
            })
        })
        .collect()
}
fn successors(p: &Problem, s: &Solution) -> HashMap<(String, String), Option<(String, String)>> {
    let mut result = HashMap::new();
    for route in &s.routes {
        let activities: Vec<_> = route
            .stops
            .iter()
            .filter_map(|s| {
                Some(key(
                    &p.jobs.get(s.job)?.id,
                    &p.jobs.get(s.job)?.activities.get(s.activity)?.id,
                ))
            })
            .collect();
        for (i, a) in activities.iter().enumerate() {
            result.insert(a.clone(), activities.get(i + 1).cloned());
        }
    }
    result
}
fn finish_audit(
    p: &Problem,
    seed: Option<&Solution>,
    solution: &Solution,
    audit: &mut ReplanAudit,
) {
    let Some(seed) = seed else {
        audit.newly_assigned_jobs = assignments(p, solution).len();
        return;
    };
    let before = assignments(p, seed);
    let after = assignments(p, solution);
    for (job, old_vehicle) in &before {
        match after.get(job) {
            Some(new_vehicle) if old_vehicle == new_vehicle => audit.retained_assignments += 1,
            Some(_) => audit.reassigned_jobs += 1,
            None => audit.previously_assigned_now_unassigned += 1,
        }
    }
    audit.newly_assigned_jobs = after.keys().filter(|id| !before.contains_key(*id)).count();
    let old_next = successors(p, seed);
    let new_next = successors(p, solution);
    audit.changed_successors = old_next
        .iter()
        .filter(|(a, next)| new_next.get(*a) != Some(*next))
        .count();
}

pub fn replan(request: &ReplanRequest) -> Result<ReplanResult, Vec<String>> {
    replan_with(request, solve_from_previous)
}

/// Compile observed operational state, invoke one backend, and independently
/// verify its proposed solution against the current residual problem.
///
/// The optional second backend argument is an **unverified warm hint**, not a
/// current incumbent. Its stop indices are remapped to the residual problem,
/// while visits, ETAs, totals, status and unassigned metadata can still describe
/// the previous world. A backend must reschedule/admit those orders under the
/// supplied problem before treating them as feasible. No solver is run before
/// the callback, and a callback error is propagated without a fallback solve.
///
/// Backend setup/search is measured by `solver_call_ms`. Preparation and final
/// verification retain their existing separate timing and budget semantics.
pub fn replan_with<F>(request: &ReplanRequest, backend: F) -> Result<ReplanResult, Vec<String>>
where
    F: FnOnce(&Problem, Option<&Solution>) -> Result<Solution, Vec<String>>,
{
    replan_with_observation(request, backend, |_| Ok(()))
}

/// The session accepts validated physical facts before planning. Keeping this
/// hook internal prevents an optimization failure from erasing accepted custody
/// history, and reuses the prepared model rather than rebuilding a dense world.
pub(crate) fn replan_with_observation<F, O>(
    request: &ReplanRequest,
    backend: F,
    observe: O,
) -> Result<ReplanResult, Vec<String>>
where
    F: FnOnce(&Problem, Option<&Solution>) -> Result<Solution, Vec<String>>,
    O: FnOnce(&Problem) -> Result<(), Vec<String>>,
{
    let started = Instant::now();
    let mut prepared = prepare(request)?;
    observe(&prepared.problem)?;
    let preparation_ms = started.elapsed().as_millis();
    let phase = Instant::now();
    let solution = backend(&prepared.problem, prepared.seed.as_ref())?;
    let solver_call_ms = phase.elapsed().as_millis();
    let phase = Instant::now();
    verify(&prepared.problem, &solution)?;
    let independent_replay_ms = phase.elapsed().as_millis();
    let phase = Instant::now();
    finish_audit(
        &prepared.problem,
        prepared.seed.as_ref(),
        &solution,
        &mut prepared.audit,
    );
    let timings = ReplanTimings {
        preparation_ms,
        solver_call_ms,
        independent_replay_ms,
        audit_ms: phase.elapsed().as_millis(),
        total_replan_ms: started.elapsed().as_millis(),
    };
    Ok(ReplanResult {schema_version:1,source_problem_type:request.problem.problem_type,revision:request.revision,previous_revision:request.previous_revision,
        observed_at_s:request.now_s,residual_problem:prepared.problem,solution,audit:prepared.audit,timings,
        warnings:vec!["Stateless result: compare its revision with current operational state before dispatch.".into(),
            "No transfers are inferred. Onboard/part-completed jobs remain on their observed vehicle.".into(),
            "Costs describe the remaining horizon; historical costs are sunk and reported separately by the caller.".into()]})
}

/// Rebuilds the residual model from observations before replaying the emitted
/// route. This catches tampering with carried loads, fuel, deadlines or locks.
pub fn verify_replan(request: &ReplanRequest, result: &ReplanResult) -> Result<(), Vec<String>> {
    let mut prepared = prepare(request)?;
    if result.schema_version != 1
        || result.source_problem_type != request.problem.problem_type
        || result.revision != request.revision
        || result.previous_revision != request.previous_revision
        || !result.observed_at_s.is_finite()
        || (result.observed_at_s - request.now_s).abs() > EPS
        || serde_json::to_value(&result.residual_problem).map_err(|e| error(e.to_string()))?
            != serde_json::to_value(&prepared.problem).map_err(|e| error(e.to_string()))?
    {
        return Err(error(
            "replan revision/time or residual state does not match observations",
        ));
    }
    verify(&prepared.problem, &result.solution)?;
    finish_audit(
        &prepared.problem,
        prepared.seed.as_ref(),
        &result.solution,
        &mut prepared.audit,
    );
    if result.audit != prepared.audit {
        return Err(error("replan audit does not match independent replay"));
    }
    Ok(())
}
