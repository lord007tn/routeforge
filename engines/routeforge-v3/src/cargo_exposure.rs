//! FIFO cargo lifetime. Search tracking and emitted-plan replay are independent.
use crate::{dynamic::ReplanRequest, model::*, schedule::Failure};
use std::collections::{HashMap, HashSet, VecDeque};

fn finite(x: f64) -> bool {
    x.is_finite() && x >= 0.
}

pub(crate) fn validate(p: &Problem, errors: &mut Vec<String>) {
    for job in &p.jobs {
        let Some(exposure) = &job.cargo_exposure else {
            continue;
        };
        let dimension = p.resources.iter().position(|r| r == &exposure.resource);
        if dimension.is_none()
            || exposure.max_duration_s.is_none() && exposure.max_distance_m.is_none()
            || exposure
                .max_duration_s
                .into_iter()
                .chain(exposure.max_distance_m)
                .any(|x| !finite(x))
        {
            errors.push(format!("invalid cargo exposure limits/resource {}", job.id));
            continue;
        }
        let d = dimension.unwrap();
        if job.activities.iter().any(|a| {
            a.load_change.get(d).is_some_and(|&x| {
                x > EPS && a.kind != ActivityKind::Pickup
                    || x < -EPS && a.kind != ActivityKind::Delivery
            })
        }) {
            errors.push(format!(
                "cargo exposure requires pickup/delivery quantity changes {}",
                job.id
            ));
        }
        if let Some(carry) = &exposure.carry {
            let vehicle = p.vehicles.iter().find(|v| v.id == carry.vehicle_id);
            let total: f64 = carry.cohorts.iter().map(|c| c.quantity).sum();
            if !job.already_onboard
                || !finite(carry.observed_at_s)
                || !finite(carry.vehicle_distance_m)
                || carry.cohorts.is_empty()
                || !total.is_finite()
                || (total - job.initial(d)).abs() > EPS
                || carry.cohorts.iter().any(|c| {
                    !finite(c.quantity)
                        || c.quantity <= EPS
                        || !finite(c.loaded_at_s)
                        || c.loaded_at_s > carry.observed_at_s + EPS
                        || !finite(c.distance_m)
                })
                || carry
                    .cohorts
                    .windows(2)
                    .any(|c| c[0].loaded_at_s > c[1].loaded_at_s + EPS)
                || vehicle.is_none_or(|v| {
                    !v.fixed_start || (v.shift.start_s - carry.observed_at_s).abs() > EPS
                })
            {
                errors.push(format!("invalid factual cargo exposure carry {}", job.id));
            }
        } else if job.already_onboard && job.initial(d) > EPS {
            errors.push(format!(
                "onboard cargo exposure requires factual carry {}",
                job.id
            ));
        }
    }
}

#[derive(Clone)]
struct Batch {
    quantity: f64,
    loaded_at: f64,
    origin_distance: f64,
}
#[derive(Clone)]
struct Tracked {
    dimension: usize,
    max_time: Option<f64>,
    max_distance: Option<f64>,
    batches: VecDeque<Batch>,
}
#[derive(Clone, Default)]
pub(crate) struct Tracker {
    jobs: HashMap<usize, Tracked>,
}

impl Tracker {
    pub(crate) fn new(p: &Problem, stops: &[StopRef], start: f64) -> Self {
        let mut jobs = HashMap::new();
        for j in stops.iter().map(|s| s.job).collect::<HashSet<_>>() {
            let job = &p.jobs[j];
            let Some(e) = &job.cargo_exposure else {
                continue;
            };
            let dimension = p
                .resources
                .iter()
                .position(|r| r == &e.resource)
                .expect("validated exposure resource");
            let batches = if let Some(carry) = &e.carry {
                carry
                    .cohorts
                    .iter()
                    .map(|c| Batch {
                        quantity: c.quantity,
                        loaded_at: c.loaded_at_s,
                        origin_distance: -c.distance_m,
                    })
                    .collect()
            } else if job.initial(dimension) > EPS {
                VecDeque::from([Batch {
                    quantity: job.initial(dimension),
                    loaded_at: start,
                    origin_distance: 0.,
                }])
            } else {
                VecDeque::new()
            };
            jobs.insert(
                j,
                Tracked {
                    dimension,
                    max_time: e.max_duration_s,
                    max_distance: e.max_distance_m,
                    batches,
                },
            );
        }
        Self { jobs }
    }
    pub(crate) fn earliest_absolute_expiry(&self) -> Option<f64> {
        self.jobs
            .values()
            .filter_map(|tracked| {
                let limit = tracked.max_time?;
                tracked
                    .batches
                    .iter()
                    .filter(|batch| batch.quantity > EPS)
                    .map(|batch| batch.loaded_at + limit)
                    .min_by(f64::total_cmp)
            })
            .min_by(f64::total_cmp)
    }
    pub(crate) fn check(&self, time: f64, distance: f64) -> Result<(), Failure> {
        for tracked in self.jobs.values() {
            for batch in &tracked.batches {
                if !time.is_finite()
                    || !distance.is_finite()
                    || time + EPS < batch.loaded_at
                    || tracked
                        .max_time
                        .is_some_and(|m| time - batch.loaded_at > m + EPS)
                    || tracked
                        .max_distance
                        .is_some_and(|m| distance - batch.origin_distance > m + EPS)
                {
                    return Err(Failure::new(
                        "cargo_exposure",
                        "cargo time/distance lifetime exceeded",
                    ));
                }
            }
        }
        Ok(())
    }
    pub(crate) fn activity(
        &mut self,
        p: &Problem,
        stop: StopRef,
        start: f64,
        finish: f64,
        distance: f64,
    ) -> Result<(), Failure> {
        self.check(finish, distance)?;
        let Some(tracked) = self.jobs.get_mut(&stop.job) else {
            return Ok(());
        };
        let change = p.jobs[stop.job].activities[stop.activity].load_change[tracked.dimension];
        if change > EPS {
            tracked.batches.push_back(Batch {
                quantity: change,
                loaded_at: start,
                origin_distance: distance,
            });
        } else if change < -EPS {
            let mut remaining = -change;
            while remaining > EPS {
                let Some(batch) = tracked.batches.front_mut() else {
                    return Err(Failure::new(
                        "cargo_exposure",
                        "cargo unload exceeds tracked FIFO quantity",
                    ));
                };
                let take = remaining.min(batch.quantity);
                batch.quantity -= take;
                remaining -= take;
                if batch.quantity <= EPS {
                    tracked.batches.pop_front();
                }
            }
        }
        self.check(finish, distance)
    }
}

/// Independent quantity-interval replay. Every unloaded quantity interval is
/// intersected with the ordered loading intervals; no search tracker is used.
pub(crate) fn replay_route(p: &Problem, route: &Route) -> Result<(), String> {
    // Index actual activity visits once. Prefix distances include every detour,
    // fuel/rest stop and other job; clocks remain the original emitted clocks.
    let mut events: HashMap<usize, Vec<(usize, &Visit, f64)>> = HashMap::new();
    let (mut distance, mut step) = (0., 0);
    for visit in &route.visits {
        distance += visit.distance_from_previous_m;
        if visit.kind != "activity" {
            continue;
        }
        let stop = *route.stops.get(step).ok_or("missing exposure activity")?;
        step += 1;
        if p.jobs[stop.job].cargo_exposure.is_some() {
            events
                .entry(stop.job)
                .or_default()
                .push((stop.activity, visit, distance));
        }
    }
    let start = route
        .visits
        .first()
        .ok_or("missing cargo route start")?
        .departure_s;
    for (j, events) in events {
        let Some(e) = &p.jobs[j].cargo_exposure else {
            continue;
        };
        let d = p
            .resources
            .iter()
            .position(|r| r == &e.resource)
            .ok_or("unknown exposure resource")?;
        let mut pickups = initial_intervals(&p.jobs[j], d, start);
        let mut quantity = pickups.last().map_or(0., |x| x.1);
        for &(activity, visit, distance) in &events {
            let amount = p.jobs[j].activities[activity].load_change[d];
            if amount > EPS {
                pickups.push((quantity, quantity + amount, visit.service_start_s, distance));
                quantity += amount;
            }
        }
        let mut delivered = 0.;
        for (activity, visit, distance) in events {
            let amount = -p.jobs[j].activities[activity].load_change[d];
            if amount <= EPS {
                continue;
            }
            let end = delivered + amount;
            for (low, high, loaded, origin) in &pickups {
                if high.min(end) - low.max(delivered) > EPS
                    && (visit.departure_s + EPS < *loaded
                        || e.max_duration_s
                            .is_some_and(|m| visit.departure_s - loaded > m + EPS)
                        || e.max_distance_m
                            .is_some_and(|m| distance - origin > m + EPS))
                {
                    return Err(format!("cargo exposure violated {}", p.jobs[j].id));
                }
            }
            delivered = end;
        }
    }
    Ok(())
}

/// (quantity lower bound, upper bound, loading clock, route distance origin).
fn loading_intervals(
    p: &Problem,
    route: &Route,
    j: usize,
    d: usize,
) -> Result<Vec<(f64, f64, f64, f64)>, String> {
    let job = &p.jobs[j];
    let start = route
        .visits
        .first()
        .ok_or("missing cargo route start")?
        .departure_s;
    let mut intervals = initial_intervals(job, d, start);
    let mut quantity = intervals.last().map_or(0., |x| x.1);
    let mut distance = 0.;
    let mut step = 0;
    for visit in &route.visits {
        distance += visit.distance_from_previous_m;
        if visit.kind != "activity" {
            continue;
        }
        let stop = *route
            .stops
            .get(step)
            .ok_or("missing cargo route activity")?;
        step += 1;
        if stop.job == j {
            let amount = job.activities[stop.activity].load_change[d];
            if amount > EPS {
                intervals.push((quantity, quantity + amount, visit.service_start_s, distance));
                quantity += amount;
            }
        }
    }
    Ok(intervals)
}

fn initial_intervals(job: &Job, d: usize, start: f64) -> Vec<(f64, f64, f64, f64)> {
    let mut intervals = Vec::new();
    let mut quantity = 0.;
    if let Some(carry) = job.cargo_exposure.as_ref().and_then(|e| e.carry.as_ref()) {
        for c in &carry.cohorts {
            intervals.push((
                quantity,
                quantity + c.quantity,
                c.loaded_at_s,
                -c.distance_m,
            ));
            quantity += c.quantity;
        }
    } else if job.initial(d) > EPS {
        quantity = job.initial(d);
        intervals.push((0., quantity, start, 0.));
    }
    intervals
}

/// Cohorts unloaded at one endpoint, for a cross-vehicle transfer replay.
pub(crate) fn unloaded_cohorts(
    p: &Problem,
    route: &Route,
    j: usize,
    a: usize,
    resource: &str,
) -> Result<Vec<CargoCohort>, String> {
    let d = p
        .resources
        .iter()
        .position(|r| r == resource)
        .ok_or("unknown transfer exposure resource")?;
    let intervals = loading_intervals(p, route, j, d)?;
    let mut delivered = 0.;
    let mut distance = 0.;
    let mut step = 0;
    for visit in &route.visits {
        distance += visit.distance_from_previous_m;
        if visit.kind != "activity" {
            continue;
        }
        let stop = *route
            .stops
            .get(step)
            .ok_or("missing transfer exposure activity")?;
        step += 1;
        if stop.job != j {
            continue;
        }
        let amount = -p.jobs[j].activities[stop.activity].load_change[d];
        if amount <= EPS {
            continue;
        }
        if stop.activity == a {
            return Ok(intervals
                .into_iter()
                .filter_map(|(lo, hi, time, origin)| {
                    let quantity = hi.min(delivered + amount) - lo.max(delivered);
                    (quantity > EPS).then_some(CargoCohort {
                        quantity,
                        loaded_at_s: time,
                        distance_m: distance - origin,
                    })
                })
                .collect());
        }
        delivered += amount;
    }
    Err("transfer unload endpoint absent".into())
}

/// Reconstruct carries only from observed histories and odometer boundaries.
/// Old planned travel is deliberately never consulted.
pub(crate) fn prepare_carry(
    request: &ReplanRequest,
) -> Result<HashMap<String, CargoCarry>, Vec<String>> {
    let p = &request.problem;
    if !p.jobs.iter().any(|j| j.cargo_exposure.is_some()) {
        return Ok(HashMap::new());
    }
    let states: HashMap<_, _> = request
        .vehicle_states
        .iter()
        .map(|s| (s.vehicle_id.as_str(), s))
        .collect();
    let jobs: HashMap<_, _> = p.jobs.iter().map(|j| (j.id.as_str(), j)).collect();
    let mut observed_last = HashMap::new();
    let mut by_job: HashMap<&str, Vec<_>> = HashMap::new();
    for record in &request.completed {
        by_job
            .entry(record.job_id.as_str())
            .or_default()
            .push(record);
        let bounded = jobs
            .get(record.job_id.as_str())
            .is_some_and(|j| j.cargo_exposure.is_some());
        if bounded && record.distance_consumed_m.is_none() {
            return Err(vec![format!(
                "cargo exposure history needs observed odometer {}:{}",
                record.job_id, record.activity_id
            )]);
        }
        if let Some(distance) = record.distance_consumed_m {
            if !finite(distance)
                || states
                    .get(record.vehicle_id.as_str())
                    .is_none_or(|s| distance > s.distance_consumed_m + EPS)
                || observed_last
                    .get(record.vehicle_id.as_str())
                    .is_some_and(|last| distance + EPS < *last)
            {
                return Err(vec![
                    "completed odometer is invalid, decreases or exceeds observed vehicle distance"
                        .into(),
                ]);
            }
            observed_last.insert(record.vehicle_id.as_str(), distance);
        }
    }
    let onboard_by_job: HashMap<_, _> = request
        .vehicle_states
        .iter()
        .flat_map(|s| s.onboard.iter().map(move |o| (o.job_id.as_str(), s)))
        .collect();
    let mut result = HashMap::new();
    for job in &p.jobs {
        let Some(e) = &job.cargo_exposure else {
            continue;
        };
        let d = p
            .resources
            .iter()
            .position(|r| r == &e.resource)
            .expect("validated exposure resource");
        let records = by_job
            .get(job.id.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let onboard = onboard_by_job.get(job.id.as_str()).copied();
        let owner = onboard
            .map(|s| s.vehicle_id.as_str())
            .or_else(|| records.first().map(|r| r.vehicle_id.as_str()))
            .or_else(|| e.carry.as_ref().map(|c| c.vehicle_id.as_str()));
        let Some(owner) = owner else { continue };
        let state = states
            .get(owner)
            .ok_or_else(|| vec!["missing cargo exposure vehicle state".into()])?;
        let mut batches: VecDeque<Batch> = if let Some(carry) = &e.carry {
            if carry.vehicle_id != owner
                || carry.observed_at_s > request.now_s + EPS
                || carry.vehicle_distance_m > state.distance_consumed_m + EPS
            {
                return Err(vec![
                    "cargo carry boundary disagrees with observed vehicle".into(),
                ]);
            }
            carry
                .cohorts
                .iter()
                .map(|c| Batch {
                    quantity: c.quantity,
                    loaded_at: c.loaded_at_s,
                    origin_distance: carry.vehicle_distance_m - c.distance_m,
                })
                .collect()
        } else if job.initial(d) > EPS {
            let start = state.route_started_at_s.ok_or_else(|| {
                vec!["initial cargo exposure history requires actual route start".into()]
            })?;
            VecDeque::from([Batch {
                quantity: job.initial(d),
                loaded_at: start,
                origin_distance: 0.,
            }])
        } else {
            VecDeque::new()
        };
        for record in records {
            if record.vehicle_id != owner {
                return Err(vec![
                    "cargo exposure history changes owner without an explicit transfer".into(),
                ]);
            }
            if e.carry.as_ref().is_some_and(|c| {
                record.departure_s + EPS < c.observed_at_s
                    || record.distance_consumed_m.unwrap() + EPS < c.vehicle_distance_m
            }) {
                return Err(vec![
                    "cargo completion precedes its carry observation boundary".into(),
                ]);
            }
            let a = job
                .activities
                .iter()
                .find(|a| a.id == record.activity_id)
                .ok_or_else(|| vec!["unknown cargo exposure activity".into()])?;
            let place = a
                .places
                .get(record.place_index)
                .ok_or_else(|| vec!["unknown cargo exposure place".into()])?;
            let distance = record.distance_consumed_m.unwrap();
            let start = record.departure_s - place.service_s;
            if !finite(start)
                || batches.iter().any(|b| {
                    record.departure_s + EPS < b.loaded_at
                        || e.max_duration_s
                            .is_some_and(|m| record.departure_s - b.loaded_at > m + EPS)
                        || e.max_distance_m
                            .is_some_and(|m| distance - b.origin_distance > m + EPS)
                })
            {
                return Err(vec![format!(
                    "completed history violates cargo exposure {}",
                    job.id
                )]);
            }
            let change = a.load_change[d];
            if change > EPS {
                batches.push_back(Batch {
                    quantity: change,
                    loaded_at: start,
                    origin_distance: distance,
                });
            } else if change < -EPS {
                let mut amount = -change;
                while amount > EPS {
                    let Some(batch) = batches.front_mut() else {
                        return Err(vec!["completed cargo unload exceeds FIFO load".into()]);
                    };
                    let take = amount.min(batch.quantity);
                    batch.quantity -= take;
                    amount -= take;
                    if batch.quantity <= EPS {
                        batches.pop_front();
                    }
                }
            }
            if batches.iter().any(|b| {
                e.max_duration_s
                    .is_some_and(|m| record.departure_s - b.loaded_at > m + EPS)
                    || e.max_distance_m
                        .is_some_and(|m| distance - b.origin_distance > m + EPS)
            }) {
                return Err(vec![format!(
                    "completed loading service violates cargo exposure {}",
                    job.id
                )]);
            }
        }
        if onboard.is_some() && !batches.is_empty() {
            result.insert(
                job.id.clone(),
                CargoCarry {
                    observed_at_s: request.now_s,
                    vehicle_id: owner.into(),
                    vehicle_distance_m: state.distance_consumed_m,
                    cohorts: batches
                        .into_iter()
                        .map(|b| CargoCohort {
                            quantity: b.quantity,
                            loaded_at_s: b.loaded_at,
                            distance_m: state.distance_consumed_m - b.origin_distance,
                        })
                        .collect(),
                },
            );
        }
    }
    Ok(result)
}

/// Check a new accepted boundary against retained custody facts. This closes
/// the no-completed-pickup case: a replacement world is not loading evidence.
pub(crate) fn verify_carry_continuity(
    previous: &CargoCarry,
    resource: &str,
    job: &Job,
    records: &[&crate::dynamic::CompletedActivity],
    observed_distance: f64,
    current: Option<&CargoCarry>,
    problem: &Problem,
) -> Result<(), Vec<String>> {
    let fail = || {
        vec!["onboard cargo cohort origins/quantity require matching observed pickup, unload or transfer facts".into()]
    };
    let exposure = job
        .cargo_exposure
        .as_ref()
        .filter(|e| e.resource == resource)
        .ok_or_else(fail)?;
    let d = problem
        .resources
        .iter()
        .position(|name| name == resource)
        .ok_or_else(fail)?;
    let mut cohorts: VecDeque<_> = previous.cohorts.iter().cloned().collect();
    let mut baseline = previous.vehicle_distance_m;
    for record in records {
        let distance = record.distance_consumed_m.ok_or_else(fail)?;
        if record.vehicle_id != previous.vehicle_id
            || record.departure_s + EPS < previous.observed_at_s
            || distance + EPS < baseline
        {
            return Err(fail());
        }
        for cohort in &mut cohorts {
            cohort.distance_m += (distance - baseline).max(0.);
        }
        baseline = distance;
        let activity = job
            .activities
            .iter()
            .find(|a| a.id == record.activity_id)
            .ok_or_else(fail)?;
        let place = activity.places.get(record.place_index).ok_or_else(fail)?;
        if cohorts.iter().any(|c| {
            record.departure_s + EPS < c.loaded_at_s
                || exposure
                    .max_duration_s
                    .is_some_and(|m| record.departure_s - c.loaded_at_s > m + EPS)
                || exposure
                    .max_distance_m
                    .is_some_and(|m| c.distance_m > m + EPS)
        }) {
            return Err(fail());
        }
        let change = activity.load_change[d];
        if change > EPS {
            cohorts.push_back(CargoCohort {
                quantity: change,
                loaded_at_s: record.departure_s - place.service_s,
                distance_m: 0.,
            });
        } else if change < -EPS {
            let mut amount = -change;
            while amount > EPS {
                let cohort = cohorts.front_mut().ok_or_else(fail)?;
                let take = amount.min(cohort.quantity);
                cohort.quantity -= take;
                amount -= take;
                if cohort.quantity <= EPS {
                    cohorts.pop_front();
                }
            }
        }
    }
    if observed_distance + EPS < baseline {
        return Err(fail());
    }
    for cohort in &mut cohorts {
        cohort.distance_m += (observed_distance - baseline).max(0.);
    }
    if cohorts.is_empty() {
        return if current.is_none() {
            Ok(())
        } else {
            Err(fail())
        };
    }
    let current = current.ok_or_else(fail)?;
    if current.vehicle_id != previous.vehicle_id
        || current.observed_at_s + EPS < previous.observed_at_s
        || (current.vehicle_distance_m - observed_distance).abs() > EPS
        || current.cohorts.len() != cohorts.len()
        || current.cohorts.iter().zip(&cohorts).any(|(next, before)| {
            (next.quantity - before.quantity).abs() > EPS
                || (next.loaded_at_s - before.loaded_at_s).abs() > EPS
                || (next.distance_m - before.distance_m).abs() > EPS
        })
    {
        return Err(fail());
    }
    Ok(())
}
