//! Original sparse parallel savings constructor for a guarded planar CVRP.
//! Clarke/Wright's depot saving is d(0,a)+d(0,b)-d(a,b). This is a heuristic,
//! not an exact fleet/route optimizer. No third-party implementation is used.
use crate::{model::*, schedule::schedule, spatial::KdTree, static_search, travel::Network};
use std::{collections::HashSet, time::Instant};

const NONE: usize = usize::MAX;

pub fn supports(p: &Problem) -> bool {
    let Some(first) = p.vehicles.first() else {
        return false;
    };
    matches!(p.travel, TravelData::SyntheticEuclidean { .. })
        && static_search::supports(p)
        && p.objective.per_distance_m > 0.
        && p.objective.per_duration_s == 0.
        && p.objective.per_fuel_l == 0.
        && p.vehicles.iter().all(|v| {
            v.start == first.start
                && v.end == first.start
                && v.capacity == first.capacity
                && v.shift == first.shift
                && v.max_stops.is_none()
                && v.max_places.is_none()
                && v.max_distance_m.is_none()
                && v.max_route_duration_s
                    .is_none_or(|d| d >= v.shift.end_s - v.shift.start_s)
        })
        && p.jobs.iter().all(|j| {
            j.activities[0].places[0]
                .windows
                .iter()
                .any(|w| w.start_s <= first.shift.start_s && w.end_s >= first.shift.end_s)
        })
}

struct Paths {
    parent: Vec<usize>,
    sizes: Vec<usize>,
    ends: Vec<[usize; 2]>,
    links: Vec<[usize; 2]>,
    loads: Vec<Vec<f64>>,
    capacity: Vec<f64>,
    count: usize,
}
impl Paths {
    fn new(p: &Problem) -> Self {
        let n = p.jobs.len();
        Self {
            parent: (0..n).collect(),
            sizes: vec![1; n],
            ends: (0..n).map(|j| [j, j]).collect(),
            links: vec![[NONE; 2]; n],
            loads: p
                .jobs
                .iter()
                .map(|j| (0..p.resources.len()).map(|d| j.initial(d)).collect())
                .collect(),
            capacity: p.vehicles[0].capacity.clone(),
            count: n,
        }
    }
    fn root(&mut self, mut j: usize) -> usize {
        while self.parent[j] != j {
            self.parent[j] = self.parent[self.parent[j]];
            j = self.parent[j];
        }
        j
    }
    fn fits(&self, a: usize, b: usize) -> bool {
        self.capacity
            .iter()
            .enumerate()
            .all(|(d, &q)| self.loads[a][d] + self.loads[b][d] <= q + EPS)
    }
    fn merge(&mut self, a: usize, b: usize) -> bool {
        let mut x = self.root(a);
        let mut y = self.root(b);
        if x == y || !self.ends[x].contains(&a) || !self.ends[y].contains(&b) || !self.fits(x, y) {
            return false;
        }
        let left = if self.ends[x][0] == a {
            self.ends[x][1]
        } else {
            self.ends[x][0]
        };
        let right = if self.ends[y][0] == b {
            self.ends[y][1]
        } else {
            self.ends[y][0]
        };
        let link = |links: &mut [usize; 2], j| {
            if links[0] == NONE {
                links[0] = j;
            } else {
                links[1] = j;
            }
        };
        link(&mut self.links[a], b);
        link(&mut self.links[b], a);
        if self.sizes[x] < self.sizes[y] {
            std::mem::swap(&mut x, &mut y);
        }
        self.parent[y] = x;
        self.sizes[x] += self.sizes[y];
        self.ends[x] = [left, right];
        for d in 0..self.capacity.len() {
            let add = self.loads[y][d];
            self.loads[x][d] += add;
        }
        self.count -= 1;
        true
    }
}

/// Returns only a fully scheduled complete assignment, never partial paths.
pub fn construct(p: &Problem, deadline: Instant) -> Option<Vec<Route>> {
    if Instant::now() >= deadline || p.validate().is_err() || !supports(p) {
        return None;
    }
    let TravelData::SyntheticEuclidean { coordinates_m, .. } = &p.travel else {
        return None;
    };
    let n = p.jobs.len();
    let net = Network::new(p);
    let depot = p.vehicles[0].start;
    let loc: Vec<_> = p
        .jobs
        .iter()
        .map(|j| j.activities[0].places[0].location)
        .collect();
    let points: Vec<_> = loc.iter().map(|&i| coordinates_m[i]).collect();
    let tree = KdTree::new(&points)?;
    let depot_cost: Vec<_> = loc.iter().map(|&l| net.distance(depot, l)).collect();
    let saving = |a: usize, b: usize| depot_cost[a] + depot_cost[b] - net.distance(loc[a], loc[b]);
    let mut edges = Vec::with_capacity(n.saturating_mul(64));
    let mut seen = HashSet::new();
    for (j, &point) in points.iter().enumerate() {
        if Instant::now() >= deadline {
            return None;
        }
        for k in tree.nearest(point, Some(j), 64.min(n - 1)) {
            let pair = (j.min(k), j.max(k));
            if seen.insert(pair) {
                edges.push((saving(j, k), pair.0, pair.1));
            }
        }
    }
    edges.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut paths = Paths::new(p);
    for (i, (score, a, b)) in edges.into_iter().enumerate() {
        if i % 256 == 0 && Instant::now() >= deadline {
            return None;
        }
        if score * p.objective.per_distance_m + p.objective.per_vehicle < -EPS
            && paths.count <= p.vehicles.len()
        {
            continue;
        }
        paths.merge(a, b);
    }
    // Sparse customer links can leave isolated residual endpoints. Fleet repair
    // scans only the much smaller component list and remains deadline bounded.
    while paths.count > p.vehicles.len() {
        if paths.count > 1024 || Instant::now() >= deadline {
            return None;
        }
        let roots: Vec<_> = (0..n).filter(|&j| paths.parent[j] == j).collect();
        let mut best: Option<(f64, usize, usize)> = None;
        for (i, &a) in roots.iter().enumerate() {
            if Instant::now() >= deadline {
                return None;
            }
            for &b in &roots[i + 1..] {
                if paths.fits(a, b) {
                    for x in paths.ends[a] {
                        for y in paths.ends[b] {
                            let score = saving(x, y);
                            if best.is_none_or(|old| score > old.0) {
                                best = Some((score, x, y));
                            }
                        }
                    }
                }
            }
        }
        let (_, a, b) = best?;
        if !paths.merge(a, b) {
            return None;
        }
    }
    let mut routes = Vec::with_capacity(p.vehicles.len());
    let mut selected = vec![false; n];
    for root in (0..n).filter(|&j| paths.parent[j] == j) {
        let mut previous = NONE;
        let mut current = paths.ends[root][0];
        let mut stops = Vec::new();
        while current != NONE {
            if selected[current] {
                return None;
            }
            selected[current] = true;
            stops.push(StopRef {
                job: current,
                activity: 0,
            });
            let next = paths.links[current]
                .into_iter()
                .find(|&j| j != NONE && j != previous)
                .unwrap_or(NONE);
            previous = current;
            current = next;
        }
        let v = routes.len();
        routes.push(schedule(p, &net, v, &stops, Some(deadline)).ok()?);
    }
    if selected.iter().any(|&v| !v) {
        return None;
    }
    while routes.len() < p.vehicles.len() {
        routes.push(schedule(p, &net, routes.len(), &[], Some(deadline)).ok()?);
    }
    Some(routes)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Problem {
        serde_json::from_value(serde_json::json!({"locations":["d","a","b","c","e","f","g"],"resources":["units"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0,0],[20,0],[21,0],[22,0],[-20,0],[-21,0],[-22,0]],"speed_mps":1},
            "vehicles":(0..2).map(|v|serde_json::json!({"id":format!("v{v}"),"start":0,"end":0,"capacity":[3],"shift":{"start_s":0,"end_s":1000}})).collect::<Vec<_>>(),
            "jobs":(0..6).map(|j|serde_json::json!({"id":format!("j{j}"),"initial_load":[1],"activities":[{"id":"drop","kind":"delivery","load_change":[-1],"places":[{"location":j+1,"windows":[{"start_s":0,"end_s":1000}]}]}]})).collect::<Vec<_>>() })).unwrap()
    }
    #[test]
    fn endpoint_paths_serve_each_job_once_with_canonical_capacity_and_cost() {
        let p = fixture();
        let routes = construct(&p, Instant::now() + std::time::Duration::from_secs(1)).unwrap();
        assert_eq!(routes.len(), 2);
        assert_eq!(routes.iter().map(|r| r.objective_cost).sum::<f64>(), 88.);
        let mut seen: Vec<_> = routes
            .iter()
            .flat_map(|r| r.stops.iter().map(|s| s.job))
            .collect();
        seen.sort_unstable();
        assert_eq!(seen, (0..6).collect::<Vec<_>>());
        assert!(routes.iter().all(|r| r.stops.len() == 3));
    }
    #[test]
    fn multidimensional_merges_do_not_form_cycles_or_overload() {
        let mut p = fixture();
        p.resources.push("volume".into());
        for v in &mut p.vehicles {
            v.capacity.push(6.);
        }
        for j in &mut p.jobs {
            j.initial_load.push(2.);
            j.activities[0].load_change.push(-2.);
        }
        let mut paths = Paths::new(&p);
        assert!(paths.merge(0, 1));
        assert!(!paths.merge(0, 1));
        assert!(paths.merge(1, 2));
        assert!(!paths.merge(1, 3));
        assert!(!paths.merge(2, 3));
        assert_eq!(paths.count, 4);
        let root = paths.root(0);
        assert_eq!(paths.loads[root], vec![3., 6.]);
    }
    #[test]
    fn unsupported_windows_and_expired_construction_never_return_partial_routes() {
        let mut p = fixture();
        assert!(construct(&p, Instant::now()).is_none());
        p.jobs[0].activities[0].places[0].windows[0].end_s = 50.;
        assert!(!supports(&p));
        assert!(construct(&p, Instant::now() + std::time::Duration::from_secs(1)).is_none());
    }
}
