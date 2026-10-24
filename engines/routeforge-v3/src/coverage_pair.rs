use crate::{model::*, travel::Network};
use std::{collections::HashMap, time::Instant};

/// Gap coordinates refer to the unchanged old activity sequence.
#[derive(Clone, Copy)]
pub(super) struct PairPlan {
    pub pickup_gap: usize,
    pub delivery_gap: usize,
    pub estimate: f64,
    pub finish_hint_s: f64,
}

#[derive(Clone, Copy)]
pub(super) struct OwnerHint {
    pub estimate: f64,
    pub proximity_s: f64,
    pub finish_hint_s: f64,
}

#[derive(Clone, Copy)]
pub(super) struct PairBudget {
    pub deadline: Instant,
    pub per_window: bool,
}

pub(super) struct RouteIndex {
    locations: Vec<usize>,
    ready_s: Vec<f64>,
    loads: Vec<Vec<f64>>,
    adjacent_gaps: HashMap<usize, Vec<usize>>,
}

impl RouteIndex {
    pub fn new(p: &Problem, vehicle: usize, route: &Route) -> Option<Self> {
        let activities: Vec<_> = route
            .visits
            .iter()
            .filter(|v| v.kind == "activity")
            .collect();
        if activities.len() != route.stops.len() {
            return None;
        }
        let mut index = Self {
            locations: Vec::with_capacity(activities.len()),
            ready_s: vec![p.vehicles[vehicle].shift.start_s],
            loads: vec![
                route
                    .visits
                    .first()
                    .map_or_else(|| vec![0.; p.resources.len()], |v| v.load_after.clone()),
            ],
            adjacent_gaps: HashMap::new(),
        };
        for (i, visit) in activities.into_iter().enumerate() {
            index.locations.push(visit.location);
            index.ready_s.push(visit.departure_s);
            index.loads.push(visit.load_after.clone());
            index
                .adjacent_gaps
                .entry(visit.location)
                .or_default()
                .extend([i, i + 1]);
        }
        for gaps in index.adjacent_gaps.values_mut() {
            gaps.dedup();
        }
        Some(index)
    }

    fn neighbors(&self, v: &Vehicle, gap: usize) -> (usize, usize) {
        (
            gap.checked_sub(1).map_or(v.start, |i| self.locations[i]),
            self.locations.get(gap).copied().unwrap_or(v.end),
        )
    }

    fn cost(p: &Problem, v: &Vehicle, distance: f64, duration: f64) -> f64 {
        let fuel = v.fuel.as_ref().map_or(0., |f| {
            distance * f.litres_per_km / 1000. + duration * f.idle_litres_per_hour / 3600.
        });
        let cost = distance * p.objective.per_distance_m
            + duration * p.objective.per_duration_s
            + fuel * p.objective.per_fuel_l;
        if cost.is_finite() {
            cost
        } else {
            f64::INFINITY
        }
    }

    fn edge(
        &self,
        net: &Network<'_>,
        v: &Vehicle,
        gap: usize,
        place: &Place,
    ) -> Option<(f64, f64)> {
        let (from, to) = self.neighbors(v, gap);
        let (first_d, first_t) = net.base(from, place.location)?;
        let (last_d, last_t) = net.base(place.location, to)?;
        let (old_d, old_t) = if self.locations.is_empty() {
            (0., 0.)
        } else {
            net.base(from, to).unwrap_or((0., 0.))
        };
        Some((
            first_d + last_d - old_d,
            first_t + place.service_s + last_t - old_t,
        ))
    }

    fn timing(place: &Place, arrival: f64, deadline: Instant) -> (f64, f64) {
        place
            .windows
            .iter()
            .take_while(|_| Instant::now() < deadline)
            .map(|w| {
                let proximity = (w.start_s - arrival).max(arrival - w.end_s).max(0.);
                (proximity, arrival.max(w.start_s) + place.service_s)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .unwrap_or((f64::INFINITY, arrival + place.service_s))
    }

    /// Sample every window and nearby matching locations without scanning all
    /// route gaps. These nominations rank owners; they never reject a route.
    fn hint_gaps(&self, v: &Vehicle, place: &Place, deadline: Instant) -> Vec<usize> {
        let lower = v.locked_prefix.len();
        if lower > self.locations.len() {
            return vec![];
        }
        let mut pool = vec![lower, self.locations.len()];
        let adjacent = self.adjacent_gaps.get(&place.location);
        for window in place
            .windows
            .iter()
            .take_while(|_| Instant::now() < deadline)
        {
            for target in [window.start_s, window.end_s] {
                let gap = self
                    .ready_s
                    .partition_point(|&time| time < target)
                    .min(self.locations.len());
                pool.extend([gap, gap.saturating_sub(1)]);
                if let Some(gaps) = adjacent {
                    let position = gaps.partition_point(|&gap| self.ready_s[gap] < target);
                    for index in [position.saturating_sub(1), position] {
                        if let Some(&gap) = gaps.get(index) {
                            pool.push(gap);
                        }
                    }
                }
            }
        }
        pool.retain(|&gap| gap >= lower);
        pool.sort_unstable();
        pool.dedup();
        pool
    }

    pub fn owner_hint(
        &self,
        p: &Problem,
        net: &Network<'_>,
        vehicle: usize,
        block: &[StopRef],
        deadline: Instant,
    ) -> OwnerHint {
        let v = &p.vehicles[vehicle];
        let mut estimate = 0.;
        let mut proximity_s = 0.;
        let mut finish_hint_s = v.shift.start_s;
        for stop in block {
            let place = &p.jobs[stop.job].activities[stop.activity].places[0];
            let mut cost = f64::INFINITY;
            let mut timing = (f64::INFINITY, f64::INFINITY);
            for gap in self.hint_gaps(v, place, deadline) {
                if Instant::now() >= deadline {
                    break;
                }
                let edge = self
                    .edge(net, v, gap, place)
                    .map_or(f64::INFINITY, |(d, t)| Self::cost(p, v, d, t));
                cost = cost.min(edge);
                let (from, _) = self.neighbors(v, gap);
                let arrival = self.ready_s[gap]
                    + net
                        .base(from, place.location)
                        .map_or(f64::INFINITY, |(_, time)| time);
                let candidate = Self::timing(place, arrival, deadline);
                if candidate
                    .0
                    .total_cmp(&timing.0)
                    .then(candidate.1.total_cmp(&timing.1))
                    == std::cmp::Ordering::Less
                {
                    timing = candidate;
                }
            }
            // Independent activity gaps intentionally ignore pair coupling.
            // Only the subsequent pair planner and full schedule admit a move.
            estimate += cost;
            proximity_s += timing.0;
            finish_hint_s = finish_hint_s.max(timing.1);
        }
        OwnerHint {
            estimate,
            proximity_s,
            finish_hint_s,
        }
    }

    /// Retain both spatial and temporal choices. Old times only rank; they do
    /// not establish whether the altered route can satisfy an appointment.
    fn gaps(
        &self,
        p: &Problem,
        net: &Network<'_>,
        vehicle: usize,
        place: &Place,
        lower: usize,
        budget: PairBudget,
    ) -> Vec<usize> {
        let deadline = budget.deadline;
        let v = &p.vehicles[vehicle];
        let lower = lower.max(v.locked_prefix.len());
        if lower > self.locations.len() {
            return vec![];
        }
        let mut pool = self
            .adjacent_gaps
            .get(&place.location)
            .cloned()
            .unwrap_or_else(|| (lower..=self.locations.len()).collect());
        pool.extend([lower, self.locations.len()]);
        for window in place
            .windows
            .iter()
            .take_while(|_| Instant::now() < deadline)
        {
            for target in [window.start_s, window.end_s] {
                let gap = self
                    .ready_s
                    .partition_point(|&time| time < target)
                    .min(self.locations.len());
                pool.extend([gap, gap.saturating_sub(1)]);
            }
        }
        pool.sort_unstable();
        pool.dedup();
        let mut ranked = Vec::with_capacity(pool.len());
        for gap in pool.into_iter().filter(|&g| g >= lower) {
            if Instant::now() >= deadline {
                break;
            }
            let (from, _) = self.neighbors(v, gap);
            let arrival = self.ready_s[gap]
                + net
                    .base(from, place.location)
                    .map_or(f64::INFINITY, |(_, t)| t);
            let proximity = Self::timing(place, arrival, deadline).0;
            let cost = self
                .edge(net, v, gap, place)
                .map_or(f64::INFINITY, |(d, t)| Self::cost(p, v, d, t));
            ranked.push((gap, cost, proximity, arrival));
        }
        let by_cost = |a: &(usize, f64, f64, f64), b: &(usize, f64, f64, f64)| {
            a.1.total_cmp(&b.1)
                .then(a.2.total_cmp(&b.2))
                .then(a.0.cmp(&b.0))
        };
        let Some(best) = ranked.iter().min_by(|a, b| by_cost(a, b)).copied() else {
            return vec![];
        };
        let mut selected = vec![best.0];
        if !budget.per_window {
            // While many jobs remain, retain one temporal alternative across
            // all windows. Two gaps per activity give at most four pair plans.
            if let Some(other) = ranked.iter().filter(|a| a.0 != best.0).min_by(|a, b| {
                a.2.total_cmp(&b.2)
                    .then(a.1.total_cmp(&b.1))
                    .then(a.0.cmp(&b.0))
            }) {
                selected.push(other.0);
            }
            return selected;
        }
        // A cheap slot in the first window must not erase a distinct later
        // appointment. Retain a temporal alternative for each declared window.
        for window in place
            .windows
            .iter()
            .take_while(|_| Instant::now() < deadline)
        {
            let proximity = |arrival: f64| {
                (window.start_s - arrival)
                    .max(arrival - window.end_s)
                    .max(0.)
            };
            if let Some(other) =
                ranked
                    .iter()
                    .filter(|a| !selected.contains(&a.0))
                    .min_by(|a, b| {
                        proximity(a.3)
                            .total_cmp(&proximity(b.3))
                            .then(a.1.total_cmp(&b.1))
                            .then(a.0.cmp(&b.0))
                    })
            {
                selected.push(other.0);
            }
        }
        selected
    }

    pub fn plans(
        &self,
        p: &Problem,
        net: &Network<'_>,
        vehicle: usize,
        block: &[StopRef],
        budget: PairBudget,
    ) -> Vec<PairPlan> {
        let deadline = budget.deadline;
        let [pickup_stop, drop_stop] = block else {
            return vec![];
        };
        let pickup_activity = &p.jobs[pickup_stop.job].activities[pickup_stop.activity];
        let drop_activity = &p.jobs[drop_stop.job].activities[drop_stop.activity];
        let [pickup] = pickup_activity.places.as_slice() else {
            return vec![];
        };
        let [drop] = drop_activity.places.as_slice() else {
            return vec![];
        };
        let quantity = &pickup_activity.load_change;
        let v = &p.vehicles[vehicle];
        let mut plans = Vec::with_capacity(4);
        for i in self.gaps(p, net, vehicle, pickup, 0, budget) {
            for j in self.gaps(p, net, vehicle, drop, i, budget) {
                if Instant::now() >= deadline {
                    return plans;
                }
                // The added load is present only between pickup and delivery.
                // A suffix bound would incorrectly reject an early unload.
                if self.loads[i..=j].iter().any(|load| {
                    load.iter()
                        .zip(quantity)
                        .zip(&v.capacity)
                        .any(|((old, added), cap)| old + added > cap + EPS)
                }) {
                    continue;
                }
                let edges = if i == j {
                    let (from, to) = self.neighbors(v, i);
                    net.base(from, pickup.location)
                        .zip(net.base(pickup.location, drop.location))
                        .zip(net.base(drop.location, to))
                        .map(|(((a, t), (b, u)), (c, w))| {
                            let (old_d, old_t) = if self.locations.is_empty() {
                                (0., 0.)
                            } else {
                                net.base(from, to).unwrap_or((0., 0.))
                            };
                            (
                                a + b + c - old_d,
                                t + u + w + pickup.service_s + drop.service_s - old_t,
                            )
                        })
                } else {
                    self.edge(net, v, i, pickup)
                        .zip(self.edge(net, v, j, drop))
                        .map(|((a, t), (b, u))| (a + b, t + u))
                };
                let estimate = edges.map_or(f64::INFINITY, |(d, t)| Self::cost(p, v, d, t))
                    + if self.locations.is_empty() {
                        p.objective.per_vehicle
                    } else {
                        0.
                    };
                let (from, _) = self.neighbors(v, i);
                let pickup_arrival = self.ready_s[i]
                    + net
                        .base(from, pickup.location)
                        .map_or(f64::INFINITY, |(_, t)| t);
                let pickup_finish = Self::timing(pickup, pickup_arrival, deadline).1;
                let (from, _) = self.neighbors(v, j);
                let drop_arrival = if i == j {
                    pickup_finish
                        + net
                            .base(pickup.location, drop.location)
                            .map_or(f64::INFINITY, |(_, t)| t)
                } else {
                    self.ready_s[j]
                        + net
                            .base(from, drop.location)
                            .map_or(f64::INFINITY, |(_, t)| t)
                };
                let finish_hint_s = Self::timing(drop, drop_arrival.max(pickup_finish), deadline).1;
                plans.push(PairPlan {
                    pickup_gap: i,
                    delivery_gap: j,
                    estimate,
                    finish_hint_s,
                });
            }
        }
        plans.sort_by(|a, b| {
            a.estimate
                .total_cmp(&b.estimate)
                .then(a.finish_hint_s.total_cmp(&b.finish_hint_s))
                .then(a.pickup_gap.cmp(&b.pickup_gap))
                .then(a.delivery_gap.cmp(&b.delivery_gap))
        });
        plans
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::Duration;

    #[test]
    fn coarse_pairs_stay_bounded_while_detailed_pairs_keep_a_later_appointment() {
        let p: Problem = serde_json::from_value(json!({
            "locations":["depot","pickup","far","drop"],"resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.],[100.,0.],[11.,0.]],"speed_mps":1.},
            "vehicles":[{"id":"truck","start":0,"end":0,"capacity":[3.],"shift":{"start_s":0.,"end_s":300.}}],
            "jobs":[
                {"id":"old","precedence":[[0,1],[1,2]],"activities":[
                    {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":0,"windows":[{"start_s":0.,"end_s":0.}]}]},
                    {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":1,"windows":[{"start_s":100.,"end_s":100.}]}]},
                    {"id":"far","kind":"delivery","load_change":[0.],"places":[{"location":2,"windows":[{"start_s":200.,"end_s":200.}]}]}
                ]},
                {"id":"new","activities":[
                    {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":1,"windows":[{"start_s":10.,"end_s":10.},{"start_s":101.,"end_s":101.}]}]},
                    {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":3,"windows":[{"start_s":12.,"end_s":12.},{"start_s":103.,"end_s":103.}]}]}
                ]}
            ]
        })).unwrap();
        p.validate().unwrap();
        let net = Network::new(&p);
        let old: Vec<_> = (0..3)
            .map(|activity| StopRef { job: 0, activity })
            .collect();
        let route = crate::schedule::schedule(&p, &net, 0, &old, None).unwrap();
        let index = RouteIndex::new(&p, 0, &route).unwrap();
        let coarse = PairBudget {
            deadline: Instant::now() + Duration::from_secs(60),
            per_window: false,
        };
        let detailed = PairBudget {
            per_window: true,
            ..coarse
        };
        let pickup = &p.jobs[1].activities[0].places[0];
        // The first appointment has two close old-route gaps; retaining only
        // a global temporal alternative leaves out the gap after the 100s drop.
        assert_eq!(index.gaps(&p, &net, 0, pickup, 0, coarse), vec![1, 0]);
        assert!(index.gaps(&p, &net, 0, pickup, 0, detailed).contains(&2));
        let block = [
            StopRef {
                job: 1,
                activity: 0,
            },
            StopRef {
                job: 1,
                activity: 1,
            },
        ];
        let coarse_plans = index.plans(&p, &net, 0, &block, coarse);
        assert!(!coarse_plans.is_empty() && coarse_plans.len() <= 4);
        let detailed_plans = index.plans(&p, &net, 0, &block, detailed);
        assert!(
            detailed_plans
                .iter()
                .any(|plan| plan.pickup_gap == 2 && plan.delivery_gap == 2)
        );
        let mut sequence = route.stops.clone();
        sequence.splice(2..2, block);
        crate::schedule::schedule(&p, &net, 0, &sequence, None).unwrap();
    }
}
