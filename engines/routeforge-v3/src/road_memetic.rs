//! Original directed CVRP iterated population search.
//!
//! Capacity-infeasible trajectories are private. A conservative all-orders
//! clock certificate permits constant-time route deltas; publication always
//! uses the full canonical scheduler and preserves the incumbent job multiset.
use crate::{model::*, schedule::schedule, static_search, travel::Network};
use serde::Serialize;
use std::time::Instant;

const NONE: usize = usize::MAX;
const DIMS: usize = 4;

#[derive(Default, Debug, Clone, Serialize)]
pub struct Stats {
    pub supported: bool,
    pub clock_certified: bool,
    pub evaluations: usize,
    pub moves: usize,
    pub descents: usize,
    pub offspring: usize,
    pub feasible: usize,
    pub improvements: usize,
    pub rejected_replays: usize,
    pub repairs: usize,
    pub repaired_feasible: usize,
    pub initial: f64,
    pub best: f64,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Config {
    pub neighbours: usize,
    pub population: usize,
    pub swap_star: bool,
    pub crossover: bool,
    pub penalty_scale: f64,
    pub late_acceptance: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            neighbours: 32,
            population: 8,
            swap_star: true,
            crossover: true,
            penalty_scale: 1.,
            late_acceptance: false,
        }
    }
}

struct Data {
    n: usize,
    d: Vec<f64>,
    q: Vec<[f64; DIMS]>,
    cap: [f64; DIMS],
    dims: usize,
    fixed: f64,
    near: Vec<Vec<usize>>,
    penalty_base: f64,
}
impl Data {
    #[inline]
    fn edge(&self, a: usize, b: usize) -> f64 {
        self.d[a * (self.n + 1) + b]
    }
    #[inline]
    fn excess(&self, q: [f64; DIMS]) -> f64 {
        (0..self.dims)
            .map(|k| (q[k] - self.cap[k]).max(0.) / self.cap[k].max(1.))
            .sum()
    }
    fn route(&self, nodes: Vec<usize>) -> R {
        let mut r = R {
            nodes,
            q: [0.; DIMS],
            distance: 0.,
            reversal: vec![],
            prefix: vec![],
        };
        r.refresh(self);
        r
    }
    fn build(p: &Problem, deadline: Instant, cfg: Config) -> Option<Self> {
        if !supports(p) {
            return None;
        }
        let first = p.vehicles.first()?;
        let n = p.jobs.len();
        let mut loc: Vec<_> = p
            .jobs
            .iter()
            .map(|j| j.activities[0].places[0].location)
            .collect();
        loc.push(first.start);
        let net = Network::new(p);
        let mut d = vec![0.; (n + 1) * (n + 1)];
        let mut longest: f64 = 0.;
        for (a, &la) in loc.iter().enumerate() {
            if Instant::now() >= deadline {
                return None;
            }
            for (b, &lb) in loc.iter().enumerate() {
                let (dist, dur) = net.base(la, lb)?;
                if !dist.is_finite() || !dur.is_finite() {
                    return None;
                }
                d[a * (n + 1) + b] = dist * p.objective.per_distance_m;
                longest = longest.max(dur);
            }
        }
        let service: f64 = p
            .jobs
            .iter()
            .map(|j| j.activities[0].places[0].service_s)
            .sum();
        // Even a route containing every job uses no more than n+1 arcs. This
        // certificate remains sound on nonmetric, asymmetric road matrices.
        if longest * (n + 1) as f64 + service > first.shift.end_s - first.shift.start_s + EPS {
            return None;
        }
        d[n * (n + 1) + n] = 0.; // empty virtual route has no travelled depot self-loop
        let mut q = vec![[0.; DIMS]; n];
        for (j, values) in q.iter_mut().enumerate() {
            for (k, x) in values.iter_mut().enumerate().take(p.resources.len()) {
                *x = p.jobs[j].initial(k);
            }
        }
        let mut cap = [0.; DIMS];
        cap[..p.resources.len()].copy_from_slice(&first.capacity);
        let mut data = Self {
            n,
            d,
            q,
            cap,
            dims: p.resources.len(),
            fixed: p.objective.per_vehicle,
            near: vec![vec![]; n],
            penalty_base: 0.,
        };
        let k = cfg.neighbours.max(1).min(n - 1);
        for u in 0..n {
            if Instant::now() >= deadline {
                return None;
            }
            let mut row: Vec<_> = (0..n).filter(|&v| u != v).collect();
            // Union of useful incoming and outgoing arcs: one-way streets do
            // not disappear merely because the reverse direction is costly.
            let rank = |v| data.edge(u, v).min(data.edge(v, u));
            if row.len() > k {
                row.select_nth_unstable_by(k, |&a, &b| rank(a).total_cmp(&rank(b)).then(a.cmp(&b)));
            }
            row.truncate(k);
            row.sort_unstable_by(|&a, &b| rank(a).total_cmp(&rank(b)).then(a.cmp(&b)));
            data.penalty_base += rank(row[0]);
            data.near[u] = row;
        }
        // Normalized excess is multiplied by a complete-route distance scale.
        data.penalty_base =
            (data.penalty_base / n as f64).max(1.) * (n as f64 / p.vehicles.len() as f64).max(1.);
        Some(data)
    }
}

/// Cheap structural classifier. The all-orders clock proof is evaluated while
/// copying matrix arcs in `improve`; failure leaves the incumbent untouched.
/// Validation precedes every job-place index and fixed-size load-array copy.
pub fn supports(p: &Problem) -> bool {
    let Some(first) = p.vehicles.first() else {
        return false;
    };
    let n = p.jobs.len();
    (2..=2500).contains(&n)
        && p.validate().is_ok()
        && static_search::supports(p)
        && matches!(p.travel, TravelData::Matrix { .. })
        && p.objective.per_distance_m > EPS
        && p.objective.per_duration_s == 0.
        && p.objective.per_fuel_l == 0.
        && !p.resources.is_empty()
        && p.resources.len() <= DIMS
        && first.capacity.iter().all(|&x| x > 0.)
        && p.vehicles.iter().all(|v| {
            v.start == first.start
                && v.end == first.start
                && v.capacity == first.capacity
                && v.shift == first.shift
                && !v.fixed_start
                && v.max_stops.is_none()
                && v.max_distance_m.is_none()
                && v.max_places.is_none_or(|x| x >= n)
                && v.max_route_duration_s
                    .is_none_or(|x| x >= v.shift.end_s - v.shift.start_s)
        })
        && p.jobs.iter().all(|j| {
            j.passenger_group.is_none()
                && j.activities[0].kind == ActivityKind::Delivery
                && j.activities[0].places[0].windows[0].start_s <= first.shift.start_s
                && j.activities[0].places[0].windows[0].end_s >= first.shift.end_s
        })
}

#[derive(Clone)]
struct R {
    nodes: Vec<usize>,
    q: [f64; DIMS],
    distance: f64,
    reversal: Vec<f64>,
    prefix: Vec<[f64; DIMS]>,
}
impl R {
    fn refresh(&mut self, d: &Data) {
        self.q = [0.; DIMS];
        self.distance = 0.;
        self.reversal.clear();
        self.reversal.push(0.);
        self.prefix.clear();
        self.prefix.push([0.; DIMS]);
        let mut prev = d.n;
        for (i, &u) in self.nodes.iter().enumerate() {
            self.distance += d.edge(prev, u);
            for k in 0..d.dims {
                self.q[k] += d.q[u][k];
            }
            self.prefix.push(self.q);
            if i > 0 {
                self.reversal
                    .push(self.reversal[i - 1] + d.edge(u, prev) - d.edge(prev, u));
            }
            prev = u;
        }
        if !self.nodes.is_empty() {
            self.distance += d.edge(prev, d.n) + d.fixed;
        }
    }
    #[inline]
    fn before(&self, i: usize, depot: usize) -> usize {
        if i == 0 { depot } else { self.nodes[i - 1] }
    }
    #[inline]
    fn after(&self, i: usize, depot: usize) -> usize {
        self.nodes.get(i).copied().unwrap_or(depot)
    }
}
#[derive(Clone)]
struct S {
    routes: Vec<R>,
    cost: f64,
    excess: f64,
}
impl S {
    fn refresh(&mut self, d: &Data) {
        self.cost = self.routes.iter().map(|r| r.distance).sum();
        self.excess = self.routes.iter().map(|r| d.excess(r.q)).sum();
    }
    fn score(&self, penalty: f64) -> f64 {
        self.cost + self.excess * penalty
    }
    fn feasible(&self) -> bool {
        self.excess < 1e-9
    }
}
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn pick(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
    fn shuffle<T>(&mut self, list: &mut [T]) {
        for i in (1..list.len()).rev() {
            let j = self.pick(i + 1);
            list.swap(i, j);
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Relocate(usize, usize, usize, usize, usize),
    Swap(usize, usize, usize, usize),
    Exchange(usize, usize, usize, usize, usize, usize),
    Reverse(usize, usize, usize),
    Tails(usize, usize, usize, usize),
    Star(usize, usize, usize, usize, usize, usize),
}
#[derive(Clone, Copy)]
struct Move {
    score: f64,
    kind: Kind,
}

fn altered_load(mut base: [f64; DIMS], remove: [f64; DIMS], insert: [f64; DIMS]) -> [f64; DIMS] {
    for k in 0..DIMS {
        base[k] += insert[k] - remove[k];
    }
    base
}
#[inline]
fn insertion(d: &Data, r: &R, u: usize, gap: usize) -> f64 {
    let a = r.before(gap, d.n);
    let b = r.after(gap, d.n);
    d.edge(a, u) + d.edge(u, b) - d.edge(a, b) + if r.nodes.is_empty() { d.fixed } else { 0. }
}
#[inline]
fn removal(d: &Data, r: &R, i: usize) -> f64 {
    let u = r.nodes[i];
    let a = r.before(i, d.n);
    let b = r.after(i + 1, d.n);
    d.edge(a, b) - d.edge(a, u) - d.edge(u, b) - if r.nodes.len() == 1 { d.fixed } else { 0. }
}
fn commit(d: &Data, s: &mut S, mv: Kind) {
    let (a, b) = match mv {
        Kind::Relocate(a, i, len, b, gap) => {
            let block: Vec<_> = s.routes[a].nodes.drain(i..i + len).collect();
            let at = if a == b && gap > i { gap - len } else { gap };
            s.routes[b].nodes.splice(at..at, block);
            (a, b)
        }
        Kind::Swap(a, i, b, j) => {
            let u = s.routes[a].nodes[i];
            s.routes[a].nodes[i] = s.routes[b].nodes[j];
            s.routes[b].nodes[j] = u;
            (a, b)
        }
        Kind::Exchange(a, i, x, b, j, y) => {
            let left: Vec<_> = s.routes[a].nodes.drain(i..i + x).collect();
            let right: Vec<_> = s.routes[b].nodes.drain(j..j + y).collect();
            s.routes[a].nodes.splice(i..i, right);
            s.routes[b].nodes.splice(j..j, left);
            (a, b)
        }
        Kind::Reverse(a, i, j) => {
            s.routes[a].nodes[i..=j].reverse();
            (a, a)
        }
        Kind::Tails(a, i, b, j) => {
            let x = s.routes[a].nodes.split_off(i);
            let y = s.routes[b].nodes.split_off(j);
            s.routes[a].nodes.extend(y);
            s.routes[b].nodes.extend(x);
            (a, b)
        }
        Kind::Star(a, i, b, j, ga, gb) => {
            let u = s.routes[a].nodes.remove(i);
            let v = s.routes[b].nodes.remove(j);
            s.routes[a]
                .nodes
                .insert(if ga > i { ga - 1 } else { ga }, v);
            s.routes[b]
                .nodes
                .insert(if gb > j { gb - 1 } else { gb }, u);
            (a, b)
        }
    };
    s.routes[a].refresh(d);
    if a != b {
        s.routes[b].refresh(d);
    }
    s.refresh(d);
}

fn descent(
    d: &Data,
    s: &mut S,
    penalty: f64,
    rng: &mut Random,
    deadline: Instant,
    stats: &mut Stats,
) {
    stats.descents += 1;
    let mut owner = vec![NONE; d.n];
    let mut pos = vec![0; d.n];
    let mut versions = vec![1usize; s.routes.len()];
    let mut tested = vec![0usize; d.n];
    let mut clock = 1usize;
    let reindex = |s: &S, owner: &mut [usize], pos: &mut [usize]| {
        for (a, r) in s.routes.iter().enumerate() {
            for (i, &u) in r.nodes.iter().enumerate() {
                owner[u] = a;
                pos[u] = i;
            }
        }
    };
    reindex(s, &mut owner, &mut pos);
    let mut order: Vec<_> = (0..d.n).collect();
    for _pass in 0..200 {
        if Instant::now() >= deadline {
            return;
        }
        rng.shuffle(&mut order);
        let mut changed = false;
        for &u in &order {
            if Instant::now() >= deadline {
                return;
            }
            let a = owner[u];
            let i = pos[u];
            let ra = &s.routes[a];
            let alen = ra.nodes.len();
            let previous_test = tested[u];
            tested[u] = clock;
            let mut best: Option<Move> = None;
            let mut consider = |delta: f64, kind: Kind| {
                stats.evaluations += 1;
                if delta < -1e-7 && best.is_none_or(|b| delta < b.score) {
                    best = Some(Move { score: delta, kind });
                }
            };
            if let Some(b) = s.routes.iter().position(|r| r.nodes.is_empty()) {
                for len in 1..=3.min(alen - i) {
                    let before = ra.before(i, d.n);
                    let last = ra.nodes[i + len - 1];
                    let after = ra.after(i + len, d.n);
                    let q = altered_load(ra.prefix[i + len], ra.prefix[i], [0.; DIMS]);
                    let delta = d.edge(before, after) - d.edge(before, u) - d.edge(last, after)
                        + d.edge(d.n, u)
                        + d.edge(last, d.n)
                        + d.fixed
                        - if alen == len { d.fixed } else { 0. };
                    let cap = penalty
                        * (d.excess(altered_load(ra.q, q, [0.; DIMS])) + d.excess(q)
                            - d.excess(ra.q));
                    consider(delta + cap, Kind::Relocate(a, i, len, b, 0));
                }
            }
            for &v in &d.near[u] {
                let b = owner[v];
                let j = pos[v];
                let rb = &s.routes[b];
                if versions[a].max(versions[b]) <= previous_test {
                    continue;
                }
                if a == b {
                    let lo = i.min(j);
                    let hi = i.max(j);
                    if lo < hi {
                        let before = ra.before(lo, d.n);
                        let after = ra.after(hi + 1, d.n);
                        let delta = d.edge(before, ra.nodes[hi]) + d.edge(ra.nodes[lo], after)
                            - d.edge(before, ra.nodes[lo])
                            - d.edge(ra.nodes[hi], after)
                            + ra.reversal[hi]
                            - ra.reversal[lo];
                        consider(delta, Kind::Reverse(a, lo, hi));
                    }
                }
                for len in 1..=3.min(alen - i) {
                    let last = ra.nodes[i + len - 1];
                    let before = ra.before(i, d.n);
                    let after = ra.after(i + len, d.n);
                    let remove = d.edge(before, after)
                        - d.edge(before, u)
                        - d.edge(last, after)
                        - if alen == len { d.fixed } else { 0. };
                    let mut q = [0.; DIMS];
                    for &node in &ra.nodes[i..i + len] {
                        for (k, x) in q.iter_mut().enumerate().take(d.dims) {
                            *x += d.q[node][k];
                        }
                    }
                    for gap in [j, j + 1] {
                        if a == b && gap >= i && gap <= i + len {
                            continue;
                        }
                        let prev = rb.before(gap, d.n);
                        let next = rb.after(gap, d.n);
                        let add = d.edge(prev, u) + d.edge(last, next) - d.edge(prev, next);
                        let cap = if a == b {
                            0.
                        } else {
                            penalty
                                * (d.excess(altered_load(ra.q, q, [0.; DIMS]))
                                    + d.excess(altered_load(rb.q, [0.; DIMS], q))
                                    - d.excess(ra.q)
                                    - d.excess(rb.q))
                        };
                        consider(remove + add + cap, Kind::Relocate(a, i, len, b, gap));
                    }
                }
                if a != b {
                    let qa = altered_load(ra.q, d.q[u], d.q[v]);
                    let qb = altered_load(rb.q, d.q[v], d.q[u]);
                    let cap =
                        penalty * (d.excess(qa) + d.excess(qb) - d.excess(ra.q) - d.excess(rb.q));
                    let ap = ra.before(i, d.n);
                    let an = ra.after(i + 1, d.n);
                    let bp = rb.before(j, d.n);
                    let bn = rb.after(j + 1, d.n);
                    let delta = d.edge(ap, v) + d.edge(v, an) + d.edge(bp, u) + d.edge(u, bn)
                        - d.edge(ap, u)
                        - d.edge(u, an)
                        - d.edge(bp, v)
                        - d.edge(v, bn);
                    consider(delta + cap, Kind::Swap(a, i, b, j));
                    for x in 1..=2.min(alen - i) {
                        for y in 1..=2.min(rb.nodes.len() - j) {
                            if x == 1 && y == 1 {
                                continue;
                            }
                            let ae = ra.nodes[i + x - 1];
                            let be = rb.nodes[j + y - 1];
                            let an = ra.after(i + x, d.n);
                            let bn = rb.after(j + y, d.n);
                            let qa = altered_load(ra.prefix[i + x], ra.prefix[i], [0.; DIMS]);
                            let qb = altered_load(rb.prefix[j + y], rb.prefix[j], [0.; DIMS]);
                            let cap = penalty
                                * (d.excess(altered_load(ra.q, qa, qb))
                                    + d.excess(altered_load(rb.q, qb, qa))
                                    - d.excess(ra.q)
                                    - d.excess(rb.q));
                            let delta =
                                d.edge(ap, v) + d.edge(be, an) + d.edge(bp, u) + d.edge(ae, bn)
                                    - d.edge(ap, u)
                                    - d.edge(ae, an)
                                    - d.edge(bp, v)
                                    - d.edge(be, bn);
                            consider(delta + cap, Kind::Exchange(a, i, x, b, j, y));
                        }
                    }
                    // Tail exchanges use exact prefix loads; no symmetry is
                    // assumed and both old internal tail orders are retained.
                    {
                        let ta = altered_load(ra.q, ra.prefix[i], [0.; DIMS]);
                        let tb = altered_load(rb.q, rb.prefix[j], [0.; DIMS]);
                        let cap = penalty
                            * (d.excess(altered_load(ra.q, ta, tb))
                                + d.excess(altered_load(rb.q, tb, ta))
                                - d.excess(ra.q)
                                - d.excess(rb.q));
                        consider(
                            d.edge(ap, v) + d.edge(bp, u) - d.edge(ap, u) - d.edge(bp, v) + cap,
                            Kind::Tails(a, i, b, j),
                        );
                    }
                }
            }
            if let Some(mv) = best {
                let (a, b) = match mv.kind {
                    Kind::Relocate(a, _, _, b, _)
                    | Kind::Swap(a, _, b, _)
                    | Kind::Exchange(a, _, _, b, _, _)
                    | Kind::Tails(a, _, b, _)
                    | Kind::Star(a, _, b, _, _, _) => (a, b),
                    Kind::Reverse(a, _, _) => (a, a),
                };
                commit(d, s, mv.kind);
                clock += 1;
                versions[a] = clock;
                versions[b] = clock;
                stats.moves += 1;
                changed = true;
                reindex(s, &mut owner, &mut pos);
            }
        }
        if !changed {
            return;
        }
    }
}

// Exact best insertion in a route after another node is removed. All gaps
// including the new removal bridge are evaluated, rather than assuming that
// the other customer's previous position is best (SWAP*).
#[cfg(test)]
fn star_gap(d: &Data, r: &R, remove: usize, insert: usize) -> (f64, usize) {
    let mut best = (f64::INFINITY, remove);
    for gap in 0..=r.nodes.len() {
        if gap == remove + 1 {
            continue;
        }
        let (a, b) = if gap == remove {
            (r.before(remove, d.n), r.after(remove + 1, d.n))
        } else {
            (r.before(gap, d.n), r.after(gap, d.n))
        };
        let delta = d.edge(a, insert) + d.edge(insert, b) - d.edge(a, b);
        if delta < best.0 {
            best = (delta, gap);
        }
    }
    best
}
fn insertion_top3(d: &Data, r: &R, u: usize) -> [(f64, usize); 3] {
    let mut best = [(f64::INFINITY, 0); 3];
    for gap in 0..=r.nodes.len() {
        let val = insertion(d, r, u, gap);
        if val < best[2].0 {
            best[2] = (val, gap);
            best.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        }
    }
    best
}
fn cached_star_gap(
    d: &Data,
    r: &R,
    remove: usize,
    u: usize,
    top: &[(f64, usize); 3],
) -> (f64, usize) {
    let mut best = (f64::INFINITY, remove);
    for &(cost, gap) in top {
        if gap != remove && gap != remove + 1 && cost < best.0 {
            best = (cost, gap);
        }
    }
    let a = r.before(remove, d.n);
    let b = r.after(remove + 1, d.n);
    let bridge = d.edge(a, u) + d.edge(u, b) - d.edge(a, b);
    if bridge < best.0 {
        best = (bridge, remove);
    }
    best
}
fn star_descent(
    d: &Data,
    s: &mut S,
    penalty: f64,
    rng: &mut Random,
    deadline: Instant,
    stats: &mut Stats,
) {
    let mut pairs = vec![];
    for a in 0..s.routes.len() {
        for b in a + 1..s.routes.len() {
            pairs.push((a, b));
        }
    }
    rng.shuffle(&mut pairs);
    for (a, b) in pairs {
        if Instant::now() >= deadline {
            return;
        }
        let ra = &s.routes[a];
        let rb = &s.routes[b];
        let mut best: Option<Move> = None;
        if ra.nodes.is_empty() || rb.nodes.is_empty() {
            continue;
        }
        let into_b: Vec<_> = ra.nodes.iter().map(|&u| insertion_top3(d, rb, u)).collect();
        let into_a: Vec<_> = rb.nodes.iter().map(|&v| insertion_top3(d, ra, v)).collect();
        for (i, &u) in ra.nodes.iter().enumerate() {
            for (j, &v) in rb.nodes.iter().enumerate() {
                // Route-pair search is exact over all cross-route node pairs.
                let cap = penalty
                    * (d.excess(altered_load(ra.q, d.q[u], d.q[v]))
                        + d.excess(altered_load(rb.q, d.q[v], d.q[u]))
                        - d.excess(ra.q)
                        - d.excess(rb.q));
                let (ca, ga) = cached_star_gap(d, ra, i, v, &into_a[j]);
                let (cb, gb2) = cached_star_gap(d, rb, j, u, &into_b[i]);
                let delta = removal(d, ra, i) + removal(d, rb, j) + ca + cb + cap;
                stats.evaluations += 1;
                if delta < -1e-7 && best.is_none_or(|x| delta < x.score) {
                    best = Some(Move {
                        score: delta,
                        kind: Kind::Star(a, i, b, j, ga, gb2),
                    });
                }
            }
        }
        if let Some(mv) = best {
            commit(d, s, mv.kind);
            stats.moves += 1;
        }
    }
}

fn insert_missing(
    d: &Data,
    s: &mut S,
    missing: &mut [usize],
    penalty: f64,
    rng: &mut Random,
    noise: f64,
    deadline: Instant,
) -> bool {
    rng.shuffle(missing);
    for &u in missing.iter() {
        if Instant::now() >= deadline {
            return false;
        }
        let mut best = (f64::INFINITY, 0, 0);
        for (a, r) in s.routes.iter().enumerate() {
            let cap = penalty * (d.excess(altered_load(r.q, [0.; DIMS], d.q[u])) - d.excess(r.q));
            for gap in 0..=r.nodes.len() {
                let delta = insertion(d, r, u, gap) + cap;
                let perturbed = delta + noise * (rng.next() % 10000) as f64 / 10000.;
                if perturbed < best.0 {
                    best = (perturbed, a, gap);
                }
            }
        }
        s.routes[best.1].nodes.insert(best.2, u);
        s.routes[best.1].refresh(d);
    }
    s.refresh(d);
    true
}
fn shake(
    d: &Data,
    s: &mut S,
    strength: usize,
    penalty: f64,
    rng: &mut Random,
    deadline: Instant,
) -> bool {
    let mut owner = vec![0; d.n];
    for (a, r) in s.routes.iter().enumerate() {
        for &u in &r.nodes {
            owner[u] = a;
        }
    }
    let seed = rng.pick(d.n);
    let mut removed = vec![seed];
    if rng.pick(4) == 0 {
        let a = owner[seed];
        removed = s.routes[a].nodes.clone();
        for &v in &d.near[seed] {
            if removed.len() >= strength {
                break;
            }
            if !removed.contains(&v) {
                removed.push(v);
            }
        }
    } else {
        for &v in &d.near[seed] {
            if removed.len() >= strength {
                break;
            }
            removed.push(v);
        }
        while removed.len() < strength.min(d.n) {
            let v = rng.pick(d.n);
            if !removed.contains(&v) {
                removed.push(v);
            }
        }
    }
    let mut marked = vec![false; d.n];
    for &u in &removed {
        marked[u] = true;
    }
    for r in &mut s.routes {
        r.nodes.retain(|&u| !marked[u]);
        r.refresh(d);
    }
    s.refresh(d);
    let noise = if rng.pick(3) == 0 {
        d.penalty_base * 0.15
    } else {
        0.
    };
    insert_missing(d, s, &mut removed, penalty, rng, noise, deadline)
}
fn crossover(
    d: &Data,
    a: &S,
    b: &S,
    penalty: f64,
    rng: &mut Random,
    deadline: Instant,
) -> Option<S> {
    let mut chosen = vec![false; d.n];
    let mut routes = vec![];
    let mut order: Vec<_> = (0..a.routes.len()).collect();
    rng.shuffle(&mut order);
    let keep = (a.routes.len() / 3) + rng.pick((a.routes.len() / 3).max(1));
    for &i in &order[..keep] {
        for &u in &a.routes[i].nodes {
            chosen[u] = true;
        }
        routes.push(a.routes[i].clone());
    }
    let mut missing = vec![];
    for r in &b.routes {
        let seq: Vec<_> = r.nodes.iter().copied().filter(|&u| !chosen[u]).collect();
        if seq.is_empty() {
            continue;
        }
        if routes.len() < a.routes.len() {
            routes.push(d.route(seq));
        } else {
            missing.extend(seq);
        }
    }
    while routes.len() < a.routes.len() {
        routes.push(d.route(vec![]));
    }
    let mut s = S {
        routes,
        cost: 0.,
        excess: 0.,
    };
    s.refresh(d);
    if insert_missing(d, &mut s, &mut missing, penalty, rng, 0., deadline) {
        Some(s)
    } else {
        None
    }
}

/// Improve a complete fleet-indexed incumbent. Only exact canonical schedules
/// with the same job set and strictly lower true objective replace its routes.
pub fn improve(
    p: &Problem,
    routes: &mut [Route],
    deadline: Instant,
    seed: u64,
    cfg: Config,
) -> Stats {
    let mut stats = Stats::default();
    if routes.len() != p.vehicles.len()
        || Instant::now() >= deadline
        || !cfg.penalty_scale.is_finite()
        || cfg.penalty_scale <= 0.
    {
        return stats;
    }
    let Some(d) = Data::build(p, deadline, cfg) else {
        return stats;
    };
    let mut seen = vec![false; d.n];
    for (v, r) in routes.iter().enumerate() {
        if r.vehicle_id != p.vehicles[v].id {
            return stats;
        }
        for s in &r.stops {
            if s.job >= d.n || s.activity != 0 || seen[s.job] {
                return stats;
            }
            seen[s.job] = true;
        }
    }
    if seen.iter().any(|&x| !x) {
        return stats;
    }
    let initial = S {
        routes: routes
            .iter()
            .map(|r| d.route(r.stops.iter().map(|s| s.job).collect()))
            .collect(),
        cost: 0.,
        excess: 0.,
    };
    let mut best = initial;
    best.refresh(&d);
    if !best.feasible() {
        return stats;
    }
    stats.supported = true;
    stats.clock_certified = true;
    stats.initial = best.cost;
    stats.best = best.cost;
    let mut pool = vec![best.clone()];
    let mut current = best.clone();
    let mut rng = Random(seed.max(1));
    let mut accepted = best.clone();
    let mut history = vec![(best.cost, best.excess); 64];
    let mut penalty = d.penalty_base * cfg.penalty_scale;
    let mut feasible_count = 0;
    let mut stagnation = 0;
    while Instant::now() < deadline {
        descent(&d, &mut current, penalty, &mut rng, deadline, &mut stats);
        if cfg.swap_star && Instant::now() < deadline {
            star_descent(&d, &mut current, penalty, &mut rng, deadline, &mut stats);
            descent(&d, &mut current, penalty, &mut rng, deadline, &mut stats);
        }
        if !current.feasible() && rng.pick(2) == 0 && Instant::now() < deadline {
            stats.repairs += 1;
            let mut repaired = current.clone();
            descent(
                &d,
                &mut repaired,
                penalty * 10.,
                &mut rng,
                deadline,
                &mut stats,
            );
            if repaired.feasible() {
                stats.repaired_feasible += 1;
                current = repaired;
            }
        }
        stats.offspring += 1;
        if current.feasible() {
            stats.feasible += 1;
            feasible_count += 1;
            if current.cost < best.cost - 1e-6 {
                best = current.clone();
                stats.improvements += 1;
                stats.best = best.cost;
                stagnation = 0;
            } else {
                stagnation += 1;
            }
        } else {
            stagnation += 1;
        }
        if stats.offspring % 8 == 0 {
            penalty *= if feasible_count >= 3 { 0.8 } else { 1.25 };
            penalty = penalty.clamp(d.penalty_base * 0.2, d.penalty_base * 200.);
            feasible_count = 0;
        }
        pool.push(current.clone());
        pool.sort_unstable_by(|a, b| a.score(penalty).total_cmp(&b.score(penalty)));
        pool.dedup_by(|a, b| (a.cost - b.cost).abs() < 1e-6 && (a.excess - b.excess).abs() < 1e-9);
        pool.truncate(cfg.population.max(2));
        if Instant::now() >= deadline {
            break;
        }
        if cfg.late_acceptance {
            let idx = stats.offspring % history.len();
            let old = history[idx].0 + history[idx].1 * penalty;
            if current.score(penalty) < accepted.score(penalty) - 1e-7
                || current.score(penalty) < old - 1e-7
            {
                accepted = current.clone();
            }
            if accepted.score(penalty) < old {
                history[idx] = (accepted.cost, accepted.excess);
            }
            if stagnation > 200 {
                accepted = best.clone();
                history.fill((best.cost, best.excess));
                stagnation = 0;
            }
            current = accepted.clone();
        } else {
            current = if rng.pick(3) == 0 {
                best.clone()
            } else {
                pool[rng.pick(pool.len())].clone()
            };
        }
        if cfg.crossover && pool.len() > 1 && rng.pick(4) == 0 {
            let other = rng.pick(pool.len());
            if let Some(child) = crossover(&d, &current, &pool[other], penalty, &mut rng, deadline)
            {
                current = child;
            }
        }
        let strength = (8 + rng.pick(25) + (stagnation / 10).min(25)).min(d.n);
        if !shake(&d, &mut current, strength, penalty, &mut rng, deadline) {
            break;
        }
    }
    if best.cost < stats.initial - 1e-6 {
        let net = Network::new(p);
        let replay: Option<Vec<_>> = best
            .routes
            .iter()
            .enumerate()
            .map(|(v, r)| {
                let stops: Vec<_> = r
                    .nodes
                    .iter()
                    .map(|&job| StopRef { job, activity: 0 })
                    .collect();
                schedule(p, &net, v, &stops, None).ok()
            })
            .collect();
        if let Some(replay) = replay
            && replay.iter().map(|r| r.objective_cost).sum::<f64>()
                < routes.iter().map(|r| r.objective_cost).sum::<f64>() - 1e-6
        {
            routes.clone_from_slice(&replay);
        } else {
            stats.rejected_replays += 1;
        }
    }
    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    fn data(n: usize) -> Data {
        let mut d = Data {
            n,
            d: vec![0.; (n + 1) * (n + 1)],
            q: vec![[1., 0., 0., 0.]; n],
            cap: [4., 0., 0., 0.],
            dims: 1,
            fixed: 3.,
            near: vec![vec![]; n],
            penalty_base: 10.,
        };
        for a in 0..=n {
            for b in 0..=n {
                if a != b {
                    d.d[a * (n + 1) + b] = ((a * 19 + b * 7 + a * b * 3) % 31 + 1) as f64;
                }
            }
        }
        d
    }
    #[test]
    fn every_directed_move_delta_matches_complete_recomputation() {
        let d = data(8);
        let mut s = S {
            routes: vec![d.route(vec![0, 1, 2, 3]), d.route(vec![4, 5, 6, 7])],
            cost: 0.,
            excess: 0.,
        };
        s.refresh(&d);
        for a in 0..2 {
            for b in 0..2 {
                for i in 0..4 {
                    for gap in 0..=4 {
                        for len in 1..=2.min(4 - i) {
                            if a == b && gap >= i && gap <= i + len {
                                continue;
                            }
                            let r = &s.routes[a];
                            let t = &s.routes[b];
                            let u = r.nodes[i];
                            let v = r.nodes[i + len - 1];
                            let x = r.before(i, d.n);
                            let y = r.after(i + len, d.n);
                            let z = t.before(gap, d.n);
                            let w = t.after(gap, d.n);
                            let delta = d.edge(x, y) - d.edge(x, u) - d.edge(v, y)
                                + d.edge(z, u)
                                + d.edge(v, w)
                                - d.edge(z, w);
                            let mut next = s.clone();
                            commit(&d, &mut next, Kind::Relocate(a, i, len, b, gap));
                            assert!((next.cost - s.cost - delta).abs() < 1e-9);
                        }
                    }
                }
            }
        }
        for a in 0..2 {
            let r = &s.routes[a];
            for i in 0..4 {
                for j in i + 1..4 {
                    let x = r.before(i, d.n);
                    let y = r.after(j + 1, d.n);
                    let delta = d.edge(x, r.nodes[j]) + d.edge(r.nodes[i], y)
                        - d.edge(x, r.nodes[i])
                        - d.edge(r.nodes[j], y)
                        + r.reversal[j]
                        - r.reversal[i];
                    let mut next = s.clone();
                    commit(&d, &mut next, Kind::Reverse(a, i, j));
                    assert!((next.cost - s.cost - delta).abs() < 1e-9);
                }
            }
        }
    }
    #[test]
    fn swap_star_all_gap_oracle_and_capacity_penalty() {
        let d = data(8);
        let mut s = S {
            routes: vec![d.route(vec![0, 1, 2, 3]), d.route(vec![4, 5, 6, 7])],
            cost: 0.,
            excess: 0.,
        };
        s.refresh(&d);
        for i in 0..4 {
            for j in 0..4 {
                let (ca, ga) = star_gap(&d, &s.routes[0], i, s.routes[1].nodes[j]);
                let (cb, gb) = star_gap(&d, &s.routes[1], j, s.routes[0].nodes[i]);
                let expected =
                    removal(&d, &s.routes[0], i) + removal(&d, &s.routes[1], j) + ca + cb;
                let mut next = s.clone();
                commit(&d, &mut next, Kind::Star(0, i, 1, j, ga, gb));
                assert!((next.cost - s.cost - expected).abs() < 1e-9);
                let mut oracle = f64::INFINITY;
                for x in 0..4 {
                    for y in 0..4 {
                        let mut z = s.clone();
                        let u = z.routes[0].nodes.remove(i);
                        let v = z.routes[1].nodes.remove(j);
                        z.routes[0].nodes.insert(x, v);
                        z.routes[1].nodes.insert(y, u);
                        z.routes[0].refresh(&d);
                        z.routes[1].refresh(&d);
                        z.refresh(&d);
                        oracle = oracle.min(z.cost);
                    }
                }
                assert!((next.cost - oracle).abs() < 1e-9);
            }
        }
        let q = altered_load([4., 0., 0., 0.], [0.; 4], [1., 0., 0., 0.]);
        assert_eq!(d.excess(q), 0.25);
    }
    #[test]
    fn top_three_insertion_cache_is_exact_after_each_possible_removal() {
        let d = data(9);
        for len in 1..=8 {
            let r = d.route((0..len).collect());
            for u in len..9 {
                let top = insertion_top3(&d, &r, u);
                for remove in 0..len {
                    let direct = star_gap(&d, &r, remove, u);
                    let cached = cached_star_gap(&d, &r, remove, u, &top);
                    assert!((direct.0 - cached.0).abs() < 1e-9);
                }
            }
        }
    }
    #[test]
    fn route_inheritance_and_destroy_repair_conserve_complete_multiset() {
        let d = data(8);
        let mut rng = Random(271828);
        let mut a = S {
            routes: vec![
                d.route(vec![0, 1, 2]),
                d.route(vec![3, 4]),
                d.route(vec![5, 6, 7]),
            ],
            cost: 0.,
            excess: 0.,
        };
        a.refresh(&d);
        let mut b = S {
            routes: vec![
                d.route(vec![0, 3, 6]),
                d.route(vec![1, 4, 7]),
                d.route(vec![2, 5]),
            ],
            cost: 0.,
            excess: 0.,
        };
        b.refresh(&d);
        for _ in 0..50 {
            let deadline = Instant::now() + std::time::Duration::from_secs(1);
            let mut child = crossover(&d, &a, &b, 100., &mut rng, deadline).unwrap();
            assert!(shake(&d, &mut child, 5, 100., &mut rng, deadline));
            let mut nodes: Vec<_> = child.routes.iter().flat_map(|r| r.nodes.clone()).collect();
            nodes.sort_unstable();
            assert_eq!(nodes, (0..8).collect::<Vec<_>>());
            a = child;
        }
    }
    #[test]
    fn directed_block_exchange_all_tail_cuts_and_empty_route_oracles() {
        let d = data(8);
        let penalty = 17.;
        for split in 0..=8 {
            let mut s = S {
                routes: vec![d.route((0..split).collect()), d.route((split..8).collect())],
                cost: 0.,
                excess: 0.,
            };
            s.refresh(&d);
            for a in 0..2 {
                let b = 1 - a;
                let ra = &s.routes[a];
                let rb = &s.routes[b];
                for i in 0..ra.nodes.len() {
                    for len in 1..=3.min(ra.nodes.len() - i) {
                        for gap in 0..=rb.nodes.len() {
                            let u = ra.nodes[i];
                            let last = ra.nodes[i + len - 1];
                            let before = ra.before(i, d.n);
                            let after = ra.after(i + len, d.n);
                            let prev = rb.before(gap, d.n);
                            let next = rb.after(gap, d.n);
                            let delta =
                                d.edge(before, after) - d.edge(before, u) - d.edge(last, after)
                                    + d.edge(prev, u)
                                    + d.edge(last, next)
                                    - d.edge(prev, next)
                                    - if ra.nodes.len() == len { d.fixed } else { 0. }
                                    + if rb.nodes.is_empty() { d.fixed } else { 0. };
                            let q = altered_load(ra.prefix[i + len], ra.prefix[i], [0.; DIMS]);
                            let cap = d.excess(altered_load(ra.q, q, [0.; DIMS]))
                                + d.excess(altered_load(rb.q, [0.; DIMS], q))
                                - d.excess(ra.q)
                                - d.excess(rb.q);
                            let mut z = s.clone();
                            commit(&d, &mut z, Kind::Relocate(a, i, len, b, gap));
                            assert!(
                                (z.score(penalty) - s.score(penalty) - delta - cap * penalty).abs()
                                    < 1e-8
                            );
                        }
                    }
                }
                for i in 0..ra.nodes.len() {
                    for j in 0..rb.nodes.len() {
                        for x in 1..=2.min(ra.nodes.len() - i) {
                            for y in 1..=2.min(rb.nodes.len() - j) {
                                let u = ra.nodes[i];
                                let v = rb.nodes[j];
                                let ae = ra.nodes[i + x - 1];
                                let be = rb.nodes[j + y - 1];
                                let ap = ra.before(i, d.n);
                                let bp = rb.before(j, d.n);
                                let an = ra.after(i + x, d.n);
                                let bn = rb.after(j + y, d.n);
                                let delta =
                                    d.edge(ap, v) + d.edge(be, an) + d.edge(bp, u) + d.edge(ae, bn)
                                        - d.edge(ap, u)
                                        - d.edge(ae, an)
                                        - d.edge(bp, v)
                                        - d.edge(be, bn);
                                let qa = altered_load(ra.prefix[i + x], ra.prefix[i], [0.; DIMS]);
                                let qb = altered_load(rb.prefix[j + y], rb.prefix[j], [0.; DIMS]);
                                let cap = d.excess(altered_load(ra.q, qa, qb))
                                    + d.excess(altered_load(rb.q, qb, qa))
                                    - d.excess(ra.q)
                                    - d.excess(rb.q);
                                let mut z = s.clone();
                                commit(&d, &mut z, Kind::Exchange(a, i, x, b, j, y));
                                assert!(
                                    (z.score(penalty) - s.score(penalty) - delta - cap * penalty)
                                        .abs()
                                        < 1e-8
                                );
                            }
                        }
                    }
                }
                for i in 0..=ra.nodes.len() {
                    for j in 0..=rb.nodes.len() {
                        let ap = ra.before(i, d.n);
                        let u = ra.after(i, d.n);
                        let bp = rb.before(j, d.n);
                        let v = rb.after(j, d.n);
                        let ta = altered_load(ra.q, ra.prefix[i], [0.; DIMS]);
                        let tb = altered_load(rb.q, rb.prefix[j], [0.; DIMS]);
                        let cap = d.excess(altered_load(ra.q, ta, tb))
                            + d.excess(altered_load(rb.q, tb, ta))
                            - d.excess(ra.q)
                            - d.excess(rb.q);
                        let before_used =
                            usize::from(!ra.nodes.is_empty()) + usize::from(!rb.nodes.is_empty());
                        let after_used = usize::from(i + rb.nodes.len() - j > 0)
                            + usize::from(j + ra.nodes.len() - i > 0);
                        let delta = d.edge(ap, v) + d.edge(bp, u) - d.edge(ap, u) - d.edge(bp, v)
                            + (after_used as f64 - before_used as f64) * d.fixed;
                        let mut z = s.clone();
                        commit(&d, &mut z, Kind::Tails(a, i, b, j));
                        assert!(
                            (z.score(penalty) - s.score(penalty) - delta - cap * penalty).abs()
                                < 1e-8
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn repeated_commits_have_no_load_cost_or_reversal_cache_drift() {
        let mut d = data(17);
        for (j, q) in d.q.iter_mut().enumerate() {
            q[0] = (j + 1) as f64 * 0.13;
        }
        for edge in &mut d.d {
            *edge *= 0.17;
        }
        let mut s = S {
            routes: vec![
                d.route((0..7).collect()),
                d.route((7..12).collect()),
                d.route((12..17).collect()),
            ],
            cost: 0.,
            excess: 0.,
        };
        s.refresh(&d);
        let mut rng = Random(987654321);
        for _ in 0..1000 {
            let mut a = rng.pick(3);
            if s.routes[a].nodes.is_empty() {
                a = s.routes.iter().position(|r| !r.nodes.is_empty()).unwrap();
            }
            let b = (a + 1 + rng.pick(2)) % 3;
            let i = rng.pick(s.routes[a].nodes.len());
            let gap = rng.pick(s.routes[b].nodes.len() + 1);
            commit(&d, &mut s, Kind::Relocate(a, i, 1, b, gap));
            let rebuilt: Vec<_> = s.routes.iter().map(|r| d.route(r.nodes.clone())).collect();
            let cost: f64 = rebuilt.iter().map(|r| r.distance).sum();
            let excess: f64 = rebuilt.iter().map(|r| d.excess(r.q)).sum();
            assert!((s.cost - cost).abs() < 1e-9 && (s.excess - excess).abs() < 1e-9);
            for (r, oracle) in s.routes.iter().zip(&rebuilt) {
                for (k, &x) in r.q.iter().enumerate() {
                    assert!((x - oracle.q[k]).abs() < 1e-9);
                }
                assert_eq!(r.reversal, oracle.reversal);
                assert_eq!(r.prefix, oracle.prefix);
            }
        }
    }
}
