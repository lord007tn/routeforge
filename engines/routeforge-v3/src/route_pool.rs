//! Bounded small-fleet route-column search with exact assignment-conditioned DP.
//!
//! Distance-only, static atomic deliveries/visits; unions of windows stay unions.
//! Each (subset,last) retains non-dominated (distance,earliest departure) labels.
//! A completed DP is exact for its assigned job set, never for the whole VRP.
use crate::{
    model::*,
    schedule::{compatible, schedule},
    travel::Network,
};
use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};

const MAX_JOBS: usize = 60;
const MAX_ROUTE: usize = 11;
const MAX_LABELS: usize = 180_000;
const MAX_COLUMNS: usize = 60_000;

#[derive(Clone, Debug, Default)]
pub struct PoolStats {
    pub supported: bool,
    pub dp_calls: usize,
    pub dp_labels: usize,
    pub cache_hits: usize,
    pub exact_routes: usize,
    pub aborted_routes: usize,
    pub accepted_moves: usize,
    pub perturbations: usize,
    pub pool_nodes: usize,
    pub pool_improvements: usize,
    pub assignment_improvements: usize,
    pub diverse_restarts: usize,
    pub cyclic_improvements: usize,
}

pub fn supports(p: &Problem) -> bool {
    !p.has_advanced_constraints()
        && !p.jobs.is_empty()
        && p.jobs.len() <= MAX_JOBS
        && p.vehicles.len() <= 8
        && p.conditions.is_empty()
        && p.fuel_stations.is_empty()
        && p.seat_dimension().is_none()
        && p.resources.len() <= 4
        && p.objective.per_duration_s == 0.
        && p.objective.per_fuel_l == 0.
        && p.objective.per_distance_m > 0.
        && p.vehicles.iter().all(|v| {
            v.fuel.is_none()
                && v.locked_prefix.is_empty()
                && v.visited_locations.is_empty()
                && !v.no_mixed_passengers
                && (v.fixed_start
                    || v.max_route_duration_s
                        .is_none_or(|limit| limit + EPS >= v.shift.end_s - v.shift.start_s))
        })
        && p.jobs.iter().all(|j| {
            !j.already_onboard
                && j.max_ride_time_s.is_none()
                && j.activities.len() == 1
                && j.activities[0].places.len() == 1
                && matches!(
                    j.activities[0].kind,
                    ActivityKind::Delivery | ActivityKind::Visit
                )
                && j.activities[0]
                    .load_change
                    .iter()
                    .enumerate()
                    .all(|(d, &q)| (q + j.initial(d)).abs() <= EPS)
        })
}

#[derive(Clone)]
struct Label {
    distance: f64,
    departure: f64,
    previous: usize,
    last: usize,
}

fn earliest(place: &Place, arrival: f64) -> Option<f64> {
    place
        .windows
        .iter()
        .filter_map(|w| {
            let start = arrival.max(w.start_s);
            (start <= w.end_s + EPS).then_some(start + place.service_s)
        })
        .min_by(f64::total_cmp)
}

enum DpResult {
    Feasible(Route),
    Infeasible,
    Aborted,
}

fn optimize_route(
    p: &Problem,
    net: &Network<'_>,
    vehicle: usize,
    mask: u64,
    deadline: Instant,
    stats: &mut PoolStats,
) -> DpResult {
    if Instant::now() >= deadline {
        return DpResult::Aborted;
    }
    let v = &p.vehicles[vehicle];
    let jobs: Vec<_> = (0..p.jobs.len())
        .filter(|&j| mask & (1 << j) != 0)
        .collect();
    let n = jobs.len();
    if n > MAX_ROUTE {
        return DpResult::Aborted;
    }
    if n == 0 {
        return match schedule(p, net, vehicle, &[], Some(deadline)) {
            Ok(route) => DpResult::Feasible(route),
            Err(_) => DpResult::Aborted,
        };
    }
    if v.max_stops.is_some_and(|limit| n > limit)
        || jobs.iter().any(|&j| !compatible(p, v, &p.jobs[j]))
        || (0..p.resources.len())
            .any(|d| jobs.iter().map(|&j| p.jobs[j].initial(d)).sum::<f64>() > v.capacity[d] + EPS)
        || v.max_places.is_some_and(|limit| {
            jobs.iter()
                .map(|&j| p.jobs[j].activities[0].places[0].location)
                .collect::<HashSet<_>>()
                .len()
                > limit
        })
    {
        return DpResult::Infeasible;
    }
    let states = 1_usize << n;
    let mut cells = vec![Vec::<usize>::new(); states * n];
    let mut arena: Vec<Label> = Vec::new();
    for (i, &j) in jobs.iter().enumerate() {
        let place = &p.jobs[j].activities[0].places[0];
        if let Some((distance, travel)) = net.base(v.start, place.location)
            && let Some(departure) = earliest(place, v.shift.start_s + travel)
            && departure <= v.shift.end_s + EPS
        {
            cells[(1 << i) * n + i].push(arena.len());
            arena.push(Label {
                distance,
                departure,
                previous: usize::MAX,
                last: i,
            });
        }
    }
    let mut expansions = 0;
    for subset in 1..states {
        if subset % 16 == 0 && Instant::now() >= deadline {
            return DpResult::Aborted;
        }
        for last in 0..n {
            if subset & (1 << last) == 0 {
                continue;
            }
            let ids = cells[subset * n + last].clone();
            for id in ids {
                let previous = arena[id].clone();
                for (next, &j) in jobs.iter().enumerate() {
                    if subset & (1 << next) != 0 {
                        continue;
                    }
                    expansions += 1;
                    if expansions % 2048 == 0 && Instant::now() >= deadline {
                        return DpResult::Aborted;
                    }
                    let place = &p.jobs[j].activities[0].places[0];
                    let from = p.jobs[jobs[last]].activities[0].places[0].location;
                    let Some((arc, travel)) = net.base(from, place.location) else {
                        continue;
                    };
                    let distance = previous.distance + arc;
                    if v.max_distance_m.is_some_and(|limit| distance > limit + EPS) {
                        continue;
                    }
                    let Some(departure) = earliest(place, previous.departure + travel) else {
                        continue;
                    };
                    if departure > v.shift.end_s + EPS {
                        continue;
                    }
                    let cell = &mut cells[(subset | (1 << next)) * n + next];
                    // Conservative exact float comparisons; no tolerance-based
                    // domination that could discard a narrowly feasible label.
                    if cell.iter().any(|&old| {
                        arena[old].distance <= distance && arena[old].departure <= departure
                    }) {
                        continue;
                    }
                    cell.retain(|&old| {
                        !(distance <= arena[old].distance && departure <= arena[old].departure)
                    });
                    if arena.len() >= MAX_LABELS {
                        stats.dp_labels += arena.len();
                        return DpResult::Aborted;
                    }
                    cell.push(arena.len());
                    arena.push(Label {
                        distance,
                        departure,
                        previous: id,
                        last: next,
                    });
                }
            }
        }
    }
    stats.dp_labels += arena.len();
    let mut best = None;
    let mut best_distance = f64::INFINITY;
    for last in 0..n {
        let from = p.jobs[jobs[last]].activities[0].places[0].location;
        let Some((arc, travel)) = net.base(from, v.end) else {
            continue;
        };
        for &id in &cells[(states - 1) * n + last] {
            let label = &arena[id];
            let distance = label.distance + arc;
            let end = label.departure + travel;
            if end <= v.shift.end_s + EPS
                && v.max_distance_m.is_none_or(|limit| distance <= limit + EPS)
                && v.max_route_duration_s
                    .is_none_or(|limit| end - v.shift.start_s <= limit + EPS)
                && distance < best_distance
            {
                best = Some(id);
                best_distance = distance;
            }
        }
    }
    let Some(mut id) = best else {
        return DpResult::Infeasible;
    };
    let mut stops = Vec::with_capacity(n);
    loop {
        let label = &arena[id];
        stops.push(StopRef {
            job: jobs[label.last],
            activity: 0,
        });
        if label.previous == usize::MAX {
            break;
        }
        id = label.previous;
    }
    stops.reverse();
    match schedule(p, net, vehicle, &stops, Some(deadline)) {
        Ok(route) if (route.distance_m - best_distance).abs() <= 1e-4 => {
            stats.exact_routes += 1;
            DpResult::Feasible(route)
        }
        _ => DpResult::Aborted,
    }
}

struct Search<'a> {
    p: &'a Problem,
    net: Network<'a>,
    until: Instant,
    cache: HashMap<(usize, u64), Option<Route>>,
    stats: PoolStats,
}
impl Search<'_> {
    fn cyclic(&mut self, masks: &mut [u64], routes: &mut [Route], rng: &mut u64) -> bool {
        if routes.len() != 3 || Instant::now() >= self.until {
            return false;
        }
        let mut order: Vec<_> = (0..3).map(|v| bits(masks[v]).collect::<Vec<_>>()).collect();
        for jobs in &mut order {
            for i in (1..jobs.len()).rev() {
                let j = random(rng, i + 1);
                jobs.swap(i, j);
            }
        }
        let old = total(routes);
        for &a in &order[0] {
            for &b in &order[1] {
                for &c in &order[2] {
                    for [x, y, z] in [[b, c, a], [c, a, b]] {
                        if Instant::now() >= self.until {
                            return false;
                        }
                        let next = [
                            (masks[0] ^ (1 << a)) | (1 << x),
                            (masks[1] ^ (1 << b)) | (1 << y),
                            (masks[2] ^ (1 << c)) | (1 << z),
                        ];
                        let Some(left) = self.route(0, next[0]) else {
                            continue;
                        };
                        let Some(mid) = self.route(1, next[1]) else {
                            continue;
                        };
                        if left.objective_cost + mid.objective_cost + EPS >= old {
                            continue;
                        }
                        let Some(right) = self.route(2, next[2]) else {
                            continue;
                        };
                        if left.objective_cost + mid.objective_cost + right.objective_cost + EPS
                            < old
                        {
                            masks.copy_from_slice(&next);
                            routes.clone_from_slice(&[left, mid, right]);
                            self.stats.cyclic_improvements += 1;
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
    fn reseat(&mut self, masks: &mut [u64], routes: &mut [Route]) -> bool {
        let n = routes.len();
        if n < 2 || Instant::now() >= self.until {
            return false;
        }
        // Optimize whole job-set ownership jointly over the physical depots.
        // This is an exact matching over these sets, not a global VRP bound.
        let mut columns = vec![vec![None; n]; n];
        for (v, row) in columns.iter_mut().enumerate() {
            for (j, &mask) in masks.iter().enumerate() {
                if Instant::now() >= self.until {
                    return false;
                }
                row[j] = self.route(v, mask);
            }
        }
        let states = 1_usize << n;
        let mut dp = vec![f64::INFINITY; states];
        let mut choice = vec![usize::MAX; states];
        dp[0] = 0.;
        for subset in 0..states - 1 {
            let v = subset.count_ones() as usize;
            for (j, column) in columns[v].iter().enumerate() {
                if subset & (1 << j) != 0 {
                    continue;
                }
                let Some(route) = column else {
                    continue;
                };
                let next = subset | (1 << j);
                let cost = dp[subset] + route.objective_cost;
                if cost < dp[next] {
                    dp[next] = cost;
                    choice[next] = j;
                }
            }
        }
        if dp[states - 1] + EPS >= total(routes) {
            return false;
        }
        let mut remaining = states - 1;
        let mut replacements = routes.to_vec();
        let mut replacement_masks = masks.to_vec();
        for v in (0..n).rev() {
            let j = choice[remaining];
            if j == usize::MAX {
                return false;
            }
            replacements[v] = columns[v][j].as_ref().unwrap().clone();
            replacement_masks[v] = masks[j];
            remaining ^= 1 << j;
        }
        routes.clone_from_slice(&replacements);
        masks.clone_from_slice(&replacement_masks);
        self.stats.assignment_improvements += 1;
        true
    }

    fn restart(&mut self, masks: &mut [u64], routes: &mut [Route], rng: &mut u64) -> bool {
        let mut jobs: Vec<_> = routes
            .iter()
            .flat_map(|r| r.stops.iter().map(|s| s.job))
            .collect();
        for i in (1..jobs.len()).rev() {
            let j = random(rng, i + 1);
            jobs.swap(i, j);
        }
        let mut candidate = Vec::new();
        let mut candidate_masks = Vec::new();
        let mut offset = 0;
        for (v, route) in routes.iter().enumerate() {
            let count = route.stops.len();
            let mask = jobs[offset..offset + count]
                .iter()
                .fold(0_u64, |m, &j| m | (1 << j));
            let Some(route) = self.route(v, mask) else {
                return false;
            };
            candidate.push(route);
            candidate_masks.push(mask);
            offset += count;
        }
        routes.clone_from_slice(&candidate);
        masks.clone_from_slice(&candidate_masks);
        self.stats.diverse_restarts += 1;
        true
    }
    fn route(&mut self, v: usize, mask: u64) -> Option<Route> {
        if let Some(result) = self.cache.get(&(v, mask)) {
            self.stats.cache_hits += 1;
            return result.clone();
        }
        if self.cache.len() >= MAX_COLUMNS || Instant::now() >= self.until {
            return None;
        }
        self.stats.dp_calls += 1;
        let result = match optimize_route(self.p, &self.net, v, mask, self.until, &mut self.stats) {
            DpResult::Feasible(route) => Some(route),
            DpResult::Infeasible => None,
            DpResult::Aborted => {
                self.stats.aborted_routes += 1;
                return None;
            }
        };
        self.cache.insert((v, mask), result.clone());
        result
    }

    fn pair(
        &mut self,
        masks: &mut [u64],
        routes: &mut [Route],
        replacement: [(usize, u64); 2],
        improve: bool,
    ) -> bool {
        let [(a, left), (b, right)] = replacement;
        let Some(l) = self.route(a, left) else {
            return false;
        };
        let Some(r) = self.route(b, right) else {
            return false;
        };
        if improve
            && l.objective_cost + r.objective_cost + EPS
                >= routes[a].objective_cost + routes[b].objective_cost
        {
            return false;
        }
        masks[a] = left;
        masks[b] = right;
        routes[a] = l;
        routes[b] = r;
        true
    }

    fn recombine(&mut self, selected: u64, best: &mut Vec<Route>) {
        if self.p.vehicles.len() != 3 || Instant::now() >= self.until {
            return;
        }
        // Borrow rejected columns: copying every scheduled visit at every
        // local optimum wastes time and memory outside the enumeration slice.
        let until = self.until.min(Instant::now() + Duration::from_millis(20));
        let mut columns: Vec<Vec<(u64, &Route)>> = vec![vec![]; 3];
        for (&(v, mask), route) in &self.cache {
            if let Some(route) = route {
                columns[v].push((mask, route));
            }
        }
        // Exact enumeration over the retained columns only, with a hard slice.
        for a in &mut columns {
            a.sort_unstable_by(|x, y| {
                x.1.objective_cost
                    .total_cmp(&y.1.objective_cost)
                    .then_with(|| x.0.cmp(&y.0))
            });
        }
        let mut cost = total(best);
        for (amask, a) in &columns[0] {
            if a.objective_cost >= cost {
                break;
            }
            for (bmask, b) in &columns[1] {
                self.stats.pool_nodes += 1;
                if self.stats.pool_nodes % 256 == 0 && Instant::now() >= until {
                    return;
                }
                if a.objective_cost + b.objective_cost >= cost {
                    break;
                }
                if amask & bmask != 0 {
                    continue;
                }
                let remaining = selected & !(amask | bmask);
                if let Some(Some(c)) = self.cache.get(&(2, remaining))
                    && a.objective_cost + b.objective_cost + c.objective_cost + EPS < cost
                {
                    cost = a.objective_cost + b.objective_cost + c.objective_cost;
                    *best = vec![(*a).clone(), (*b).clone(), c.clone()];
                    self.stats.pool_improvements += 1;
                }
            }
        }
    }
}
fn total(routes: &[Route]) -> f64 {
    routes.iter().map(|r| r.objective_cost).sum()
}
fn bits(mask: u64) -> impl Iterator<Item = usize> {
    (0..MAX_JOBS).filter(move |&j| mask & (1 << j) != 0)
}
fn random(seed: &mut u64, n: usize) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed as usize % n
}

/// Requires a verified, full-fleet aligned incumbent. Conserves its exact job set.
/// Final routes are replayed before replacing it; caller verifies the Solution.
pub fn improve(p: &Problem, routes: &mut [Route], deadline: Instant) -> PoolStats {
    if !supports(p)
        || routes.len() != p.vehicles.len()
        || p.validate().is_err()
        || Instant::now() >= deadline
    {
        return PoolStats::default();
    }
    let mut masks = vec![0_u64; routes.len()];
    let mut selected = 0_u64;
    for (v, route) in routes.iter().enumerate() {
        if route.vehicle_id != p.vehicles[v].id || route.stops.len() > MAX_ROUTE {
            return PoolStats::default();
        }
        for stop in &route.stops {
            if stop.job >= p.jobs.len() || stop.activity != 0 || selected & (1 << stop.job) != 0 {
                return PoolStats::default();
            }
            masks[v] |= 1 << stop.job;
            selected |= 1 << stop.job;
        }
    }
    let net = Network::new(p);
    let mut baseline = Vec::new();
    for (v, route) in routes.iter().enumerate() {
        let Ok(route) = schedule(p, &net, v, &route.stops, Some(deadline)) else {
            return PoolStats::default();
        };
        baseline.push(route);
    }
    let mut search = Search {
        p,
        net,
        until: deadline,
        cache: HashMap::new(),
        stats: PoolStats {
            supported: true,
            ..PoolStats::default()
        },
    };
    let mut current = baseline.clone();
    let mut best = baseline.clone();
    for v in 0..routes.len() {
        if let Some(route) = search.route(v, masks[v]) {
            current[v] = route;
        }
    }
    search.reseat(&mut masks, &mut current);
    if total(&current) + EPS < total(&best) {
        best = current.clone();
    }
    let mut rng = p.config.seed.max(1);
    let mut iteration = 0;
    while Instant::now() < deadline && search.cache.len() < MAX_COLUMNS {
        let mut moved = false;
        let mut order: Vec<_> = (0..routes.len()).collect();
        for i in (1..order.len()).rev() {
            let j = random(&mut rng, i + 1);
            order.swap(i, j);
        }
        'pairs: for &a in &order {
            let mut from: Vec<_> = bits(masks[a]).collect();
            for i in (1..from.len()).rev() {
                let j = random(&mut rng, i + 1);
                from.swap(i, j);
            }
            for &b in &order {
                if a == b {
                    continue;
                }
                for &j in &from {
                    if Instant::now() >= deadline {
                        break 'pairs;
                    }
                    let l = masks[a] ^ (1 << j);
                    let enlarged = masks[b] | (1 << j);
                    if masks[b].count_ones() < MAX_ROUTE as u32
                        && search.pair(&mut masks, &mut current, [(a, l), (b, enlarged)], true)
                    {
                        moved = true;
                        break 'pairs;
                    }
                    let to: Vec<_> = bits(masks[b]).collect();
                    for k in to {
                        let r = masks[b] ^ (1 << k);
                        if search.pair(
                            &mut masks,
                            &mut current,
                            [(a, l | (1 << k)), (b, r | (1 << j))],
                            true,
                        ) {
                            moved = true;
                            break 'pairs;
                        }
                    }
                }
            }
        }
        if moved {
            search.stats.accepted_moves += 1;
            if total(&current) + EPS < total(&best) {
                best = current.clone();
            }
        } else {
            if search.reseat(&mut masks, &mut current) {
                if total(&current) + EPS < total(&best) {
                    best = current.clone();
                }
                continue;
            }
            if search.cyclic(&mut masks, &mut current, &mut rng) {
                if total(&current) + EPS < total(&best) {
                    best = current.clone();
                }
                continue;
            }
            search.recombine(selected, &mut best);
            // Explore a new assignment through feasible non-improving pair
            // exchanges, retaining a separate best actual incumbent.
            let mut changed = false;
            let mut changed_jobs = 0_u64;
            let kick_size = 2 + (iteration / 6) % 3;
            let mut swaps = 0;
            for _ in 0..96 {
                if routes.len() < 2 || Instant::now() >= deadline {
                    break;
                }
                let a = random(&mut rng, routes.len());
                let b = random(&mut rng, routes.len());
                if a == b || masks[a] == 0 || masks[b] == 0 {
                    continue;
                }
                let aa: Vec<_> = bits(masks[a]).collect();
                let bb: Vec<_> = bits(masks[b]).collect();
                let j = aa[random(&mut rng, aa.len())];
                let k = bb[random(&mut rng, bb.len())];
                if changed_jobs & ((1 << j) | (1 << k)) != 0 {
                    continue;
                }
                let l = (masks[a] ^ (1 << j)) | (1 << k);
                let r = (masks[b] ^ (1 << k)) | (1 << j);
                if search.pair(&mut masks, &mut current, [(a, l), (b, r)], false) {
                    changed = true;
                    changed_jobs |= (1 << j) | (1 << k);
                    swaps += 1;
                    search.stats.perturbations += 1;
                    if swaps >= kick_size {
                        break;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        iteration += 1;
        if iteration % 12 == 0 {
            search.recombine(selected, &mut best);
            current = best.clone();
            for (v, route) in current.iter().enumerate() {
                masks[v] = route.stops.iter().fold(0, |m, s| m | (1 << s.job));
            }
            if iteration % 24 != 0 {
                search.restart(&mut masks, &mut current, &mut rng);
            }
        }
    }
    search.recombine(selected, &mut best);
    if total(&best) + EPS < total(&baseline) {
        // Already canonical scheduler-produced columns. Conserve the exact
        // assignment multiset once more before publication, including empties.
        let union = best
            .iter()
            .flat_map(|r| r.stops.iter())
            .fold(0_u64, |m, s| m | (1 << s.job));
        let count = best.iter().map(|r| r.stops.len()).sum::<usize>();
        if union == selected && count == selected.count_ones() as usize {
            routes.clone_from_slice(&best);
        }
    }
    search.stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture(seed: usize, n: usize) -> Problem {
        let distance: Vec<Vec<_>> = (0..=n)
            .map(|a| {
                (0..=n)
                    .map(|b| {
                        if a == b {
                            0
                        } else {
                            (a * 13 + b * 29 + seed * 17) % 19 + 1
                        }
                    })
                    .collect()
            })
            .collect();
        let duration: Vec<Vec<_>> = (0..=n)
            .map(|a| {
                (0..=n)
                    .map(|b| {
                        if a == b {
                            0
                        } else {
                            (a * 5 + b * 11 + seed * 3) % 7 + 1
                        }
                    })
                    .collect()
            })
            .collect();
        serde_json::from_value(json!({
            "locations":(0..=n).map(|i|i.to_string()).collect::<Vec<_>>(),"resources":["units"],
            "travel":{"kind":"matrix","distances_m":distance,"durations_s":duration},
            "vehicles":[{"id":"v","start":0,"end":0,"fixed_start":true,"capacity":[n],"shift":{"start_s":0.,"end_s":70.}}],
            "jobs":(0..n).map(|j|json!({"id":format!("j{j}"),"initial_load":[1.],"activities":[{"id":"drop","kind":"delivery","load_change":[-1.],
                "places":[{"location":j+1,"service_s":1.,"windows":[{"start_s":(j*3) as f64,"end_s":(j*3+8) as f64},{"start_s":25.,"end_s":32.},{"start_s":42.,"end_s":60.}]}]}]})).collect::<Vec<_>>()
        })).unwrap()
    }
    fn permutations(jobs: &mut [usize], i: usize, p: &Problem, net: &Network<'_>, best: &mut f64) {
        if i == jobs.len() {
            let stops: Vec<_> = jobs
                .iter()
                .map(|&job| StopRef { job, activity: 0 })
                .collect();
            if let Ok(route) = schedule(p, net, 0, &stops, None) {
                *best = best.min(route.objective_cost);
            }
        } else {
            for j in i..jobs.len() {
                jobs.swap(i, j);
                permutations(jobs, i + 1, p, net, best);
                jobs.swap(i, j);
            }
        }
    }

    #[test]
    fn multiwindow_pareto_dp_matches_independent_permutation_scheduler_oracle() {
        for seed in 0..12 {
            let p = fixture(seed, 5);
            p.validate().unwrap();
            assert!(supports(&p));
            let net = Network::new(&p);
            let mut expected = f64::INFINITY;
            permutations(&mut [0, 1, 2, 3, 4], 0, &p, &net, &mut expected);
            let mut stats = PoolStats::default();
            match optimize_route(
                &p,
                &net,
                0,
                31,
                Instant::now() + Duration::from_secs(2),
                &mut stats,
            ) {
                DpResult::Feasible(route) => {
                    assert_eq!(route.objective_cost, expected, "seed{seed}")
                }
                DpResult::Infeasible => assert!(expected.is_infinite()),
                DpResult::Aborted => panic!("small oracle was truncated"),
            }
        }
    }

    #[test]
    fn disjoint_window_holes_are_not_filled_and_nonmetric_prefix_returns_are_not_pruned() {
        let mut p = fixture(0, 2);
        p.vehicles[0].shift.end_s = 20.;
        p.jobs[0].activities[0].places[0].service_s = 0.;
        p.jobs[1].activities[0].places[0].service_s = 0.;
        p.jobs[0].activities[0].places[0].windows = vec![
            Window {
                start_s: 0.,
                end_s: 1.,
            },
            Window {
                start_s: 10.,
                end_s: 11.,
            },
        ];
        p.jobs[1].activities[0].places[0].windows = vec![Window {
            start_s: 6.,
            end_s: 7.,
        }];
        let mut m = vec![
            vec![Some(0.), Some(5.), Some(6.)],
            vec![Some(1.), Some(0.), Some(1.)],
            vec![Some(1.), Some(100.), Some(0.)],
        ];
        p.travel = TravelData::Matrix {
            distances_m: m.clone(),
            durations_s: m.clone(),
        };
        assert!(matches!(
            optimize_route(
                &p,
                &Network::new(&p),
                0,
                3,
                Instant::now() + Duration::from_secs(1),
                &mut PoolStats::default()
            ),
            DpResult::Infeasible
        ));
        p.vehicles[0].shift.end_s = 5.;
        for job in &mut p.jobs {
            job.activities[0].places[0].windows = vec![Window {
                start_s: 0.,
                end_s: 5.,
            }];
        }
        m[0][1] = Some(1.);
        m[1][0] = Some(100.);
        m[0][2] = Some(9.);
        p.travel = TravelData::Matrix {
            distances_m: m.clone(),
            durations_s: m,
        };
        let DpResult::Feasible(route) = optimize_route(
            &p,
            &Network::new(&p),
            0,
            3,
            Instant::now() + Duration::from_secs(1),
            &mut PoolStats::default(),
        ) else {
            panic!("nonmetric feasible detour lost")
        };
        assert_eq!(route.distance_m, 3.);
        assert_eq!(
            route.stops.iter().map(|s| s.job).collect::<Vec<_>>(),
            vec![0, 1]
        );
    }

    #[test]
    fn three_vehicle_matching_crosses_a_pairwise_assignment_barrier() {
        let mut p = fixture(0, 3);
        let mut vehicles = vec![p.vehicles[0].clone(); 3];
        let mut distance = vec![vec![Some(0.); 6]; 6];
        for (v, vehicle) in vehicles.iter_mut().enumerate() {
            vehicle.id = format!("v{v}");
            vehicle.start = v;
            vehicle.end = v;
            vehicle.capacity = vec![1.];
            for j in 0..3 {
                distance[v][3 + j] = Some(if j == v {
                    10.
                } else if j == (v + 1) % 3 {
                    1.
                } else {
                    100.
                });
            }
        }
        p.vehicles = vehicles;
        p.locations = (0..6).map(|i| i.to_string()).collect();
        let duration = (0..6)
            .map(|a| (0..6).map(|b| Some(if a == b { 0. } else { 1. })).collect())
            .collect();
        p.travel = TravelData::Matrix {
            distances_m: distance,
            durations_s: duration,
        };
        for (j, job) in p.jobs.iter_mut().enumerate() {
            job.activities[0].places[0].location = 3 + j;
            job.activities[0].places[0].service_s = 0.;
            job.activities[0].places[0].windows = vec![Window {
                start_s: 0.,
                end_s: 70.,
            }];
        }
        p.validate().unwrap();
        let net = Network::new(&p);
        let mut routes: Vec<_> = (0..3)
            .map(|v| {
                schedule(
                    &p,
                    &net,
                    v,
                    &[StopRef {
                        job: v,
                        activity: 0,
                    }],
                    None,
                )
                .unwrap()
            })
            .collect();
        assert_eq!(total(&routes), 30.);
        for a in 0..3 {
            for b in a + 1..3 {
                let ra = schedule(
                    &p,
                    &net,
                    a,
                    &[StopRef {
                        job: b,
                        activity: 0,
                    }],
                    None,
                )
                .unwrap();
                let rb = schedule(
                    &p,
                    &net,
                    b,
                    &[StopRef {
                        job: a,
                        activity: 0,
                    }],
                    None,
                )
                .unwrap();
                assert!(ra.objective_cost + rb.objective_cost > 20.);
            }
        }
        let mut search = Search {
            p: &p,
            net,
            until: Instant::now() + Duration::from_secs(1),
            cache: HashMap::new(),
            stats: PoolStats::default(),
        };
        let mut masks = [1, 2, 4];
        assert!(search.reseat(&mut masks, &mut routes));
        assert_eq!(total(&routes), 3.);
        assert_eq!(masks, [2, 4, 1]);
        assert_eq!(search.stats.assignment_improvements, 1);
        for (v, route) in routes.iter().enumerate() {
            assert_eq!(
                schedule(&p, &search.net, v, &route.stops, None)
                    .unwrap()
                    .objective_cost,
                route.objective_cost
            );
        }
    }

    #[test]
    fn truncated_dp_and_unsupported_duration_clock_leave_the_incumbent_alone() {
        let mut p = fixture(4, 5);
        let net = Network::new(&p);
        assert!(matches!(
            optimize_route(&p, &net, 0, 31, Instant::now(), &mut PoolStats::default()),
            DpResult::Aborted
        ));
        p.vehicles[0].fixed_start = false;
        p.vehicles[0].max_route_duration_s = Some(15.);
        assert!(!supports(&p));
        p.vehicles[0].max_route_duration_s = None;
        p.jobs[0].already_onboard = true;
        assert!(!supports(&p));
    }
}
