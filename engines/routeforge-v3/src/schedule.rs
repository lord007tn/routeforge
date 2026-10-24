use crate::{
    model::*,
    travel::{Leg, Network},
};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

#[derive(Clone, Debug)]
pub struct Failure {
    pub code: &'static str,
    pub detail: String,
}
impl Failure {
    pub fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

pub fn passenger_group(problem: &Problem, job: &Job) -> Option<PassengerGroup> {
    let s = problem.seat_dimension()?;
    (job.initial(s) > EPS || job.activities.iter().any(|a| a.load_change[s].abs() > EPS))
        .then_some(job.passenger_group.unwrap_or(PassengerGroup::Unspecified))
}
pub fn place_compatible(vehicle: &Vehicle, place: &Place) -> bool {
    place
        .allowed_vehicle_ids
        .as_ref()
        .is_none_or(|ids| ids.contains(&vehicle.id))
}
pub fn compatible(problem: &Problem, vehicle: &Vehicle, job: &Job) -> bool {
    crate::cargo::compatible(vehicle, job)
        && job
            .cargo_exposure
            .as_ref()
            .and_then(|e| e.carry.as_ref())
            .is_none_or(|carry| carry.vehicle_id == vehicle.id)
        && (vehicle.depot_loading_allowed
            || job.already_onboard
            || (0..problem.resources.len()).all(|d| job.initial(d) <= EPS)
            // Plain depot goods can wait for a reload.
            || (vehicle.reload.is_some()
                && job.cargo.is_none()
                && job.cargo_exposure.is_none()
                && passenger_group(problem, job).is_none()))
        && job
            .allowed_vehicle_ids
            .as_ref()
            .is_none_or(|ids| ids.contains(&vehicle.id))
        && !job.forbidden_vehicle_ids.contains(&vehicle.id)
        && job
            .required_skills
            .iter()
            .all(|s| vehicle.skills.contains(s))
        && job.activities.iter().all(|a| {
            a.places
                .iter()
                .any(|place| place_compatible(vehicle, place))
        })
        && passenger_group(problem, job)
            .is_none_or(|g| vehicle.allowed_passenger_groups.contains(&g))
        && (0..problem.resources.len()).all(|d| {
            job.initial(d) <= vehicle.capacity[d] + EPS
                && job
                    .activities
                    .iter()
                    .all(|a| a.load_change[d].abs() <= vehicle.capacity[d] + EPS)
        })
        && vehicle
            .max_stops
            .is_none_or(|limit| job.activities.len() <= limit)
}

/// Passenger groups onboard (bits) initially and after each stop.
fn sequence_groups(problem: &Problem, stops: &[StopRef]) -> Vec<u8> {
    let Some(seats) = problem.seat_dimension() else {
        return vec![0; stops.len() + 1];
    };
    let mut seen = HashSet::new();
    let mut groups = [0.; 3];
    for stop in stops {
        let job = &problem.jobs[stop.job];
        if seen.insert(stop.job) {
            if let Some(g) = passenger_group(problem, job) {
                groups[g.index()] += job.initial(seats);
            }
        }
    }
    let bits =
        |groups: &[f64; 3]| (0..3).fold(0u8, |m, g| if groups[g] > EPS { m | 1 << g } else { m });
    let mut out = vec![bits(&groups)];
    for stop in stops {
        let job = &problem.jobs[stop.job];
        if let Some(g) = passenger_group(problem, job) {
            groups[g.index()] += job.activities[stop.activity].load_change[seats];
        }
        out.push(bits(&groups));
    }
    out
}

/// Time-independent checks precede the more expensive scheduling and fuel labels.
pub fn sequence_loads(
    problem: &Problem,
    vehicle: &Vehicle,
    stops: &[StopRef],
) -> Result<Vec<Vec<f64>>, Failure> {
    let dims = problem.resources.len();
    if vehicle.locked_prefix.len() > stops.len()
        || vehicle.locked_prefix.iter().zip(stops).any(|(lock, stop)| {
            problem.jobs.get(stop.job).is_none_or(|job| {
                job.id != lock.job_id
                    || job
                        .activities
                        .get(stop.activity)
                        .is_none_or(|a| a.id != lock.activity_id)
            })
        })
    {
        return Err(Failure::new(
            "locked_prefix",
            "accepted activity prefix cannot change",
        ));
    }
    if vehicle.max_stops.is_some_and(|x| stops.len() > x) {
        return Err(Failure::new(
            "max_stops",
            "customer activity limit exceeded",
        ));
    }
    let mut members = HashSet::new();
    for stop in stops {
        if stop.job >= problem.jobs.len()
            || stop.activity >= problem.jobs[stop.job].activities.len()
        {
            return Err(Failure::new(
                "unknown_activity",
                "out-of-range activity reference",
            ));
        }
        members.insert(stop.job);
    }
    let mut load = vec![0.; dims];
    let mut groups = [0.; 3];
    let seats = problem.seat_dimension();
    let mut job_load = HashMap::new();
    let mut cargo = crate::cargo::Occupancy::new(problem, vehicle);
    let mut seen = HashSet::new();
    for &idx in &members {
        let j = &problem.jobs[idx];
        if !compatible(problem, vehicle, j) {
            return Err(Failure::new(
                "vehicle_compatibility",
                format!("{} cannot serve {}", vehicle.id, j.id),
            ));
        }
        let initial: Vec<_> = (0..dims).map(|d| j.initial(d)).collect();
        cargo.update(idx, &initial)?;
        for d in 0..dims {
            load[d] += initial[d];
        }
        if let (Some(s), Some(g)) = (seats, passenger_group(problem, j)) {
            groups[g.index()] += initial[s];
        }
        job_load.insert(idx, initial);
    }
    let check = |load: &[f64], groups: &[f64; 3]| -> Result<(), Failure> {
        if load
            .iter()
            .zip(&vehicle.capacity)
            .any(|(a, b)| *a < -EPS || *a > *b + EPS)
        {
            return Err(Failure::new("capacity", "load outside capacity bounds"));
        }
        if vehicle.no_mixed_passengers && groups.iter().filter(|x| **x > EPS).count() > 1 {
            return Err(Failure::new(
                "passenger_mixing",
                "different passenger groups onboard simultaneously",
            ));
        }
        Ok(())
    };
    check(&load, &groups)?;
    let mut result = vec![load.clone()];
    for stop in stops {
        let j = &problem.jobs[stop.job];
        if !seen.insert(*stop) {
            return Err(Failure::new(
                "duplicate_activity",
                format!("{}:{}", j.id, stop.activity),
            ));
        }
        if j.edges().iter().any(|[a, b]| {
            *b == stop.activity
                && !seen.contains(&StopRef {
                    job: stop.job,
                    activity: *a,
                })
        }) {
            return Err(Failure::new(
                "precedence",
                format!("pickup/precedence violated for {}", j.id),
            ));
        }
        let own = job_load.get_mut(&stop.job).expect("member initialized");
        let a = &j.activities[stop.activity];
        for d in 0..dims {
            own[d] += a.load_change[d];
            load[d] += a.load_change[d];
        }
        if own.iter().any(|x| *x < -EPS) {
            return Err(Failure::new(
                "pickup_before_delivery",
                format!("{} delivers load it has not picked up", j.id),
            ));
        }
        cargo.update(stop.job, own)?;
        if let (Some(s), Some(g)) = (seats, passenger_group(problem, j)) {
            groups[g.index()] += a.load_change[s];
        }
        check(&load, &groups)?;
        result.push(load.clone());
    }
    for idx in members {
        if problem.jobs[idx]
            .activities
            .iter()
            .enumerate()
            .any(|(a, _)| {
                !seen.contains(&StopRef {
                    job: idx,
                    activity: a,
                })
            })
        {
            return Err(Failure::new(
                "partial_job",
                "all activities of a job must stay on one vehicle",
            ));
        }
    }
    if load.iter().any(|x| x.abs() > EPS) {
        return Err(Failure::new(
            "nonempty_end_load",
            "job load conservation failed",
        ));
    }
    Ok(result)
}

#[derive(Clone)]
struct Label {
    driver_index: usize,
    location: usize,
    time: f64,
    fuel: Option<f64>,
    distance: f64,
    used: f64,
    added: f64,
    visits: Vec<Visit>,
    ride_departures: HashMap<usize, f64>,
    exposure: crate::cargo_exposure::Tracker,
    /// Driving clocks of the current driver under its rest rules.
    rest: crate::drivers::RestClock,
}

fn visit(kind: &str, location: usize, time: f64, load: &[f64], fuel: Option<f64>) -> Visit {
    Visit {
        kind: kind.into(),
        driver_id: None,
        handover_id: None,
        location,
        job_id: None,
        activity_id: None,
        station_id: None,
        rest_area_id: None,
        place_index: None,
        arrival_s: time,
        service_start_s: time,
        departure_s: time,
        load_after: load.to_vec(),
        fuel_after_l: fuel,
        fuel_added_l: 0.,
        distance_from_previous_m: 0.,
        driving_from_previous_s: 0.,
        closure_wait_from_previous_s: 0.,
    }
}
/// Route cost so far at the vehicle's rates (`Vehicle::rates`).
fn score(o: &Objective, label: &Label) -> f64 {
    let start = label.visits.first().map_or(label.time, |v| v.departure_s);
    label.distance * o.per_distance_m
        + (label.time - start) * o.per_duration_s
        + label.used * o.per_fuel_l
}
fn consume(vehicle: &Vehicle, label: &mut Label, litres: f64) -> bool {
    if !litres.is_finite() || litres < -EPS {
        return false;
    }
    if let Some(f) = &vehicle.fuel {
        let left = label.fuel.unwrap_or(0.) - litres;
        if left + EPS < f.reserve_l {
            return false;
        }
        label.fuel = Some(left);
        label.used += litres;
    }
    true
}
fn idle(vehicle: &Vehicle, label: &mut Label, seconds: f64) -> bool {
    consume(
        vehicle,
        label,
        vehicle
            .fuel
            .as_ref()
            .map_or(0., |f| f.idle_litres_per_hour / 3600.)
            * seconds.max(0.),
    )
}
fn apply_leg(vehicle: &Vehicle, mut next: Label, leg: Leg) -> Option<Label> {
    if !consume(vehicle, &mut next, leg.fuel_l) {
        return None;
    }
    next.time = leg.arrival_s;
    next.distance += leg.distance_m;
    if vehicle
        .max_distance_m
        .is_some_and(|m| next.distance > m + EPS)
        || next.time > vehicle.shift.end_s + EPS
    {
        return None;
    }
    Some(next)
}
fn prune(p: &Problem, o: &Objective, labels: &mut Vec<Label>, limit: usize) {
    labels.sort_by(|a, b| {
        score(o, a)
            .total_cmp(&score(o, b))
            .then_with(|| a.time.total_cmp(&b.time))
            .then_with(|| b.fuel.unwrap_or(0.).total_cmp(&a.fuel.unwrap_or(0.)))
    });
    // Keep one fuel-rich prefix even if cheaper low-fuel alternatives fill
    // the beam. An early cheap arrival can be unable to reach a later stop.
    // This remains a bounded heuristic; it is not exact label dominance.
    if limit > 1 && labels.len() > limit {
        let mut fuel_slot = None;
        if let Some((index, fuel)) = labels
            .iter()
            .enumerate()
            .filter_map(|(index, label)| label.fuel.map(|fuel| (index, fuel)))
            .max_by(|(a, fuel_a), (b, fuel_b)| {
                fuel_a
                    .total_cmp(fuel_b)
                    .then_with(|| score(o, &labels[*b]).total_cmp(&score(o, &labels[*a])))
            })
        {
            if index < limit {
                fuel_slot = Some(index);
            } else if fuel > labels[limit - 1].fuel.unwrap_or(0.) + EPS {
                labels.swap(limit - 1, index);
                fuel_slot = Some(limit - 1);
            }
            if labels[0].fuel.is_some_and(|best| best + EPS >= fuel) {
                fuel_slot = Some(0);
            }
        }
        // Cheap early pickups can fill the beam while a later pickup is the
        // only way to reach an unloading window within its lifetime. Keep
        // one latest absolute expiry, not remaining slack (both pickups start
        // with the same slack). Preserve the best score and any fuel reserve.
        let lifetime_expiry = |label: &Label| {
            label
                .ride_departures
                .iter()
                .filter_map(|(&job, &departure)| {
                    p.jobs[job].max_ride_time_s.map(|limit| departure + limit)
                })
                .chain(label.exposure.earliest_absolute_expiry())
                .min_by(f64::total_cmp)
        };
        if let Some((index, expiry)) = labels
            .iter()
            .enumerate()
            .filter_map(|(index, label)| lifetime_expiry(label).map(|expiry| (index, expiry)))
            .max_by(|(a, expiry_a), (b, expiry_b)| {
                expiry_a
                    .total_cmp(expiry_b)
                    .then_with(|| score(o, &labels[*b]).total_cmp(&score(o, &labels[*a])))
            })
        {
            let replacement = (1..limit)
                .rev()
                .find(|&slot| Some(slot) != fuel_slot)
                .filter(|&slot| {
                    index >= limit
                        && lifetime_expiry(&labels[slot]).is_none_or(|prior| expiry > prior + EPS)
                });
            if let Some(slot) = replacement {
                labels.swap(slot, index);
            }
        }
    }
    labels.truncate(limit);
}

struct FuelSearch<'a, 'p> {
    p: &'p Problem,
    net: &'a Network<'p>,
    vehicle: &'p Vehicle,
    load: &'a [f64],
    /// Passenger groups onboard during this leg; an incoming driver must carry them.
    groups: u8,
    target: usize,
    stations: &'a [usize],
    deadline: Option<Instant>,
    allow_handovers: bool,
    drivers: &'a crate::drivers::DriverContext<'p>,
}
impl FuelSearch<'_, '_> {
    /// `travel_free` under the current driver's rest rules: when the leg would
    /// exceed a driving limit, a break (or daily rest) is taken here first.
    /// Pauses are taken as late as possible, so that later waits can absorb
    /// them; this is a greedy rule, not an exact break-scheduling search.
    fn travel(&self, label: &Label, target: usize) -> Option<(Label, Leg)> {
        let Some(rules) = self.drivers.rest(label.driver_index) else {
            return self.travel_free(label, target);
        };
        let (mut arrived, leg) = self.travel_free(label, target)?;
        let mut clock = label.rest;
        rules.credit(&mut clock, leg.departure_s - label.time);
        let Some(pause) = rules.pause_before(&clock, leg.driving_s)? else {
            if !rules.drive(&mut clock, leg.driving_s) {
                return None;
            }
            arrived.rest = clock;
            return Some((arrived, leg));
        };
        let mut rested = label.clone();
        let mut v = visit("rest", label.location, label.time, self.load, rested.fuel);
        v.driver_id = self.drivers.id(label.driver_index).map(str::to_owned);
        v.departure_s = label.time + pause;
        rested.visits.push(v);
        rested.time = label.time + pause;
        if rested.time > self.vehicle.shift.end_s + EPS {
            return None;
        }
        rules.credit(&mut rested.rest, pause);
        let (mut arrived, leg) = self.travel_free(&rested, target)?;
        let mut clock = rested.rest;
        rules.credit(&mut clock, leg.departure_s - rested.time);
        if !rules.drive(&mut clock, leg.driving_s) {
            return None;
        }
        arrived.rest = clock;
        Some((arrived, leg))
    }
    fn travel_free(&self, label: &Label, target: usize) -> Option<(Label, Leg)> {
        let mut departures = vec![label.time];
        if self.drivers.id(label.driver_index).is_some() {
            departures = self
                .drivers
                .calendar(label.driver_index)
                .iter()
                .filter(|w| w.end_s + EPS >= label.time)
                .map(|w| label.time.max(w.start_s))
                .collect();
            // A stationary zero-duration leg requires no driver work.
            if label.location == target {
                departures.insert(0, label.time);
            }
        }
        for departure in departures {
            let Some(leg) =
                self.net
                    .leg(label.location, target, departure, self.vehicle, self.load)
            else {
                continue;
            };
            if leg.arrival_s > departure + EPS
                && !self
                    .drivers
                    .available(label.driver_index, departure, leg.arrival_s)
            {
                continue;
            }
            let mut waiting = label.clone();
            if departure > label.time + EPS {
                if !idle(self.vehicle, &mut waiting, departure - label.time) {
                    continue;
                }
                let mut v = visit(
                    "driver_wait",
                    label.location,
                    label.time,
                    self.load,
                    waiting.fuel,
                );
                v.driver_id = self.drivers.id(label.driver_index).map(str::to_owned);
                v.departure_s = departure;
                waiting.visits.push(v);
                waiting.time = departure;
            }
            if let Some(arrived) = apply_leg(self.vehicle, waiting, leg) {
                return Some((arrived, leg));
            }
        }
        None
    }
    fn expand(
        &self,
        label: &Label,
        hops: usize,
        used: &mut Vec<usize>,
        targets: &mut Vec<(Label, Leg)>,
    ) {
        if self.deadline.is_some_and(|d| Instant::now() >= d) {
            return;
        }
        let mut ample = false;
        if let Some((mut arrived, leg)) = self.travel(label, self.target) {
            arrived.location = self.target;
            ample = self
                .vehicle
                .fuel
                .as_ref()
                .is_none_or(|f| arrived.fuel.unwrap_or(0.) >= 0.6 * f.tank_l);
            targets.push((arrived, leg));
        }
        if self.allow_handovers {
            if let Some(h) = self
                .drivers
                .assignment
                .and_then(|a| a.handovers.get(label.driver_index))
            {
                let mut meetings = Vec::new();
                FuelSearch {
                    target: h.location,
                    allow_handovers: false,
                    ..*self
                }
                .expand(label, hops, used, &mut meetings);
                for (mut next, leg) in meetings {
                    if !self.drivers.carries(next.driver_index + 1, self.groups) {
                        continue;
                    }
                    let Some(start) = self.drivers.handover_start(next.driver_index, h, next.time)
                    else {
                        continue;
                    };
                    let finish = start + h.buffer_s;
                    if finish > self.vehicle.shift.end_s + EPS
                        || !idle(self.vehicle, &mut next, finish - leg.arrival_s)
                    {
                        continue;
                    }
                    let mut v = visit(
                        "driver_handover",
                        h.location,
                        leg.arrival_s,
                        self.load,
                        next.fuel,
                    );
                    v.handover_id = Some(h.id.clone());
                    v.driver_id = Some(h.to_driver_id.clone());
                    v.service_start_s = start;
                    v.departure_s = finish;
                    v.distance_from_previous_m = leg.distance_m;
                    v.driving_from_previous_s = leg.driving_s;
                    v.closure_wait_from_previous_s = leg.closure_wait_s;
                    next.location = h.location;
                    next.time = finish;
                    next.driver_index += 1;
                    next.rest = self.drivers.rest_clock(next.driver_index);
                    next.visits.push(v);
                    self.expand(&next, hops, used, targets);
                }
            }
        }
        if ample || hops >= self.p.config.max_refuel_hops || self.vehicle.fuel.is_none() {
            return;
        }
        let fuel = self.vehicle.fuel.as_ref().expect("fuel enabled");
        let mut stations: Vec<_> = self
            .stations
            .iter()
            .copied()
            .filter(|idx| !used.contains(idx))
            .map(|idx| {
                let s = &self.p.fuel_stations[idx];
                (
                    idx,
                    self.net.distance(label.location, s.location)
                        + self.net.distance(s.location, self.target),
                )
            })
            .collect();
        stations.sort_by(|a, b| a.1.total_cmp(&b.1));
        stations.truncate(self.p.config.fuel_station_candidates);
        for (idx, _) in stations {
            let station = &self.p.fuel_stations[idx];
            let Some((arrived, leg)) = self.travel(label, station.location) else {
                continue;
            };
            for window in &station.windows {
                let earliest = arrived.time.max(window.start_s);
                // Refuel duration includes setup and the tank deficit after any
                // parked waiting. Search each driver interval because idle fuel
                // may increase the deficit before work can begin.
                let starts: Vec<_> = self
                    .drivers
                    .id(arrived.driver_index)
                    .map(|_| {
                        self.drivers
                            .calendar(arrived.driver_index)
                            .iter()
                            .map(|w| earliest.max(w.start_s))
                            .collect()
                    })
                    .unwrap_or_else(|| vec![earliest]);
                for start in starts {
                    let mut next = arrived.clone();
                    if !idle(self.vehicle, &mut next, start - arrived.time) {
                        continue;
                    }
                    let added = fuel.tank_l - next.fuel.unwrap_or(0.);
                    if added <= EPS {
                        continue;
                    }
                    let finish = start + station.setup_s + added / station.litres_per_second;
                    if finish > window.end_s + EPS || finish > self.vehicle.shift.end_s + EPS {
                        continue;
                    }
                    if !self.drivers.available(next.driver_index, start, finish) {
                        continue;
                    }
                    next.location = station.location;
                    next.time = finish;
                    next.fuel = Some(fuel.tank_l);
                    next.added += added;
                    let mut v = visit(
                        "refuel",
                        station.location,
                        leg.arrival_s,
                        self.load,
                        next.fuel,
                    );
                    v.station_id = Some(station.id.clone());
                    v.driver_id = self.drivers.id(next.driver_index).map(str::to_owned);
                    v.service_start_s = start;
                    v.departure_s = finish;
                    v.fuel_added_l = added;
                    v.distance_from_previous_m = leg.distance_m;
                    v.driving_from_previous_s = leg.driving_s;
                    v.closure_wait_from_previous_s = leg.closure_wait_s;
                    next.visits.push(v);
                    used.push(idx);
                    self.expand(&next, hops + 1, used, targets);
                    used.pop();
                }
            }
        }
    }
}

/// Unloading windows and driver availability can require different pre-loading
/// waits. These candidate floors never replace scheduling admission checks.
fn pickup_service_floors(
    p: &Problem,
    job: &Job,
    vehicle: &Vehicle,
    service_s: f64,
    drivers: &crate::drivers::DriverContext<'_>,
) -> Vec<f64> {
    let Some((pickup, delivery)) = job.ride_pair() else {
        return vec![0.];
    };
    let exposure_limit = job
        .cargo_exposure
        .as_ref()
        .filter(|e| {
            p.resources
                .iter()
                .position(|r| r == &e.resource)
                .is_some_and(|d| job.activities[pickup].load_change[d] > EPS)
        })
        .and_then(|e| e.max_duration_s);
    if job.max_ride_time_s.is_none() && exposure_limit.is_none() {
        return vec![0.];
    }
    let mut floors = Vec::new();
    for place in job.activities[delivery]
        .places
        .iter()
        .filter(|place| place_compatible(vehicle, place))
    {
        for window in &place.windows {
            let floor = |delivery_start: f64| {
                let ride_floor = job
                    .max_ride_time_s
                    .map_or(0., |limit| (delivery_start - limit - service_s).max(0.));
                // Cargo lifetime starts with loading and ends after unloading.
                let exposure_floor = exposure_limit.map_or(0., |limit| {
                    (delivery_start + place.service_s - limit).max(0.)
                });
                ride_floor.max(exposure_floor)
            };
            floors.push(floor(window.start_s));
            // A broad customer window may straddle a driver break. Include the
            // later work interval even when the first window bound is earlier.
            // Future handover drivers only suggest waits; actual custody and
            // handover feasibility remain checked by the normal label expansion.
            let last_driver = drivers.assignment.map_or(0, |a| a.handovers.len());
            for interval in (0..=last_driver).flat_map(|index| drivers.calendar(index)) {
                let start = window.start_s.max(interval.start_s);
                if start <= window.end_s + EPS && start + place.service_s <= interval.end_s + EPS {
                    floors.push(floor(start));
                }
            }
        }
    }
    floors.sort_by(f64::total_cmp);
    floors.dedup_by(|a, b| (*a - *b).abs() < EPS);
    floors
}

/// Latest feasible start of a fixed static delivery/visit sequence. Its greedy
/// finish is max(start + total_elapsed, earliest_finish), so duration decreases
/// monotonically with the start. Keep the generic departure candidates too.
fn static_latest_departure(
    p: &Problem,
    net: &Network<'_>,
    vehicle: &Vehicle,
    stops: &[StopRef],
    deadline: Option<Instant>,
) -> Option<f64> {
    let span = vehicle.shift.end_s - vehicle.shift.start_s;
    if (vehicle.rates(&p.objective).per_duration_s <= 0.
        && vehicle
            .max_route_duration_s
            .is_none_or(|limit| limit >= span - EPS))
        || vehicle.fixed_start
        || !p.driver_policy.is_empty()
        || vehicle.fuel.is_some()
        || !p.conditions.is_empty()
        || !vehicle.locked_prefix.is_empty()
        || !vehicle.visited_locations.is_empty()
        || !vehicle.depot_loading_allowed
        || stops.is_empty()
    {
        return None;
    }
    let mut latest = vehicle.shift.end_s;
    let mut next = vehicle.end;
    for stop in stops.iter().rev() {
        if deadline.is_some_and(|d| Instant::now() >= d) {
            return None;
        }
        let job = p.jobs.get(stop.job)?;
        if job.already_onboard
            || job.max_ride_time_s.is_some()
            || job.activities.len() != 1
            || stop.activity != 0
        {
            return None;
        }
        let activity = &job.activities[0];
        if !matches!(activity.kind, ActivityKind::Delivery | ActivityKind::Visit)
            || activity.places.len() != 1
        {
            return None;
        }
        let place = &activity.places[0];
        if place.windows.len() != 1 {
            return None;
        }
        let travel = net.base(place.location, next)?.1;
        if !travel.is_finite() || travel < 0. {
            return None;
        }
        latest = place.windows[0]
            .end_s
            .min(latest - travel - place.service_s);
        if latest < place.windows[0].start_s - EPS {
            return None;
        }
        next = place.location;
    }
    if deadline.is_some_and(|d| Instant::now() >= d) {
        return None;
    }
    let departure = latest - net.base(vehicle.start, next)?.1;
    (departure.is_finite() && departure >= vehicle.shift.start_s - EPS)
        .then_some(departure.max(vehicle.shift.start_s))
}

fn start_times(
    p: &Problem,
    net: &Network<'_>,
    vehicle: &Vehicle,
    drivers: &crate::drivers::DriverContext<'_>,
    stops: &[StopRef],
    load: &[f64],
    deadline: Option<Instant>,
) -> (Vec<f64>, bool) {
    let mut times = vec![vehicle.shift.start_s];
    if vehicle.fixed_start {
        return (times, false);
    }
    if let Some(assignment) = crate::drivers::assignment(p, vehicle) {
        times.extend(
            crate::drivers::calendar(p, &assignment.initial_driver_id)
                .iter()
                .map(|w| w.start_s.max(vehicle.shift.start_s))
                .filter(|&t| t <= vehicle.shift.end_s + EPS),
        );
    }
    let first = stops[0];
    let job = &p.jobs[first.job];
    let a = &job.activities[first.activity];
    // Latest direct departure reaching each lower window bound avoids needless
    // pre-pickup waiting and its fuel/route-duration cost under FIFO traffic.
    for place in &a.places {
        if !place_compatible(vehicle, place) {
            continue;
        }
        let floors = if a.kind == ActivityKind::Pickup {
            pickup_service_floors(p, job, vehicle, place.service_s, drivers)
        } else {
            vec![0.]
        };
        for w in &place.windows {
            for &floor in &floors {
                if deadline.is_some_and(|d| Instant::now() >= d) {
                    return (times, false);
                }
                let target = w.start_s.max(floor);
                if target > w.end_s + EPS {
                    continue;
                }
                if let Some(departure) =
                    net.latest_departure(vehicle.start, place.location, target, vehicle, load)
                {
                    times.push(departure);
                }
            }
        }
    }
    let exact_departure = static_latest_departure(p, net, vehicle, stops, deadline);
    if let Some(departure) = exact_departure {
        times.push(departure);
    }
    times.sort_by(f64::total_cmp);
    times.dedup_by(|a, b| (*a - *b).abs() < EPS);
    (times, exact_departure.is_some())
}

pub fn schedule(
    p: &Problem,
    net: &Network<'_>,
    vehicle_idx: usize,
    stops: &[StopRef],
    deadline: Option<Instant>,
) -> Result<Route, Failure> {
    schedule_floored(p, net, vehicle_idx, stops, deadline, &[], &mut None)
}

/// `schedule` that, when a drop would exceed its ride limit, retries with the
/// pickup delayed by the excess, as the fleet kernel's replay does: downstream
/// timing (waits, rests, refuelling) can make the needed delay one the
/// window-based pickup floors do not contain. At most 12 retries.
pub fn schedule_with_ride_repair(
    p: &Problem,
    net: &Network<'_>,
    vehicle_idx: usize,
    stops: &[StopRef],
    deadline: Option<Instant>,
) -> Result<Route, Failure> {
    let mut floors: Vec<(usize, f64)> = Vec::new();
    let mut failure = Failure::new("ride_time", "pickup delay repair did not converge");
    for _ in 0..12 {
        let mut hint = None;
        match schedule_floored(p, net, vehicle_idx, stops, deadline, &floors, &mut hint) {
            Ok(route) => return Ok(route),
            Err(f) if f.code == "ride_time" => failure = f,
            Err(f) => return Err(f),
        }
        let Some((job, floor)) = hint else {
            return Err(failure);
        };
        match floors.iter_mut().find(|(j, _)| *j == job) {
            Some(entry) if floor > entry.1 + EPS => entry.1 = floor,
            Some(_) => return Err(failure),
            None => floors.push((job, floor)),
        }
    }
    Err(failure)
}

/// The exact scheduler with extra candidate service floors for pickups
/// (`(job, floor)`); a ride-time failure records the pickup start it needed.
fn schedule_floored(
    p: &Problem,
    net: &Network<'_>,
    vehicle_idx: usize,
    stops: &[StopRef],
    deadline: Option<Instant>,
    extra_floors: &[(usize, f64)],
    ride_hint: &mut Option<(usize, f64)>,
) -> Result<Route, Failure> {
    let vehicle = &p.vehicles[vehicle_idx];
    let rates = vehicle.rates(&p.objective);
    if stops.is_empty() && vehicle.locked_prefix.is_empty() {
        return Ok(Route {
            vehicle_id: vehicle.id.clone(),
            stops: vec![],
            visits: vec![],
            distance_m: 0.,
            duration_s: 0.,
            fuel_used_l: 0.,
            fuel_added_l: 0.,
            objective_cost: 0.,
        });
    }
    let loads = sequence_loads(p, vehicle, stops)?;
    let groups = sequence_groups(p, stops);
    let drivers = crate::drivers::DriverContext::new(p, vehicle);
    if !drivers.carries(0, groups[0]) {
        return Err(Failure::new(
            "driver_passengers",
            "an onboard passenger group is not permitted for the current driver",
        ));
    }
    let initial_fuel = vehicle.fuel.as_ref().map(|f| f.initial_l);
    let (starts, exact_departure) =
        start_times(p, net, vehicle, &drivers, stops, &loads[0], deadline);
    // This guarded static profile has no branching places, windows or fuel
    // paths: preserve its at most three deterministic departure labels even
    // with a one-label generic beam, which could otherwise lose the optimum.
    let beam = if exact_departure {
        p.config.schedule_beam.max(starts.len())
    } else {
        p.config.schedule_beam
    };
    let mut labels: Vec<_> = starts
        .into_iter()
        .map(|t| Label {
            driver_index: 0,
            location: vehicle.start,
            time: t,
            fuel: initial_fuel,
            distance: 0.,
            used: 0.,
            added: 0.,
            visits: vec![{
                let mut v = visit("start", vehicle.start, t, &loads[0], initial_fuel);
                v.driver_id = drivers.id(0).map(str::to_owned);
                v
            }],
            ride_departures: HashMap::new(),
            exposure: crate::cargo_exposure::Tracker::new(p, stops, t),
            rest: drivers.rest_clock(0),
        })
        .collect();
    let mut last_failure = "time_window_or_fuel";
    for (step, stop) in stops.iter().enumerate() {
        if deadline.is_some_and(|d| Instant::now() >= d) {
            return Err(Failure::new(
                "search_deadline",
                "candidate scheduling budget reached",
            ));
        }
        let job = &p.jobs[stop.job];
        let activity = &job.activities[stop.activity];
        let locked_place = vehicle.locked_prefix.get(step).map(|lock| lock.place_index);
        let floors_by_place: Vec<_> = activity
            .places
            .iter()
            .enumerate()
            .map(|(place_idx, place)| {
                if locked_place.is_some_and(|locked| locked != place_idx)
                    || !place_compatible(vehicle, place)
                {
                    Vec::new()
                } else if activity.kind == ActivityKind::Pickup {
                    let mut floors =
                        pickup_service_floors(p, job, vehicle, place.service_s, &drivers);
                    floors.extend(
                        extra_floors
                            .iter()
                            .filter(|(j, _)| *j == stop.job)
                            .map(|(_, f)| *f),
                    );
                    floors.sort_by(f64::total_cmp);
                    floors.dedup_by(|a, b| (*a - *b).abs() < EPS);
                    floors
                } else {
                    vec![0.]
                }
            })
            .collect();
        let mut nexts = Vec::new();
        *ride_hint = None;
        for label in &labels {
            for (place_idx, place) in activity.places.iter().enumerate() {
                if locked_place.is_some_and(|locked| locked != place_idx) {
                    last_failure = "locked_place";
                    continue;
                }
                if !place_compatible(vehicle, place) {
                    last_failure = "place_compatibility";
                    continue;
                }
                let floors = &floors_by_place[place_idx];
                let mut options = Vec::new();
                FuelSearch {
                    p,
                    net,
                    vehicle,
                    load: &loads[step],
                    groups: groups[step],
                    target: place.location,
                    stations: net.stations(vehicle_idx),
                    deadline,
                    allow_handovers: true,
                    drivers: &drivers,
                }
                .expand(label, 0, &mut Vec::new(), &mut options);
                for (arrived, leg) in options {
                    if !drivers.carries(arrived.driver_index, groups[step + 1]) {
                        last_failure = "driver_passengers";
                        continue;
                    }
                    for (window, mut start) in place.windows.iter().flat_map(|window| {
                        let earliest = arrived.time.max(window.start_s);
                        floors
                            .iter()
                            .enumerate()
                            .filter_map(move |(index, &floor)| {
                                // Earlier floors clamp to the same arrival/window start.
                                (index == 0 || floor > earliest + EPS)
                                    .then_some((window, earliest.max(floor)))
                            })
                    }) {
                        if start > window.end_s + EPS {
                            last_failure = "time_window_or_fuel";
                            continue;
                        }
                        let Some(driver_start) = drivers.work_start(
                            arrived.driver_index,
                            start,
                            place.service_s,
                            window.end_s,
                        ) else {
                            last_failure = "driver_calendar";
                            continue;
                        };
                        start = driver_start;
                        if start > window.end_s + EPS {
                            continue;
                        }
                        let finish = start + place.service_s;
                        if finish > vehicle.shift.end_s + EPS {
                            continue;
                        }
                        let mut next = arrived.clone();
                        if let Some(rules) = drivers.rest(next.driver_index) {
                            if rules.waiting_counts_as_rest {
                                rules.credit(&mut next.rest, start - arrived.time);
                            }
                        }
                        if next
                            .exposure
                            .activity(p, *stop, start, finish, next.distance)
                            .is_err()
                        {
                            last_failure = "cargo_exposure";
                            continue;
                        }
                        if let Some(limit) = job.max_ride_time_s {
                            if activity.kind == ActivityKind::Delivery {
                                let Some(pickup_departure) = next.ride_departures.remove(&stop.job)
                                else {
                                    last_failure = "ride_time";
                                    continue;
                                };
                                if start < pickup_departure - EPS
                                    || start - pickup_departure > limit + EPS
                                {
                                    last_failure = "ride_time";
                                    let excess = start - pickup_departure - limit;
                                    let pickup_start = next
                                        .visits
                                        .iter()
                                        .rev()
                                        .find(|v| {
                                            v.kind == "activity"
                                                && v.job_id.as_deref() == Some(job.id.as_str())
                                                && v.activity_id.as_deref()
                                                    != Some(activity.id.as_str())
                                        })
                                        .map(|v| v.service_start_s);
                                    if let Some(floor) =
                                        pickup_start.map(|s| s + excess).filter(|_| excess > EPS)
                                    {
                                        if ride_hint.is_none_or(|(_, f)| floor < f) {
                                            *ride_hint = Some((stop.job, floor));
                                        }
                                    }
                                    continue;
                                }
                            } else if activity.kind == ActivityKind::Pickup {
                                next.ride_departures.insert(stop.job, finish);
                            }
                        }
                        if !idle(vehicle, &mut next, finish - arrived.time) {
                            last_failure = "fuel_reserve";
                            continue;
                        }
                        next.time = finish;
                        next.location = place.location;
                        let mut v = visit(
                            "activity",
                            place.location,
                            arrived.time,
                            &loads[step + 1],
                            next.fuel,
                        );
                        v.job_id = Some(job.id.clone());
                        v.driver_id = drivers.id(next.driver_index).map(str::to_owned);
                        v.activity_id = Some(activity.id.clone());
                        v.place_index = Some(place_idx);
                        v.service_start_s = start;
                        v.departure_s = finish;
                        v.distance_from_previous_m = leg.distance_m;
                        v.driving_from_previous_s = leg.driving_s;
                        v.closure_wait_from_previous_s = leg.closure_wait_s;
                        next.visits.push(v);
                        if vehicle.max_places.is_some_and(|limit| {
                            next.visits
                                .iter()
                                .filter(|v| v.kind == "activity")
                                .map(|v| v.location)
                                .chain(vehicle.visited_locations.iter().copied())
                                .collect::<HashSet<_>>()
                                .len()
                                > limit
                        }) {
                            last_failure = "max_places";
                            continue;
                        }
                        nexts.push(next);
                    }
                }
            }
        }
        if nexts.is_empty() {
            return Err(Failure::new(
                last_failure,
                format!(
                    "no retained schedule reaches {}:{} within windows, shift, fuel and place limits",
                    job.id, activity.id
                ),
            ));
        }
        prune(p, &rates, &mut nexts, beam);
        labels = nexts;
    }
    let mut complete = Vec::new();
    for label in &labels {
        let mut options = Vec::new();
        FuelSearch {
            p,
            net,
            vehicle,
            load: loads.last().expect("load vector"),
            groups: *groups.last().expect("group vector"),
            target: vehicle.end,
            stations: net.stations(vehicle_idx),
            deadline,
            allow_handovers: true,
            drivers: &drivers,
        }
        .expand(label, 0, &mut Vec::new(), &mut options);
        for (mut next, leg) in options {
            next.location = vehicle.end;
            let duration = next.time - next.visits[0].departure_s;
            if vehicle
                .max_route_duration_s
                .is_some_and(|m| duration > m + EPS)
            {
                continue;
            }
            let mut v = visit(
                "end",
                vehicle.end,
                next.time,
                loads.last().expect("load vector"),
                next.fuel,
            );
            v.distance_from_previous_m = leg.distance_m;
            v.driver_id = drivers.id(next.driver_index).map(str::to_owned);
            v.driving_from_previous_s = leg.driving_s;
            v.closure_wait_from_previous_s = leg.closure_wait_s;
            next.visits.push(v);
            complete.push(next);
        }
    }
    prune(p, &rates, &mut complete, beam);
    let Some(best) = complete.into_iter().next() else {
        return Err(Failure::new(
            "return_leg_or_shift",
            "no retained feasible return to the specified end depot",
        ));
    };
    let cost = score(&rates, &best) + rates.per_vehicle;
    if !cost.is_finite() {
        return Err(Failure::new(
            "numeric_overflow",
            "objective exceeds finite numeric range",
        ));
    }
    Ok(Route {
        vehicle_id: vehicle.id.clone(),
        stops: stops.to_vec(),
        duration_s: best.time - best.visits[0].departure_s,
        visits: best.visits,
        distance_m: best.distance,
        fuel_used_l: best.used,
        fuel_added_l: best.added,
        objective_cost: cost,
    })
}
