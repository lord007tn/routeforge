//! Replays emitted visits. It deliberately does not call the search scheduler
//! or its sequence/load checker. The travel oracle is shared as the input model.
use crate::{model::*, travel::Network};
use std::collections::{HashMap, HashSet};

fn same(a: f64, b: f64) -> bool {
    a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-4
}
fn group(p: &Problem, j: &Job) -> Option<PassengerGroup> {
    let d = p.seat_dimension()?;
    (j.initial(d) > EPS || j.activities.iter().any(|a| a.load_change[d].abs() > EPS))
        .then_some(j.passenger_group.unwrap_or(PassengerGroup::Unspecified))
}
fn push(errors: &mut Vec<String>, ok: bool, message: impl Into<String>) {
    if !ok && errors.len() < 100 {
        errors.push(message.into());
    }
}
fn check_load(
    p: &Problem,
    v: &Vehicle,
    load: &[f64],
    groups: &[f64; 3],
    own: &HashMap<usize, Vec<f64>>,
    cargo_jobs: &HashSet<usize>,
    errors: &mut Vec<String>,
) {
    push(
        errors,
        load.iter()
            .zip(&v.capacity)
            .all(|(a, b)| a.is_finite() && *a >= -EPS && *a <= *b + EPS),
        format!("capacity violated on {}", v.id),
    );
    push(
        errors,
        !v.no_mixed_passengers || groups.iter().filter(|x| **x > EPS).count() <= 1,
        format!("passenger mixing on {}", v.id),
    );
    if cargo_jobs.is_empty() {
        return;
    }
    let classes: HashSet<_> = cargo_jobs
        .iter()
        .filter_map(|&job| {
            let remaining = &own[&job];
            let cargo = p.jobs[job].cargo.as_ref()?;
            let dimension = p
                .resources
                .iter()
                .position(|name| name == &cargo.resource)?;
            (remaining[dimension] > EPS).then_some(cargo.class_id.as_str())
        })
        .collect();
    push(
        errors,
        !v.cargo.as_ref().is_some_and(|cargo| cargo.no_mixed_classes) || classes.len() <= 1,
        format!("cargo class mixing on {}", v.id),
    );
    push(
        errors,
        !p.cargo_policy
            .incompatible_pairs
            .iter()
            .any(|[a, b]| classes.contains(a.as_str()) && classes.contains(b.as_str())),
        format!("incompatible cargo classes on {}", v.id),
    );
}

/// Authoritative quantities derived by replay, suitable for downstream pricing.
/// Reported route and solution totals are only consistency checks.
#[derive(Clone, Debug)]
pub struct RouteMetrics {
    pub vehicle_id: String,
    pub distance_m: f64,
    pub duration_s: f64,
    pub fuel_used_l: f64,
}

#[derive(Clone, Debug)]
pub struct ReplayMetrics {
    pub routes: Vec<RouteMetrics>,
    pub total_duration_s: f64,
}

pub fn verify(p: &Problem, s: &Solution) -> Result<(), Vec<String>> {
    replay_metrics(p, s).map(|_| ())
}

pub fn replay_metrics(p: &Problem, s: &Solution) -> Result<ReplayMetrics, Vec<String>> {
    p.validate()?;
    let net = Network::new(p);
    let driver_roster = crate::drivers::DriverIndex::new(p);
    let vehicle_by_id: HashMap<_, _> = p.vehicles.iter().map(|v| (v.id.as_str(), v)).collect();
    let job_by_id: HashMap<_, _> = p
        .jobs
        .iter()
        .enumerate()
        .map(|(i, job)| (job.id.as_str(), i))
        .collect();
    let station_by_id: HashMap<_, _> = p
        .fuel_stations
        .iter()
        .map(|station| (station.id.as_str(), station))
        .collect();
    let mut errors = Vec::new();
    let mut vehicles_seen = HashSet::new();
    let mut job_owner = HashMap::new();
    let mut global_activities = HashSet::new();
    let mut total_distance = 0.;
    let mut total_duration = 0.;
    let mut total_fuel = 0.;
    let mut total_cost = 0.;
    let mut route_metrics = Vec::new();
    for route in &s.routes {
        let Some(&v) = vehicle_by_id.get(route.vehicle_id.as_str()) else {
            errors.push("unknown route vehicle".into());
            continue;
        };
        push(
            &mut errors,
            vehicles_seen.insert(&v.id),
            format!("duplicate route for {}", v.id),
        );
        if route.stops.is_empty() || route.visits.len() < 2 {
            errors.push(format!("empty or malformed emitted route {}", v.id));
            continue;
        }
        if route
            .stops
            .iter()
            .any(|r| r.job >= p.jobs.len() || r.activity >= p.jobs[r.job].activities.len())
        {
            errors.push("invalid activity indices".into());
            continue;
        }
        let jobs: HashSet<_> = route.stops.iter().map(|r| r.job).collect();
        push(
            &mut errors,
            route.stops.len() >= v.locked_prefix.len(),
            "locked prefix truncated",
        );
        for (lock, stop) in v.locked_prefix.iter().zip(&route.stops) {
            let job = &p.jobs[stop.job];
            push(
                &mut errors,
                job.id == lock.job_id && job.activities[stop.activity].id == lock.activity_id,
                "locked prefix changed",
            );
        }
        let dims = p.resources.len();
        let mut load = vec![0.; dims];
        let mut groups = [0.; 3];
        let seats = p.seat_dimension();
        let mut own = HashMap::new();
        // Multi-trip routes: reload visits open trips; a job's depot goods are
        // loaded when the trip of its first activity starts.
        let mut stop_trip = Vec::with_capacity(route.stops.len());
        let mut trips = 0usize;
        for visit in &route.visits {
            match visit.kind.as_str() {
                "reload" => trips += 1,
                "activity" => stop_trip.push(trips),
                _ => {}
            }
        }
        let first_trip = |j: usize| {
            route
                .stops
                .iter()
                .zip(&stop_trip)
                .find(|(r, _)| r.job == j)
                .map_or(0, |(_, t)| *t)
        };
        let loaded_later = |j: usize| {
            v.reload.is_some()
                && !p.jobs[j].already_onboard
                && first_trip(j) > 0
                && (0..p.resources.len()).any(|d| p.jobs[j].initial(d) > EPS)
        };
        for &j in &jobs {
            let job = &p.jobs[j];
            push(
                &mut errors,
                job_owner.insert(j, &v.id).is_none(),
                format!("job {} split between routes", job.id),
            );
            push(
                &mut errors,
                (v.depot_loading_allowed
                    || job.already_onboard
                    || (0..dims).all(|d| job.initial(d) <= EPS)
                    || loaded_later(j))
                    && job
                        .cargo_exposure
                        .as_ref()
                        .and_then(|e| e.carry.as_ref())
                        .is_none_or(|carry| carry.vehicle_id == v.id)
                    && job
                        .allowed_vehicle_ids
                        .as_ref()
                        .is_none_or(|ids| ids.contains(&v.id))
                    && !job.forbidden_vehicle_ids.contains(&v.id)
                    && job.required_skills.iter().all(|x| v.skills.contains(x)),
                format!("vehicle compatibility {}", job.id),
            );
            push(
                &mut errors,
                group(p, job).is_none_or(|g| v.allowed_passenger_groups.contains(&g)),
                format!("passenger eligibility {}", job.id),
            );
            if let Some(required) = &job.cargo {
                push(
                    &mut errors,
                    required.required_equipment.iter().all(|equipment| {
                        v.cargo
                            .as_ref()
                            .is_some_and(|cargo| cargo.equipment.contains(equipment))
                    }) && required.temperature_c.is_none_or(|allowed| {
                        v.cargo
                            .as_ref()
                            .and_then(|cargo| cargo.temperature_c)
                            .is_some_and(|maintained| {
                                maintained.min_c >= allowed.min_c
                                    && maintained.max_c <= allowed.max_c
                            })
                    }),
                    format!("cargo equipment/temperature compatibility {}", job.id),
                );
            }
            let x: Vec<_> = (0..dims).map(|d| job.initial(d)).collect();
            if loaded_later(j) {
                // Loaded at a reload; only plain goods may wait for one.
                push(
                    &mut errors,
                    job.cargo.is_none() && job.cargo_exposure.is_none() && group(p, job).is_none(),
                    format!(
                        "goods of {} with a cargo class, lifetime or passenger group load at the start",
                        job.id
                    ),
                );
                own.insert(j, vec![0.; dims]);
                continue;
            }
            for d in 0..dims {
                load[d] += x[d];
            }
            if let (Some(d), Some(g)) = (seats, group(p, job)) {
                groups[g.index()] += x[d];
            }
            own.insert(j, x);
        }
        let mut reloads = 0usize;
        let mut cargo_jobs: HashSet<_> = jobs
            .iter()
            .copied()
            .filter(|&j| {
                p.jobs[j].cargo.as_ref().is_some_and(|cargo| {
                    let d = p
                        .resources
                        .iter()
                        .position(|r| r == &cargo.resource)
                        .expect("validated resource");
                    own[&j][d] > EPS
                })
            })
            .collect();
        check_load(p, v, &load, &groups, &own, &cargo_jobs, &mut errors);
        let initial = &route.visits[0];
        let drivers = driver_roster.context(v);
        let mut driver_index = 0;
        let mut rest_clock = drivers.rest_clock(0);
        let onboard_groups = |groups: &[f64; 3]| {
            (0..3).fold(0u8, |m, g| if groups[g] > EPS { m | 1 << g } else { m })
        };
        push(
            &mut errors,
            drivers.carries(0, onboard_groups(&groups)),
            format!(
                "onboard passenger group not permitted for the initial driver of {}",
                v.id
            ),
        );
        push(
            &mut errors,
            initial.driver_id.as_deref() == drivers.id(0) && initial.handover_id.is_none(),
            "initial driver identity mismatch",
        );
        push(
            &mut errors,
            initial.kind == "start"
                && initial.location == v.start
                && initial.arrival_s >= v.shift.start_s - EPS
                && initial.departure_s <= v.shift.end_s + EPS
                && (!v.fixed_start || same(initial.departure_s, v.shift.start_s))
                && same(initial.arrival_s, initial.service_start_s)
                && same(initial.arrival_s, initial.departure_s),
            format!("invalid start depot {}", v.id),
        );
        push(
            &mut errors,
            initial.job_id.is_none()
                && initial.activity_id.is_none()
                && initial.station_id.is_none()
                && initial.place_index.is_none()
                && same(initial.fuel_added_l, 0.)
                && same(initial.distance_from_previous_m, 0.)
                && same(initial.driving_from_previous_s, 0.)
                && same(initial.closure_wait_from_previous_s, 0.),
            "invalid start metadata",
        );
        push(
            &mut errors,
            initial.load_after.len() == dims
                && initial
                    .load_after
                    .iter()
                    .zip(&load)
                    .all(|(a, b)| same(*a, *b)),
            "initial load mismatch",
        );
        let mut fuel = v.fuel.as_ref().map(|x| x.initial_l);
        push(
            &mut errors,
            match (fuel, initial.fuel_after_l) {
                (Some(a), Some(b)) => same(a, b),
                (None, None) => true,
                _ => false,
            },
            "initial fuel mismatch",
        );
        let mut distance = 0.;
        let mut used = 0.;
        let mut added = 0.;
        let mut activity_index = 0;
        let mut seen = HashSet::new();
        let mut places: HashSet<_> = v.visited_locations.iter().copied().collect();
        let mut ride_departures = HashMap::new();
        let start_departure = if v.fixed_start {
            v.shift.start_s
        } else {
            initial.departure_s
        };
        let mut replay_departure = start_departure;
        for (idx, visit) in route.visits.iter().enumerate().skip(1) {
            let prev = &route.visits[idx - 1];
            if visit.location >= p.locations.len() || prev.location >= p.locations.len() {
                errors.push("visit location out of range".into());
                continue;
            }
            let Some(leg) = net.leg(prev.location, visit.location, replay_departure, v, &load)
            else {
                errors.push("unreachable or closed travel leg".into());
                continue;
            };
            if leg.arrival_s > replay_departure + EPS && drivers.id(driver_index).is_some() {
                push(
                    &mut errors,
                    drivers.available(driver_index, replay_departure, leg.arrival_s),
                    "driving or road-closure work crosses driver unavailability",
                );
            }
            if visit.kind != "driver_handover" {
                push(
                    &mut errors,
                    visit.driver_id.as_deref() == drivers.id(driver_index)
                        && visit.handover_id.is_none(),
                    "visit driver identity mismatch",
                );
            }
            push(
                &mut errors,
                same(visit.arrival_s, leg.arrival_s)
                    && same(visit.distance_from_previous_m, leg.distance_m)
                    && same(visit.driving_from_previous_s, leg.driving_s)
                    && same(visit.closure_wait_from_previous_s, leg.closure_wait_s),
                format!("travel replay mismatch on {} visit {}", v.id, idx),
            );
            if let Some(rules) = drivers.rest(driver_index) {
                push(
                    &mut errors,
                    rules.drive(&mut rest_clock, leg.driving_s),
                    format!("driving into {} visit {} exceeds the rest rules", v.id, idx),
                );
            }
            push(
                &mut errors,
                visit.service_start_s.is_finite()
                    && visit.departure_s.is_finite()
                    && visit.service_start_s + EPS >= visit.arrival_s
                    && visit.departure_s + EPS >= visit.service_start_s
                    && visit.departure_s <= v.shift.end_s + EPS,
                "invalid visit timing",
            );
            distance += leg.distance_m;
            if let Some(f) = &v.fuel {
                used += leg.fuel_l;
                let left = fuel.unwrap_or(0.) - leg.fuel_l;
                push(
                    &mut errors,
                    left + EPS >= f.reserve_l,
                    "fuel reserve exhausted during travel",
                );
                fuel = Some(left);
            }
            // Service start is a legal waiting decision. Arrival and departure
            // are consequences of the oracle and declared work, not decisions.
            let service_start = visit.service_start_s.max(leg.arrival_s);
            let mut next_departure = leg.arrival_s;
            match visit.kind.as_str() {
                "activity" => {
                    if let Some(rules) = drivers.rest(driver_index) {
                        if rules.waiting_counts_as_rest {
                            rules.credit(&mut rest_clock, service_start - leg.arrival_s);
                        }
                    }
                    let Some(&r) = route.stops.get(activity_index) else {
                        errors.push("too many activity visits".into());
                        continue;
                    };
                    activity_index += 1;
                    if let Some(lock) = v.locked_prefix.get(activity_index - 1) {
                        push(
                            &mut errors,
                            visit.place_index == Some(lock.place_index),
                            "locked place changed",
                        );
                    }
                    let job = &p.jobs[r.job];
                    let a = &job.activities[r.activity];
                    push(
                        &mut errors,
                        visit.job_id.as_deref() == Some(&job.id)
                            && visit.activity_id.as_deref() == Some(&a.id)
                            && visit.station_id.is_none()
                            && same(visit.fuel_added_l, 0.),
                        "activity identity mismatch",
                    );
                    push(
                        &mut errors,
                        seen.insert(r) && global_activities.insert(r),
                        "duplicate activity",
                    );
                    push(
                        &mut errors,
                        job.edges()
                            .iter()
                            .filter(|[_, b]| *b == r.activity)
                            .all(|[before, _]| {
                                seen.contains(&StopRef {
                                    job: r.job,
                                    activity: *before,
                                })
                            }),
                        format!("precedence violated {}", job.id),
                    );
                    let place = visit.place_index.and_then(|i| a.places.get(i));
                    if let Some(place) = place {
                        next_departure = service_start + place.service_s;
                        if drivers.id(driver_index).is_some() {
                            push(
                                &mut errors,
                                drivers.available(driver_index, service_start, next_departure),
                                "customer service crosses driver unavailability",
                            );
                        }
                        push(
                            &mut errors,
                            place
                                .allowed_vehicle_ids
                                .as_ref()
                                .is_none_or(|ids| ids.contains(&v.id)),
                            format!("place vehicle compatibility {}:{}", job.id, a.id),
                        );
                        push(
                            &mut errors,
                            place.location == visit.location
                                && same(visit.departure_s - visit.service_start_s, place.service_s)
                                && place.windows.iter().any(|w| {
                                    service_start >= w.start_s - EPS
                                        && service_start <= w.end_s + EPS
                                }),
                            format!("activity window/service violated {}:{}", job.id, a.id),
                        );
                    } else {
                        errors.push("unknown place alternative".into());
                    }
                    if let Some(limit) = job.max_ride_time_s {
                        match a.kind {
                            ActivityKind::Pickup => {
                                ride_departures.insert(r.job, next_departure);
                            }
                            ActivityKind::Delivery => {
                                let pickup_departure = ride_departures.remove(&r.job);
                                push(
                                    &mut errors,
                                    pickup_departure.is_some_and(|pickup| {
                                        service_start.is_finite()
                                            && pickup <= service_start + EPS
                                            && service_start - pickup <= limit + EPS
                                    }),
                                    format!("maximum ride time violated {}", job.id),
                                );
                            }
                            ActivityKind::Visit => {}
                        }
                    }
                    if let Some(f) = &v.fuel {
                        let burn =
                            (next_departure - leg.arrival_s) * f.idle_litres_per_hour / 3600.;
                        used += burn;
                        fuel = fuel.map(|x| x - burn);
                    }
                    let own_load = own.get_mut(&r.job).expect("route member");
                    for d in 0..dims {
                        own_load[d] += a.load_change[d];
                        load[d] += a.load_change[d];
                    }
                    if let Some(cargo) = &job.cargo {
                        let d = p
                            .resources
                            .iter()
                            .position(|r| r == &cargo.resource)
                            .expect("validated resource");
                        if own_load[d] > EPS {
                            cargo_jobs.insert(r.job);
                        } else {
                            cargo_jobs.remove(&r.job);
                        }
                    }
                    push(
                        &mut errors,
                        own_load.iter().all(|x| *x >= -EPS),
                        format!("delivery before pickup {}", job.id),
                    );
                    if let (Some(d), Some(g)) = (seats, group(p, job)) {
                        groups[g.index()] += a.load_change[d];
                    }
                    push(
                        &mut errors,
                        drivers.carries(driver_index, onboard_groups(&groups)),
                        format!("passenger group not permitted for the driver at {}", job.id),
                    );
                    check_load(p, v, &load, &groups, &own, &cargo_jobs, &mut errors);
                    places.insert(visit.location);
                }
                "refuel" => {
                    let station = visit
                        .station_id
                        .as_ref()
                        .and_then(|id| station_by_id.get(id.as_str()).copied());
                    if let (Some(station), Some(f)) = (station, &v.fuel) {
                        let wait = service_start - leg.arrival_s;
                        let burn = wait * f.idle_litres_per_hour / 3600.;
                        used += burn;
                        fuel = fuel.map(|x| x - burn);
                        push(
                            &mut errors,
                            fuel.is_some_and(|x| x + EPS >= f.reserve_l),
                            "fuel reserve exhausted waiting at station",
                        );
                        let expected_added = f.tank_l - fuel.unwrap_or(0.);
                        let duration = station.setup_s + expected_added / station.litres_per_second;
                        next_departure = service_start + duration;
                        if drivers.id(driver_index).is_some() {
                            push(
                                &mut errors,
                                drivers.available(driver_index, service_start, next_departure),
                                "refuelling work crosses driver unavailability",
                            );
                        }
                        push(
                            &mut errors,
                            station.location == visit.location
                                && station
                                    .allowed_vehicle_ids
                                    .as_ref()
                                    .is_none_or(|ids| ids.contains(&v.id))
                                && expected_added > EPS
                                && same(visit.fuel_added_l, expected_added)
                                && same(visit.departure_s - visit.service_start_s, duration)
                                && station.windows.iter().any(|w| {
                                    service_start >= w.start_s - EPS
                                        && next_departure <= w.end_s + EPS
                                }),
                            "invalid refuel quantity, station or window",
                        );
                        push(
                            &mut errors,
                            visit.job_id.is_none()
                                && visit.activity_id.is_none()
                                && visit.place_index.is_none(),
                            "invalid refuel metadata",
                        );
                        added += expected_added;
                        fuel = Some(f.tank_l);
                    } else {
                        errors.push("refuel without a known compatible fuel model/station".into());
                    }
                }
                "reload" => {
                    if let Some(r) = &v.reload {
                        next_departure = service_start + r.service_s;
                        reloads += 1;
                        if drivers.id(driver_index).is_some() {
                            push(
                                &mut errors,
                                drivers.available(driver_index, service_start, next_departure),
                                "reload work crosses driver unavailability",
                            );
                        }
                        push(
                            &mut errors,
                            visit.location == r.location.unwrap_or(v.start)
                                && r.max_trips.is_none_or(|m| reloads < m)
                                && visit.job_id.is_none()
                                && visit.activity_id.is_none()
                                && visit.station_id.is_none()
                                && visit.place_index.is_none()
                                && same(visit.fuel_added_l, 0.),
                            "invalid reload visit or trip limit",
                        );
                        if let Some(f) = &v.fuel {
                            let burn =
                                (next_departure - leg.arrival_s) * f.idle_litres_per_hour / 3600.;
                            used += burn;
                            fuel = fuel.map(|x| x - burn);
                        }
                        for &j in &jobs {
                            if loaded_later(j) && first_trip(j) == reloads {
                                let x: Vec<_> = (0..dims).map(|d| p.jobs[j].initial(d)).collect();
                                for d in 0..dims {
                                    load[d] += x[d];
                                }
                                own.insert(j, x);
                                if p.jobs[j].cargo.is_some() {
                                    cargo_jobs.insert(j);
                                }
                            }
                        }
                        check_load(p, v, &load, &groups, &own, &cargo_jobs, &mut errors);
                    } else {
                        errors.push("reload without a reload model".into());
                    }
                }
                "driver_wait" => {
                    next_departure = visit.departure_s;
                    push(
                        &mut errors,
                        !p.driver_policy.is_empty()
                            && visit.location == prev.location
                            && same(service_start, leg.arrival_s)
                            && visit.job_id.is_none()
                            && visit.activity_id.is_none()
                            && visit.station_id.is_none()
                            && visit.place_index.is_none()
                            && same(visit.fuel_added_l, 0.),
                        "invalid parked driver wait",
                    );
                    if let Some(rules) = drivers.rest(driver_index) {
                        rules.credit(&mut rest_clock, next_departure - leg.arrival_s);
                    }
                    if let Some(f) = &v.fuel {
                        let burn =
                            (next_departure - leg.arrival_s) * f.idle_litres_per_hour / 3600.;
                        used += burn;
                        fuel = fuel.map(|x| x - burn);
                    }
                }
                "rest" => {
                    // A break or daily rest with the engine off: no fuel burn;
                    // where the previous visit ended, or at a declared area.
                    next_departure = visit.departure_s;
                    let rules = drivers.rest(driver_index);
                    let place = match &visit.rest_area_id {
                        None => visit.location == prev.location,
                        Some(id) => p
                            .rest_areas
                            .iter()
                            .any(|a| &a.id == id && a.location == visit.location),
                    };
                    push(
                        &mut errors,
                        rules.is_some()
                            && place
                            && same(service_start, leg.arrival_s)
                            && next_departure + EPS >= service_start
                            && visit.job_id.is_none()
                            && visit.activity_id.is_none()
                            && visit.station_id.is_none()
                            && visit.place_index.is_none()
                            && same(visit.fuel_added_l, 0.),
                        "invalid rest visit",
                    );
                    if let Some(rules) = rules {
                        rules.credit(&mut rest_clock, next_departure - leg.arrival_s);
                    }
                }
                "driver_handover" => {
                    let handover = drivers
                        .assignment
                        .and_then(|a| a.handovers.get(driver_index));
                    if let Some(h) = handover {
                        next_departure = service_start + h.buffer_s;
                        push(
                            &mut errors,
                            visit.handover_id.as_deref() == Some(h.id.as_str())
                                && visit.driver_id.as_deref() == Some(h.to_driver_id.as_str())
                                && visit.location == h.location
                                && visit.job_id.is_none()
                                && visit.activity_id.is_none()
                                && visit.station_id.is_none()
                                && visit.place_index.is_none()
                                && same(visit.fuel_added_l, 0.)
                                && service_start
                                    >= h.window.start_s.max(h.replacement_ready_at_s) - EPS
                                && next_departure <= h.window.end_s + EPS
                                && drivers.available(driver_index, service_start, next_departure)
                                && drivers.available(
                                    driver_index + 1,
                                    service_start,
                                    next_departure,
                                ),
                            "invalid driver rendezvous, overlap or handover buffer",
                        );
                        driver_index += 1;
                        rest_clock = drivers.rest_clock(driver_index);
                        push(
                            &mut errors,
                            drivers.carries(driver_index, onboard_groups(&groups)),
                            "onboard passenger group not permitted for the incoming driver",
                        );
                        if let Some(f) = &v.fuel {
                            let burn =
                                (next_departure - leg.arrival_s) * f.idle_litres_per_hour / 3600.;
                            used += burn;
                            fuel = fuel.map(|x| x - burn);
                        }
                    } else {
                        errors.push("undeclared driver handover".into());
                    }
                }
                "end" => {
                    push(
                        &mut errors,
                        idx + 1 == route.visits.len()
                            && visit.location == v.end
                            && same(visit.arrival_s, visit.departure_s)
                            && same(visit.arrival_s, visit.service_start_s),
                        "invalid end depot",
                    );
                    push(
                        &mut errors,
                        visit.job_id.is_none()
                            && visit.activity_id.is_none()
                            && visit.station_id.is_none()
                            && visit.place_index.is_none()
                            && same(visit.fuel_added_l, 0.),
                        "invalid end metadata",
                    );
                }
                _ => errors.push("unknown visit kind".into()),
            }
            push(
                &mut errors,
                same(visit.departure_s, next_departure) && next_departure <= v.shift.end_s + EPS,
                "departure differs from replayed travel/service clock",
            );
            replay_departure = next_departure;
            push(
                &mut errors,
                visit.load_after.len() == dims
                    && visit
                        .load_after
                        .iter()
                        .zip(&load)
                        .all(|(a, b)| same(*a, *b)),
                "published load does not match replay",
            );
            match (&v.fuel, fuel, visit.fuel_after_l) {
                (Some(f), Some(a), Some(b)) => push(
                    &mut errors,
                    same(a, b) && a + EPS >= f.reserve_l && a <= f.tank_l + EPS,
                    "published fuel or reserve mismatch",
                ),
                (None, None, None) => {}
                _ => errors.push("missing/unexpected fuel state".into()),
            }
        }
        push(
            &mut errors,
            route.visits.last().is_some_and(|v| v.kind == "end")
                && activity_index == route.stops.len(),
            "missing end or activity visits",
        );
        for j in jobs {
            push(
                &mut errors,
                p.jobs[j].activities.iter().enumerate().all(|(a, _)| {
                    seen.contains(&StopRef {
                        job: j,
                        activity: a,
                    })
                }),
                format!("partial job {}", p.jobs[j].id),
            );
        }
        push(
            &mut errors,
            load.iter().all(|x| x.abs() <= EPS),
            "nonzero end load",
        );
        push(
            &mut errors,
            ride_departures.is_empty(),
            "passenger pickup without a completed delivery",
        );
        let duration = replay_departure - start_departure;
        let o = v.rates(&p.objective);
        let cost = distance * o.per_distance_m
            + duration * o.per_duration_s
            + used * o.per_fuel_l
            + o.per_vehicle;
        push(
            &mut errors,
            v.max_stops.is_none_or(|m| activity_index <= m)
                && v.max_places.is_none_or(|m| places.len() <= m)
                && v.max_distance_m.is_none_or(|m| distance <= m + EPS)
                && v.max_route_duration_s.is_none_or(|m| duration <= m + EPS),
            "vehicle route/stop/place limit violated",
        );
        push(
            &mut errors,
            same(distance, route.distance_m)
                && same(duration, route.duration_s)
                && same(used, route.fuel_used_l)
                && same(added, route.fuel_added_l)
                && same(cost, route.objective_cost),
            "route totals mismatch",
        );
        total_distance += distance;
        total_duration += duration;
        total_fuel += used;
        total_cost += cost;
        if let Err(message) = crate::cargo_exposure::replay_route(p, route) {
            push(&mut errors, false, message);
        }
        route_metrics.push(RouteMetrics {
            vehicle_id: v.id.clone(),
            distance_m: distance,
            duration_s: duration,
            fuel_used_l: used,
        });
    }
    let mut unassigned = HashSet::new();
    let mut unassigned_priority = 0u64;
    for u in &s.unassigned {
        if let Some(&j) = job_by_id.get(u.job_id.as_str()) {
            let fresh = unassigned.insert(j);
            push(
                &mut errors,
                fresh && !job_owner.contains_key(&j),
                "duplicate or served unassigned job",
            );
            if fresh {
                unassigned_priority = unassigned_priority
                    .checked_add(p.jobs[j].priority)
                    .ok_or_else(|| vec!["unassigned priority overflow".into()])?;
            }
        } else {
            errors.push("unknown unassigned job".into());
        }
    }
    for j in 0..p.jobs.len() {
        push(
            &mut errors,
            job_owner.contains_key(&j) ^ unassigned.contains(&j),
            format!(
                "job {} must be completely served or explicitly unassigned",
                p.jobs[j].id
            ),
        );
    }
    let full = unassigned.is_empty();
    let obligations_served = p.required_job_ids.iter().all(|id| {
        job_by_id
            .get(id.as_str())
            .is_some_and(|j| job_owner.contains_key(j))
    });
    push(
        &mut errors,
        s.schema_version == 1
            && s.status
                == if full {
                    "complete_feasible"
                } else {
                    "partial_feasible"
                }
            && s.dispatchable == ((full || p.config.allow_partial) && obligations_served),
        "solution status/dispatchability mismatch",
    );
    push(
        &mut errors,
        same(total_distance, s.total_distance_m)
            && same(total_duration, s.total_duration_s)
            && same(total_fuel, s.total_fuel_used_l)
            && same(total_cost, s.objective_cost)
            && unassigned_priority == s.unassigned_priority,
        "solution totals mismatch",
    );
    crate::transfers::verify(p, s, &mut errors);
    if errors.is_empty() {
        Ok(ReplayMetrics {
            routes: route_metrics,
            total_duration_s: total_duration,
        })
    } else {
        Err(errors)
    }
}
