//! Original localized CVRP iterated search. Mechanisms and negative trials are
//! recorded in research/competitive-round4-large.md. No third-party code used.
use crate::{model::*, schedule::schedule, spatial::KdTree, travel::Network};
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
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub neighbors: usize,
    pub temperature_factor: f64,
    pub strings: bool,
    pub repartition: bool,
    pub stronger_strings: bool,
    pub cycles: bool,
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

struct Search<'a> {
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
}

impl<'a> Search<'a> {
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
            self.snapshot.push((r, self.routes[r].clone()));
        }
    }
    fn refresh(&mut self, r: usize) {
        self.cost -= self.costs[r];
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
    }
    fn rollback(&mut self) {
        let snapshots = std::mem::take(&mut self.snapshot);
        for (r, route) in snapshots {
            self.routes[r] = route;
            self.refresh(r);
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
                if !self.fits(r, j) {
                    continue;
                }
                if self.routes[r].is_empty() {
                    let c = 2. * self.edge(NONE, j) + self.p.objective.per_vehicle;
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
                    let c = self.edge(before, j) + self.edge(j, after) - self.edge(before, after);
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
        if (0..D).any(|d| {
            self.loads[r][d] - da[d] + db[d] > self.cap[d] + EPS
                || self.loads[s][d] - db[d] + da[d] > self.cap[d] + EPS
        }) {
            return false;
        }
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
        if fwd_a.min(rev_a) + new_b - old_a - old_b + fixed >= -EPS {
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
            if self.fits(s, j) {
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
            if (0..D).all(|d| {
                self.loads[r][d] - self.demand[j][d] + self.demand[k][d] <= self.cap[d] + EPS
                    && self.loads[s][d] - self.demand[k][d] + self.demand[j][d] <= self.cap[d] + EPS
            }) {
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
    fn local(&mut self, deadline: Instant, wide: bool) {
        self.rng.shuffle(&mut self.active);
        let width = if wide {
            48
        } else {
            self.settings.neighbors.clamp(1, 64)
        };
        for pass in 0..2 {
            let mut changed = false;
            let mut ix = 0;
            while ix < self.active.len() {
                if ix % 64 == 0 && Instant::now() >= deadline {
                    return;
                }
                let j = self.active[ix];
                changed |= self.improve_vertex(j, width);
                ix += 1;
            }
            if !changed || pass == 1 {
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
    let mut s = Search {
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
    };
    for r in 0..m {
        s.refresh(r);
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
    let mut stagnant = 0;
    while Instant::now() < deadline && s.stats.iterations < p.config.max_iterations {
        s.stats.iterations += 1;
        let iteration = s.stats.iterations;
        let seed = s.rng.pick(n);
        let current = s.cost;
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
        if settings.cycles && iteration % 8 == 0 && Instant::now() < deadline {
            s.cycle(seed);
        }
        if s.cost < best_cost - EPS {
            best_cost = s.cost;
            best = s.routes.clone();
            s.stats.improvements += 1;
            stagnant = 0;
        } else {
            stagnant += 1;
        }
        let progress = (started.elapsed().as_secs_f64() / total).min(1.);
        let factor = if settings.temperature_factor.is_finite() && settings.temperature_factor > 0.
        {
            settings.temperature_factor
        } else {
            0.8
        };
        let temp = mean_arc * factor * (0.015f64).powf(progress);
        if s.cost <= current + EPS || s.rng.unit() < ((current - s.cost) / temp.max(1e-9)).exp() {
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
        let mut s = Search {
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
