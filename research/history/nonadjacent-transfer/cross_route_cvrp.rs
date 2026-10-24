//! Original cross-route assignment research on top of our MIT localized CVRP.
//! Experiments are recorded in research/competitive-round5-large.md.
use crate::{model::*, schedule::schedule, spatial::KdTree, travel::Network};
use std::collections::HashMap;
use std::time::Instant;
const NONE: usize = usize::MAX;
const D: usize = 4;

#[derive(Default, Debug)]
pub struct Stats {
    pub supported: bool,
    pub iterations: usize,
    pub accepted: usize,
    pub improvements: usize,
    pub moves: usize,
    pub candidates: usize,
    pub repair_failures: usize,
    pub repartitions: usize,
    pub cycles: usize,
    pub chains: usize,
    pub crosses: usize,
    pub infeasible_candidates: usize,
    pub restarts: usize,
    pub capacity_repairs: usize,
    pub swap_stars: usize,
    pub pair_scans: usize,
    pub pair_skips: usize,
    pub nonadjacent_calls: usize,
    pub nonadjacent_attempts: usize,
    pub nonadjacent_feasible_pairs: usize,
    pub nonadjacent_commits: usize,
    pub nonadjacent_moved_jobs: usize,
    pub nonadjacent_cancelled: usize,
    pub finish_start_cost: f64,
    pub finish_end_cost: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub neighbors: usize,
    pub temperature_factor: f64,
    pub strings: bool,
    pub repartition: bool,
    pub stronger_strings: bool,
    pub cycles: bool,
    pub chain_depth: usize,
    pub chain_interval: usize,
    pub cross_length: usize,
    pub open_chains: bool,
    pub local_passes: usize,
    pub regret_order: bool,
    pub intensification: bool,
    pub penalized: bool,
    pub feasibility_target: f64,
    pub restart_interval: usize,
    pub capacity_repair: bool,
    pub lock_initial_fleet: bool,
    pub pair_interval: usize,
    pub pair_start_fraction: f64,
    pub finish_fraction: f64,
    pub finish_cross_length: usize,
    pub finish_chain_depth: usize,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            neighbors: 12,
            temperature_factor: 0.8,
            strings: false,
            repartition: false,
            stronger_strings: false,
            cycles: false,
            chain_depth: 4,
            chain_interval: 32,
            cross_length: 0,
            open_chains: true,
            local_passes: 2,
            regret_order: false,
            intensification: false,
            penalized: false,
            feasibility_target: 0.35,
            restart_interval: 0,
            capacity_repair: false,
            lock_initial_fleet: false,
            pair_interval: 0,
            pair_start_fraction: 0.,
            finish_fraction: 1.,
            finish_cross_length: 0,
            finish_chain_depth: 0,
        }
    }
}

/// Restrict the fast algebra to a symmetric homogeneous unconstrained CVRP.
/// The global all-customers duration bound proves temporal feasibility for
/// every internal permutation rather than silently ignoring time constraints.
pub fn supports(p: &Problem) -> bool {
    if !routeforge_support(p) {
        return false;
    }
    let TravelData::SyntheticEuclidean {
        coordinates_m,
        speed_mps,
        distance_rounding_m,
    } = &p.travel
    else {
        return false;
    };
    let minx = coordinates_m
        .iter()
        .map(|x| x[0])
        .fold(f64::INFINITY, f64::min);
    let maxx = coordinates_m
        .iter()
        .map(|x| x[0])
        .fold(f64::NEG_INFINITY, f64::max);
    let miny = coordinates_m
        .iter()
        .map(|x| x[1])
        .fold(f64::INFINITY, f64::min);
    let maxy = coordinates_m
        .iter()
        .map(|x| x[1])
        .fold(f64::NEG_INFINITY, f64::max);
    let bound = (maxx - minx).hypot(maxy - miny) + distance_rounding_m.unwrap_or(0.);
    let services: f64 = p
        .jobs
        .iter()
        .map(|j| j.activities[0].places[0].service_s)
        .sum();
    let span = p.vehicles[0].shift.end_s - p.vehicles[0].shift.start_s;
    let distance_bound = (p.jobs.len() + 1) as f64 * bound;
    bound.is_finite()
        && (distance_bound * p.objective.per_distance_m
            + p.vehicles.len() as f64 * p.objective.per_vehicle)
            .is_finite()
        && distance_bound / speed_mps + services <= span + EPS
}

fn routeforge_support(p: &Problem) -> bool {
    crate::savings::supports(p)
        && p.resources.len() <= D
        && p.jobs.iter().all(|j| j.passenger_group.is_none())
        && p.vehicles
            .iter()
            .all(|v| v.capacity.iter().all(|x| *x > 0.))
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn shuffle(&mut self, a: &mut [usize]) {
        for i in (1..a.len()).rev() {
            let j = self.pick(i + 1);
            a.swap(i, j);
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct PairInsertion {
    delta: f64,
    first_gap: usize,
    second_gap: usize,
    first_before_second: bool,
}

struct NonadjacentPlan {
    first: usize,
    second: usize,
    versions: (u64, u64),
    outgoing: [usize; 2],
    incoming: usize,
    orders: [Vec<usize>; 2],
    delta: f64,
}

struct Search<'a, const P: bool = false> {
    p: &'a Problem,
    net: Network<'a>,
    loc: Vec<usize>,
    demand: Vec<[f64; D]>,
    cap: [f64; D],
    neighbors: Vec<Vec<usize>>,
    routes: Vec<Vec<usize>>,
    loads: Vec<[f64; D]>,
    costs: Vec<f64>,
    owner: Vec<usize>,
    pos: Vec<usize>,
    snapshot: Vec<(usize, Vec<usize>)>,
    saved: Vec<bool>,
    active: Vec<usize>,
    active_mark: Vec<bool>,
    cost: f64,
    rng: Rng,
    stats: Stats,
    settings: Settings,
    points: Vec<[f64; 2]>,
    integer_geometry: bool,
    deadline: Instant,
    penalty: f64,
    overload: f64,
    inverse_cap: [f64; D],
    enabled_routes: Vec<bool>,
    route_versions: Vec<u64>,
    saved_versions: Vec<u64>,
    version_counter: u64,
    pair_versions: HashMap<(usize, usize), (u64, u64)>,
}

impl<'a, const P: bool> Search<'a, P> {
    fn activate(&mut self, j: usize) {
        if j != NONE && !self.active_mark[j] && self.active.len() < 256 {
            self.active_mark[j] = true;
            self.active.push(j);
        }
    }
    fn clear_active(&mut self) {
        for j in self.active.drain(..) {
            self.active_mark[j] = false;
        }
    }
    #[inline]
    fn edge(&self, a: usize, b: usize) -> f64 {
        if self.integer_geometry {
            let a = self.points[if a == NONE { self.loc.len() } else { a }];
            let b = self.points[if b == NONE { self.loc.len() } else { b }];
            let dx = a[0] - b[0];
            let dy = a[1] - b[1];
            // A guarded squared diameter <=2^40 gives an exact integer sum.
            // Its distance from a half-integer square is at least1/4,
            // far wider than sqrt/hypot floating-point error in this range.
            return f64::from(((dx * dx + dy * dy).sqrt() + 0.5) as u32)
                * self.p.objective.per_distance_m;
        }
        let la = if a == NONE {
            self.p.vehicles[0].start
        } else {
            self.loc[a]
        };
        let lb = if b == NONE {
            self.p.vehicles[0].start
        } else {
            self.loc[b]
        };
        self.net.distance(la, lb) * self.p.objective.per_distance_m
    }
    fn route_cost(&self, r: &[usize]) -> f64 {
        if r.is_empty() {
            return 0.;
        }
        let mut c = self.p.objective.per_vehicle;
        let mut prev = NONE;
        for &j in r {
            c += self.edge(prev, j);
            prev = j;
        }
        c + self.edge(prev, NONE)
    }
    fn remember(&mut self, r: usize) {
        if !self.saved[r] {
            self.saved[r] = true;
            self.saved_versions[r] = self.route_versions[r];
            self.snapshot.push((r, self.routes[r].clone()));
        }
    }
    fn refresh(&mut self, r: usize) {
        self.version_counter += 1;
        self.route_versions[r] = self.version_counter;
        self.cost -= self.costs[r];
        if P && self.penalty > 0. {
            self.overload -= self.load_excess(&self.loads[r]);
        }
        self.loads[r] = [0.; D];
        for (i, &j) in self.routes[r].iter().enumerate() {
            self.owner[j] = r;
            self.pos[j] = i;
            for d in 0..D {
                self.loads[r][d] += self.demand[j][d];
            }
        }
        self.costs[r] = self.route_cost(&self.routes[r]);
        self.cost += self.costs[r];
        if P && self.penalty > 0. {
            self.overload += self.load_excess(&self.loads[r]);
        }
        if self.overload.abs() < 1e-10 {
            self.overload = 0.;
        }
    }
    fn load_excess(&self, load: &[f64; D]) -> f64 {
        (0..self.p.resources.len())
            .map(|d| ((load[d] - self.cap[d]) * self.inverse_cap[d]).max(0.))
            .sum()
    }
    fn feasible(&self) -> bool {
        self.loads
            .iter()
            .all(|load| (0..D).all(|d| load[d] <= self.cap[d] + EPS))
    }
    fn insertion_penalty(&self, r: usize, j: usize) -> f64 {
        if !P || self.penalty == 0. {
            return 0.;
        }
        let mut load = self.loads[r];
        for (d, x) in load.iter_mut().enumerate() {
            *x += self.demand[j][d];
        }
        self.penalty * (self.load_excess(&load) - self.load_excess(&self.loads[r]))
    }
    fn rollback(&mut self) {
        let snapshots = std::mem::take(&mut self.snapshot);
        for (r, route) in snapshots {
            self.routes[r] = route;
            self.refresh(r);
            self.route_versions[r] = self.saved_versions[r];
            self.saved[r] = false;
        }
        self.clear_active();
    }
    fn commit(&mut self) {
        for (r, _) in self.snapshot.drain(..) {
            self.saved[r] = false;
        }
        self.clear_active();
    }
    fn fits(&self, r: usize, j: usize) -> bool {
        (0..D).all(|d| self.loads[r][d] + self.demand[j][d] <= self.cap[d] + EPS)
    }
    fn remove(&mut self, j: usize) {
        let r = self.owner[j];
        let i = self.pos[j];
        let before = if i == 0 { NONE } else { self.routes[r][i - 1] };
        let after = self.routes[r].get(i + 1).copied().unwrap_or(NONE);
        self.activate(j);
        self.activate(before);
        self.activate(after);
        self.remember(r);
        self.routes[r].remove(self.pos[j]);
        self.owner[j] = NONE;
        self.refresh(r);
    }
    fn insert(&mut self, j: usize, r: usize, at: usize) {
        let before = if at == 0 {
            NONE
        } else {
            self.routes[r][at - 1]
        };
        let after = self.routes[r].get(at).copied().unwrap_or(NONE);
        self.activate(j);
        self.activate(before);
        self.activate(after);
        self.remember(r);
        self.routes[r].insert(at, j);
        self.refresh(r);
    }
    fn insertion(&mut self, j: usize) -> Option<(f64, usize, usize)> {
        let mut choices = [NONE; 64];
        let mut count = 0;
        for &k in self.neighbors[j].iter().take(48) {
            let r = self.owner[k];
            if r != NONE && !choices[..count].contains(&r) {
                choices[count] = r;
                count += 1;
            }
        }
        // Nearby routes first, then every remaining route only if no local
        // capacity-compatible insertion exists. Empty routes retain fleet cap.
        let mut best: Option<(f64, usize, usize)> = None;
        for phase in 0..2 {
            for choice in 0..if phase == 0 { count } else { self.routes.len() } {
                let r = if phase == 0 {
                    *choices.get(choice).expect("local choice exists")
                } else {
                    choice
                };
                if !self.enabled_routes[r] {
                    continue;
                }
                if (!P || self.penalty == 0.) && !self.fits(r, j) {
                    continue;
                }
                let insertion_penalty = self.insertion_penalty(r, j);
                if self.routes[r].is_empty() {
                    let c =
                        2. * self.edge(NONE, j) + self.p.objective.per_vehicle + insertion_penalty;
                    if best.is_none_or(|x| c < x.0) {
                        best = Some((c, r, 0));
                    }
                    continue;
                }
                let mut before = NONE;
                for at in 0..=self.routes[r].len() {
                    let after = self.routes[r].get(at).copied().unwrap_or(NONE);
                    if self.settings.strings
                        && best.is_some()
                        && self.rng.pick(if self.settings.stronger_strings {
                            20
                        } else {
                            50
                        }) == 0
                    {
                        before = after;
                        continue;
                    }
                    let c = self.edge(before, j) + self.edge(j, after) - self.edge(before, after)
                        + insertion_penalty;
                    self.stats.candidates += 1;
                    if best.is_none_or(|x| c < x.0) {
                        best = Some((c, r, at));
                    }
                    before = after;
                }
            }
            if best.is_some() {
                break;
            }
        }
        best
    }
    /// Regret measures competition between distinct routes, rather than two
    /// insertion gaps in the same route. A unique feasible nearby route has
    /// infinite regret and therefore receives priority during reconstruction.
    fn route_regret(&self, j: usize) -> f64 {
        let mut choices = [NONE; 64];
        let mut count = 0;
        for &near in self.neighbors[j].iter().take(48) {
            let r = self.owner[near];
            if r != NONE && !choices[..count].contains(&r) {
                choices[count] = r;
                count += 1;
            }
        }
        let mut best = [f64::INFINITY; 2];
        for &r in &choices[..count] {
            if !self.fits(r, j) {
                continue;
            }
            let mut delta = self.three_gaps(r, j)[0].0;
            if self.routes[r].is_empty() {
                delta += self.p.objective.per_vehicle;
            }
            if delta < best[1] {
                best[1] = delta;
                if best[1] < best[0] {
                    best.swap(0, 1);
                }
            }
        }
        if best[0].is_finite() {
            best[1] - best[0]
        } else {
            f64::INFINITY
        }
    }
    fn ruin(&mut self, seed: usize, amount: usize, whole_route: bool) -> Vec<usize> {
        let mut removed = Vec::new();
        if whole_route {
            let r = self.owner[seed];
            removed.extend(self.routes[r].iter().copied());
            self.remember(r);
            self.routes[r].clear();
            for &j in &removed {
                self.owner[j] = NONE;
                self.activate(j);
            }
            self.refresh(r);
        }
        let mut j = seed;
        while removed.len() < amount {
            if self.owner[j] != NONE {
                self.remove(j);
                removed.push(j);
            }
            let mut next = NONE;
            // Alternate contiguous route fragments and spatial jumps; the
            // different walk gives exchanges across saturated route borders.
            if self.rng.pick(3) == 0 {
                for &k in &self.neighbors[j] {
                    if self.owner[k] != NONE {
                        let r = self.owner[k];
                        let pos = self.pos[k];
                        next = self.routes[r][(pos + 1).min(self.routes[r].len() - 1)];
                        break;
                    }
                }
            } else {
                let offset = self.rng.pick(8);
                for &k in self.neighbors[j]
                    .iter()
                    .skip(offset)
                    .chain(self.neighbors[j].iter())
                {
                    if self.owner[k] != NONE {
                        next = k;
                        break;
                    }
                }
            }
            if next == NONE {
                break;
            }
            j = next;
        }
        removed
    }
    fn strings(&mut self, seed: usize) -> Vec<usize> {
        let mut anchors = vec![seed];
        let mut routes = vec![self.owner[seed]];
        for &j in &self.neighbors[seed] {
            let r = self.owner[j];
            if !routes.contains(&r) {
                routes.push(r);
                anchors.push(j);
                if anchors.len() == 6 {
                    break;
                }
            }
        }
        let number = (if self.settings.stronger_strings {
            3 + self.rng.pick(3)
        } else {
            1 + self.rng.pick(4)
        })
        .min(anchors.len());
        let mut removed = Vec::new();
        for &anchor in anchors.iter().take(number) {
            let r = self.owner[anchor];
            let len = (if self.settings.stronger_strings {
                8 + self.rng.pick(17)
            } else {
                4 + self.rng.pick(9)
            })
            .min(self.routes[r].len());
            let offset = self.rng.pick(len);
            let start = self.pos[anchor]
                .saturating_sub(offset)
                .min(self.routes[r].len() - len);
            removed.extend_from_slice(&self.routes[r][start..start + len]);
        }
        for &j in &removed {
            self.remove(j);
        }
        removed
    }
    /// Exact capacity-constrained shortest path over one fixed giant order.
    /// State(k,j) is the minimum cost of serving its firstj vertices withk
    /// nonempty routes. It does not claim optimality over customer orders.
    fn split_order(&self, tour: &[usize], vehicles: usize) -> Option<Vec<Vec<usize>>> {
        let n = tour.len();
        if n == 0 {
            return Some(vec![]);
        }
        let mut internal = vec![0.; n];
        for i in 1..n {
            internal[i] = internal[i - 1] + self.edge(tour[i - 1], tour[i]);
        }
        let mut cost = vec![vec![f64::INFINITY; n + 1]; vehicles + 1];
        let mut prev = vec![vec![NONE; n + 1]; vehicles + 1];
        cost[0][0] = 0.;
        for k in 1..=vehicles {
            for end in 1..=n {
                let mut load = [0.; D];
                for start in (0..end).rev() {
                    for (d, x) in load.iter_mut().enumerate() {
                        *x += self.demand[tour[start]][d];
                    }
                    if (0..D).any(|d| load[d] > self.cap[d] + EPS) {
                        break;
                    }
                    let candidate =
                        cost[k - 1][start] + self.edge(NONE, tour[start]) + internal[end - 1]
                            - internal[start]
                            + self.edge(tour[end - 1], NONE)
                            + self.p.objective.per_vehicle;
                    if candidate < cost[k][end] {
                        cost[k][end] = candidate;
                        prev[k][end] = start;
                    }
                }
            }
        }
        let mut k = (1..=vehicles).min_by(|&a, &b| cost[a][n].total_cmp(&cost[b][n]))?;
        if !cost[k][n].is_finite() {
            return None;
        }
        let mut end = n;
        let mut result = Vec::new();
        while end > 0 {
            let start = prev[k][end];
            if start == NONE {
                return None;
            }
            result.push(tour[start..end].to_vec());
            end = start;
            k -= 1;
        }
        result.reverse();
        Some(result)
    }
    fn repartition(&mut self, seed: usize, deadline: Instant) -> bool {
        let point = self.points[seed];
        let mut rank: Vec<_> = self
            .routes
            .iter()
            .enumerate()
            .filter(|(_, r)| !r.is_empty())
            .map(|(v, r)| {
                let d = r
                    .iter()
                    .map(|&j| {
                        let q = self.points[j];
                        (q[0] - point[0]).powi(2) + (q[1] - point[1]).powi(2)
                    })
                    .fold(f64::INFINITY, f64::min);
                (d, v)
            })
            .collect();
        rank.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let selected: Vec<_> = rank.into_iter().take(4).map(|x| x.1).collect();
        if selected.len() < 2 {
            return false;
        }
        let mut jobs: Vec<_> = selected
            .iter()
            .flat_map(|&r| self.routes[r].iter().copied())
            .collect();
        if jobs.len() > 800 || Instant::now() >= deadline {
            return false;
        }
        if self.rng.pick(2) == 0 {
            let depot = self.points[self.loc.len()];
            jobs.sort_unstable_by(|&a, &b| {
                let a = self.points[a];
                let b = self.points[b];
                (a[1] - depot[1])
                    .atan2(a[0] - depot[0])
                    .total_cmp(&(b[1] - depot[1]).atan2(b[0] - depot[0]))
            });
        } else {
            let points: Vec<_> = jobs.iter().map(|&j| self.points[j]).collect();
            let Some(mut active) = crate::spatial::ActiveIndex::new(&points) else {
                return false;
            };
            let first = self.rng.pick(jobs.len());
            let mut point = points[first];
            active.remove(first);
            let mut order = vec![jobs[first]];
            while let Some(j) = active.take_nearest(point) {
                order.push(jobs[j]);
                point = points[j];
            }
            jobs = order;
        }
        let Some(mut pieces) = self.split_order(&jobs, selected.len()) else {
            return false;
        };
        while pieces.len() < selected.len() {
            pieces.push(vec![]);
        }
        for (r, order) in selected.into_iter().zip(pieces) {
            self.remember(r);
            self.routes[r] = order;
            self.refresh(r);
            for _ in 0..5 {
                let before = self.costs[r];
                self.intra(r);
                if self.costs[r] >= before - EPS || Instant::now() >= deadline {
                    break;
                }
            }
            let ids = self.routes[r].clone();
            for j in ids {
                self.activate(j);
            }
        }
        self.stats.repartitions += 1;
        true
    }
    fn intra(&mut self, r: usize) {
        let len = self.routes[r].len();
        for i in 0..len.saturating_sub(2) {
            if i % 16 == 0 && Instant::now() >= self.deadline {
                return;
            }
            let a = if i == 0 { NONE } else { self.routes[r][i - 1] };
            let b = self.routes[r][i];
            for k in i + 1..len {
                let c = self.routes[r][k];
                let d = self.routes[r].get(k + 1).copied().unwrap_or(NONE);
                self.stats.candidates += 1;
                if self.edge(a, c) + self.edge(b, d) + EPS < self.edge(a, b) + self.edge(c, d) {
                    self.remember(r);
                    self.routes[r][i..=k].reverse();
                    self.refresh(r);
                    self.stats.moves += 1;
                    break;
                }
            }
        }
    }
    fn blocks(&mut self, r: usize, i: usize, s: usize, z: usize, na: usize, nb: usize) -> bool {
        if i + na > self.routes[r].len() || z + nb > self.routes[s].len() {
            return false;
        }
        let mut da = [0.; D];
        let mut db = [0.; D];
        for &j in &self.routes[r][i..i + na] {
            for (d, x) in da.iter_mut().enumerate() {
                *x += self.demand[j][d];
            }
        }
        for &j in &self.routes[s][z..z + nb] {
            for (d, x) in db.iter_mut().enumerate() {
                *x += self.demand[j][d];
            }
        }
        let mut new_r = self.loads[r];
        let mut new_s = self.loads[s];
        for d in 0..D {
            new_r[d] += db[d] - da[d];
            new_s[d] += da[d] - db[d];
        }
        if (!P || self.penalty == 0.)
            && (0..D).any(|d| new_r[d] > self.cap[d] + EPS || new_s[d] > self.cap[d] + EPS)
        {
            return false;
        }
        let penalty_delta = if !P || self.penalty == 0. {
            0.
        } else {
            self.penalty
                * (self.load_excess(&new_r) + self.load_excess(&new_s)
                    - self.load_excess(&self.loads[r])
                    - self.load_excess(&self.loads[s]))
        };
        let pa = if i == 0 { NONE } else { self.routes[r][i - 1] };
        let qa = self.routes[r].get(i + na).copied().unwrap_or(NONE);
        let pb = if z == 0 { NONE } else { self.routes[s][z - 1] };
        let qb = self.routes[s].get(z + nb).copied().unwrap_or(NONE);
        let af = self.routes[r][i];
        let al = self.routes[r][i + na - 1];
        let old_a = self.edge(pa, af) + self.edge(al, qa);
        let fwd_a = self.edge(pb, af) + self.edge(al, qb);
        let rev_a = self.edge(pb, al) + self.edge(af, qb);
        let (old_b, new_b, reverse_b) = if nb == 0 {
            (self.edge(pb, qb), self.edge(pa, qa), false)
        } else {
            let bf = self.routes[s][z];
            let bl = self.routes[s][z + nb - 1];
            let fwd = self.edge(pa, bf) + self.edge(bl, qa);
            let rev = self.edge(pa, bl) + self.edge(bf, qa);
            (
                self.edge(pb, bf) + self.edge(bl, qb),
                fwd.min(rev),
                rev < fwd,
            )
        };
        let fixed = if self.routes[r].len() == na && nb == 0 {
            -self.p.objective.per_vehicle
        } else {
            0.
        };
        if fwd_a.min(rev_a) + new_b - old_a - old_b + fixed + penalty_delta >= -EPS {
            return false;
        }
        let mut a = self.routes[r][i..i + na].to_vec();
        let mut b = self.routes[s][z..z + nb].to_vec();
        for &j in a.iter().chain(&b) {
            self.activate(j);
        }
        for j in [pa, qa, pb, qb] {
            self.activate(j);
        }
        if rev_a < fwd_a {
            a.reverse();
        }
        if reverse_b {
            b.reverse();
        }
        self.remember(r);
        self.remember(s);
        self.routes[r].splice(i..i + na, b);
        self.routes[s].splice(z..z + nb, a);
        self.refresh(r);
        self.refresh(s);
        self.stats.moves += 1;
        true
    }
    /// Long contiguous CROSS exchanges jointly reassign customer fragments.
    /// Interior symmetric arcs cancel in the combined cost, including optional
    /// independent reversal. Prefix fragment loads make each pair evaluation O(D).
    fn long_cross(&mut self, j: usize) -> bool {
        let r = self.owner[j];
        let i = self.pos[j];
        let limit = self.settings.cross_length.min(24);
        let na = limit.min(self.routes[r].len() - i);
        if na == 0 {
            return false;
        }
        let mut left_load = vec![[0.; D]; na + 1];
        for a in 1..=na {
            let previous = left_load[a - 1];
            for (d, x) in left_load[a].iter_mut().enumerate() {
                *x = previous[d] + self.demand[self.routes[r][i + a - 1]][d];
            }
        }
        let mut anchors = vec![];
        for &k in self.neighbors[j].iter().take(48) {
            let s = self.owner[k];
            if s != r && anchors.iter().filter(|&&u| self.owner[u] == s).count() < 2 {
                anchors.push(k);
                if anchors.len() == 8 {
                    break;
                }
            }
        }
        let mut best = (0., NONE, 0, 0);
        for k in anchors {
            let s = self.owner[k];
            let z = self.pos[k];
            let nb = limit.min(self.routes[s].len() - z);
            let mut right_load = vec![[0.; D]; nb + 1];
            for b in 1..=nb {
                let previous = right_load[b - 1];
                for (d, x) in right_load[b].iter_mut().enumerate() {
                    *x = previous[d] + self.demand[self.routes[s][z + b - 1]][d];
                }
            }
            let pa = if i == 0 { NONE } else { self.routes[r][i - 1] };
            let pb = if z == 0 { NONE } else { self.routes[s][z - 1] };
            for (a, da) in left_load.iter().enumerate().skip(1) {
                let al = self.routes[r][i + a - 1];
                let qa = self.routes[r].get(i + a).copied().unwrap_or(NONE);
                for (b, db) in right_load.iter().enumerate().skip(1) {
                    self.stats.candidates += 1;
                    if (0..D).any(|d| {
                        self.loads[r][d] - da[d] + db[d] > self.cap[d] + EPS
                            || self.loads[s][d] - db[d] + da[d] > self.cap[d] + EPS
                    }) {
                        continue;
                    }
                    let bl = self.routes[s][z + b - 1];
                    let qb = self.routes[s].get(z + b).copied().unwrap_or(NONE);
                    let newa = (self.edge(pb, j) + self.edge(al, qb))
                        .min(self.edge(pb, al) + self.edge(j, qb));
                    let newb = (self.edge(pa, k) + self.edge(bl, qa))
                        .min(self.edge(pa, bl) + self.edge(k, qa));
                    let delta = newa + newb
                        - self.edge(pa, j)
                        - self.edge(al, qa)
                        - self.edge(pb, k)
                        - self.edge(bl, qb);
                    if delta < best.0 - EPS {
                        best = (delta, k, a, b);
                    }
                }
            }
        }
        if best.1 == NONE {
            return false;
        }
        let k = best.1;
        let applied = self.blocks(r, i, self.owner[k], self.pos[k], best.2, best.3);
        if applied {
            self.stats.crosses += 1;
        }
        applied
    }
    /// Exhaustive independent-position SWAP* for two complete routes. A single
    /// cross-distance table supplies every gap/replacement query: O(n*m) sqrt
    /// calls, then constant-time arithmetic per Cartesian customer pair.
    fn swap_star_pair(&mut self, r: usize, s: usize) -> bool {
        if r == s || self.routes[r].is_empty() || self.routes[s].is_empty() {
            return false;
        }
        let key = (r.min(s), r.max(s));
        let versions = (self.route_versions[key.0], self.route_versions[key.1]);
        if self.pair_versions.get(&key) == Some(&versions) {
            self.stats.pair_skips += 1;
            return false;
        }
        let a = self.routes[r].clone();
        let b = self.routes[s].clone();
        let n = a.len();
        let m = b.len();
        if n.saturating_mul(m) > 262144 {
            return false;
        }
        let mut cross = vec![0.; n * m];
        for (i, &j) in a.iter().enumerate() {
            if i % 32 == 0 && Instant::now() >= self.deadline {
                return false;
            }
            for (z, &k) in b.iter().enumerate() {
                cross[i * m + z] = self.edge(j, k);
            }
        }
        let depot_a: Vec<_> = a.iter().map(|&j| self.edge(NONE, j)).collect();
        let depot_b: Vec<_> = b.iter().map(|&j| self.edge(NONE, j)).collect();
        let gaps_a: Vec<_> = (0..=n)
            .map(|i| {
                self.edge(
                    if i == 0 { NONE } else { a[i - 1] },
                    a.get(i).copied().unwrap_or(NONE),
                )
            })
            .collect();
        let gaps_b: Vec<_> = (0..=m)
            .map(|z| {
                self.edge(
                    if z == 0 { NONE } else { b[z - 1] },
                    b.get(z).copied().unwrap_or(NONE),
                )
            })
            .collect();
        let bridges_a: Vec<_> = (0..n)
            .map(|i| {
                self.edge(
                    if i == 0 { NONE } else { a[i - 1] },
                    a.get(i + 1).copied().unwrap_or(NONE),
                )
            })
            .collect();
        let bridges_b: Vec<_> = (0..m)
            .map(|z| {
                self.edge(
                    if z == 0 { NONE } else { b[z - 1] },
                    b.get(z + 1).copied().unwrap_or(NONE),
                )
            })
            .collect();
        let mut to_a = vec![[(f64::INFINITY, NONE); 3]; m];
        let mut to_b = vec![[(f64::INFINITY, NONE); 3]; n];
        let retain = |top: &mut [(f64, usize); 3], delta: f64, at: usize| {
            if delta < top[2].0 {
                top[2] = (delta, at);
                if top[2].0 < top[1].0 {
                    top.swap(1, 2);
                }
                if top[1].0 < top[0].0 {
                    top.swap(0, 1);
                }
            }
        };
        for (z, top) in to_a.iter_mut().enumerate() {
            for (at, &old_gap) in gaps_a.iter().enumerate() {
                let first = if at == 0 {
                    depot_b[z]
                } else {
                    cross[(at - 1) * m + z]
                };
                let second = if at == n {
                    depot_b[z]
                } else {
                    cross[at * m + z]
                };
                retain(top, first + second - old_gap, at);
            }
        }
        for (i, top) in to_b.iter_mut().enumerate() {
            for (at, &old_gap) in gaps_b.iter().enumerate() {
                let first = if at == 0 {
                    depot_a[i]
                } else {
                    cross[i * m + at - 1]
                };
                let second = if at == m {
                    depot_a[i]
                } else {
                    cross[i * m + at]
                };
                retain(top, first + second - old_gap, at);
            }
        }
        let mut best = (0., NONE, 0, 0, 0);
        for (i, &j) in a.iter().enumerate() {
            for (z, &k) in b.iter().enumerate() {
                self.stats.candidates += 1;
                let mut ar = self.loads[r];
                let mut bs = self.loads[s];
                for d in 0..D {
                    ar[d] += self.demand[k][d] - self.demand[j][d];
                    bs[d] += self.demand[j][d] - self.demand[k][d];
                }
                if (0..D).any(|d| ar[d] > self.cap[d] + EPS || bs[d] > self.cap[d] + EPS) {
                    continue;
                }
                let merged_a = (if i == 0 {
                    depot_b[z]
                } else {
                    cross[(i - 1) * m + z]
                }) + (if i + 1 == n {
                    depot_b[z]
                } else {
                    cross[(i + 1) * m + z]
                }) - bridges_a[i];
                let merged_b = (if z == 0 {
                    depot_a[i]
                } else {
                    cross[i * m + z - 1]
                }) + (if z + 1 == m {
                    depot_a[i]
                } else {
                    cross[i * m + z + 1]
                }) - bridges_b[z];
                let mut ins_a = (merged_a, i);
                let mut ins_b = (merged_b, z);
                for &(delta, at) in &to_a[z] {
                    if at != NONE && at != i && at != i + 1 && delta < ins_a.0 {
                        ins_a = (delta, at - usize::from(at > i));
                    }
                }
                for &(delta, at) in &to_b[i] {
                    if at != NONE && at != z && at != z + 1 && delta < ins_b.0 {
                        ins_b = (delta, at - usize::from(at > z));
                    }
                }
                let physical = bridges_a[i] - gaps_a[i] - gaps_a[i + 1] + bridges_b[z]
                    - gaps_b[z]
                    - gaps_b[z + 1]
                    + ins_a.0
                    + ins_b.0;
                let delta = physical
                    + if !P || self.penalty == 0. {
                        0.
                    } else {
                        self.penalty
                            * (self.load_excess(&ar) + self.load_excess(&bs)
                                - self.load_excess(&self.loads[r])
                                - self.load_excess(&self.loads[s]))
                    };
                if delta < best.0 - EPS {
                    best = (delta, i, z, ins_a.1, ins_b.1);
                }
            }
        }
        self.stats.pair_scans += 1;
        self.pair_versions.insert(key, versions);
        if best.1 == NONE {
            return false;
        }
        let (_, i, z, at_a, at_b) = best;
        let j = a[i];
        let k = b[z];
        for q in [
            j,
            k,
            if i == 0 { NONE } else { a[i - 1] },
            a.get(i + 1).copied().unwrap_or(NONE),
            if z == 0 { NONE } else { b[z - 1] },
            b.get(z + 1).copied().unwrap_or(NONE),
        ] {
            self.activate(q);
        }
        self.remember(r);
        self.remember(s);
        self.routes[r].remove(i);
        self.routes[s].remove(z);
        for (route, at) in [(r, at_a), (s, at_b)] {
            self.activate(if at == 0 {
                NONE
            } else {
                self.routes[route][at - 1]
            });
            self.activate(self.routes[route].get(at).copied().unwrap_or(NONE));
        }
        self.routes[r].insert(at_a, k);
        self.routes[s].insert(at_b, j);
        self.refresh(r);
        self.refresh(s);
        self.stats.moves += 1;
        self.stats.swap_stars += 1;
        true
    }
    fn pair_swap(&mut self, seed: usize) -> bool {
        let r = self.owner[seed];
        let mut targets = vec![];
        for &near in &self.neighbors[seed] {
            let s = self.owner[near];
            if s != r && !targets.contains(&s) {
                targets.push(s);
                if targets.len() == 4 {
                    break;
                }
            }
        }
        if targets.is_empty() {
            return false;
        }
        let which = self.stats.iterations / self.settings.pair_interval.max(1) % targets.len();
        self.swap_star_pair(r, targets[which])
    }
    fn best_without(&self, r: usize, excluded: usize, j: usize) -> (f64, usize) {
        let mut prev = NONE;
        let mut at = 0;
        let mut best = (f64::INFINITY, 0);
        for &next in self.routes[r].iter().chain(std::iter::once(&NONE)) {
            if next == excluded {
                continue;
            }
            let delta = self.edge(prev, j) + self.edge(j, next) - self.edge(prev, next);
            if delta < best.0 {
                best = (delta, at);
            }
            prev = next;
            at += 1;
        }
        best
    }
    fn boundary(&self, j: usize) -> (usize, usize, f64) {
        let r = self.owner[j];
        let i = self.pos[j];
        let a = if i == 0 { NONE } else { self.routes[r][i - 1] };
        let b = self.routes[r].get(i + 1).copied().unwrap_or(NONE);
        (a, b, self.edge(a, j) + self.edge(j, b))
    }
    /// Best three original insertion gaps. Deleting one vertex invalidates
    /// exactly its two adjacent gaps; the new merged gap is checked separately.
    fn three_gaps(&self, r: usize, incoming: usize) -> [(f64, usize); 3] {
        let mut top = [(f64::INFINITY, NONE); 3];
        let mut prev = NONE;
        for at in 0..=self.routes[r].len() {
            let next = self.routes[r].get(at).copied().unwrap_or(NONE);
            let x = (
                self.edge(prev, incoming) + self.edge(incoming, next) - self.edge(prev, next),
                at,
            );
            if x.0 < top[2].0 {
                top[2] = x;
                if top[2].0 < top[1].0 {
                    top.swap(1, 2);
                }
                if top[1].0 < top[0].0 {
                    top.swap(0, 1);
                }
            }
            prev = next;
        }
        top
    }
    fn replacement(
        &self,
        outgoing: usize,
        incoming: usize,
        top: &[(f64, usize); 3],
    ) -> (f64, usize) {
        let r = self.owner[outgoing];
        let i = self.pos[outgoing];
        let (a, b, old) = self.boundary(outgoing);
        let removal = self.edge(a, b) - old;
        let mut best = (
            self.edge(a, incoming) + self.edge(incoming, b) - self.edge(a, b),
            i,
        );
        for &(delta, at) in top {
            if at != NONE && at != i && at != i + 1 && delta < best.0 {
                best = (delta, at - usize::from(at > i));
            }
        }
        debug_assert!(r != NONE);
        (removal + best.0, best.1)
    }
    /// Beam-bounded ejection cycles through distinct routes. Every arc replaces
    /// one outgoing vertex by the incoming vertex at its independently best
    /// insertion gap. The virtual path never mutates the incumbent; final loads
    /// and exact additive deltas are checked before one atomic transaction.
    fn chain(&mut self, root: usize) -> bool {
        self.chain_with_depth(root, self.settings.chain_depth)
    }
    fn chain_with_depth(&mut self, root: usize, max_depth: usize) -> bool {
        let home = self.owner[root];
        let depth = max_depth.clamp(2, 5);
        let mut path = vec![];
        let mut used = vec![home];
        let mut best = (0., Vec::new());
        self.extend_chain(root, root, home, 0., depth, &mut used, &mut path, &mut best);
        if best.1.is_empty() {
            return false;
        }
        for &(r, outgoing, incoming, at) in &best.1 {
            self.remember(r);
            self.activate(outgoing);
            self.activate(incoming);
            if outgoing != NONE {
                let i = self.pos[outgoing];
                let before = if i == 0 { NONE } else { self.routes[r][i - 1] };
                let after = self.routes[r].get(i + 1).copied().unwrap_or(NONE);
                self.activate(before);
                self.activate(after);
                self.routes[r].remove(i);
            }
            if incoming != NONE {
                self.routes[r].insert(at, incoming);
            }
        }
        // All old positions are consumed above before any owner map changes.
        for &(r, _, _, _) in &best.1 {
            self.refresh(r);
        }
        self.stats.moves += 1;
        self.stats.chains += 1;
        true
    }
    fn replacement_penalty(&self, outgoing: usize, incoming: usize) -> f64 {
        if !P || self.penalty == 0. {
            return 0.;
        }
        let r = self.owner[outgoing];
        let mut load = self.loads[r];
        for (d, x) in load.iter_mut().enumerate() {
            *x += self.demand[incoming][d] - self.demand[outgoing][d];
        }
        self.penalty * (self.load_excess(&load) - self.load_excess(&self.loads[r]))
    }
    /// Focus overload repair on the smallest positive atomic load, preferring
    /// high deletion saving among ties. Global spare nonempty routes are
    /// considered at the root; a small violation cannot remain forgotten
    /// outside the latest ruin frontier indefinitely.
    fn repair_capacity(&mut self) -> bool {
        let r = (0..self.routes.len())
            .filter(|&r| (0..D).any(|d| self.loads[r][d] > self.cap[d] + EPS))
            .max_by(|&a, &b| {
                self.load_excess(&self.loads[a])
                    .total_cmp(&self.load_excess(&self.loads[b]))
            });
        let Some(r) = r else {
            return false;
        };
        let mut roots: Vec<_> = self.routes[r]
            .iter()
            .copied()
            .filter_map(|j| {
                let weight: f64 = (0..self.p.resources.len())
                    .map(|d| self.demand[j][d] * self.inverse_cap[d])
                    .sum();
                let useful =
                    (0..D).any(|d| self.loads[r][d] > self.cap[d] + EPS && self.demand[j][d] > EPS);
                if !useful {
                    return None;
                }
                let (a, b, old) = self.boundary(j);
                Some((weight, old - self.edge(a, b), j))
            })
            .collect();
        roots.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then_with(|| b.1.total_cmp(&a.1)));
        let Some(&(_, _, j)) = roots.first() else {
            return false;
        };
        let changed = self.chain_with_depth(j, 3);
        if changed {
            self.stats.capacity_repairs += 1;
        }
        changed
    }
    #[allow(clippy::too_many_arguments)]
    fn extend_chain(
        &mut self,
        root: usize,
        incoming: usize,
        home: usize,
        partial: f64,
        left: usize,
        used: &mut Vec<usize>,
        path: &mut Vec<(usize, usize, usize, usize)>,
        best: &mut (f64, Vec<(usize, usize, usize, usize)>),
    ) {
        if !path.is_empty()
            && (0..D).all(|d| {
                self.loads[home][d] - self.demand[root][d] + self.demand[incoming][d]
                    <= self.cap[d] + EPS
            })
        {
            let top = self.three_gaps(home, incoming);
            let (delta, at) = self.replacement(root, incoming, &top);
            let delta = delta + self.replacement_penalty(root, incoming);
            self.stats.candidates += 1;
            if partial + delta < best.0 - EPS {
                best.0 = partial + delta;
                best.1 = path.clone();
                best.1.push((home, root, incoming, at));
            }
        }
        if left <= 1 || Instant::now() >= self.deadline {
            return;
        }
        let mut targets = [NONE; 4];
        let mut count = 0;
        for &near in self.neighbors[incoming].iter().take(48) {
            let r = self.owner[near];
            if !used.contains(&r) && !targets[..count].contains(&r) {
                targets[count] = r;
                count += 1;
                if count == targets.len() {
                    break;
                }
            }
        }
        if self.settings.open_chains {
            let (a, b, old) = self.boundary(root);
            let mut removal = self.edge(a, b)
                - old
                - if self.routes[home].len() == 1 {
                    self.p.objective.per_vehicle
                } else {
                    0.
                };
            let mut home_load = self.loads[home];
            for (d, x) in home_load.iter_mut().enumerate() {
                *x -= self.demand[root][d];
            }
            removal +=
                self.penalty * (self.load_excess(&home_load) - self.load_excess(&self.loads[home]));
            let empty = self
                .routes
                .iter()
                .enumerate()
                .position(|(r, jobs)| self.enabled_routes[r] && jobs.is_empty());
            let mut terminal = targets[..count].to_vec();
            if P && self.penalty > 0. && path.is_empty() {
                for r in 0..self.routes.len() {
                    if self.enabled_routes[r]
                        && !self.routes[r].is_empty()
                        && !used.contains(&r)
                        && !terminal.contains(&r)
                        && self.fits(r, incoming)
                    {
                        terminal.push(r);
                    }
                }
            }
            if let Some(r) = empty {
                if !used.contains(&r) && !terminal.contains(&r) {
                    terminal.push(r);
                }
            }
            for r in terminal {
                if !self.fits(r, incoming) {
                    continue;
                }
                let gap = self.three_gaps(r, incoming)[0];
                let fixed = if self.routes[r].is_empty() {
                    self.p.objective.per_vehicle
                } else {
                    0.
                };
                let delta = partial + removal + gap.0 + fixed + self.insertion_penalty(r, incoming);
                if delta < best.0 - EPS {
                    best.0 = delta;
                    best.1 = path.clone();
                    best.1.push((home, root, NONE, 0));
                    best.1.push((r, NONE, incoming, gap.1));
                }
            }
        }
        let mut arcs: Vec<(f64, usize, usize, usize)> = Vec::with_capacity(count * 2);
        for &r in &targets[..count] {
            let top = self.three_gaps(r, incoming);
            let mut ranked = [(f64::INFINITY, NONE, 0); 2];
            for &outgoing in &self.routes[r] {
                if (0..D).any(|d| {
                    self.loads[r][d] - self.demand[outgoing][d] + self.demand[incoming][d]
                        > self.cap[d] + EPS
                }) {
                    continue;
                }
                let (delta, at) = self.replacement(outgoing, incoming, &top);
                let delta = delta + self.replacement_penalty(outgoing, incoming);
                self.stats.candidates += 1;
                if delta < ranked[1].0 {
                    ranked[1] = (delta, outgoing, at);
                    if ranked[1].0 < ranked[0].0 {
                        ranked.swap(0, 1);
                    }
                }
            }
            for &(delta, outgoing, at) in &ranked {
                if outgoing != NONE {
                    arcs.push((delta, r, outgoing, at));
                }
            }
        }
        arcs.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        for (delta, r, outgoing, at) in arcs.into_iter().take(4) {
            used.push(r);
            path.push((r, outgoing, incoming, at));
            self.extend_chain(
                root,
                outgoing,
                home,
                partial + delta,
                left - 1,
                used,
                path,
                best,
            );
            path.pop();
            used.pop();
        }
    }
    fn outgoing(&self, r: usize) -> Vec<usize> {
        let mut ranked: Vec<_> = self.routes[r]
            .iter()
            .map(|&j| {
                let (a, b, c) = self.boundary(j);
                (c - self.edge(a, b), j)
            })
            .collect();
        ranked.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        ranked.into_iter().take(3).map(|x| x.1).collect()
    }
    /// Exact simultaneous three-route exchange. Outgoing vertices are selected
    /// by deletion saving, so flow may cross the far side of a saturated route.
    fn cycle(&mut self, j: usize) -> bool {
        let r = self.owner[j];
        let (ja, jb, jold) = self.boundary(j);
        let mut candidates = [NONE; 4];
        let mut count = 0;
        for &k in self.neighbors[j].iter().take(48) {
            let s = self.owner[k];
            if s != r && !candidates[..count].contains(&s) {
                candidates[count] = s;
                count += 1;
                if count == 4 {
                    break;
                }
            }
        }
        let mut best: Option<(f64, usize, usize)> = None;
        for &s in &candidates[..count] {
            for k in self.outgoing(s) {
                if (0..D).any(|d| {
                    self.loads[s][d] - self.demand[k][d] + self.demand[j][d] > self.cap[d] + EPS
                }) {
                    continue;
                }
                let (ka, kb, kold) = self.boundary(k);
                let ds = self.edge(ka, j) + self.edge(j, kb) - kold;
                let mut targets = [NONE; 4];
                let mut tc = 0;
                for &near in self.neighbors[k].iter().take(48) {
                    let t = self.owner[near];
                    if t != r && t != s && !targets[..tc].contains(&t) {
                        targets[tc] = t;
                        tc += 1;
                        if tc == 4 {
                            break;
                        }
                    }
                }
                for &t in &targets[..tc] {
                    for h in self.outgoing(t) {
                        self.stats.candidates += 1;
                        if (0..D).any(|d| {
                            self.loads[t][d] - self.demand[h][d] + self.demand[k][d]
                                > self.cap[d] + EPS
                                || self.loads[r][d] - self.demand[j][d] + self.demand[h][d]
                                    > self.cap[d] + EPS
                        }) {
                            continue;
                        }
                        let (ha, hb, hold) = self.boundary(h);
                        let delta = ds + self.edge(ja, h) + self.edge(h, jb) - jold
                            + self.edge(ha, k)
                            + self.edge(k, hb)
                            - hold;
                        if delta < -EPS && best.is_none_or(|x| delta < x.0) {
                            best = Some((delta, k, h));
                        }
                    }
                }
            }
        }
        let Some((_, k, h)) = best else {
            return false;
        };
        let s = self.owner[k];
        let t = self.owner[h];
        let i = self.pos[j];
        let z = self.pos[k];
        let w = self.pos[h];
        let (ka, kb, _) = self.boundary(k);
        let (ha, hb, _) = self.boundary(h);
        for x in [j, k, h, ja, jb, ka, kb, ha, hb] {
            self.activate(x);
        }
        for q in [r, s, t] {
            self.remember(q);
        }
        self.routes[r][i] = h;
        self.routes[s][z] = j;
        self.routes[t][w] = k;
        for q in [r, s, t] {
            self.refresh(q);
        }
        self.stats.moves += 1;
        self.stats.cycles += 1;
        true
    }
    /// Exactly insert two independent jobs into a fixed residual sequence.
    /// Different original gaps are additive; a shared gap needs both orders.
    fn nonadjacent_pair_insertion(
        &self,
        residual: &[usize],
        u: usize,
        v: usize,
    ) -> Option<PairInsertion> {
        let mut top = [[(f64::INFINITY, NONE); 2]; 2];
        let mut best = PairInsertion {
            delta: f64::INFINITY,
            first_gap: 0,
            second_gap: 0,
            first_before_second: true,
        };
        let consider = |best: &mut PairInsertion, candidate: PairInsertion| {
            let key = |x: &PairInsertion| (x.first_gap, x.second_gap, !x.first_before_second);
            if candidate.delta < best.delta
                || (candidate.delta == best.delta && key(&candidate) < key(best))
            {
                *best = candidate;
            }
        };
        let between = self.edge(u, v);
        let mut before = NONE;
        for gap in 0..=residual.len() {
            if gap % 16 == 0 && Instant::now() >= self.deadline {
                return None;
            }
            let after = residual.get(gap).copied().unwrap_or(NONE);
            let old = self.edge(before, after);
            let left = [self.edge(before, u), self.edge(before, v)];
            let right = [self.edge(u, after), self.edge(v, after)];
            for token in 0..2 {
                let item = (left[token] + right[token] - old, gap);
                if item.0 < top[token][1].0
                    || (item.0 == top[token][1].0 && item.1 < top[token][1].1)
                {
                    top[token][1] = item;
                    if top[token][1].0 < top[token][0].0
                        || (top[token][1].0 == top[token][0].0 && top[token][1].1 < top[token][0].1)
                    {
                        top[token].swap(0, 1);
                    }
                }
            }
            for (delta, first_before_second) in [
                (left[0] + between + right[1] - old, true),
                (left[1] + between + right[0] - old, false),
            ] {
                consider(
                    &mut best,
                    PairInsertion {
                        delta,
                        first_gap: gap,
                        second_gap: gap,
                        first_before_second,
                    },
                );
            }
            before = after;
        }
        for &(first, first_gap) in &top[0] {
            for &(second, second_gap) in &top[1] {
                if first_gap != NONE && second_gap != NONE && first_gap != second_gap {
                    consider(
                        &mut best,
                        PairInsertion {
                            delta: first + second,
                            first_gap,
                            second_gap,
                            first_before_second: true,
                        },
                    );
                }
            }
        }
        (best.delta.is_finite() && Instant::now() < self.deadline).then_some(best)
    }
    fn nonadjacent_materialize(
        residual: &[usize],
        u: usize,
        v: usize,
        insertion: PairInsertion,
    ) -> Vec<usize> {
        let mut order = Vec::with_capacity(residual.len() + 2);
        for gap in 0..=residual.len() {
            if insertion.first_gap == gap && insertion.second_gap == gap {
                if insertion.first_before_second {
                    order.extend([u, v]);
                } else {
                    order.extend([v, u]);
                }
            } else {
                if insertion.first_gap == gap {
                    order.push(u);
                }
                if insertion.second_gap == gap {
                    order.push(v);
                }
            }
            if let Some(&job) = residual.get(gap) {
                order.push(job);
            }
        }
        order
    }
    /// Pure two-row proposal. No job owner, route version or journal changes.
    fn nonadjacent_plan(&mut self, u: usize, v: usize, y: usize) -> Option<NonadjacentPlan> {
        if Instant::now() >= self.deadline || u == v || u == y || v == y {
            return None;
        }
        let a = *self.owner.get(u)?;
        let b = *self.owner.get(y)?;
        if a == NONE
            || b == NONE
            || a == b
            || self.owner.get(v).copied()? != a
            || self.pos[u].abs_diff(self.pos[v]) < 2
        {
            return None;
        }
        if (0..D).any(|d| {
            self.loads[a][d] - self.demand[u][d] - self.demand[v][d] + self.demand[y][d]
                > self.cap[d] + EPS
                || self.loads[b][d] - self.demand[y][d] + self.demand[u][d] + self.demand[v][d]
                    > self.cap[d] + EPS
        }) {
            return None;
        }
        let mut first: Vec<_> = self.routes[a]
            .iter()
            .copied()
            .filter(|&j| j != u && j != v)
            .collect();
        let second: Vec<_> = self.routes[b].iter().copied().filter(|&j| j != y).collect();
        let load = |row: &[usize]| {
            let mut sum = [0.; D];
            for &job in row {
                for (d, x) in sum.iter_mut().enumerate() {
                    *x += self.demand[job][d];
                }
            }
            sum
        };
        let mut first_load = load(&first);
        let mut second_load = load(&second);
        for d in 0..D {
            first_load[d] += self.demand[y][d];
            second_load[d] += self.demand[u][d] + self.demand[v][d];
        }
        if (0..D).any(|d| {
            !first_load[d].is_finite()
                || !second_load[d].is_finite()
                || first_load[d] < -EPS
                || second_load[d] < -EPS
                || first_load[d] > self.cap[d] + EPS
                || second_load[d] > self.cap[d] + EPS
        }) {
            return None;
        }
        self.stats.nonadjacent_feasible_pairs += 1;
        let mut best = (f64::INFINITY, 0);
        let mut before = NONE;
        for gap in 0..=first.len() {
            if gap % 16 == 0 && Instant::now() >= self.deadline {
                return None;
            }
            let after = first.get(gap).copied().unwrap_or(NONE);
            let delta = self.edge(before, y) + self.edge(y, after) - self.edge(before, after);
            if delta < best.0 {
                best = (delta, gap);
            }
            before = after;
        }
        let insertion = self.nonadjacent_pair_insertion(&second, u, v)?;
        first.insert(best.1, y);
        let second = Self::nonadjacent_materialize(&second, u, v, insertion);
        let delta =
            self.route_cost(&first) + self.route_cost(&second) - self.costs[a] - self.costs[b];
        if !delta.is_finite() || Instant::now() >= self.deadline {
            return None;
        }
        Some(NonadjacentPlan {
            first: a,
            second: b,
            versions: (self.route_versions[a], self.route_versions[b]),
            outgoing: [u, v],
            incoming: y,
            orders: [first, second],
            delta,
        })
    }
    fn nonadjacent_apply(&mut self, plan: NonadjacentPlan) -> bool {
        if Instant::now() >= self.deadline
            || plan.delta >= -EPS
            || plan.versions
                != (
                    self.route_versions[plan.first],
                    self.route_versions[plan.second],
                )
        {
            return false;
        }
        let mut old_sorted: Vec<_> = self.routes[plan.first]
            .iter()
            .chain(&self.routes[plan.second])
            .copied()
            .collect();
        let mut new_sorted: Vec<_> = plan.orders.iter().flatten().copied().collect();
        old_sorted.sort_unstable();
        new_sorted.sort_unstable();
        if old_sorted != new_sorted || old_sorted.windows(2).any(|x| x[0] == x[1]) {
            return false;
        }
        for row in &plan.orders {
            let mut load = [0.; D];
            for &job in row {
                for (d, x) in load.iter_mut().enumerate() {
                    *x += self.demand[job][d];
                }
            }
            if (0..D).any(|d| !load[d].is_finite() || load[d] < -EPS || load[d] > self.cap[d] + EPS)
            {
                return false;
            }
        }
        let actual = self.route_cost(&plan.orders[0]) + self.route_cost(&plan.orders[1])
            - self.costs[plan.first]
            - self.costs[plan.second];
        if !actual.is_finite()
            || actual >= -EPS
            || (actual - plan.delta).abs() > EPS
            || Instant::now() >= self.deadline
        {
            return false;
        }
        let mut frontier = Vec::with_capacity(24);
        let selected = [plan.outgoing[0], plan.outgoing[1], plan.incoming];
        for row in [
            &self.routes[plan.first],
            &self.routes[plan.second],
            &plan.orders[0],
            &plan.orders[1],
        ] {
            for (at, &job) in row.iter().enumerate() {
                if selected.contains(&job) {
                    frontier.push(job);
                    if at > 0 {
                        frontier.push(row[at - 1]);
                    }
                    if let Some(&next) = row.get(at + 1) {
                        frontier.push(next);
                    }
                }
            }
        }
        self.remember(plan.first);
        self.remember(plan.second);
        let [first, second] = plan.orders;
        self.routes[plan.first] = first;
        self.routes[plan.second] = second;
        self.refresh(plan.first);
        self.refresh(plan.second);
        for job in frontier {
            self.activate(job);
        }
        self.stats.moves += 1;
        self.stats.nonadjacent_commits += 1;
        self.stats.nonadjacent_moved_jobs += 3;
        true
    }
    fn nonadjacent_outgoing(&self, route: usize) -> Vec<usize> {
        let mut ranked: Vec<_> = self.routes[route]
            .iter()
            .map(|&job| {
                let (a, b, old) = self.boundary(job);
                let class = if self.demand[job][0] == 0. {
                    0.
                } else {
                    self.demand[job][0]
                };
                (class, old - self.edge(a, b), job)
            })
            .collect();
        ranked.sort_unstable_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then(b.1.total_cmp(&a.1))
                .then(a.2.cmp(&b.2))
        });
        let classes = ranked
            .iter()
            .enumerate()
            .filter(|&(i, item)| i == 0 || item.0 != ranked[i - 1].0)
            .count();
        if classes > 3 {
            ranked.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.2.cmp(&b.2)));
            return ranked.into_iter().take(9).map(|x| x.2).collect();
        }
        let mut result = Vec::with_capacity(9);
        let mut previous = None;
        let mut count = 0;
        for (class, _, job) in ranked {
            if previous != Some(class) {
                previous = Some(class);
                count = 0;
            }
            if count < 3 {
                result.push(job);
                count += 1;
            }
        }
        result
    }
    fn nonadjacent_transfer(&mut self, root: usize) -> bool {
        self.stats.nonadjacent_calls += 1;
        if Instant::now() >= self.deadline {
            self.stats.nonadjacent_cancelled += 1;
            return false;
        }
        let Some(&a) = self.owner.get(root) else {
            return false;
        };
        if a == NONE {
            return false;
        }
        let mut partners: Vec<_> = self.routes[a]
            .iter()
            .copied()
            .filter(|&j| self.pos[root].abs_diff(self.pos[j]) >= 2)
            .map(|j| {
                let (x, y, old) = self.boundary(j);
                (old - self.edge(x, y), j)
            })
            .collect();
        partners.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        partners.truncate(6);
        let mut targets = Vec::with_capacity(4);
        for &near in self.neighbors[root].iter().take(48) {
            let owner = self.owner[near];
            if owner != NONE && owner != a && !targets.contains(&owner) {
                targets.push(owner);
                if targets.len() == 4 {
                    break;
                }
            }
        }
        for b in targets {
            let outgoing = self.nonadjacent_outgoing(b);
            for &(_, partner) in &partners {
                for &incoming in &outgoing {
                    if Instant::now() >= self.deadline {
                        self.stats.nonadjacent_cancelled += 1;
                        return false;
                    }
                    self.stats.nonadjacent_attempts += 1;
                    self.stats.candidates += 1;
                    if let Some(plan) = self.nonadjacent_plan(root, partner, incoming) {
                        if plan.delta < -EPS && self.nonadjacent_apply(plan) {
                            return true;
                        }
                    }
                    if Instant::now() >= self.deadline {
                        self.stats.nonadjacent_cancelled += 1;
                        return false;
                    }
                }
            }
        }
        if Instant::now() >= self.deadline {
            self.stats.nonadjacent_cancelled += 1;
        }
        false
    }
    fn nonadjacent_with_education(&mut self, root: usize, deadline: Instant, wide: bool) -> bool {
        let previous = std::mem::take(&mut self.active);
        for &job in &previous {
            self.active_mark[job] = false;
        }
        let changed = self.nonadjacent_transfer(root);
        if changed {
            self.local(deadline, wide);
            for job in previous {
                self.activate(job);
            }
        } else {
            self.clear_active();
            self.active = previous;
            for &job in &self.active {
                self.active_mark[job] = true;
            }
        }
        changed
    }
    fn improve_vertex(&mut self, j: usize, width: usize) -> bool {
        let r = self.owner[j];
        if r == NONE {
            return false;
        }
        let i = self.pos[j];
        let before = if i == 0 { NONE } else { self.routes[r][i - 1] };
        let after = self.routes[r].get(i + 1).copied().unwrap_or(NONE);
        let removal = self.edge(before, after) - self.edge(before, j) - self.edge(j, after);
        for neighbor_index in 0..width.min(self.neighbors[j].len()) {
            let k = self.neighbors[j][neighbor_index];
            let s = self.owner[k];
            if s == NONE {
                continue;
            }
            let z = self.pos[k];
            if r == s {
                let low = i.min(z);
                let high = i.max(z);
                for (a, b) in [(low + 1, high), (low, high)] {
                    if a >= b {
                        continue;
                    }
                    let x = if a == 0 { NONE } else { self.routes[r][a - 1] };
                    let u = self.routes[r][a];
                    let v = self.routes[r][b];
                    let y = self.routes[r].get(b + 1).copied().unwrap_or(NONE);
                    self.stats.candidates += 1;
                    if self.edge(x, v) + self.edge(u, y) < self.edge(x, u) + self.edge(v, y) - EPS {
                        for t in [x, u, v, y] {
                            self.activate(t);
                        }
                        self.remember(r);
                        self.routes[r][a..=b].reverse();
                        self.refresh(r);
                        self.stats.moves += 1;
                        return true;
                    }
                }
                continue;
            }
            let kb = if z == 0 { NONE } else { self.routes[s][z - 1] };
            let ka = self.routes[s].get(z + 1).copied().unwrap_or(NONE);
            self.stats.candidates += 1;
            // Relocate into either side of the neighbor.
            if (!P || self.penalty == 0.) && self.fits(s, j) {
                let fixed = if self.routes[r].len() == 1 {
                    -self.p.objective.per_vehicle
                } else {
                    0.
                };
                for (x, y, at) in [(kb, k, z), (k, ka, z + 1)] {
                    if removal + fixed + self.edge(x, j) + self.edge(j, y) - self.edge(x, y) < -EPS
                    {
                        self.remove(j);
                        self.insert(j, s, at);
                        self.stats.moves += 1;
                        return true;
                    }
                }
            }
            // Balanced singleton exchange traverses capacity barriers without
            // allowing overload into the incumbent.
            if (!P || self.penalty == 0.)
                && (0..D).all(|d| {
                    self.loads[r][d] - self.demand[j][d] + self.demand[k][d] <= self.cap[d] + EPS
                        && self.loads[s][d] - self.demand[k][d] + self.demand[j][d]
                            <= self.cap[d] + EPS
                })
            {
                let delta = self.edge(before, k)
                    + self.edge(k, after)
                    + self.edge(kb, j)
                    + self.edge(j, ka)
                    - self.edge(before, j)
                    - self.edge(j, after)
                    - self.edge(kb, k)
                    - self.edge(k, ka);
                if delta < -EPS {
                    for t in [j, k, before, after, kb, ka] {
                        self.activate(t);
                    }
                    self.remember(r);
                    self.remember(s);
                    self.routes[r][i] = k;
                    self.routes[s][z] = j;
                    self.refresh(r);
                    self.refresh(s);
                    self.stats.moves += 1;
                    return true;
                }
                if self.rng.pick(32) == 0 {
                    let a = self.best_without(r, j, k);
                    let b = self.best_without(s, k, j);
                    let other_removal = self.edge(kb, ka) - self.edge(kb, k) - self.edge(k, ka);
                    if removal + other_removal + a.0 + b.0 < -EPS {
                        self.remove(j);
                        self.remove(k);
                        self.insert(k, r, a.1);
                        self.insert(j, s, b.1);
                        self.stats.moves += 1;
                        return true;
                    }
                }
            }
            // Small contiguous exchanges conserve exact multidimensional load
            // while escaping singleton-swap local minima. Different iterations
            // rotate operator families rather than doing complete global VND.
            let mode = self.stats.iterations % 5;
            let (na, nb) = match mode {
                0 => (2, 0),
                1 => (2, 1),
                2 => (2, 2),
                3 => (3, 1),
                _ => (3, 2),
            };
            if self.blocks(r, i, s, z, na, nb) {
                return true;
            }
            // Symmetric 2-opt* exchanges prefixes/suffixes, including reversal.
            // Incremental prefix loads keep the evaluation independent of
            // unmodified route length after this local scan.
            if self.rng.pick(8) == 0 {
                for rev in [false, true] {
                    let fixed =
                        if rev && i + 1 == self.routes[r].len() && z + 1 == self.routes[s].len() {
                            -self.p.objective.per_vehicle
                        } else {
                            0.
                        };
                    let delta = if rev {
                        self.edge(j, k) + self.edge(after, ka)
                    } else {
                        self.edge(j, ka) + self.edge(k, after)
                    } - self.edge(j, after)
                        - self.edge(k, ka)
                        + fixed;
                    if delta >= -EPS {
                        continue;
                    }
                    let cut = z + 1;
                    let mut ar = self.routes[r][..=i].to_vec();
                    let mut bs = self.routes[s][..cut].to_vec();
                    if rev {
                        ar.extend(self.routes[s][..cut].iter().rev().copied());
                        bs = self.routes[r][i + 1..].iter().rev().copied().collect();
                        bs.extend_from_slice(&self.routes[s][cut..]);
                    } else {
                        ar.extend_from_slice(&self.routes[s][cut..]);
                        bs.extend_from_slice(&self.routes[r][i + 1..]);
                    }
                    let mut la = [0.; D];
                    let mut lb = [0.; D];
                    for &u in &ar {
                        for (d, x) in la.iter_mut().enumerate() {
                            *x += self.demand[u][d];
                        }
                    }
                    for &u in &bs {
                        for (d, x) in lb.iter_mut().enumerate() {
                            *x += self.demand[u][d];
                        }
                    }
                    if (0..D).all(|d| la[d] <= self.cap[d] + EPS && lb[d] <= self.cap[d] + EPS) {
                        for t in [j, k, after, ka] {
                            self.activate(t);
                        }
                        self.remember(r);
                        self.remember(s);
                        self.routes[r] = ar;
                        self.routes[s] = bs;
                        self.refresh(r);
                        self.refresh(s);
                        self.stats.moves += 1;
                        return true;
                    }
                }
            }
        }
        false
    }
    /// Exact normalized capacity-penalty deltas permit temporary working
    /// overload. The complete physical best is updated only when every resource
    /// is actually feasible; no penalized score is published as route quality.
    fn penalized_vertex(&mut self, j: usize, width: usize) -> bool {
        let r = self.owner[j];
        let i = self.pos[j];
        let (before, after, old_j) = self.boundary(j);
        let removal = self.edge(before, after)
            - old_j
            - if self.routes[r].len() == 1 {
                self.p.objective.per_vehicle
            } else {
                0.
            };
        for ni in 0..width.min(self.neighbors[j].len()) {
            let k = self.neighbors[j][ni];
            let s = self.owner[k];
            if r == s {
                continue;
            }
            let z = self.pos[k];
            let (kb, ka, old_k) = self.boundary(k);
            let old_excess = self.load_excess(&self.loads[r]) + self.load_excess(&self.loads[s]);
            let first = removal + self.edge(kb, j) + self.edge(j, k) - self.edge(kb, k);
            let second = removal + self.edge(k, j) + self.edge(j, ka) - self.edge(k, ka);
            let (physical, at) = if first < second {
                (first, z)
            } else {
                (second, z + 1)
            };
            self.stats.candidates += 2;
            // Nonnegative excess gives an exact lower bound without computing
            // any new load labels. Most arcs in a local optimum reject here.
            if physical - self.penalty * old_excess < -EPS {
                let mut ar = self.loads[r];
                let mut bs = self.loads[s];
                for d in 0..D {
                    ar[d] -= self.demand[j][d];
                    bs[d] += self.demand[j][d];
                }
                let excess_delta =
                    self.penalty * (self.load_excess(&ar) + self.load_excess(&bs) - old_excess);
                if physical + excess_delta < -EPS {
                    self.remove(j);
                    self.insert(j, s, at);
                    self.stats.moves += 1;
                    return true;
                }
            }
            let physical =
                self.edge(before, k) + self.edge(k, after) + self.edge(kb, j) + self.edge(j, ka)
                    - old_j
                    - old_k;
            self.stats.candidates += 1;
            if physical - self.penalty * old_excess >= -EPS {
                continue;
            }
            let mut ar = self.loads[r];
            let mut bs = self.loads[s];
            for d in 0..D {
                ar[d] += self.demand[k][d] - self.demand[j][d];
                bs[d] += self.demand[j][d] - self.demand[k][d];
            }
            if physical
                + self.penalty * (self.load_excess(&ar) + self.load_excess(&bs) - old_excess)
                < -EPS
            {
                for x in [j, k, before, after, kb, ka] {
                    self.activate(x);
                }
                self.remember(r);
                self.remember(s);
                self.routes[r][i] = k;
                self.routes[s][z] = j;
                self.refresh(r);
                self.refresh(s);
                self.stats.moves += 1;
                return true;
            }
        }
        self.improve_vertex(j, width)
    }
    fn local(&mut self, deadline: Instant, wide: bool) {
        self.rng.shuffle(&mut self.active);
        let width = if wide {
            48
        } else {
            self.settings.neighbors.clamp(1, 64)
        };
        let passes = self.settings.local_passes.clamp(1, 12);
        for pass in 0..passes {
            let mut changed = false;
            let mut ix = 0;
            while ix < self.active.len() {
                if ix % 64 == 0 && Instant::now() >= deadline {
                    return;
                }
                let j = self.active[ix];
                changed |= if P && self.penalty > 0. {
                    self.penalized_vertex(j, width)
                } else {
                    self.improve_vertex(j, width)
                };
                ix += 1;
            }
            if !changed || pass + 1 == passes {
                break;
            }
        }
    }
}

/// Mutates only on a complete canonically feasible objective improvement.
pub fn improve(p: &Problem, routes: &mut Vec<Route>, deadline: Instant, seed: u64) -> Stats {
    improve_with_settings(p, routes, deadline, seed, Settings::default())
}
pub fn improve_with_settings(
    p: &Problem,
    routes: &mut Vec<Route>,
    deadline: Instant,
    seed: u64,
    settings: Settings,
) -> Stats {
    if settings.penalized {
        improve_mode::<true>(p, routes, deadline, seed, settings)
    } else {
        improve_mode::<false>(p, routes, deadline, seed, settings)
    }
}
fn improve_mode<const P: bool>(
    p: &Problem,
    routes: &mut Vec<Route>,
    deadline: Instant,
    seed: u64,
    settings: Settings,
) -> Stats {
    if !supports(p)
        || Instant::now() >= deadline
        || p.config.max_iterations == 0
        || routes.len() != p.vehicles.len()
    {
        return Stats::default();
    }
    let n = p.jobs.len();
    let mut counts = vec![0; n];
    for r in routes.iter() {
        for s in &r.stops {
            if s.job >= n || s.activity != 0 {
                return Stats::default();
            }
            counts[s.job] += 1;
        }
    }
    if counts.iter().any(|&x| x != 1) {
        return Stats::default();
    }
    let TravelData::SyntheticEuclidean { coordinates_m, .. } = &p.travel else {
        return Stats::default();
    };
    let loc: Vec<_> = p
        .jobs
        .iter()
        .map(|j| j.activities[0].places[0].location)
        .collect();
    let mut points: Vec<_> = loc.iter().map(|&i| coordinates_m[i]).collect();
    let Some(kd) = KdTree::new(&points) else {
        return Stats::default();
    };
    let mut neighbors = Vec::with_capacity(n);
    for (j, &point) in points.iter().enumerate() {
        if j % 128 == 0 && Instant::now() >= deadline {
            return Stats::default();
        }
        neighbors.push(kd.nearest(point, Some(j), 64.min(n - 1)));
    }
    points.push(coordinates_m[p.vehicles[0].start]);
    let minx = points.iter().map(|x| x[0]).fold(f64::INFINITY, f64::min);
    let maxx = points
        .iter()
        .map(|x| x[0])
        .fold(f64::NEG_INFINITY, f64::max);
    let miny = points.iter().map(|x| x[1]).fold(f64::INFINITY, f64::min);
    let maxy = points
        .iter()
        .map(|x| x[1])
        .fold(f64::NEG_INFINITY, f64::max);
    let integer_geometry = matches!(&p.travel,TravelData::SyntheticEuclidean{distance_rounding_m:Some(step),..} if *step==1.)
        && points
            .iter()
            .flatten()
            .all(|x| x.abs() <= 1_000_000. && x.fract() == 0.)
        && (maxx - minx).powi(2) + (maxy - miny).powi(2) <= (1u64 << 40) as f64;
    let mut cap = [0.; D];
    for (d, x) in cap.iter_mut().enumerate().take(p.resources.len()) {
        *x = p.vehicles[0].capacity[d];
    }
    let demand = p
        .jobs
        .iter()
        .map(|j| {
            let mut a = [0.; D];
            for (d, x) in a.iter_mut().enumerate().take(p.resources.len()) {
                *x = j.initial(d);
            }
            a
        })
        .collect();
    let plain = routes
        .iter()
        .map(|r| r.stops.iter().map(|s| s.job).collect())
        .collect();
    let m = p.vehicles.len();
    let mut s = Search::<P> {
        p,
        net: Network::new(p),
        loc,
        demand,
        cap,
        neighbors,
        routes: plain,
        loads: vec![[0.; D]; m],
        costs: vec![0.; m],
        owner: vec![NONE; n],
        pos: vec![0; n],
        snapshot: vec![],
        saved: vec![false; m],
        active: vec![],
        active_mark: vec![false; n],
        cost: 0.,
        rng: Rng(seed.max(1)),
        stats: Stats {
            supported: true,
            ..Stats::default()
        },
        settings,
        points,
        integer_geometry,
        deadline,
        penalty: 0.,
        overload: 0.,
        inverse_cap: cap.map(|x| if x > 0. { 1. / x } else { 0. }),
        enabled_routes: routes
            .iter()
            .map(|r| !settings.lock_initial_fleet || !r.stops.is_empty())
            .collect(),
        route_versions: vec![0; m],
        saved_versions: vec![0; m],
        version_counter: 0,
        pair_versions: HashMap::new(),
    };
    for r in 0..m {
        s.refresh(r);
    }
    if !s.feasible() {
        return Stats::default();
    }
    let mut best = s.routes.clone();
    let mut best_cost = s.cost;
    let original_cost: f64 = routes.iter().map(|r| r.objective_cost).sum();
    // Initial route polishing avoids a global pair-neighborhood sweep.
    for r in 0..m {
        if Instant::now() >= deadline {
            break;
        }
        s.intra(r);
    }
    s.commit();
    if s.cost < best_cost {
        best = s.routes.clone();
        best_cost = s.cost;
    }
    let started = Instant::now();
    let total = deadline
        .saturating_duration_since(started)
        .as_secs_f64()
        .max(0.001);
    let mean_arc = best_cost / (n + 2 * m) as f64;
    let initial_penalty = mean_arc * s.cap[0];
    if P {
        s.penalty = initial_penalty;
    }
    let mut feasible_samples = 0;
    let mut stagnant = 0;
    let mut finishing = false;
    while Instant::now() < deadline && s.stats.iterations < p.config.max_iterations {
        s.stats.iterations += 1;
        let iteration = s.stats.iterations;
        if P && settings.restart_interval > 0 && iteration % settings.restart_interval == 0 {
            // A fresh trajectory starts from the separate feasible elite,
            // while retaining the learned penalty and continuing the RNG.
            // No weighted historical score survives a penalty change.
            s.commit();
            s.routes = best.clone();
            for r in 0..m {
                s.refresh(r);
            }
            s.stats.restarts += 1;
        }
        if P && iteration % 128 == 0 {
            let ratio = feasible_samples as f64 / 127.;
            let target = if settings.feasibility_target.is_finite() {
                settings.feasibility_target.clamp(0.15, 0.85)
            } else {
                0.35
            };
            let factor = if ratio < target - 0.15 {
                1.25
            } else if ratio > target + 0.15 {
                0.8
            } else {
                1.
            };
            s.penalty = (s.penalty * factor).clamp(initial_penalty * 0.05, initial_penalty * 100.);
            feasible_samples = 0;
        }
        let seed = s.rng.pick(n);
        let current = s.cost + s.penalty * s.overload;
        let progress = (started.elapsed().as_secs_f64() / total).min(1.);
        if settings.intensification
            || (settings.finish_fraction.is_finite()
                && settings.finish_fraction < 1.
                && progress >= settings.finish_fraction.max(0.))
        {
            if !finishing {
                s.commit();
                s.routes = best.clone();
                for r in 0..m {
                    s.refresh(r);
                }
                s.stats.finish_start_cost = best_cost;
                s.settings.cross_length = s.settings.cross_length.max(settings.finish_cross_length);
                s.settings.chain_depth = s.settings.chain_depth.max(settings.finish_chain_depth);
                finishing = true;
            }
            // The final phase starts from the feasible physical elite and
            // keeps every accepted move capacity-feasible and non-worsening.
            s.penalty = 0.;
            let pair_changed =
                settings.pair_interval > 0 && Instant::now() < deadline && s.pair_swap(seed);
            let cross_changed = !pair_changed
                && s.settings.cross_length > 0
                && Instant::now() < deadline
                && s.long_cross(seed);
            if !pair_changed
                && !cross_changed
                && s.settings.chain_depth >= 2
                && Instant::now() < deadline
            {
                s.chain(seed);
            }
            s.local(deadline, false);
            if s.cost < best_cost - EPS && s.feasible() {
                best_cost = s.cost;
                best = s.routes.clone();
                s.stats.improvements += 1;
            }
            s.stats.finish_end_cost = best_cost;
            s.commit();
            continue;
        }
        let whole = iteration % 16 == 0 && s.routes[s.owner[seed]].len() <= 256;
        let amount = if whole {
            s.routes[s.owner[seed]].len() + 8
        } else {
            8 + s.rng.pick(if stagnant > 500 { 40 } else { 16 })
        };
        let split = settings.repartition && iteration % 256 == 0 && s.repartition(seed, deadline);
        let mut removed = if split {
            vec![]
        } else if settings.strings && iteration % 2 == 0 && !whole {
            s.strings(seed)
        } else {
            s.ruin(seed, amount.min(n / 2).max(1), whole)
        };
        match s.rng.pick(4) {
            0 => s.rng.shuffle(&mut removed),
            1 => removed.sort_unstable_by(|&a, &b| s.demand[b][0].total_cmp(&s.demand[a][0])),
            2 => removed.sort_unstable_by(|&a, &b| s.edge(NONE, b).total_cmp(&s.edge(NONE, a))),
            _ => removed.sort_unstable_by(|&a, &b| s.edge(NONE, a).total_cmp(&s.edge(NONE, b))),
        }
        if settings.regret_order && iteration % 4 == 0 {
            let mut priorities: Vec<_> = removed
                .into_iter()
                .map(|j| (s.route_regret(j), j))
                .collect();
            priorities.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
            removed = priorities.into_iter().map(|x| x.1).collect();
        }
        let mut repaired = true;
        for j in removed {
            if let Some((_, r, at)) = s.insertion(j) {
                s.insert(j, r, at);
            } else {
                repaired = false;
                break;
            }
        }
        if !repaired {
            s.stats.repair_failures += 1;
            s.rollback();
            continue;
        }
        s.local(deadline, stagnant > 1000);
        if settings.pair_interval > 0
            && progress >= settings.pair_start_fraction.clamp(0., 1.)
            && iteration % settings.pair_interval == 0
            && Instant::now() < deadline
        {
            s.clear_active();
            if s.pair_swap(seed) {
                s.local(deadline, false);
            }
        }
        if P && settings.capacity_repair
            && iteration % 8 == 0
            && s.overload > 1e-10
            && Instant::now() < deadline
        {
            s.repair_capacity();
            s.local(deadline, false);
        }
        if settings.cycles && iteration % 8 == 0 && Instant::now() < deadline {
            s.cycle(seed);
        }
        if !P && settings.cycles && iteration % 256 == 0 && Instant::now() < deadline {
            s.nonadjacent_with_education(seed, deadline, stagnant > 1000);
        }
        if settings.chain_depth >= 2
            && iteration % settings.chain_interval.max(1) == 0
            && Instant::now() < deadline
        {
            s.chain(seed);
        }
        if settings.cross_length > 0 && iteration % 32 == 0 && Instant::now() < deadline {
            s.long_cross(seed);
        }
        if s.cost < best_cost - EPS && s.feasible() {
            best_cost = s.cost;
            best = s.routes.clone();
            s.stats.improvements += 1;
            stagnant = 0;
        } else if P && s.cost + s.penalty * s.overload < current - EPS {
            // An improving penalized working state is progress even while it
            // crosses an infeasible assignment barrier. Do not automatically
            // escalate to broad expensive search merely because the separate
            // feasible-best memory has not changed on this iteration.
            stagnant = 0;
        } else {
            stagnant += 1;
        }
        if P {
            if s.overload < 1e-10 {
                feasible_samples += 1;
            } else {
                s.stats.infeasible_candidates += 1;
            }
        }
        let progress = (started.elapsed().as_secs_f64() / total).min(1.);
        let factor = if settings.temperature_factor.is_finite() && settings.temperature_factor > 0.
        {
            settings.temperature_factor
        } else {
            0.8
        };
        let temp = mean_arc * factor * (0.015f64).powf(progress);
        let proposed = s.cost + s.penalty * s.overload;
        if proposed <= current + EPS || s.rng.unit() < ((current - proposed) / temp.max(1e-9)).exp()
        {
            s.stats.accepted += 1;
            s.commit();
        } else {
            s.rollback();
        }
    }
    if best_cost < original_cost - EPS {
        let net = Network::new(p);
        let mut scheduled = Vec::with_capacity(m);
        for (v, order) in best.into_iter().enumerate() {
            let stops: Vec<_> = order
                .into_iter()
                .map(|job| StopRef { job, activity: 0 })
                .collect();
            let Ok(r) = schedule(p, &net, v, &stops, None) else {
                return s.stats;
            };
            scheduled.push(r);
        }
        let cost: f64 = scheduled.iter().map(|r| r.objective_cost).sum();
        if cost < original_cost - EPS {
            *routes = scheduled;
        }
    }
    s.stats
}

#[cfg(test)]
mod algebra_tests {
    use super::*;
    fn nonadjacent_problem() -> Problem {
        let mut p = problem();
        p.objective.per_distance_m = 1.;
        p.objective.per_vehicle = 0.;
        for vehicle in &mut p.vehicles {
            vehicle.capacity = vec![5., 5.];
        }
        if let TravelData::SyntheticEuclidean {
            coordinates_m,
            speed_mps,
            distance_rounding_m,
        } = &mut p.travel
        {
            *coordinates_m = vec![
                [0., 0.],
                [100., 0.],
                [10., 0.],
                [100., 0.],
                [10., 0.],
                [100., 0.],
                [0., 0.],
                [0., 0.],
                [0., 0.],
                [0., 0.],
            ];
            *speed_mps = 1.;
            *distance_rounding_m = Some(1.);
        }
        for (job, q) in p.jobs.iter_mut().zip([1., 3., 1., 2., 3., 1., 1., 1., 1.]) {
            job.initial_load = vec![q, 0.];
            job.activities[0].load_change = vec![-q, 0.];
        }
        p.validate().unwrap();
        p
    }
    fn nonadjacent_search(p: &Problem) -> Search<'_> {
        let mut s = search(p);
        for (j, job) in p.jobs.iter().enumerate() {
            for d in 0..D {
                s.demand[j][d] = job.initial(d);
            }
        }
        for d in 0..D {
            s.cap[d] = p.vehicles[0].capacity.get(d).copied().unwrap_or(0.);
        }
        s.routes = vec![vec![0, 1, 2], vec![3, 4], vec![5, 6, 7, 8]];
        for r in 0..3 {
            s.refresh(r);
        }
        s.commit();
        s
    }
    fn nonadjacent_raw_cost(p: &Problem, route: &[usize]) -> f64 {
        if route.is_empty() {
            return 0.;
        }
        let net = Network::new(p);
        let mut previous = p.vehicles[0].start;
        let mut result = p.objective.per_vehicle;
        for &job in route {
            let location = p.jobs[job].activities[0].places[0].location;
            result += net.distance(previous, location) * p.objective.per_distance_m;
            previous = location;
        }
        result + net.distance(previous, p.vehicles[0].end) * p.objective.per_distance_m
    }
    fn nonadjacent_pair_oracle(p: &Problem, residual: &[usize], u: usize, v: usize) -> f64 {
        let mut best = f64::INFINITY;
        for first in 0..=residual.len() {
            let mut one = residual.to_vec();
            one.insert(first, u);
            for second in 0..=one.len() {
                let mut two = one.clone();
                two.insert(second, v);
                best = best.min(nonadjacent_raw_cost(p, &two));
            }
        }
        best
    }
    #[test]
    fn nonadjacent_joint_insertion_matches_every_small_gap_pair_and_order() {
        let p = problem();
        let s = search(&p);
        let mut cases = 0;
        for u in 0..9 {
            for v in 0..9 {
                if u == v {
                    continue;
                }
                let remaining: Vec<_> = (0..9).filter(|&j| j != u && j != v).take(3).collect();
                for len in 0..=3 {
                    let residual = &remaining[..len];
                    let insertion = s.nonadjacent_pair_insertion(residual, u, v).unwrap();
                    let result =
                        Search::<false>::nonadjacent_materialize(residual, u, v, insertion);
                    let expected = nonadjacent_pair_oracle(&p, residual, u, v);
                    assert!((nonadjacent_raw_cost(&p, &result) - expected).abs() < EPS);
                    let residual_cost = if residual.is_empty() {
                        p.objective.per_vehicle
                    } else {
                        nonadjacent_raw_cost(&p, residual)
                    };
                    assert!((residual_cost + insertion.delta - expected).abs() < EPS);
                    cases += 1;
                }
            }
        }
        assert_eq!(cases, 288);
    }
    #[test]
    fn nonadjacent_shared_gap_ties_and_distinct_gap_optimum_are_exact() {
        let mut p = nonadjacent_problem();
        if let TravelData::SyntheticEuclidean { coordinates_m, .. } = &mut p.travel {
            coordinates_m[1] = [100., 0.];
            coordinates_m[2] = [0., 100.];
            coordinates_m[3] = [50., 0.];
            coordinates_m[4] = [0., 50.];
        }
        let s = nonadjacent_search(&p);
        let insertion = s.nonadjacent_pair_insertion(&[0, 1], 2, 3).unwrap();
        assert_eq!(
            (insertion.first_gap, insertion.second_gap, insertion.delta),
            (0, 2, 0.)
        );
        let tie = s.nonadjacent_pair_insertion(&[], 0, 2).unwrap();
        assert_eq!(
            (tie.first_gap, tie.second_gap, tie.first_before_second),
            (0, 0, true)
        );
        let result = Search::<false>::nonadjacent_materialize(&[], 0, 2, tie);
        assert_eq!(result, vec![0, 2]);
        assert!(
            (nonadjacent_raw_cost(&p, &result) - nonadjacent_pair_oracle(&p, &[], 0, 2)).abs()
                < EPS
        );
    }
    #[test]
    fn nonadjacent_real_euclidean_cardinality_move_beats_contiguous_two_for_one() {
        let p = nonadjacent_problem();
        let mut s = nonadjacent_search(&p);
        assert_eq!(s.cost, 580.);
        let original = s.routes.clone();
        let versions = s.route_versions.clone();
        // Both full routes have no capacity-feasible adjacent 2-for-1 token.
        // This says nothing about other operators or a prior 2-opt reorder.
        for (a, b) in [(0, 1), (1, 0)] {
            for at in 0..s.routes[a].len() - 1 {
                for incoming in 0..s.routes[b].len() {
                    assert!(!s.blocks(a, at, b, incoming, 2, 1));
                }
            }
        }
        let plan = s.nonadjacent_plan(0, 2, 3).unwrap();
        assert_eq!(plan.delta, -360.);
        assert!(s.nonadjacent_apply(plan));
        assert_eq!(s.cost, 220.);
        assert_eq!((s.routes[0].len(), s.routes[1].len()), (2, 3));
        assert_eq!(
            (s.stats.nonadjacent_commits, s.stats.nonadjacent_moved_jobs),
            (1, 3)
        );
        check(&s);
        s.rollback();
        assert_eq!(s.routes, original);
        assert_eq!(s.route_versions, versions);
        assert_eq!(s.cost, 580.);
        check(&s);
    }
    #[test]
    fn nonadjacent_complete_two_row_proposal_matches_independent_exhaustive_placement() {
        let p = problem();
        let mut cases = 0;
        for seed in 1..25 {
            let mut s = search(&p);
            let mut jobs: Vec<_> = (0..9).collect();
            s.rng = Rng(seed);
            s.rng.shuffle(&mut jobs);
            s.routes = vec![jobs[..3].to_vec(), jobs[3..6].to_vec(), jobs[6..].to_vec()];
            for r in 0..3 {
                s.refresh(r);
            }
            for a in 0..3 {
                for b in 0..3 {
                    if a == b {
                        continue;
                    }
                    let u = s.routes[a][0];
                    let v = s.routes[a][2];
                    let y = s.routes[b][1];
                    let ar = vec![s.routes[a][1]];
                    let br = vec![s.routes[b][0], s.routes[b][2]];
                    let mut first_best = f64::INFINITY;
                    for gap in 0..=ar.len() {
                        let mut row = ar.clone();
                        row.insert(gap, y);
                        first_best = first_best.min(nonadjacent_raw_cost(&p, &row));
                    }
                    let optimum = first_best + nonadjacent_pair_oracle(&p, &br, u, v);
                    let plan = s.nonadjacent_plan(u, v, y).unwrap();
                    assert!((plan.delta + s.costs[a] + s.costs[b] - optimum).abs() < EPS);
                    let original = s.routes.clone();
                    let old_cost = s.cost;
                    if plan.delta < -EPS {
                        assert!(s.nonadjacent_apply(plan));
                        check(&s);
                        s.rollback();
                        assert_eq!(s.routes, original);
                        assert!((s.cost - old_cost).abs() < EPS);
                    }
                    cases += 1;
                }
            }
        }
        assert_eq!(cases, 144);
    }
    #[test]
    fn nonadjacent_multidimensional_capacity_and_stale_versions_refuse_atomically() {
        let mut p = nonadjacent_problem();
        p.jobs[0].initial_load[1] = 2.;
        p.jobs[0].activities[0].load_change[1] = -2.;
        p.jobs[2].initial_load[1] = 2.;
        p.jobs[2].activities[0].load_change[1] = -2.;
        p.jobs[4].initial_load[1] = 2.;
        p.jobs[4].activities[0].load_change[1] = -2.;
        let mut s = nonadjacent_search(&p);
        let original = s.routes.clone();
        assert!(s.nonadjacent_plan(0, 2, 3).is_none()); // B would carry6>5 in resource1.
        assert_eq!(s.routes, original);
        let p = nonadjacent_problem();
        let mut s = nonadjacent_search(&p);
        let plan = s.nonadjacent_plan(0, 2, 3).unwrap();
        s.refresh(0);
        let original = s.routes.clone();
        assert!(!s.nonadjacent_apply(plan));
        assert_eq!(s.routes, original);
        assert!(s.snapshot.is_empty());
    }
    #[test]
    fn nonadjacent_expiry_and_failed_frontier_leave_rows_versions_and_rng_unchanged() {
        let p = nonadjacent_problem();
        let mut s = nonadjacent_search(&p);
        s.activate(8);
        s.activate(4);
        let original = s.routes.clone();
        let versions = s.route_versions.clone();
        let active = s.active.clone();
        let marks = s.active_mark.clone();
        let rng = s.rng.0;
        let plan = s.nonadjacent_plan(0, 2, 3).unwrap();
        s.deadline = Instant::now() - std::time::Duration::from_millis(1);
        assert!(!s.nonadjacent_apply(plan));
        assert!(!s.nonadjacent_with_education(0, s.deadline, false));
        assert_eq!(s.routes, original);
        assert_eq!(s.route_versions, versions);
        assert_eq!(s.active, active);
        assert_eq!(s.active_mark, marks);
        assert_eq!(s.rng.0, rng);
        assert!(s.snapshot.is_empty());
        assert_eq!(
            (
                s.stats.nonadjacent_calls,
                s.stats.nonadjacent_cancelled,
                s.stats.nonadjacent_commits
            ),
            (1, 1, 0)
        );
    }
    #[test]
    fn nonadjacent_nomination_counters_and_fractional_class_fallback_are_bounded() {
        let p = nonadjacent_problem();
        let mut s = nonadjacent_search(&p);
        assert!(s.nonadjacent_transfer(0));
        assert_eq!(
            (
                s.stats.nonadjacent_calls,
                s.stats.nonadjacent_commits,
                s.stats.nonadjacent_moved_jobs
            ),
            (1, 1, 3)
        );
        assert!(s.stats.nonadjacent_feasible_pairs <= s.stats.nonadjacent_attempts);
        assert!(s.stats.nonadjacent_attempts <= 216 * s.stats.nonadjacent_calls);
        check(&s);
        s.rollback();
        check(&s);
        let mut s = nonadjacent_search(&p);
        s.routes = vec![(0..9).collect(), vec![], vec![]];
        for j in 0..9 {
            s.demand[j][0] = j as f64 + 0.25;
        }
        s.refresh(0);
        let nominees = s.nonadjacent_outgoing(0);
        assert_eq!(nominees.len(), 9);
        let mut unique = nominees.clone();
        unique.sort_unstable();
        assert_eq!(unique, (0..9).collect::<Vec<_>>());
        assert_eq!(nominees, s.nonadjacent_outgoing(0));
    }
    #[test]
    fn exhaustive_pair_swap_star_matches_all_customer_and_reinsertion_gap_combinations() {
        let p = problem();
        let mut cases = 0;
        let mut improvements = 0;
        for seed in 1..70 {
            let mut s = search(&p);
            s.rng = Rng(seed);
            let mut jobs: Vec<_> = (0..9).collect();
            s.rng.shuffle(&mut jobs);
            s.routes = vec![jobs[..3].to_vec(), jobs[3..6].to_vec(), jobs[6..].to_vec()];
            for r in 0..3 {
                s.refresh(r);
            }
            for (r, t) in [(0, 1), (0, 2), (1, 2)] {
                let original = s.routes.clone();
                let original_versions = s.route_versions.clone();
                let before = s.cost;
                let a = s.routes[r].clone();
                let b = s.routes[t].clone();
                let mut best = before;
                for (i, &j) in a.iter().enumerate() {
                    for (z, &k) in b.iter().enumerate() {
                        let mut ar = a.clone();
                        let mut bs = b.clone();
                        ar.remove(i);
                        bs.remove(z);
                        for at_a in 0..=ar.len() {
                            for at_b in 0..=bs.len() {
                                let mut ra = ar.clone();
                                let mut rb = bs.clone();
                                ra.insert(at_a, k);
                                rb.insert(at_b, j);
                                let stops_a: Vec<_> =
                                    ra.iter().map(|&job| StopRef { job, activity: 0 }).collect();
                                let stops_b: Vec<_> =
                                    rb.iter().map(|&job| StopRef { job, activity: 0 }).collect();
                                if let (Ok(ca), Ok(cb)) = (
                                    schedule(&p, &s.net, r, &stops_a, None),
                                    schedule(&p, &s.net, t, &stops_b, None),
                                ) {
                                    best = best.min(
                                        before - s.costs[r] - s.costs[t]
                                            + ca.objective_cost
                                            + cb.objective_cost,
                                    );
                                }
                            }
                        }
                    }
                }
                let changed = s.swap_star_pair(r, t);
                assert_eq!(changed, best < before - EPS);
                assert!((s.cost - best).abs() < 1e-8);
                check(&s);
                cases += 1;
                if changed {
                    improvements += 1;
                    s.rollback();
                    assert_eq!(s.routes, original);
                    assert_eq!(s.route_versions, original_versions);
                    check(&s);
                } else {
                    let scans = s.stats.pair_scans;
                    assert!(!s.swap_star_pair(r, t));
                    assert_eq!(s.stats.pair_scans, scans);
                }
            }
        }
        assert_eq!(cases, 207);
        assert!(improvements > 100);
    }
    #[test]
    fn capacity_penalty_moves_and_rollbacks_match_independent_full_objective() {
        let mut p = problem();
        for v in &mut p.vehicles {
            v.capacity = vec![3.4, 2.0];
        }
        let mut checks = 0;
        let mut overloaded = 0;
        let mut physical_increases = 0;
        for seed in 1..150 {
            let mut s = search_mode::<true>(&p);
            s.cap = [3.4, 2., 0., 0.];
            s.inverse_cap = [1. / 3.4, 0.5, 0., 0.];
            s.overload = 0.;
            s.penalty = seed as f64 * 1.7;
            s.rng = Rng(seed);
            // Recompute after changing the fixture capacity.
            s.loads = vec![[0.; D]; 3];
            for r in 0..3 {
                s.refresh(r);
            }
            let j = s.rng.pick(9);
            let target = (s.owner[j] + 1) % 3;
            s.remove(j);
            s.insert(j, target, 0);
            s.commit();
            let objective = |s: &Search<'_, true>| {
                let net = Network::new(&p);
                let mut cost = 0.;
                let mut excess = 0.;
                let mut seen = vec![];
                for (r, route) in s.routes.iter().enumerate() {
                    let mut prev = p.vehicles[r].start;
                    let mut load = vec![0.; p.resources.len()];
                    if !route.is_empty() {
                        cost += p.objective.per_vehicle;
                    }
                    for (i, &j) in route.iter().enumerate() {
                        assert_eq!(s.owner[j], r);
                        assert_eq!(s.pos[j], i);
                        seen.push(j);
                        let loc = p.jobs[j].activities[0].places[0].location;
                        cost += net.distance(prev, loc) * p.objective.per_distance_m;
                        prev = loc;
                        for (d, x) in load.iter_mut().enumerate() {
                            *x += p.jobs[j].initial(d);
                        }
                    }
                    if !route.is_empty() {
                        cost += net.distance(prev, p.vehicles[r].end) * p.objective.per_distance_m;
                    }
                    for (d, &x) in load.iter().enumerate() {
                        excess +=
                            ((x - p.vehicles[r].capacity[d]) / p.vehicles[r].capacity[d]).max(0.);
                    }
                }
                seen.sort_unstable();
                assert_eq!(seen, (0..9).collect::<Vec<_>>());
                assert!((s.cost - cost).abs() < 1e-8);
                assert!((s.overload - excess).abs() < 1e-8);
                cost + s.penalty * excess
            };
            if s.overload > EPS {
                overloaded += 1;
            }
            for step in 0..20 {
                s.stats.iterations = step % 5;
                let before = objective(&s);
                let old_physical = s.cost;
                let original = s.routes.clone();
                let root = s.rng.pick(9);
                s.settings.open_chains = true;
                let changed = if step % 3 == 0 {
                    s.chain_with_depth(root, 3)
                } else {
                    s.penalized_vertex(root, 8)
                };
                let after = objective(&s);
                if changed {
                    if s.cost > old_physical + EPS {
                        physical_increases += 1;
                    }
                    assert!(after < before - EPS);
                    checks += 1;
                    s.rollback();
                    assert_eq!(s.routes, original);
                    assert!((objective(&s) - before).abs() < 1e-8);
                }
            }
        }
        assert_eq!(overloaded, 149);
        assert!(checks > 1000);
        assert!(physical_increases > 0);
    }
    #[test]
    fn every_replacement_top_three_matches_full_removed_route_insertion() {
        let p = problem();
        let s = search(&p);
        let mut cases = 0;
        for incoming in 0..p.jobs.len() {
            for r in 0..s.routes.len() {
                if s.owner[incoming] == r {
                    continue;
                }
                let top = s.three_gaps(r, incoming);
                for &outgoing in &s.routes[r] {
                    let got = s.replacement(outgoing, incoming, &top);
                    let mut reduced = s.routes[r].clone();
                    reduced.remove(s.pos[outgoing]);
                    let expected = (0..=reduced.len())
                        .map(|at| {
                            let mut proposed = reduced.clone();
                            proposed.insert(at, incoming);
                            s.route_cost(&proposed) - s.route_cost(&s.routes[r])
                        })
                        .fold(f64::INFINITY, f64::min);
                    assert!((got.0 - expected).abs() < 1e-8);
                    reduced.insert(got.1, incoming);
                    assert!(
                        (s.route_cost(&reduced) - s.route_cost(&s.routes[r]) - got.0).abs() < 1e-8
                    );
                    cases += 1;
                }
            }
        }
        assert_eq!(cases, 54);
    }
    #[test]
    fn independent_gap_ejection_chains_preserve_coverage_load_cost_and_rollback() {
        let p = problem();
        let mut successes = 0;
        for seed in 1..120 {
            let mut s = search(&p);
            s.rng = Rng(seed);
            let mut all: Vec<_> = (0..p.jobs.len()).collect();
            s.rng.shuffle(&mut all);
            for r in 0..3 {
                s.routes[r] = all[r * 3..r * 3 + 3].to_vec();
                s.refresh(r);
            }
            s.settings.chain_depth = 5;
            let original = s.routes.clone();
            let before = s.cost;
            for root in 0..p.jobs.len() {
                if s.chain(root) {
                    successes += 1;
                    assert!(s.cost < before - EPS);
                    check(&s);
                    s.rollback();
                    assert_eq!(s.routes, original);
                    check(&s);
                    break;
                }
            }
        }
        assert!(successes > 80);
    }
    #[test]
    fn long_crosses_match_canonical_replay_across_unequal_multidimensional_fragments() {
        let p = problem();
        let mut successes = 0;
        for seed in 1..100 {
            let mut s = search(&p);
            s.rng = Rng(seed);
            let mut all: Vec<_> = (0..9).collect();
            s.rng.shuffle(&mut all);
            s.routes = vec![all[..6].to_vec(), all[6..8].to_vec(), all[8..].to_vec()];
            for r in 0..3 {
                s.refresh(r);
            }
            s.settings.cross_length = 24;
            let original = s.routes.clone();
            let before = s.cost;
            for root in 0..9 {
                if s.long_cross(root) {
                    assert!(s.cost < before - EPS);
                    check(&s);
                    successes += 1;
                    s.rollback();
                    assert_eq!(s.routes, original);
                    check(&s);
                    break;
                }
            }
        }
        assert!(successes > 80);
    }
    #[test]
    fn bounded_integer_square_root_rounding_matches_canonical_hypot_near_half_boundaries() {
        for m in 1u64..1024 {
            let q = (m * m) as f64;
            let y = m as f64;
            assert_eq!((q * q + y * y).sqrt().round(), q.hypot(y).round());
            assert_eq!(
                f64::from(((q * q + y * y).sqrt() + 0.5) as u32),
                q.hypot(y).round()
            );
            assert_eq!((q * q + y * y).sqrt().round(), q);
            let x = q - 1.;
            assert_eq!((x * x + y * y).sqrt().round(), x.hypot(y).round());
            assert_eq!(
                f64::from(((x * x + y * y).sqrt() + 0.5) as u32),
                x.hypot(y).round()
            );
            assert_eq!((x * x + y * y).sqrt().round(), q);
        }
        let mut rng = Rng(8763);
        for _ in 0..250000 {
            let x = (rng.pick(740000) as i64 - 370000) as f64;
            let y = (rng.pick(740000) as i64 - 370000) as f64;
            assert_eq!((x * x + y * y).sqrt().round(), x.hypot(y).round());
        }
    }
    fn problem() -> Problem {
        serde_json::from_value(serde_json::json!({
            "locations":(0..10).map(|i|format!("p{i}")).collect::<Vec<_>>(),"resources":["kg","volume"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0,0],[10.2,1.8],[-11.7,4.1],[0.9,-17.2],[12.8,6.4],[8.4,-10.9],[-7.8,9.4],[21.4,-3.2],[-18.1,-10.6],[6.3,5.7]],"speed_mps":1,"distance_rounding_m":0.1},
            "vehicles":(0..3).map(|i|serde_json::json!({"id":format!("v{i}"),"start":0,"end":0,"shift":{"start_s":0,"end_s":100000},"capacity":[10,10]})).collect::<Vec<_>>(),
            "jobs":(1..10).map(|i|serde_json::json!({"id":format!("j{i}"),"initial_load":[1.1,0.5],"activities":[{"id":"d","kind":"delivery","load_change":[-1.1,-0.5],"places":[{"location":i,"service_s":0,"windows":[{"start_s":0,"end_s":100000}]}]}]})).collect::<Vec<_>>(),
            "objective":{"per_distance_m":2.3,"per_vehicle":37}
        })).unwrap()
    }
    fn search(p: &Problem) -> Search<'_> {
        search_mode::<false>(p)
    }
    fn search_mode<const P: bool>(p: &Problem) -> Search<'_, P> {
        let mut s = Search::<P> {
            p,
            net: Network::new(p),
            loc: (1..10).collect(),
            demand: vec![[1.1, 0.5, 0., 0.]; 9],
            cap: [10., 10., 0., 0.],
            neighbors: (0..9)
                .map(|j| (0..9).filter(|&k| k != j).collect())
                .collect(),
            routes: vec![vec![0, 3, 6], vec![1, 4, 7], vec![2, 5, 8]],
            loads: vec![[0.; D]; 3],
            costs: vec![0.; 3],
            owner: vec![NONE; 9],
            pos: vec![0; 9],
            snapshot: vec![],
            saved: vec![false; 3],
            active: vec![],
            active_mark: vec![false; 9],
            cost: 0.,
            rng: Rng(129),
            stats: Stats::default(),
            settings: Settings::default(),
            points: if let TravelData::SyntheticEuclidean { coordinates_m, .. } = &p.travel {
                (1..10)
                    .chain(std::iter::once(0))
                    .map(|i| coordinates_m[i])
                    .collect()
            } else {
                unreachable!()
            },
            integer_geometry: false,
            deadline: Instant::now() + std::time::Duration::from_secs(5),
            penalty: 0.,
            overload: 0.,
            inverse_cap: [0.1, 0.1, 0., 0.],
            enabled_routes: vec![true; 3],
            route_versions: vec![0; 3],
            saved_versions: vec![0; 3],
            version_counter: 0,
            pair_versions: HashMap::new(),
        };
        for r in 0..3 {
            s.refresh(r);
        }
        s
    }
    fn check(s: &Search<'_>) {
        let mut seen = Vec::new();
        let mut sum = 0.;
        for (v, r) in s.routes.iter().enumerate() {
            for (i, &j) in r.iter().enumerate() {
                seen.push(j);
                assert_eq!(s.owner[j], v);
                assert_eq!(s.pos[j], i);
            }
            let stops: Vec<_> = r.iter().map(|&job| StopRef { job, activity: 0 }).collect();
            let route = schedule(s.p, &s.net, v, &stops, None).unwrap();
            assert!((route.objective_cost - s.costs[v]).abs() < EPS);
            sum += route.objective_cost;
        }
        seen.sort_unstable();
        assert_eq!(seen, (0..9).collect::<Vec<_>>());
        assert!((sum - s.cost).abs() < EPS);
    }
    #[test]
    fn every_small_block_algebra_and_transaction_matches_canonical_replay() {
        let p = problem();
        let mut accepted = 0;
        for r in 0..3 {
            for offset in 1..3 {
                for i in 0..3 {
                    for z in 0..3 {
                        for na in 1..=3 {
                            for nb in 0..=3 {
                                let mut s = search(&p);
                                let before = s.routes.clone();
                                let cost = s.cost;
                                if s.blocks(r, i, (r + offset) % 3, z, na, nb) {
                                    accepted += 1;
                                    assert!(s.cost < cost - EPS);
                                    check(&s);
                                    s.rollback();
                                    assert_eq!(s.routes, before);
                                    check(&s);
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(accepted > 30);
    }
    #[test]
    fn fixed_order_split_matches_every_up_to_three_route_cut_combination() {
        let mut p = problem();
        for v in &mut p.vehicles {
            v.capacity[0] = 4.5;
        }
        let mut s = search(&p);
        s.cap[0] = 4.5;
        let mut tour: Vec<_> = (0..9).collect();
        for _ in 0..120 {
            s.rng.shuffle(&mut tour);
            let pieces = s.split_order(&tour, 3).unwrap();
            assert_eq!(pieces.concat(), tour);
            let actual: f64 = pieces.iter().map(|r| s.route_cost(r)).sum();
            let mut oracle = f64::INFINITY;
            for a in 0..=9 {
                for b in a..=9 {
                    let split = [&tour[..a], &tour[a..b], &tour[b..]];
                    if split.iter().all(|r| {
                        (0..D).all(|d| {
                            r.iter().map(|&j| s.demand[j][d]).sum::<f64>() <= s.cap[d] + EPS
                        })
                    }) {
                        oracle = oracle.min(split.iter().map(|r| s.route_cost(r)).sum());
                    }
                }
            }
            assert!((actual - oracle).abs() < EPS);
        }
    }
    #[test]
    fn random_local_moves_and_rollbacks_preserve_exact_coverage_load_and_cost() {
        let p = problem();
        let mut s = search(&p);
        let mut accepted = 0;
        let mut cycles = 0;
        for iteration in 0..5000 {
            s.stats.iterations = iteration;
            let j = s.rng.pick(9);
            let before = s.routes.clone();
            let cost = s.cost;
            if s.improve_vertex(j, 8) {
                accepted += 1;
                assert!(s.cost < cost - EPS);
                check(&s);
                if iteration % 3 == 0 {
                    s.rollback();
                    assert_eq!(s.routes, before);
                } else {
                    s.commit();
                }
                check(&s);
            }
            if iteration % 5 == 0 {
                let before = s.cost;
                if s.cycle(j) {
                    cycles += 1;
                    assert!(s.cost < before - EPS);
                    check(&s);
                    s.commit();
                }
            }
            if iteration % 31 == 0 {
                let j = s.rng.pick(9);
                let removed = s.ruin(j, 4, false);
                for j in removed {
                    let (_, r, at) = s.insertion(j).unwrap();
                    s.insert(j, r, at);
                }
                check(&s);
                let mut jobs: Vec<_> = (0..9).collect();
                s.rng.shuffle(&mut jobs);
                for r in 0..3 {
                    s.routes[r] = jobs[r * 3..r * 3 + 3].to_vec();
                    s.refresh(r);
                }
                s.commit();
                check(&s);
                if iteration % 2 == 0 {
                    s.rollback();
                } else {
                    s.commit();
                }
                check(&s);
            }
        }
        assert!(accepted > 100);
        assert!(cycles > 0);
    }
    #[test]
    fn adjacent_strings_and_four_route_repartition_replay_complete_then_rollback() {
        let p = problem();
        for seed in 1..20 {
            let mut s = search(&p);
            s.rng = Rng(seed);
            let original = s.routes.clone();
            s.settings.stronger_strings = seed % 2 == 0;
            let removed = s.strings(0);
            for j in removed {
                let (_, r, at) = s.insertion(j).unwrap();
                s.insert(j, r, at);
            }
            check(&s);
            s.rollback();
            assert_eq!(s.routes, original);
            check(&s);
            assert!(s.repartition(0, Instant::now() + std::time::Duration::from_secs(1)));
            check(&s);
            s.rollback();
            assert_eq!(s.routes, original);
            check(&s);
        }
    }
}
