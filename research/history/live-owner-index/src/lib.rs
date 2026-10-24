//! Exact proposal-owner ranking component. No insertion or routing is performed.
use routeforge::{
    model::*,
    schedule::{compatible, place_compatible},
    spatial::KdTree,
    travel::Network,
};
use serde::Serialize;
use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashSet},
    time::Instant,
};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Unsupported,
    Invalid,
    Expired,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Ranked {
    pub vehicle: usize,
    pub rank: f64,
}
impl PartialEq for Ranked {
    fn eq(&self, other: &Self) -> bool {
        self.compare(*other).is_eq()
    }
}
impl Eq for Ranked {}
impl Ord for Ranked {
    fn cmp(&self, other: &Self) -> Ordering {
        self.compare(*other)
    }
}
impl PartialOrd for Ranked {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ranked {
    fn compare(self, other: Self) -> Ordering {
        self.rank
            .total_cmp(&other.rank)
            .then(self.vehicle.cmp(&other.vehicle))
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Work {
    pub filtered_owners: usize,
    pub physical_queries: usize,
    pub tree_visits: usize,
    pub returned_locations: usize,
    pub membership_visits: usize,
    pub distance_evaluations: usize,
}
#[derive(Clone, Debug, Serialize)]
pub struct Report {
    pub owners: Vec<Ranked>,
    pub work: Work,
}

#[derive(Clone)]
struct Metadata {
    locations: Vec<usize>,
    stops: usize,
    first_load: Option<Vec<f64>>,
}

fn check(deadline: Instant) -> Result<(), Error> {
    if Instant::now() >= deadline {
        Err(Error::Expired)
    } else {
        Ok(())
    }
}
fn location(p: &Problem, stop: StopRef) -> Result<usize, Error> {
    p.jobs
        .get(stop.job)
        .and_then(|j| j.activities.get(stop.activity))
        .and_then(|a| a.places.first())
        .map(|place| place.location)
        .ok_or(Error::Invalid)
}
fn metadata(p: &Problem, owner: usize, route: &Route) -> Result<Metadata, Error> {
    if owner >= p.vehicles.len() || route.vehicle_id != p.vehicles[owner].id {
        return Err(Error::Invalid);
    }
    let mut locations = vec![p.vehicles[owner].start];
    for &stop in &route.stops {
        locations.push(location(p, stop)?);
    }
    locations.sort_unstable();
    locations.dedup();
    if locations.iter().any(|&x| x >= p.locations.len()) {
        return Err(Error::Invalid);
    }
    let first_load = route.visits.first().map(|visit| visit.load_after.clone());
    if first_load.as_ref().is_some_and(|load| {
        load.len() > p.resources.len() || load.iter().any(|x| !x.is_finite() || *x < 0.)
    }) {
        return Err(Error::Invalid);
    }
    Ok(Metadata {
        locations,
        stops: route.stops.len(),
        first_load,
    })
}
fn passes(p: &Problem, owner: usize, job: usize, m: &Metadata) -> bool {
    let v = &p.vehicles[owner];
    let j = &p.jobs[job];
    !j.activities.iter().any(|activity| {
        !activity.places.iter().any(|place| {
            place_compatible(v, place)
                && place.windows.iter().any(|window| {
                    let start = v.shift.start_s.max(window.start_s);
                    start <= window.end_s + EPS && start + place.service_s <= v.shift.end_s + EPS
                })
        })
    }) && !v
        .max_stops
        .is_some_and(|n| m.stops.saturating_add(j.activities.len()) > n)
        && !m.first_load.as_ref().is_some_and(|load| {
            load.iter()
                .enumerate()
                .any(|(d, x)| x + j.initial(d) > v.capacity[d] + EPS)
        })
}
fn dimension(p: &Problem, job: usize, eligible: &[usize]) -> Result<(), Error> {
    if job >= p.jobs.len()
        || p.config.candidate_vehicles == 0
        || eligible.iter().any(|&v| v >= p.vehicles.len())
        || eligible.windows(2).any(|w| w[0] >= w[1])
    {
        return Err(Error::Invalid);
    }
    Ok(())
}
fn limit(p: &Problem) -> usize {
    p.config
        .candidate_vehicles
        .saturating_mul(4)
        .min(64)
        .max(p.config.candidate_vehicles)
}
fn finish(p: &Problem, mut ranked: Vec<Ranked>, empty: Option<Ranked>) -> Vec<Ranked> {
    ranked.sort_by(|a, b| a.compare(*b));
    ranked.truncate(limit(p));
    if let Some(empty) = empty {
        if !ranked.iter().any(|r| r.vehicle == empty.vehicle) {
            ranked.push(Ranked {
                vehicle: empty.vehicle,
                rank: 0.,
            });
        }
        let at = ranked
            .iter()
            .position(|r| r.vehicle == empty.vehicle)
            .unwrap();
        let entry = ranked.remove(at);
        ranked.insert(p.config.candidate_vehicles.min(ranked.len()), entry);
    }
    ranked
}

/// Independent reference: scan original route rows and Network distances.
/// Eligibility is an explicit sorted unique input, as in production Search.
pub fn full_scan(
    p: &Problem,
    net: &Network<'_>,
    routes: &[Route],
    job: usize,
    eligible: &[usize],
    deadline: Instant,
) -> Result<Report, Error> {
    dimension(p, job, eligible)?;
    check(deadline)?;
    if routes.len() != p.vehicles.len() {
        return Err(Error::Invalid);
    }
    let loc = location(p, StopRef { job, activity: 0 })?;
    let mut ranked = BinaryHeap::new();
    let mut empty: Option<Ranked> = None;
    let mut work = Work::default();
    for &v in eligible {
        check(deadline)?;
        work.filtered_owners += 1;
        // Read the original rows directly: no membership/index construction in
        // this baseline, and the same bounded heap as Search::proposal.
        let vehicle = &p.vehicles[v];
        let route = &routes[v];
        let input = &p.jobs[job];
        if input.activities.iter().any(|a| {
            !a.places.iter().any(|place| {
                place_compatible(vehicle, place)
                    && place.windows.iter().any(|w| {
                        let start = vehicle.shift.start_s.max(w.start_s);
                        start <= w.end_s + EPS
                            && start + place.service_s <= vehicle.shift.end_s + EPS
                    })
            })
        }) || vehicle
            .max_stops
            .is_some_and(|n| route.stops.len() + input.activities.len() > n)
            || route.visits.first().is_some_and(|first| {
                first
                    .load_after
                    .iter()
                    .enumerate()
                    .any(|(d, x)| x + input.initial(d) > vehicle.capacity[d] + EPS)
            })
        {
            continue;
        }
        let mut near = net.distance(p.vehicles[v].start, loc);
        work.distance_evaluations += 1;
        for &stop in &routes[v].stops {
            check(deadline)?;
            near = near.min(net.distance(location(p, stop)?, loc));
            work.distance_evaluations += 1;
        }
        let item = Ranked {
            vehicle: v,
            rank: near
                + if routes[v].stops.is_empty() {
                    p.objective.per_vehicle
                } else {
                    0.
                },
        };
        if routes[v].stops.is_empty() && empty.is_none_or(|e| item.compare(e).is_lt()) {
            empty = Some(item);
        }
        if ranked.len() < limit(p) {
            ranked.push(item);
        } else if ranked.peek().is_some_and(|worst| item < *worst) {
            ranked.pop();
            ranked.push(item);
        }
    }
    check(deadline)?;
    Ok(Report {
        owners: finish(p, ranked.into_sorted_vec(), empty),
        work,
    })
}

/// Reuses the engine's immutable coordinate tree. No route-position cache.
/// The caller supplies a validated Problem and current original Route rows,
/// just as production Search does; this component does not admit a route.
pub struct OwnerIndex<'a> {
    p: &'a Problem,
    tree: KdTree<'a>,
    points: &'a [[f64; 2]],
    step: Option<f64>,
    members: Vec<Vec<usize>>,
    rows: Vec<Metadata>,
}
impl<'a> OwnerIndex<'a> {
    pub fn new(p: &'a Problem, routes: &[Route], deadline: Instant) -> Result<Self, Error> {
        check(deadline)?;
        let TravelData::SyntheticEuclidean {
            coordinates_m: points,
            distance_rounding_m: step,
            ..
        } = &p.travel
        else {
            return Err(Error::Unsupported);
        };
        if points.is_empty()
            || points.len() != p.locations.len()
            || routes.len() != p.vehicles.len()
            || points.iter().flatten().any(|x| !x.is_finite())
            || !p.objective.per_vehicle.is_finite()
            || p.objective.per_vehicle < 0.
            || step.is_some_and(|x| !x.is_finite() || x <= 0.)
        {
            return Err(Error::Unsupported);
        }
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];
        for point in points {
            for d in 0..2 {
                low[d] = low[d].min(point[d]);
                high[d] = high[d].max(point[d]);
            }
        }
        let diameter = (high[0] - low[0]).hypot(high[1] - low[1]);
        let metric_bound = step.map_or(diameter, |s| (diameter / s).round() * s);
        if !diameter.is_finite()
            || !metric_bound.is_finite()
            || !(metric_bound + p.objective.per_vehicle).is_finite()
            || step.is_some_and(|s| !(diameter / s).is_finite())
        {
            return Err(Error::Unsupported);
        }
        let mut members = vec![Vec::new(); points.len()];
        let mut rows = Vec::with_capacity(routes.len());
        for (v, route) in routes.iter().enumerate() {
            check(deadline)?;
            let row = metadata(p, v, route)?;
            for &loc in &row.locations {
                members[loc].push(v);
            }
            rows.push(row);
        }
        let tree = KdTree::new(points).ok_or(Error::Unsupported)?;
        check(deadline)?;
        Ok(Self {
            p,
            tree,
            points,
            step: *step,
            members,
            rows,
        })
    }
    /// Update all metadata and both removed/added membership sets atomically.
    pub fn replace_route(
        &mut self,
        owner: usize,
        route: &Route,
        deadline: Instant,
    ) -> Result<(), Error> {
        check(deadline)?;
        let next = metadata(self.p, owner, route)?;
        check(deadline)?;
        let previous = &self.rows[owner];
        for &loc in &previous.locations {
            if next.locations.binary_search(&loc).is_err() {
                let at = self.members[loc]
                    .binary_search(&owner)
                    .map_err(|_| Error::Invalid)?;
                self.members[loc].remove(at);
            }
        }
        for &loc in &next.locations {
            if previous.locations.binary_search(&loc).is_err() {
                let at = self.members[loc].binary_search(&owner).unwrap_err();
                self.members[loc].insert(at, owner);
            }
        }
        self.rows[owner] = next;
        Ok(())
    }
    fn distance(&self, a: usize, b: usize) -> f64 {
        let x = self.points[a];
        let y = self.points[b];
        let raw = (x[0] - y[0]).hypot(x[1] - y[1]);
        self.step.map_or(raw, |s| (raw / s).round() * s)
    }
    pub fn rank(&self, job: usize, eligible: &[usize], deadline: Instant) -> Result<Report, Error> {
        dimension(self.p, job, eligible)?;
        check(deadline)?;
        let loc = location(self.p, StopRef { job, activity: 0 })?;
        let mut allowed = vec![false; self.rows.len()];
        let mut work = Work::default();
        let mut empty: Option<Ranked> = None;
        let mut count = 0;
        for &v in eligible {
            check(deadline)?;
            work.filtered_owners += 1;
            if !passes(self.p, v, job, &self.rows[v]) {
                continue;
            }
            allowed[v] = true;
            count += 1;
            if self.rows[v].stops == 0 {
                let item = Ranked {
                    vehicle: v,
                    rank: self.distance(self.p.vehicles[v].start, loc)
                        + self.p.objective.per_vehicle,
                };
                work.distance_evaluations += 1;
                if empty.is_none_or(|e| item.compare(e).is_lt()) {
                    empty = Some(item);
                }
            }
        }
        if count == 0 {
            check(deadline)?;
            return Ok(Report {
                owners: vec![],
                work,
            });
        }
        let mut ranks: Vec<Option<f64>> = vec![None; self.rows.len()];
        let mut k = self.points.len().min(32);
        let mut previous = 0;
        loop {
            check(deadline)?;
            let (locations, visits) = self.tree.nearest_with_visits(self.points[loc], None, k);
            work.physical_queries += 1;
            work.tree_visits += visits;
            check(deadline)?;
            for &point in &locations[previous..] {
                check(deadline)?;
                work.returned_locations += 1;
                let d = self.distance(point, loc);
                work.distance_evaluations += 1;
                for &v in &self.members[point] {
                    work.membership_visits += 1;
                    if allowed[v] {
                        let cost = d + if self.rows[v].stops == 0 {
                            self.p.objective.per_vehicle
                        } else {
                            0.
                        };
                        ranks[v] = Some(ranks[v].map_or(cost, |old| old.min(cost)));
                    }
                }
            }
            let ranked: Vec<_> = ranks
                .iter()
                .enumerate()
                .filter_map(|(v, cost)| cost.map(|rank| Ranked { vehicle: v, rank }))
                .collect();
            let mut ordered = ranked.clone();
            ordered.sort_by(|a, b| a.compare(*b));
            let enough = ordered.len() >= limit(self.p).min(count);
            let last_distance = self.distance(*locations.last().ok_or(Error::Invalid)?, loc);
            // Unseen raw distances are >= the last returned raw distance.
            // Rounded distances remain monotone. Equality cannot prune: an
            // unseen lower owner ID may tie the worst retained rounded rank.
            if k == self.points.len()
                || (enough && last_distance > ordered[limit(self.p).min(count) - 1].rank)
            {
                check(deadline)?;
                return Ok(Report {
                    owners: finish(self.p, ranked, empty),
                    work,
                });
            }
            previous = locations.len();
            k = k.saturating_mul(2).min(self.points.len());
        }
    }
}

pub fn eligible(p: &Problem, job: usize) -> Vec<usize> {
    p.vehicles
        .iter()
        .enumerate()
        .filter(|(_, v)| compatible(p, v, &p.jobs[job]))
        .map(|(i, _)| i)
        .collect()
}

/// Full published snapshots may omit unused vehicle rows. Reindex by stable ID.
pub fn complete_rows(p: &Problem, solution: &Solution) -> Result<Vec<Route>, Error> {
    let mut rows: Vec<_> = p
        .vehicles
        .iter()
        .map(|v| Route {
            vehicle_id: v.id.clone(),
            stops: vec![],
            visits: vec![],
            distance_m: 0.,
            duration_s: 0.,
            fuel_used_l: 0.,
            fuel_added_l: 0.,
            objective_cost: 0.,
        })
        .collect();
    let mut seen = HashSet::new();
    for route in &solution.routes {
        let owner = p
            .vehicles
            .iter()
            .position(|v| v.id == route.vehicle_id)
            .ok_or(Error::Invalid)?;
        if !seen.insert(owner) {
            return Err(Error::Invalid);
        }
        rows[owner] = route.clone();
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    fn fixture() -> (Problem, Vec<Route>) {
        let p: Problem = serde_json::from_value(serde_json::json!({
            "locations":["d","a","b","c","q"],"resources":["load"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0,0],[1,0],[2,0],[3,0],[10,0]],"speed_mps":1},
            "vehicles":(0..6).map(|v|serde_json::json!({"id":format!("v{v}"),"start":0,"end":0,"shift":{"start_s":0,"end_s":100},"capacity":[10]})).collect::<Vec<_>>(),
            "jobs":(1..5).map(|j|serde_json::json!({"id":format!("j{j}"),"initial_load":[1],"activities":[{"id":"d","kind":"delivery","load_change":[-1],"places":[{"location":j,"windows":[{"start_s":0,"end_s":100}]}]}]})).collect::<Vec<_>>(),
            "objective":{"per_vehicle":20},"config":{"candidate_vehicles":1}
        })).unwrap();
        let mut rows: Vec<_> = p
            .vehicles
            .iter()
            .map(|v| Route {
                vehicle_id: v.id.clone(),
                stops: vec![],
                visits: vec![],
                distance_m: 0.,
                duration_s: 0.,
                fuel_used_l: 0.,
                fuel_added_l: 0.,
                objective_cost: 0.,
            })
            .collect();
        for (v, row) in rows.iter_mut().enumerate().take(5) {
            row.stops.push(StopRef {
                job: v % 3,
                activity: 0,
            });
        }
        (p, rows)
    }
    fn end() -> Instant {
        Instant::now() + Duration::from_secs(10)
    }
    fn same(p: &Problem, rows: &[Route], index: &OwnerIndex<'_>) {
        let net = Network::new(p);
        for job in 0..p.jobs.len() {
            let e = eligible(p, job);
            assert_eq!(
                full_scan(p, &net, rows, job, &e, end()).unwrap().owners,
                index.rank(job, &e, end()).unwrap().owners
            );
        }
    }
    #[test]
    fn hand_ties_forced_empty_and_reposition() {
        let (p, rows) = fixture();
        let i = OwnerIndex::new(&p, &rows, end()).unwrap();
        let ranked = i.rank(3, &eligible(&p, 3), end()).unwrap().owners;
        assert_eq!(
            ranked.iter().map(|x| x.vehicle).collect::<Vec<_>>(),
            vec![2, 5, 1, 4, 0]
        );
        assert_eq!(ranked[1].rank, 0.);
        same(&p, &rows, &i);
    }
    #[test]
    fn membership_update_owner_shift_empty_and_repeated_locations() {
        let (p, mut rows) = fixture();
        let mut i = OwnerIndex::new(&p, &rows, end()).unwrap();
        for v in [0, 5, 2, 1] {
            rows[v].stops = vec![
                StopRef {
                    job: 2,
                    activity: 0
                };
                v % 3
            ];
            i.replace_route(v, &rows[v], end()).unwrap();
            same(&p, &rows, &i);
        }
    }
    #[test]
    fn fresh_remote_load_and_stop_limit_filters() {
        let (mut p, mut rows) = fixture();
        p.vehicles[2].max_stops = Some(1);
        let mut i = OwnerIndex::new(&p, &rows, end()).unwrap();
        same(&p, &rows, &i);
        // Use an actual schedule to populate first-departure load metadata.
        let net = Network::new(&p);
        rows[0] = routeforge::schedule::schedule(&p, &net, 0, &rows[0].stops, None).unwrap();
        rows[0].visits[0].load_after[0] = 10.;
        i.replace_route(0, &rows[0], end()).unwrap();
        same(&p, &rows, &i);
        rows[0].visits[0].load_after[0] = 0.;
        i.replace_route(0, &rows[0], end()).unwrap();
        same(&p, &rows, &i);
    }
    #[test]
    fn rounded_equal_radius_requires_owner_ties() {
        let (mut p, mut rows) = fixture();
        if let TravelData::SyntheticEuclidean {
            coordinates_m,
            distance_rounding_m,
            ..
        } = &mut p.travel
        {
            *distance_rounding_m = Some(100.);
            for (i, x) in coordinates_m.iter_mut().enumerate() {
                *x = [i as f64, 0.];
            }
        }
        for row in &mut rows {
            row.stops.clear();
        }
        let i = OwnerIndex::new(&p, &rows, end()).unwrap();
        same(&p, &rows, &i);
    }
    #[test]
    fn deadline_never_returns_partial_or_changes_membership() {
        let (p, rows) = fixture();
        let mut i = OwnerIndex::new(&p, &rows, end()).unwrap();
        assert_eq!(
            i.rank(0, &eligible(&p, 0), Instant::now()).unwrap_err(),
            Error::Expired
        );
        assert_eq!(
            i.replace_route(0, &rows[0], Instant::now()).unwrap_err(),
            Error::Expired
        );
        same(&p, &rows, &i);
        assert!(matches!(
            OwnerIndex::new(&p, &rows, Instant::now()),
            Err(Error::Expired)
        ));
    }
    #[test]
    fn alternative_places_and_shift_filters_use_original_first_place_score() {
        let (mut p, rows) = fixture();
        p.vehicles[0].shift.end_s = 0.;
        let alternative = p.jobs[0].activities[0].places[0].clone();
        p.jobs[3].activities[0].places.push(alternative);
        p.jobs[3].activities[0].places[0].allowed_vehicle_ids = Some(vec!["v0".into()]);
        let i = OwnerIndex::new(&p, &rows, end()).unwrap();
        same(&p, &rows, &i);
    }
    #[test]
    fn arbitrary_memberships_tiny_grid_oracle() {
        let (mut p, mut rows) = fixture();
        for bits in 0..64 {
            for (v, row) in rows.iter_mut().enumerate() {
                row.stops = if bits & (1 << v) != 0 {
                    vec![StopRef {
                        job: v % 3,
                        activity: 0,
                    }]
                } else {
                    vec![]
                };
            }
            p.objective.per_vehicle = (bits % 4) as f64;
            let i = OwnerIndex::new(&p, &rows, end()).unwrap();
            same(&p, &rows, &i);
        }
    }
    #[test]
    fn actual_early_stop_and_rounded_tie_expansion() {
        let (mut p, rows) = fixture();
        if let TravelData::SyntheticEuclidean { coordinates_m, .. } = &mut p.travel {
            coordinates_m[4] = [0., 0.];
            for j in 5..200 {
                coordinates_m.push([j as f64, 0.]);
                p.locations.push(format!("unused{j}"));
            }
        }
        let i = OwnerIndex::new(&p, &rows, end()).unwrap();
        let proof = i.rank(3, &eligible(&p, 3), end()).unwrap();
        assert_eq!(proof.work.physical_queries, 1);
        assert_eq!(proof.work.returned_locations, 32);
        assert_eq!(
            proof.owners.iter().map(|r| r.vehicle).collect::<Vec<_>>(),
            vec![0, 5, 1, 2, 3]
        );
        same(&p, &rows, &i);
        drop(i);
        if let TravelData::SyntheticEuclidean {
            distance_rounding_m,
            ..
        } = &mut p.travel
        {
            *distance_rounding_m = Some(1000.);
        }
        let i = OwnerIndex::new(&p, &rows, end()).unwrap();
        let proof = i.rank(3, &eligible(&p, 3), end()).unwrap();
        assert!(proof.work.physical_queries > 1);
        assert_eq!(proof.work.returned_locations, 200);
        same(&p, &rows, &i);
    }
    #[test]
    fn explicit_subset_zero_eligible_and_invalid_inputs() {
        let (p, rows) = fixture();
        let i = OwnerIndex::new(&p, &rows, end()).unwrap();
        let net = Network::new(&p);
        for owners in [vec![], vec![0], vec![1, 5], vec![0, 2, 4]] {
            assert_eq!(
                full_scan(&p, &net, &rows, 3, &owners, end())
                    .unwrap()
                    .owners,
                i.rank(3, &owners, end()).unwrap().owners
            );
        }
        assert_eq!(i.rank(3, &[2, 1], end()).unwrap_err(), Error::Invalid);
        assert_eq!(i.rank(3, &[0, 0], end()).unwrap_err(), Error::Invalid);
    }
}
