//! Coordinated direct custody transfers between explicitly declared cargo legs.
//! A bounded rendezvous search uses the existing rich route scheduler. Publication
//! always replays the original world, including cross-route timing and exposure.
use crate::dynamic::{CompletedActivity, ReplanRequest};
use crate::{model::*, schedule::schedule, travel::Network};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SynchronizedTransfer {
    pub id: String,
    /// Stable identity of the physical consignment, shared by its chain.
    pub cargo_id: String,
    pub from_job_id: String,
    pub from_activity_id: String,
    pub to_job_id: String,
    pub to_activity_id: String,
    pub location: usize,
    /// Both vehicles remain at the facility for this complete service interval.
    pub handling_s: f64,
}

fn endpoint<'a>(p: &'a Problem, job: &str, activity: &str) -> Option<(usize, usize, &'a Activity)> {
    let j = p.jobs.iter().position(|j| j.id == job)?;
    let a = p.jobs[j].activities.iter().position(|a| a.id == activity)?;
    Some((j, a, &p.jobs[j].activities[a]))
}

fn exposure_policy(job: &Job) -> Option<(&str, Option<f64>, Option<f64>)> {
    job.cargo_exposure
        .as_ref()
        .map(|x| (x.resource.as_str(), x.max_duration_s, x.max_distance_m))
}

pub(crate) fn validate(p: &Problem, errors: &mut Vec<String>) {
    let mut ids = HashSet::new();
    let mut outgoing = HashMap::new();
    let mut incoming = HashMap::new();
    for t in &p.transfers {
        let fail = |errors: &mut Vec<String>, detail: &str| {
            errors.push(format!("transfer {}: {detail}", t.id))
        };
        if t.id.is_empty()
            || t.cargo_id.is_empty()
            || !ids.insert(t.id.as_str())
            || t.location >= p.locations.len()
            || !t.handling_s.is_finite()
            || t.handling_s < 0.
            || t.from_job_id == t.to_job_id
        {
            fail(errors, "invalid identity, location or handling duration");
        }
        if outgoing.insert(t.from_job_id.as_str(), t).is_some()
            || incoming.insert(t.to_job_id.as_str(), t).is_some()
        {
            fail(
                errors,
                "branching, merging and repeated endpoints are unsupported",
            );
        }
        let (Some((from, fa, send)), Some((to, ta, receive))) = (
            endpoint(p, &t.from_job_id, &t.from_activity_id),
            endpoint(p, &t.to_job_id, &t.to_activity_id),
        ) else {
            fail(errors, "unknown endpoint");
            continue;
        };
        let sender = &p.jobs[from];
        let receiver = &p.jobs[to];
        let pair = |job: &Job| {
            job.activities.len() == 2
                && job.activities[0].kind == ActivityKind::Pickup
                && job.activities[1].kind == ActivityKind::Delivery
        };
        let residual_sender = sender.already_onboard
            && sender.activities.len() == 1
            && sender.activities[0].kind == ActivityKind::Delivery;
        if !(pair(sender) || residual_sender)
            || !pair(receiver)
            || fa + 1 != sender.activities.len()
            || ta != 0
            || send.kind != ActivityKind::Delivery
            || receive.kind != ActivityKind::Pickup
        {
            fail(
                errors,
                "use single pickup/drop legs with the transfer as sender final drop and receiver first pickup",
            );
        }
        for job in [sender, receiver] {
            if pair(job)
                && ((0..p.resources.len()).any(|d| job.initial(d) > EPS)
                    || job.activities[0].load_change.len() != p.resources.len()
                    || job.activities[1].load_change.len() != p.resources.len()
                    || !job.activities[0]
                        .load_change
                        .iter()
                        .zip(&job.activities[1].load_change)
                        .all(|(a, b)| *a >= -EPS && *b <= EPS && (a + b).abs() <= EPS))
            {
                fail(
                    errors,
                    "each original leg requires zero initial load and one unchanged pickup/drop quantity",
                );
            }
        }
        if send.load_change.len() != p.resources.len()
            || receive.load_change.len() != p.resources.len()
            || !send
                .load_change
                .iter()
                .zip(&receive.load_change)
                .all(|(a, b)| *a <= EPS && *b >= -EPS && (a + b).abs() <= EPS)
            || !receive.load_change.iter().any(|q| *q > EPS)
        {
            fail(errors, "resource quantity is not conserved");
        }
        // A chain is one indivisible physical quantity. No implicit extra loading,
        // warehouse stock, passenger relay or untracked compartment conversion.
        if sender.cargo.is_none()
            || serde_json::to_value(&sender.cargo).ok()
                != serde_json::to_value(&receiver.cargo).ok()
        {
            fail(
                errors,
                "cargo class, resource, temperature and equipment requirements must match",
            );
        }
        if exposure_policy(sender) != exposure_policy(receiver) {
            fail(
                errors,
                "exposure resource and lifetime limits must match across all legs",
            );
        }
        for activity in [send, receive] {
            if activity.places.len() != 1
                || activity.places[0].location != t.location
                || (activity.places[0].service_s - t.handling_s).abs() > EPS
            {
                fail(
                    errors,
                    "endpoints require one declared facility and equal complete handling service",
                );
            }
        }
        if let Some(before) = incoming.get(t.from_job_id.as_str()) {
            if before.cargo_id != t.cargo_id {
                fail(errors, "cargo identity changes within chain");
            }
        }
    }
    let mut done = HashSet::new();
    let mut cargo_roots = HashSet::new();
    for t in &p.transfers {
        if !incoming.contains_key(t.from_job_id.as_str())
            && !cargo_roots.insert(t.cargo_id.as_str())
        {
            errors.push(format!(
                "transfer {}: a physical cargo identity cannot name disjoint custody chains",
                t.id
            ));
        }
        if outgoing
            .get(t.to_job_id.as_str())
            .is_some_and(|next| next.cargo_id != t.cargo_id)
        {
            errors.push(format!(
                "transfer {}: cargo identity changes within chain",
                t.id
            ));
        }
        if done.contains(t.from_job_id.as_str()) {
            continue;
        }
        let mut seen = HashSet::new();
        let mut current = t.from_job_id.as_str();
        while let Some(next) = outgoing.get(current) {
            if done.contains(current) {
                break;
            }
            if !seen.insert(current) {
                errors.push(format!("transfer {}: cyclic custody chain", t.id));
                break;
            }
            current = next.to_job_id.as_str();
        }
        done.extend(seen);
    }
}

fn completion<'a>(
    request: &'a ReplanRequest,
    job: &str,
    activity: &str,
) -> Option<&'a CompletedActivity> {
    request
        .completed
        .iter()
        .find(|r| r.job_id == job && r.activity_id == activity)
}

pub(crate) fn validate_history(request: &ReplanRequest) -> Result<(), Vec<String>> {
    for t in &request.problem.transfers {
        match (
            completion(request, &t.from_job_id, &t.from_activity_id),
            completion(request, &t.to_job_id, &t.to_activity_id),
        ) {
            (None, None) => {}
            (Some(a), Some(b))
                if a.vehicle_id != b.vehicle_id
                    && (a.departure_s - b.departure_s).abs() <= EPS
                    && endpoint(&request.problem, &a.job_id, &a.activity_id)
                        .and_then(|(_, _, x)| x.places.get(a.place_index))
                        .is_some_and(|x| x.location == t.location)
                    && endpoint(&request.problem, &b.job_id, &b.activity_id)
                        .and_then(|(_, _, x)| x.places.get(b.place_index))
                        .is_some_and(|x| x.location == t.location) => {}
            _ => {
                return Err(vec![format!(
                    "transfer {} requires paired physical completion observations at its facility and synchronized departure",
                    t.id
                )]);
            }
        }
    }
    Ok(())
}

/// Carry the original physical loading clock and traveled distance through every
/// completed custody edge. Only actual event clocks/odometers enter this state.
pub(crate) fn augment_carry(
    request: &ReplanRequest,
    carries: &mut HashMap<String, CargoCarry>,
) -> Result<(), Vec<String>> {
    validate_history(request)?;
    let p = &request.problem;
    let incoming: HashMap<_, _> = p
        .transfers
        .iter()
        .map(|t| (t.to_job_id.as_str(), t))
        .collect();
    let jobs: HashMap<_, _> = p.jobs.iter().map(|j| (j.id.as_str(), j)).collect();
    let states: HashMap<_, _> = request
        .vehicle_states
        .iter()
        .map(|s| (s.vehicle_id.as_str(), s))
        .collect();
    let mut targets: HashSet<String> = carries.keys().cloned().collect();
    targets.extend(
        p.jobs
            .iter()
            .filter(|job| {
                job.cargo_exposure.is_some()
                    && job
                        .activities
                        .last()
                        .is_some_and(|a| completion(request, &job.id, &a.id).is_some())
            })
            .map(|j| j.id.clone()),
    );
    for job_id in targets {
        let job = jobs[job_id.as_str()];
        let Some(exposure) = &job.cargo_exposure else {
            continue;
        };
        let completed_drop = job
            .activities
            .last()
            .and_then(|a| completion(request, &job_id, &a.id));
        let (boundary_distance, boundary_time, observed_quantity) =
            if let Some(carry) = carries.get(&job_id) {
                (
                    carry.vehicle_distance_m,
                    request.now_s,
                    carry.cohorts.iter().map(|c| c.quantity).sum::<f64>(),
                )
            } else if let Some(drop) = completed_drop {
                let dimension = p
                    .resources
                    .iter()
                    .position(|r| r == &exposure.resource)
                    .unwrap();
                (
                    drop.distance_consumed_m.ok_or_else(|| {
                        vec!["completed transferred cargo requires observed odometer".into()]
                    })?,
                    drop.departure_s,
                    -job.activities.last().unwrap().load_change[dimension],
                )
            } else {
                continue;
            };
        let mut chain = Vec::new();
        let mut current = job_id.as_str();
        while let Some(t) = incoming.get(current) {
            if completion(request, &t.from_job_id, &t.from_activity_id).is_none() {
                break;
            }
            chain.push(*t);
            current = &t.from_job_id;
        }
        if chain.is_empty() {
            continue;
        }
        chain.reverse();
        let root = jobs[current];
        let e = root
            .cargo_exposure
            .as_ref()
            .ok_or_else(|| vec!["transfer exposure policy missing".into()])?;
        let d = p.resources.iter().position(|r| r == &e.resource).unwrap();
        let pickup = root
            .activities
            .iter()
            .find(|a| a.kind == ActivityKind::Pickup)
            .and_then(|a| completion(request, current, &a.id));
        let (mut cohorts, mut baseline) = if let Some(record) = pickup {
            let activity = root
                .activities
                .iter()
                .find(|a| a.id == record.activity_id)
                .unwrap();
            let place = &activity.places[record.place_index];
            (
                vec![CargoCohort {
                    quantity: activity.load_change[d],
                    loaded_at_s: record.departure_s - place.service_s,
                    distance_m: 0.,
                }],
                record.distance_consumed_m.ok_or_else(|| {
                    vec!["transfer origin pickup requires observed odometer".into()]
                })?,
            )
        } else if let Some(initial) = &e.carry {
            (initial.cohorts.clone(), initial.vehicle_distance_m)
        } else {
            let first =
                completion(request, &chain[0].from_job_id, &chain[0].from_activity_id).unwrap();
            let state = states
                .get(first.vehicle_id.as_str())
                .ok_or_else(|| vec!["missing transfer source vehicle observation".into()])?;
            (
                vec![CargoCohort {
                    quantity: root.initial(d),
                    loaded_at_s: state.route_started_at_s.ok_or_else(|| {
                        vec!["transfer preload requires actual route start".into()]
                    })?,
                    distance_m: 0.,
                }],
                0.,
            )
        };
        for t in &chain {
            let send = completion(request, &t.from_job_id, &t.from_activity_id).unwrap();
            let receive = completion(request, &t.to_job_id, &t.to_activity_id).unwrap();
            let end = send
                .distance_consumed_m
                .ok_or_else(|| vec!["transfer sender needs observed odometer".into()])?;
            let delta = end - baseline;
            if delta < -EPS {
                return Err(vec![
                    "transfer sender odometer precedes its custody origin".into(),
                ]);
            }
            for c in &mut cohorts {
                c.distance_m += delta.max(0.);
            }
            if cohorts.iter().any(|c| {
                e.max_duration_s
                    .is_some_and(|m| send.departure_s - c.loaded_at_s > m + EPS)
                    || e.max_distance_m.is_some_and(|m| c.distance_m > m + EPS)
            }) {
                return Err(vec![format!(
                    "completed transfer {} violates original cargo exposure",
                    t.id
                )]);
            }
            baseline = receive
                .distance_consumed_m
                .ok_or_else(|| vec!["transfer receiver needs observed odometer".into()])?;
        }
        let delta = boundary_distance - baseline;
        if delta < -EPS {
            return Err(vec![
                "observed receiver odometer precedes completed custody transfer".into(),
            ]);
        }
        for c in &mut cohorts {
            c.distance_m += delta.max(0.);
        }
        if (cohorts.iter().map(|c| c.quantity).sum::<f64>() - observed_quantity).abs() > EPS
            || cohorts.iter().any(|c| {
                e.max_duration_s
                    .is_some_and(|m| boundary_time - c.loaded_at_s > m + EPS)
                    || e.max_distance_m.is_some_and(|m| c.distance_m > m + EPS)
            })
        {
            return Err(vec![format!(
                "observed transfer cargo {job_id} violates custody quantity or original exposure"
            )]);
        }
        if let Some(carry) = carries.get_mut(&job_id) {
            carry.cohorts = cohorts;
        }
    }
    Ok(())
}

pub(crate) fn residual_links(
    request: &ReplanRequest,
    residual: &mut Problem,
) -> Result<(), Vec<String>> {
    validate_history(request)?;
    let ids: HashSet<_> = residual.jobs.iter().map(|j| j.id.as_str()).collect();
    let mut retained = Vec::new();
    for t in &request.problem.transfers {
        if completion(request, &t.from_job_id, &t.from_activity_id).is_some() {
            continue;
        }
        match (
            ids.contains(t.from_job_id.as_str()),
            ids.contains(t.to_job_id.as_str()),
        ) {
            (true, true) => retained.push(t.clone()),
            (false, false) => {}
            _ => {
                return Err(vec![format!(
                    "cannot remove one leg of pending custody transfer {}",
                    t.id
                )]);
            }
        }
    }
    residual.transfers = retained;
    Ok(())
}

fn served<'a>(s: &'a Solution, job: &str, activity: &str) -> Option<(&'a Route, &'a Visit)> {
    s.routes.iter().find_map(|r| {
        r.visits
            .iter()
            .find(|v| {
                v.kind == "activity"
                    && v.job_id.as_deref() == Some(job)
                    && v.activity_id.as_deref() == Some(activity)
            })
            .map(|v| (r, v))
    })
}

fn verify_links(
    p: &Problem,
    s: &Solution,
    links: &[&SynchronizedTransfer],
    errors: &mut Vec<String>,
) {
    for t in links {
        match (served(s,&t.from_job_id,&t.from_activity_id),served(s,&t.to_job_id,&t.to_activity_id)) {
            (None,None) => {},
            (Some((a,x)),Some((b,y))) if a.vehicle_id != b.vehicle_id
                && x.location == t.location && y.location == t.location
                && (x.service_start_s-y.service_start_s).abs() <= EPS
                && (x.departure_s-y.departure_s).abs() <= EPS
                && (x.departure_s-x.service_start_s-t.handling_s).abs() <= EPS
                && (y.departure_s-y.service_start_s-t.handling_s).abs() <= EPS => {},
            _ => errors.push(format!("transfer {}: custody endpoints must both be served by distinct vehicles at the same facility and handling interval",t.id)),
        }
    }
    verify_exposure(p, s, links, errors);
}

pub(crate) fn verify(p: &Problem, s: &Solution, errors: &mut Vec<String>) {
    if p.transfers.is_empty() {
        return;
    }
    verify_links(p, s, &p.transfers.iter().collect::<Vec<_>>(), errors);
}

/// Accumulated lifetime, including custody handling and detours, never resets at
/// the receiving pickup. The supported legs each carry one quantity unchanged.
fn verify_exposure(
    p: &Problem,
    s: &Solution,
    links: &[&SynchronizedTransfer],
    errors: &mut Vec<String>,
) {
    let incoming: HashMap<_, _> = p
        .transfers
        .iter()
        .map(|t| (t.to_job_id.as_str(), t))
        .collect();
    let by_id: HashMap<_, _> = p.jobs.iter().map(|j| (j.id.as_str(), j)).collect();
    for t in links {
        let child = &by_id[t.to_job_id.as_str()];
        let Some(limit) = child.cargo_exposure.as_ref() else {
            continue;
        };
        let Some((_, end)) = served(s, &child.id, &child.activities.last().unwrap().id) else {
            continue;
        };
        let mut current = child.id.as_str();
        let mut distance = 0.;
        let mut origins = None;
        loop {
            let job = by_id[current];
            let Some((route, drop)) = served(s, current, &job.activities.last().unwrap().id) else {
                break;
            };
            if route.stops.iter().any(|stop| {
                p.jobs
                    .get(stop.job)
                    .is_none_or(|j| stop.activity >= j.activities.len())
            }) {
                break;
            }
            if !incoming.contains_key(current) {
                let j = p.jobs.iter().position(|j| j.id == current).unwrap();
                origins = crate::cargo_exposure::unloaded_cohorts(
                    p,
                    route,
                    j,
                    job.activities.len() - 1,
                    &limit.resource,
                )
                .ok();
                break;
            }
            let pickup = job
                .activities
                .iter()
                .find(|a| a.kind == ActivityKind::Pickup)
                .and_then(|a| served(s, current, &a.id).map(|(_, v)| v));
            let mut leg_distance = 0.;
            let mut active = pickup.is_none();
            for visit in &route.visits {
                if active {
                    leg_distance += visit.distance_from_previous_m;
                }
                if pickup.is_some_and(|v| std::ptr::eq(v, visit)) {
                    active = true;
                }
                if std::ptr::eq(drop, visit) {
                    break;
                }
            }
            distance += leg_distance;
            if let Some(parent) = incoming.get(current) {
                current = &parent.from_job_id;
                continue;
            }
            break;
        }
        if origins.is_none()
            || origins.as_ref().is_some_and(|cohorts| {
                cohorts.is_empty()
                    || cohorts.iter().any(|c| {
                        end.departure_s + EPS < c.loaded_at_s
                            || limit
                                .max_duration_s
                                .is_some_and(|max| end.departure_s - c.loaded_at_s > max + EPS)
                            || limit
                                .max_distance_m
                                .is_some_and(|max| distance + c.distance_m > max + EPS)
                    })
            })
        {
            errors.push(format!("transfer chain ending {} exceeds original cargo lifetime/distance or lacks its custody origin",child.id));
        }
    }
}

fn components(p: &Problem) -> Vec<HashSet<String>> {
    // Validation guarantees disjoint directed chains, so a root walk is linear.
    let outgoing: HashMap<_, _> = p
        .transfers
        .iter()
        .map(|t| (t.from_job_id.as_str(), t.to_job_id.as_str()))
        .collect();
    let incoming: HashSet<_> = p.transfers.iter().map(|t| t.to_job_id.as_str()).collect();
    let mut groups = Vec::new();
    for t in p
        .transfers
        .iter()
        .filter(|t| !incoming.contains(t.from_job_id.as_str()))
    {
        let mut group = HashSet::new();
        let mut current = t.from_job_id.as_str();
        group.insert(current.to_owned());
        while let Some(next) = outgoing.get(current) {
            group.insert((*next).to_owned());
            current = next;
        }
        groups.push(group);
    }
    groups
}

fn normalize(p: &Problem, trial: &Problem, mut s: Solution) -> Result<Solution, Vec<String>> {
    let mut drop = HashSet::new();
    let served_jobs: HashSet<_> = s
        .routes
        .iter()
        .flat_map(|r| r.stops.iter().map(|stop| p.jobs[stop.job].id.as_str()))
        .collect();
    for group in components(p) {
        let links: Vec<_> = p
            .transfers
            .iter()
            .filter(|t| group.contains(&t.from_job_id))
            .collect();
        let mut failures = Vec::new();
        verify_links(p, &s, &links, &mut failures);
        let covered = group.iter().all(|id| served_jobs.contains(id.as_str()));
        if !covered || !failures.is_empty() {
            drop.extend(group);
        }
    }
    if !drop.is_empty() {
        let mut rebuild = trial.clone();
        // Removing another component may advance a route. Preserve each retained
        // physical rendezvous rather than independently advancing its two legs.
        for t in &p.transfers {
            if drop.contains(&t.from_job_id) {
                continue;
            }
            for (job, activity) in [
                (&t.from_job_id, &t.from_activity_id),
                (&t.to_job_id, &t.to_activity_id),
            ] {
                if let Some((_, visit)) = served(&s, job, activity) {
                    let (j, a, _) = endpoint(p, job, activity).unwrap();
                    rebuild.jobs[j].activities[a].places[0].windows = vec![Window {
                        start_s: visit.service_start_s,
                        end_s: visit.service_start_s,
                    }];
                }
            }
        }
        let net = Network::new(&rebuild);
        // Kernel mode keeps unchanged verified routes and may re-time a route the
        // bounded scheduler rejects; the default path is unchanged.
        let kernel_mode = crate::solver::kernel_enabled(p);
        let retained_endpoints: HashSet<&str> = p
            .transfers
            .iter()
            .filter(|t| !drop.contains(&t.from_job_id))
            .flat_map(|t| [t.from_job_id.as_str(), t.to_job_id.as_str()])
            .collect();
        for route in &mut s.routes {
            let before = route.stops.len();
            let mut places: Vec<usize> = route
                .visits
                .iter()
                .filter(|x| x.kind == "activity")
                .map(|x| x.place_index.unwrap_or(0))
                .collect();
            if places.len() == before {
                let mut keep = route
                    .stops
                    .iter()
                    .map(|stop| !drop.contains(&p.jobs[stop.job].id));
                places.retain(|_| keep.next().unwrap_or(false));
            }
            route
                .stops
                .retain(|stop| !drop.contains(&p.jobs[stop.job].id));
            // A route without dropped work or retained rendezvous is unchanged
            // under `rebuild`; keep its verified timing.
            if kernel_mode
                && route.stops.len() == before
                && !route
                    .stops
                    .iter()
                    .any(|stop| retained_endpoints.contains(p.jobs[stop.job].id.as_str()))
            {
                continue;
            }
            let vehicle = rebuild
                .vehicles
                .iter()
                .position(|v| v.id == route.vehicle_id)
                .unwrap();
            *route = match schedule(&rebuild, &net, vehicle, &route.stops, None) {
                Ok(r) => r,
                // The bounded scheduler can miss a valid timing the kernel
                // found; the final independent verification still applies.
                Err(f) if kernel_mode => {
                    crate::solver::kernel_retime(&rebuild, vehicle, &route.stops, &places)
                        .ok_or_else(|| vec![f.detail])?
                }
                Err(f) => return Err(vec![f.detail]),
            };
        }
        s.routes.retain(|r| !r.stops.is_empty());
        s.unassigned.retain(|u| !drop.contains(&u.job_id));
        s.unassigned.extend(drop.iter().map(|id|Unassigned{job_id:id.clone(),code:"transfer_component_not_synchronized".into(),detail:"Bounded coordinated search did not find a complete synchronized custody chain; this is not an infeasibility proof.".into()}));
    }
    s.unassigned.sort_by(|a, b| a.job_id.cmp(&b.job_id));
    let unassigned_ids: HashSet<_> = s.unassigned.iter().map(|u| u.job_id.as_str()).collect();
    s.unassigned_priority = p
        .jobs
        .iter()
        .filter(|j| unassigned_ids.contains(j.id.as_str()))
        .map(|j| j.priority)
        .sum();
    s.total_distance_m = s.routes.iter().map(|r| r.distance_m).sum();
    s.total_duration_s = s.routes.iter().map(|r| r.duration_s).sum();
    s.total_fuel_used_l = s.routes.iter().map(|r| r.fuel_used_l).sum();
    s.objective_cost = s.routes.iter().map(|r| r.objective_cost).sum();
    s.status = if s.unassigned.is_empty() {
        "complete_feasible"
    } else {
        "partial_feasible"
    }
    .into();
    s.dispatchable = (s.unassigned.is_empty() || p.config.allow_partial)
        && p.required_job_ids
            .iter()
            .all(|id| !unassigned_ids.contains(id.as_str()));
    crate::verify::verify(p, &s)?;
    Ok(s)
}

fn better(p: &Problem, candidate: &Solution, incumbent: &Solution) -> bool {
    // Set lookup: large partial plans have tens of thousands of unassigned jobs.
    let score = |s: &Solution| {
        let unassigned: HashSet<&str> = s.unassigned.iter().map(|u| u.job_id.as_str()).collect();
        (
            p.required_job_ids
                .iter()
                .filter(|id| unassigned.contains(id.as_str()))
                .count(),
            s.unassigned_priority,
            s.unassigned.len(),
        )
    };
    let (a, b) = (score(candidate), score(incumbent));
    // At equal coverage, the order the inner searches used: cost with the
    // price of jobs moved off the caller's plan.
    let cost = |s: &Solution| s.objective_cost + crate::solver::reassignment_price(p, &s.routes);
    a < b || (a == b && cost(candidate) < cost(incumbent))
}

fn accumulate(total: &mut Statistics, part: &Statistics) {
    total.search_elapsed_ms = total
        .search_elapsed_ms
        .saturating_add(part.search_elapsed_ms);
    total.iterations = total.iterations.saturating_add(part.iterations);
    total.candidate_evaluations = total
        .candidate_evaluations
        .saturating_add(part.candidate_evaluations);
    total.workers = total.workers.max(part.workers);
}

/// The time some compatible vehicle reaches activity `activity` of `job`
/// driving from its start through the job's earlier activities only; infinite
/// when none can.
fn earliest_service(p: &Problem, net: &Network<'_>, job: usize, activity: usize) -> f64 {
    p.vehicles
        .iter()
        .filter(|v| crate::schedule::compatible(p, v, &p.jobs[job]))
        .filter_map(|v| {
            let (mut at, mut time) = (v.start, v.shift.start_s);
            for (i, a) in p.jobs[job].activities[..=activity].iter().enumerate() {
                let place = a.places.first()?;
                let arrival = time + net.base(at, place.location)?.1;
                let start = place
                    .windows
                    .iter()
                    .filter(|w| arrival <= w.end_s + EPS)
                    .map(|w| arrival.max(w.start_s))
                    .min_by(f64::total_cmp)?;
                if i == activity {
                    return Some(start);
                }
                (at, time) = (place.location, start + place.service_s);
            }
            None
        })
        .fold(f64::INFINITY, f64::min)
}

fn fixed_rendezvous_times(p: &Problem) -> bool {
    !p.transfers.is_empty()
        && p.transfers.iter().all(|t| {
            // Keep genuinely variable windows and tolerance-sized handling in the
            // general coordinator. This changes search allocation, never admission.
            if t.handling_s <= EPS {
                return false;
            }
            let (Some((_, _, send)), Some((_, _, receive))) = (
                endpoint(p, &t.from_job_id, &t.from_activity_id),
                endpoint(p, &t.to_job_id, &t.to_activity_id),
            ) else {
                return false;
            };
            let (Some(a), Some(b)) = (send.places.first(), receive.places.first()) else {
                return false;
            };
            if a.windows.len() != 1 || b.windows.len() != 1 {
                return false;
            }
            let (a, b) = (a.windows[0], b.windows[0]);
            a.start_s == a.end_s && b.start_s == b.end_s && a.start_s == b.start_s
        })
}

thread_local! {
    /// Synchronized endpoint job pairs for the inner fleet kernel, which sees
    /// a trial problem whose transfer list was cleared by this coordinator.
    pub(crate) static KERNEL_TRANSFERS: std::cell::RefCell<Vec<(String, String)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The transfer pairs the kernel on this thread keeps on distinct vehicles.
pub(crate) fn kernel_pairs() -> Vec<(String, String)> {
    KERNEL_TRANSFERS.with(|pairs| pairs.borrow().clone())
}

/// Run `f` with `pairs` as this thread's transfer pairs, restoring the
/// previous ones afterwards.
pub(crate) fn with_kernel_pairs<T>(pairs: Vec<(String, String)>, f: impl FnOnce() -> T) -> T {
    let before = KERNEL_TRANSFERS.with(|x| x.replace(pairs));
    let out = f();
    KERNEL_TRANSFERS.with(|x| *x.borrow_mut() = before);
    out
}

pub(crate) fn solve(p: &Problem, seed: Option<&Solution>) -> Result<Solution, Vec<String>> {
    let pairs = p
        .transfers
        .iter()
        .map(|t| (t.from_job_id.clone(), t.to_job_id.clone()))
        .collect();
    with_kernel_pairs(pairs, || solve_coordinated(p, seed))
}

fn solve_coordinated(p: &Problem, seed: Option<&Solution>) -> Result<Solution, Vec<String>> {
    p.validate()?;
    let start = Instant::now();
    let deadline = start
        .checked_add(Duration::from_millis(p.config.time_limit_ms))
        .ok_or_else(|| vec!["transfer deadline overflow".into()])?;
    // A current-world verified incumbent is a floor. Inner independent searches
    // may disturb its coupling and must never silently erase that feasible work.
    let mut best = seed
        .filter(|s| crate::verify::verify(p, s).is_ok())
        .cloned();
    let mut work = Statistics {
        seed: p.config.seed,
        ..Statistics::default()
    };
    let mut trial = p.clone();
    trial.transfers.clear();
    let fixed_times = fixed_rendezvous_times(p);
    let quarter_ms = (p.config.time_limit_ms / 4).max(1);
    let attempt_limit = if fixed_times { 2 } else { 4 };
    // Fixed input rendezvous times are not a search dimension. Give initial
    // fleet coverage a longer contiguous search, preserving one bounded retry
    // for ownership coordination. All allocations share the original deadline.
    trial.config.time_limit_ms = if fixed_times {
        p.config
            .time_limit_ms
            .saturating_sub(p.config.time_limit_ms / 4)
            .max(1)
    } else {
        quarter_ms
    };
    let initial_remaining_ms = deadline
        .saturating_duration_since(Instant::now())
        .as_millis()
        .min(u64::MAX as u128) as u64;
    if initial_remaining_ms == 0 {
        let Some(mut incumbent) = best else {
            return Err(vec!["Transfer deadline elapsed before the first inner search; no feasibility or infeasibility conclusion was reached.".into()]);
        };
        work.elapsed_ms = start.elapsed().as_millis();
        incumbent.statistics = work;
        incumbent.warnings.push("Transfer deadline elapsed before the first inner search; retained the independently verified original incumbent.".into());
        return Ok(incumbent);
    }
    trial.config.time_limit_ms = trial.config.time_limit_ms.min(initial_remaining_ms);
    let mut raw = match crate::solver::solve_uncoupled(&trial, seed) {
        Ok(solution) => solution,
        Err(errors) => {
            let Some(mut incumbent) = best else {
                return Err(errors);
            };
            work.elapsed_ms = start.elapsed().as_millis();
            incumbent.statistics = work;
            incumbent.warnings.push("Returned the independently verified original incumbent after an inner search error; failed-attempt work counters are unavailable.".into());
            return Ok(incumbent);
        }
    };
    accumulate(&mut work, &raw.statistics);
    // A retry repeats the inner preparation (validation, eligibility, seeding
    // every route of the previous attempt); skip one the remaining time cannot
    // pay for. Small instances keep their retries.
    let overhead_ms = raw
        .statistics
        .elapsed_ms
        .saturating_sub(raw.statistics.search_elapsed_ms) as u64;
    let retry_cost_ms = 3 * overhead_ms + p.jobs.len() as u64 / 20;
    // An independently constructed baseline can violate cross-route timing.
    // Dropping that component is also illegal when it owns accepted prefixes.
    // Keep searching rather than treating an invalid baseline as solver failure.
    if let Ok(candidate) = normalize(p, &trial, raw.clone()) {
        if best
            .as_ref()
            .is_none_or(|incumbent| better(p, &candidate, incumbent))
        {
            best = Some(candidate);
        }
    }
    let net = Network::new(p);
    let mut attempts = 1;
    let mut failed_attempt = false;
    while attempts < attempt_limit
        && deadline
            .saturating_duration_since(Instant::now())
            .as_millis() as u64
            > retry_cost_ms
    {
        let mut next = p.clone();
        next.transfers.clear();
        // The observed service times are those of two separately built routes:
        // another order of the stops may meet earlier. When the first retry
        // left a transfer unserved, the second takes the earliest time
        // both sides can reach.
        let earliest = attempts == 2
            && best.as_ref().is_none_or(|s| {
                s.unassigned.iter().any(|u| {
                    p.transfers
                        .iter()
                        .any(|t| t.from_job_id == u.job_id || t.to_job_id == u.job_id)
                })
            });
        let mut possible = true;
        for t in &p.transfers {
            let (fj, fa, _) = endpoint(p, &t.from_job_id, &t.from_activity_id).unwrap();
            let (tj, ta, _) = endpoint(p, &t.to_job_id, &t.to_activity_id).unwrap();
            let send = served(&raw, &t.from_job_id, &t.from_activity_id);
            let receive = served(&raw, &t.to_job_id, &t.to_activity_id);
            let floor = if earliest {
                // The window may open long before any vehicle can be there.
                earliest_service(p, &net, fj, fa).max(earliest_service(p, &net, tj, ta))
            } else {
                send.map_or(0., |(_, v)| v.service_start_s)
                    .max(receive.map_or(0., |(_, v)| v.service_start_s))
            };
            let a = &p.jobs[fj].activities[fa].places[0];
            let b = &p.jobs[tj].activities[ta].places[0];
            let rendezvous = a
                .windows
                .iter()
                .flat_map(|x| {
                    b.windows.iter().filter_map(move |y| {
                        let lo = x.start_s.max(y.start_s).max(floor);
                        let hi = x.end_s.min(y.end_s);
                        (lo <= hi + EPS).then_some(lo)
                    })
                })
                .min_by(f64::total_cmp);
            let Some(time) = rendezvous else {
                possible = false;
                break;
            };
            next.jobs[fj].activities[fa].places[0].windows = vec![Window {
                start_s: time,
                end_s: time,
            }];
            next.jobs[tj].activities[ta].places[0].windows = vec![Window {
                start_s: time,
                end_s: time,
            }];
            if let Some((sender, _)) = send {
                if !next.jobs[tj]
                    .forbidden_vehicle_ids
                    .contains(&sender.vehicle_id)
                {
                    next.jobs[tj]
                        .forbidden_vehicle_ids
                        .push(sender.vehicle_id.clone());
                }
            }
        }
        if !possible {
            break;
        }
        next.config.time_limit_ms = deadline
            .saturating_duration_since(Instant::now())
            .as_millis()
            .min(quarter_ms as u128) as u64;
        if next.config.time_limit_ms == 0 {
            break;
        }
        next.config.seed = p.config.seed.wrapping_add(attempts);
        attempts += 1;
        match crate::solver::solve_uncoupled(&next, Some(&raw)) {
            Ok(solution) => {
                accumulate(&mut work, &solution.statistics);
                raw = solution;
                if let Ok(candidate) = normalize(p, &next, raw.clone()) {
                    if best
                        .as_ref()
                        .is_none_or(|incumbent| better(p, &candidate, incumbent))
                    {
                        best = Some(candidate);
                    }
                }
            }
            Err(_) => {
                failed_attempt = true;
                break;
            }
        }
    }
    let mut best=best.ok_or_else(||vec!["Bounded transfer coordination found no valid plan preserving the accepted prefixes; this is not an infeasibility proof.".into()])?;
    work.elapsed_ms = start.elapsed().as_millis();
    best.statistics = work;
    if failed_attempt {
        best.warnings.push("Work counters aggregate completed inner attempts; an errored inner attempt has unavailable iteration/evaluation counters.".into());
    }
    best.warnings.push(format!("Coordinated transfer search evaluated {attempts} bounded rendezvous attempts; unassigned chains are not infeasibility proofs."));
    // `best` is either the seed floor or a `normalize` result, both verified
    // against `p` above; only statistics and warnings changed since, and the
    // verifier reads neither. A repeat replay costs seconds at 1M stops.
    best.statistics.elapsed_ms = start.elapsed().as_millis();
    Ok(best)
}
