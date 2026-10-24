//! Original short-epoch memetic search with composable soft-time-window labels.
//! Rejected moves concatenate cached fragments; only accepted moves allocate
//! new route vectors. Infeasible states remain private and publication uses
//! the canonical scheduler and independent verifier, preserving its incumbent.
use crate::{
    model::*, penalized_population, schedule::schedule, static_search, travel::Network,
    verify::verify,
};
use serde::Serialize;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

const NONE: usize = usize::MAX;
const DIM: usize = 4;

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub population: usize,
    pub education_ms: u64,
    pub bootstrap_ms: u64,
    pub route_crossover: bool,
    pub rich_moves: bool,
    pub ruin_regret: bool,
    pub diverse_construction: bool,
    pub late_acceptance: bool,
    pub swap_star: bool,
    pub separate_pools: bool,
    pub route_cover: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            population: 20,
            education_ms: 20,
            bootstrap_ms: 40,
            route_crossover: true,
            rich_moves: true,
            ruin_regret: true,
            diverse_construction: true,
            late_acceptance: true,
            swap_star: false,
            separate_pools: false,
            route_cover: true,
        }
    }
}

#[derive(Default, Debug, Serialize)]
pub struct Stats {
    pub supported: bool,
    pub offspring: usize,
    pub evaluations: usize,
    pub accepted: usize,
    pub feasible_bests: usize,
    pub repair_attempts: usize,
    pub repair_successes: usize,
    pub route_crossovers: usize,
    pub ruin_attempts: usize,
    pub constructions: usize,
    pub late_accepted: usize,
    pub lower_bound_rejections: usize,
    pub swap_star_evaluations: usize,
    pub swap_star_accepted: usize,
    pub cover_attempts: usize,
    pub cover_nodes: usize,
    pub cover_bests: usize,
    pub penalty_updates: usize,
    pub replay_rejections: usize,
    pub elapsed_ms: u128,
}

/// A sequence's earliest/latest arrival domain, duration and accumulated warp.
/// Concatenation follows directly from composing waiting/late-clock maps.
#[derive(Clone, Copy, Debug)]
struct Label {
    first: usize,
    last: usize,
    duration: f64,
    warp: f64,
    early: f64,
    late: f64,
    distance: f64,
    load: [f64; DIM],
}
impl Label {
    const EMPTY: Self = Self {
        first: NONE,
        last: NONE,
        duration: 0.,
        warp: 0.,
        early: 0.,
        late: f64::INFINITY,
        distance: 0.,
        load: [0.; DIM],
    };
    fn node(index: usize, window: Window, service: f64, load: [f64; DIM]) -> Self {
        Self {
            first: index,
            last: index,
            early: window.start_s,
            late: window.end_s,
            duration: service,
            load,
            ..Self::EMPTY
        }
    }
    #[inline]
    fn then(self, right: Self, data: &Data<'_>) -> Self {
        if self.first == NONE {
            return right;
        }
        if right.first == NONE {
            return self;
        }
        let (distance, travel) = data.edge(self.last, right.first);
        let shift = self.duration - self.warp + travel;
        let wait = (right.early - shift - self.late).max(0.);
        let warp = (self.early + shift - right.late).max(0.);
        let mut load = self.load;
        for (x, y) in load.iter_mut().zip(right.load) {
            *x += y;
        }
        Self {
            first: self.first,
            last: right.last,
            duration: self.duration + right.duration + travel + wait,
            warp: self.warp + right.warp + warp,
            early: self.early.max(right.early - shift) - wait,
            late: self.late.min(right.late - shift) + warp,
            distance: self.distance + distance + right.distance,
            load,
        }
    }
}

#[derive(Clone)]
struct Weights {
    capacity: [f64; DIM],
    warp: f64,
}
impl Weights {
    fn scale(&self, factor: f64) -> Self {
        let mut result = self.clone();
        for x in &mut result.capacity {
            *x *= factor;
        }
        result.warp *= factor;
        result
    }
}

struct Data<'a> {
    p: &'a Problem,
    arcs: Vec<(f64, f64)>,
    width: usize,
    nodes: Vec<Label>,
    start: Label,
    end: Label,
    near: Vec<Vec<usize>>,
    normalized: Weights,
}
impl<'a> Data<'a> {
    fn new(p: &'a Problem, deadline: Instant) -> Option<Self> {
        let n = p.jobs.len();
        let width = n + 2;
        let v = &p.vehicles[0];
        let net = Network::new(p);
        let locations: Vec<_> = p
            .jobs
            .iter()
            .map(|j| j.activities[0].places[0].location)
            .chain([v.start, v.end])
            .collect();
        let mut arcs = Vec::with_capacity(width * width);
        for &from in &locations {
            if Instant::now() >= deadline {
                return None;
            }
            for &to in &locations {
                arcs.push(if from == to {
                    (0., 0.)
                } else {
                    net.base(from, to).unwrap_or((f64::INFINITY, f64::INFINITY))
                });
            }
        }
        let nodes: Vec<_> = p
            .jobs
            .iter()
            .enumerate()
            .map(|(i, j)| {
                let place = &j.activities[0].places[0];
                let mut load = [0.; DIM];
                for (d, q) in load.iter_mut().enumerate().take(p.resources.len()) {
                    *q = j.initial(d);
                }
                Label::node(i, place.windows[0], place.service_s, load)
            })
            .collect();
        // Existing independently tested unit normalization is shared, not a
        // learned parameter or information from future dispatch observations.
        let normalized = penalized_population::normalized_penalties(p)?;
        let mut capacity = [0.; DIM];
        for (a, b) in capacity.iter_mut().zip(normalized.capacity) {
            *a = b;
        }
        let weights = Weights {
            capacity,
            warp: normalized.time_warp,
        };
        let mut near = vec![Vec::new(); n];
        for (a, neighbors) in near.iter_mut().enumerate() {
            let mut order: Vec<_> = (0..n).filter(|&b| a != b).collect();
            // Directed proximity adds unavoidable waiting and lateness; use
            // both orientations so a narrow window does not hide predecessors.
            let proximity = |b: usize| {
                let rank = |x: usize, y: usize| {
                    let (d, t) = arcs[x * width + y];
                    d * p.objective.per_distance_m
                        + 0.1
                            * weights.warp
                            * (nodes[x].early + nodes[x].duration + t - nodes[y].late).max(0.)
                        + 0.05
                            * weights.warp
                            * (nodes[y].early - nodes[x].late - nodes[x].duration - t).max(0.)
                };
                rank(a, b).min(rank(b, a))
            };
            order.sort_unstable_by(|&a, &b| proximity(a).total_cmp(&proximity(b)));
            order.truncate(32.min(n - 1));
            *neighbors = order;
        }
        Some(Self {
            p,
            arcs,
            width,
            nodes,
            start: Label::node(
                n,
                Window {
                    start_s: v.shift.start_s,
                    end_s: v.shift.start_s,
                },
                0.,
                [0.; DIM],
            ),
            end: Label::node(n + 1, v.shift, 0., [0.; DIM]),
            near,
            normalized: weights,
        })
    }
    #[inline]
    fn edge(&self, a: usize, b: usize) -> (f64, f64) {
        self.arcs[a * self.width + b]
    }
    fn finish(&self, label: Label) -> Score {
        if label.first == NONE {
            return Score::default();
        }
        let full = self.start.then(label, self).then(self.end, self);
        let mut excess = [0.; DIM];
        for (d, x) in excess.iter_mut().enumerate().take(self.p.resources.len()) {
            *x = (full.load[d] - self.p.vehicles[0].capacity[d]).max(0.);
        }
        Score {
            cost: full.distance * self.p.objective.per_distance_m + self.p.objective.per_vehicle,
            warp: full.warp,
            excess,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Score {
    cost: f64,
    warp: f64,
    excess: [f64; DIM],
}
impl Score {
    fn feasible(&self) -> bool {
        self.cost.is_finite() && self.warp <= EPS && self.excess.iter().all(|&x| x <= EPS)
    }
    fn penalized(&self, w: &Weights) -> f64 {
        self.cost
            + self.warp * w.warp
            + self
                .excess
                .iter()
                .zip(w.capacity)
                .map(|(a, b)| a * b)
                .sum::<f64>()
    }
}

#[derive(Clone)]
struct CachedRoute {
    jobs: Vec<usize>,
    labels: Vec<Label>,
    reversed: Vec<Label>,
    score: Score,
    stamp: usize,
}
impl CachedRoute {
    fn new(data: &Data<'_>, jobs: Vec<usize>, stamp: usize) -> Self {
        let l = jobs.len();
        let mut labels = vec![Label::EMPTY; (l + 1) * (l + 1)];
        let mut reversed = labels.clone();
        for a in 0..l {
            let (mut f, mut r) = (Label::EMPTY, Label::EMPTY);
            for b in a..l {
                f = f.then(data.nodes[jobs[b]], data);
                r = data.nodes[jobs[b]].then(r, data);
                labels[a * (l + 1) + b + 1] = f;
                reversed[a * (l + 1) + b + 1] = r;
            }
        }
        let score = data.finish(labels[l]);
        Self {
            jobs,
            labels,
            reversed,
            score,
            stamp,
        }
    }
    #[inline]
    fn label(&self, a: usize, b: usize, reverse: bool) -> Label {
        if a == b {
            Label::EMPTY
        } else {
            (if reverse {
                &self.reversed
            } else {
                &self.labels
            })[a * (self.jobs.len() + 1) + b]
        }
    }
}
#[derive(Clone)]
struct State {
    routes: Vec<CachedRoute>,
    owner: Vec<usize>,
    position: Vec<usize>,
    moves: usize,
}
impl State {
    fn new(data: &Data<'_>, mut routes: Vec<Vec<usize>>) -> Self {
        routes.resize(data.p.vehicles.len(), vec![]);
        let mut result = Self {
            routes: routes
                .into_iter()
                .map(|r| CachedRoute::new(data, r, 0))
                .collect(),
            owner: vec![NONE; data.p.jobs.len()],
            position: vec![NONE; data.p.jobs.len()],
            moves: 0,
        };
        for v in 0..result.routes.len() {
            result.positions(v);
        }
        result
    }
    fn positions(&mut self, v: usize) {
        for (i, &j) in self.routes[v].jobs.iter().enumerate() {
            self.owner[j] = v;
            self.position[j] = i;
        }
    }
    fn cost(&self) -> f64 {
        self.routes.iter().map(|r| r.score.cost).sum()
    }
    fn feasible(&self) -> bool {
        self.routes.iter().all(|r| r.score.feasible())
    }
    fn penalized(&self, w: &Weights) -> f64 {
        self.routes.iter().map(|r| r.score.penalized(w)).sum()
    }
    fn signature(&self) -> Vec<usize> {
        let mut result = vec![NONE; self.owner.len()];
        for r in &self.routes {
            for pair in r.jobs.windows(2) {
                result[pair[0]] = pair[1];
            }
        }
        result
    }
}
#[derive(Clone, Copy)]
struct Fragment {
    route: usize,
    begin: usize,
    end: usize,
    reverse: bool,
}
fn f(route: usize, begin: usize, end: usize) -> Fragment {
    Fragment {
        route,
        begin,
        end,
        reverse: false,
    }
}
fn rev(route: usize, begin: usize, end: usize) -> Fragment {
    Fragment {
        route,
        begin,
        end,
        reverse: true,
    }
}
fn score_fragments(data: &Data<'_>, state: &State, parts: &[Fragment]) -> Score {
    let mut label = Label::EMPTY;
    for p in parts {
        label = label.then(state.routes[p.route].label(p.begin, p.end, p.reverse), data);
    }
    data.finish(label)
}
/// Remove only the nonnegative time-warp term. This bound is valid for
/// asymmetric travel and does not assume a distance-best TW insertion gap.
fn fragment_bound(data: &Data<'_>, state: &State, parts: &[Fragment], weights: &Weights) -> f64 {
    let mut previous = data.start.last;
    let mut distance = 0.;
    let mut load = [0.; DIM];
    let mut occupied = false;
    for p in parts {
        let label = state.routes[p.route].label(p.begin, p.end, p.reverse);
        if label.first == NONE {
            continue;
        }
        occupied = true;
        distance += data.edge(previous, label.first).0 + label.distance;
        previous = label.last;
        for (a, b) in load.iter_mut().zip(label.load) {
            *a += b;
        }
    }
    if !occupied {
        return 0.;
    }
    distance += data.edge(previous, data.end.first).0;
    distance * data.p.objective.per_distance_m
        + data.p.objective.per_vehicle
        + load
            .iter()
            .zip(&data.p.vehicles[0].capacity)
            .zip(weights.capacity)
            .map(|((&a, &b), w)| (a - b).max(0.) * w)
            .sum::<f64>()
}
fn materialize(state: &State, parts: &[Fragment]) -> Vec<usize> {
    let mut result = Vec::new();
    for p in parts {
        let s = &state.routes[p.route].jobs[p.begin..p.end];
        if p.reverse {
            result.extend(s.iter().rev().copied());
        } else {
            result.extend_from_slice(s);
        }
    }
    result
}
fn attempt(
    data: &Data<'_>,
    s: &mut State,
    pair: (usize, usize),
    left: &[Fragment],
    right: &[Fragment],
    w: &Weights,
    stats: &mut Stats,
) -> bool {
    let (a, b) = pair;
    stats.evaluations += 1;
    let old = s.routes[a].score.penalized(w)
        + if a == b {
            0.
        } else {
            s.routes[b].score.penalized(w)
        };
    let bound = fragment_bound(data, s, left, w)
        + if a == b {
            0.
        } else {
            fragment_bound(data, s, right, w)
        };
    if bound >= old - EPS {
        stats.lower_bound_rejections += 1;
        return false;
    }
    let x = score_fragments(data, s, left);
    let y = if a == b {
        Score::default()
    } else {
        score_fragments(data, s, right)
    };
    let proposed = x.penalized(w) + y.penalized(w);
    if !proposed.is_finite() || proposed >= old - EPS {
        return false;
    }
    let left = materialize(s, left);
    let right = if a == b {
        vec![]
    } else {
        materialize(s, right)
    };
    s.moves += 1;
    s.routes[a] = CachedRoute::new(data, left, s.moves);
    s.positions(a);
    if a != b {
        s.routes[b] = CachedRoute::new(data, right, s.moves);
        s.positions(b);
    }
    stats.accepted += 1;
    true
}

fn moves(
    data: &Data<'_>,
    s: &mut State,
    job: usize,
    other: usize,
    w: &Weights,
    rich: bool,
    stats: &mut Stats,
) -> bool {
    let (a, i, b, j) = (
        s.owner[job],
        s.position[job],
        s.owner[other],
        s.position[other],
    );
    let (la, lb) = (s.routes[a].jobs.len(), s.routes[b].jobs.len());
    for count in 1..=if rich { 3 } else { 2 } {
        if i + count > la {
            break;
        }
        for gap in [j, j + 1] {
            if a == b {
                if (i..=i + count).contains(&gap) {
                    continue;
                }
                let block = f(a, i, i + count);
                let parts = if gap < i {
                    [f(a, 0, gap), block, f(a, gap, i), f(a, i + count, la)]
                } else {
                    [f(a, 0, i), f(a, i + count, gap), block, f(a, gap, la)]
                };
                if attempt(data, s, (a, a), &parts, &[], w, stats) {
                    return true;
                }
            } else {
                let left = [f(a, 0, i), f(a, i + count, la)];
                let right = [f(b, 0, gap), f(a, i, i + count), f(b, gap, lb)];
                if attempt(data, s, (a, b), &left, &right, w, stats) {
                    return true;
                }
                if rich && count == 2 {
                    let right = [f(b, 0, gap), rev(a, i, i + count), f(b, gap, lb)];
                    if attempt(data, s, (a, b), &left, &right, w, stats) {
                        return true;
                    }
                }
            }
        }
    }
    if a == b {
        let (lo, hi) = (i.min(j), i.max(j) + 1);
        return attempt(
            data,
            s,
            (a, a),
            &[f(a, 0, lo), rev(a, lo, hi), f(a, hi, la)],
            &[],
            w,
            stats,
        );
    }
    for ca in 1..=if rich { 2 } else { 1 } {
        for cb in 1..=if rich { 2 } else { 1 } {
            if i + ca > la || j + cb > lb {
                continue;
            }
            if attempt(
                data,
                s,
                (a, b),
                &[f(a, 0, i), f(b, j, j + cb), f(a, i + ca, la)],
                &[f(b, 0, j), f(a, i, i + ca), f(b, j + cb, lb)],
                w,
                stats,
            ) {
                return true;
            }
        }
    }
    if attempt(
        data,
        s,
        (a, b),
        &[f(a, 0, i + 1), f(b, j + 1, lb)],
        &[f(b, 0, j + 1), f(a, i + 1, la)],
        w,
        stats,
    ) {
        return true;
    }
    rich && attempt(
        data,
        s,
        (a, b),
        &[f(a, 0, i + 1), rev(b, 0, j + 1)],
        &[rev(a, i + 1, la), f(b, j + 1, lb)],
        w,
        stats,
    )
}

fn exchanged_fragments(
    route: usize,
    remove: usize,
    length: usize,
    incoming: Fragment,
    gap: usize,
) -> [Fragment; 4] {
    if gap <= remove {
        [
            f(route, 0, gap),
            incoming,
            f(route, gap, remove),
            f(route, remove + 1, length),
        ]
    } else {
        [
            f(route, 0, remove),
            f(route, remove + 1, gap + 1),
            incoming,
            f(route, gap + 1, length),
        ]
    }
}
/// Exact minimum placement after deleting the outgoing customer. Cached
/// sequence labels make each of the L gaps constant-sized; no distance-only
/// top-three theorem is assumed for time windows.
fn best_exchange(
    data: &Data<'_>,
    s: &State,
    route: usize,
    remove: usize,
    incoming: Fragment,
    w: &Weights,
    stats: &mut Stats,
) -> ([Fragment; 4], Score) {
    let l = s.routes[route].jobs.len();
    let mut best = Score {
        cost: f64::INFINITY,
        ..Score::default()
    };
    let mut parts = [f(route, 0, 0); 4];
    for gap in 0..l {
        let candidate = exchanged_fragments(route, remove, l, incoming, gap);
        stats.swap_star_evaluations += 1;
        if fragment_bound(data, s, &candidate, w) >= best.penalized(w) - EPS {
            continue;
        }
        let score = score_fragments(data, s, &candidate);
        if score.penalized(w) < best.penalized(w) - EPS {
            best = score;
            parts = candidate;
        }
    }
    (parts, best)
}
fn swap_star(
    data: &Data<'_>,
    s: &mut State,
    job: usize,
    other: usize,
    w: &Weights,
    stats: &mut Stats,
) -> bool {
    let (a, i, b, j) = (
        s.owner[job],
        s.position[job],
        s.owner[other],
        s.position[other],
    );
    if a == b {
        return false;
    }
    let (left, x) = best_exchange(data, s, a, i, f(b, j, j + 1), w, stats);
    let (right, y) = best_exchange(data, s, b, j, f(a, i, i + 1), w, stats);
    if x.penalized(w) + y.penalized(w)
        >= s.routes[a].score.penalized(w) + s.routes[b].score.penalized(w) - EPS
    {
        return false;
    }
    if attempt(data, s, (a, b), &left, &right, w, stats) {
        stats.swap_star_accepted += 1;
        true
    } else {
        false
    }
}

struct Random(u64);
impl Random {
    fn index(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % n
    }
    fn shuffle<T>(&mut self, a: &mut [T]) {
        for i in (1..a.len()).rev() {
            a.swap(i, self.index(i + 1));
        }
    }
}
fn capture(s: &State, best: &mut State, stats: &mut Stats) {
    if s.feasible() && s.cost() < best.cost() - EPS {
        *best = s.clone();
        stats.feasible_bests += 1;
    }
}
fn educate(
    data: &Data<'_>,
    s: &mut State,
    w: &Weights,
    settings: (Instant, bool, bool),
    rng: &mut Random,
    best: &mut State,
    stats: &mut Stats,
) {
    let (deadline, rich, swap_enabled) = settings;
    let mut order: Vec<_> = (0..data.p.jobs.len()).collect();
    let mut tested = vec![NONE; order.len()];
    let mut swap_phase = false;
    loop {
        let old = s.moves;
        rng.shuffle(&mut order);
        for &job in &order {
            if Instant::now() >= deadline {
                return;
            }
            let last = tested[job];
            tested[job] = s.moves;
            // Explicit empty destinations are needed to repair soft Split.
            if let Some(empty) = s.routes.iter().position(|r| r.jobs.is_empty()) {
                let (a, i) = (s.owner[job], s.position[job]);
                let l = s.routes[a].jobs.len();
                if l > 1
                    && attempt(
                        data,
                        s,
                        (a, empty),
                        &[f(a, 0, i), f(a, i + 1, l)],
                        &[f(a, i, i + 1)],
                        w,
                        stats,
                    )
                {
                    capture(s, best, stats);
                    continue;
                }
            }
            for &other in &data.near[job] {
                if Instant::now() >= deadline {
                    return;
                }
                if last != NONE
                    && s.routes[s.owner[job]].stamp <= last
                    && s.routes[s.owner[other]].stamp <= last
                {
                    continue;
                }
                let accepted = if swap_phase {
                    swap_star(data, s, job, other, w, stats)
                } else {
                    moves(data, s, job, other, w, rich, stats)
                };
                if accepted {
                    capture(s, best, stats);
                    break;
                }
            }
        }
        if s.moves == old {
            if swap_enabled && !swap_phase {
                swap_phase = true;
                tested.fill(NONE);
            } else {
                return;
            }
        } else if swap_phase {
            swap_phase = false;
            tested.fill(NONE);
        }
    }
}

fn split(data: &Data<'_>, order: &[usize], w: &Weights, deadline: Instant) -> Option<State> {
    let n = order.len();
    let mut cost = vec![f64::INFINITY; n + 1];
    let mut prev = vec![NONE; n + 1];
    cost[0] = 0.;
    for i in 0..n {
        if Instant::now() >= deadline {
            return None;
        }
        let mut label = Label::EMPTY;
        for j in i..n {
            label = label.then(data.nodes[order[j]], data);
            let value = cost[i] + data.finish(label).penalized(w);
            if value < cost[j + 1] - EPS {
                cost[j + 1] = value;
                prev[j + 1] = i;
            }
        }
    }
    if !cost[n].is_finite() {
        return None;
    }
    let mut routes = vec![];
    let mut end = n;
    while end > 0 {
        let begin = prev[end];
        routes.push(order[begin..end].to_vec());
        end = begin;
    }
    if routes.len() > data.p.vehicles.len() {
        return None;
    }
    routes.reverse();
    Some(State::new(data, routes))
}
fn route_cross(data: &Data<'_>, a: &State, b: &State, rng: &mut Random) -> State {
    let n = data.p.jobs.len();
    let mut taken = vec![false; n];
    let mut routes = vec![];
    let mut indices: Vec<_> = (0..a.routes.len())
        .filter(|&i| !a.routes[i].jobs.is_empty())
        .collect();
    rng.shuffle(&mut indices);
    let count = 1 + rng.index(indices.len());
    for &i in &indices[..count] {
        for &j in &a.routes[i].jobs {
            taken[j] = true;
        }
        routes.push(a.routes[i].jobs.clone());
    }
    for r in &b.routes {
        let filtered: Vec<_> = r.jobs.iter().copied().filter(|&j| !taken[j]).collect();
        if !filtered.is_empty() {
            routes.push(filtered);
        }
    }
    // The native profile provides one potential vehicle per customer. Other
    // finite fleets fall back to an exact fixed-order penalized Split.
    if routes.len() > data.p.vehicles.len() {
        let order: Vec<_> = routes.into_iter().flatten().collect();
        split(
            data,
            &order,
            &data.normalized,
            Instant::now() + Duration::from_millis(5),
        )
        .unwrap_or_else(|| a.clone())
    } else {
        State::new(data, routes)
    }
}
fn order_cross(a: &State, b: &State, rng: &mut Random) -> Vec<usize> {
    let mut ar: Vec<_> = a.routes.iter().filter(|r| !r.jobs.is_empty()).collect();
    rng.shuffle(&mut ar);
    let mut br: Vec<_> = b.routes.iter().filter(|r| !r.jobs.is_empty()).collect();
    rng.shuffle(&mut br);
    let mut left: Vec<_> = ar
        .into_iter()
        .flat_map(|r| r.jobs.iter().copied())
        .collect();
    let right: Vec<_> = br
        .into_iter()
        .flat_map(|r| r.jobs.iter().copied())
        .collect();
    let n = left.len();
    let (x, y) = (rng.index(n), rng.index(n));
    let (lo, hi) = (x.min(y), x.max(y) + 1);
    let mut used = vec![false; n];
    for &j in &left[lo..hi] {
        used[j] = true;
    }
    let mut fill = right.into_iter().filter(|&j| !used[j]);
    for (i, j) in left.iter_mut().enumerate() {
        if i < lo || i >= hi {
            *j = fill.next().unwrap();
        }
    }
    if rng.index(4) == 0 {
        let (x, y) = (rng.index(n), rng.index(n));
        left.swap(x, y);
    }
    left
}
/// Cluster destruction and regret insertion keep route boundaries explicit.
/// Each insertion checks every remaining gap, including one representative
/// empty route. Rich operational constraints never enter this guarded backend.
fn ruin_regret(
    data: &Data<'_>,
    parent: &State,
    w: &Weights,
    rng: &mut Random,
    deadline: Instant,
) -> Option<State> {
    let n = data.p.jobs.len();
    let anchor = rng.index(n);
    let count = (4 + rng.index((n / 6).max(2))).min(n);
    let mut removed = vec![false; n];
    removed[anchor] = true;
    if rng.index(3) == 0 {
        for &j in &parent.routes[parent.owner[anchor]].jobs {
            removed[j] = true;
        }
    }
    let mut candidates: Vec<_> = (0..n).filter(|&j| !removed[j]).collect();
    if rng.index(3) == 0 {
        rng.shuffle(&mut candidates);
    } else {
        candidates.sort_unstable_by(|&a, &b| {
            let rank = |j| {
                let (d1, _) = data.edge(anchor, j);
                let (d2, _) = data.edge(j, anchor);
                d1 + d2
            };
            rank(a).total_cmp(&rank(b))
        });
    }
    let existing = removed.iter().filter(|v| **v).count();
    for &j in candidates.iter().take(count.saturating_sub(existing)) {
        removed[j] = true;
    }
    let routes = parent
        .routes
        .iter()
        .map(|r| r.jobs.iter().copied().filter(|&j| !removed[j]).collect())
        .collect();
    let mut state = State::new(data, routes);
    let mut pending: Vec<_> = (0..n).filter(|&j| removed[j]).collect();
    rng.shuffle(&mut pending);
    while !pending.is_empty() {
        if Instant::now() >= deadline {
            return None;
        }
        let mut selected: Option<(usize, usize, usize, f64)> = None;
        let mut selected_regret = f64::NEG_INFINITY;
        let empty = state.routes.iter().position(|r| r.jobs.is_empty());
        for (i, &job) in pending.iter().enumerate() {
            let mut best = [f64::INFINITY; 3];
            let mut target = (NONE, NONE);
            for (v, route) in state.routes.iter().enumerate() {
                if route.jobs.is_empty() && Some(v) != empty {
                    continue;
                }
                for gap in 0..=route.jobs.len() {
                    let label = route
                        .label(0, gap, false)
                        .then(data.nodes[job], data)
                        .then(route.label(gap, route.jobs.len(), false), data);
                    let delta = data.finish(label).penalized(w) - route.score.penalized(w);
                    if delta < best[0] - EPS {
                        best[2] = best[1];
                        best[1] = best[0];
                        best[0] = delta;
                        target = (v, gap);
                    } else if delta < best[1] {
                        best[2] = best[1];
                        best[1] = delta;
                    } else if delta < best[2] {
                        best[2] = delta;
                    }
                }
            }
            let regret = if best[2].is_finite() {
                best[1] + best[2] - 2. * best[0]
            } else {
                1e12 - best[0]
            };
            // Tiny randomized tie-breaking changes which equivalent cheap
            // insertion consumes a capacity/time-window opportunity first.
            let regret = regret + (rng.index(100) as f64) * 1e-7;
            if target.0 != NONE && regret > selected_regret {
                selected_regret = regret;
                selected = Some((i, target.0, target.1, best[0]));
            }
        }
        let (i, v, gap, _) = selected?;
        let job = pending.swap_remove(i);
        let mut route = state.routes[v].jobs.clone();
        route.insert(gap, job);
        state.routes[v] = CachedRoute::new(data, route, 0);
    }
    for v in 0..state.routes.len() {
        state.positions(v);
    }
    Some(state)
}
fn add(pop: &mut Vec<State>, candidate: State, w: &Weights, max: usize, separate: bool) {
    let signature = candidate.signature();
    if pop.iter().any(|s| s.signature() == signature) {
        return;
    }
    pop.push(candidate);
    pop.sort_unstable_by(|a, b| a.penalized(w).total_cmp(&b.penalized(w)));
    if pop.len() <= max {
        return;
    }
    let signatures: Vec<_> = pop.iter().map(State::signature).collect();
    let mut diversity: Vec<_> = (0..pop.len())
        .map(|i| {
            let mut distances: Vec<_> = signatures
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, s)| s.iter().zip(&signatures[i]).filter(|(x, y)| x != y).count())
                .collect();
            distances.sort_unstable();
            (i, distances.iter().take(3).sum::<usize>())
        })
        .collect();
    diversity.sort_unstable_by_key(|&(_, d)| std::cmp::Reverse(d));
    let mut ranks = vec![0; pop.len()];
    for (rank, &(i, _)) in diversity.iter().enumerate() {
        ranks[i] = rank;
    }
    let eligible: Vec<_> = if separate {
        let feasible = pop.iter().filter(|s| s.feasible()).count();
        let remove_feasible = feasible > max / 2;
        pop.iter()
            .enumerate()
            .filter(|(_, s)| s.feasible() == remove_feasible)
            .map(|(i, _)| i)
            .collect()
    } else {
        (0..pop.len()).collect()
    };
    let remove = eligible
        .iter()
        .enumerate()
        .skip(1)
        .max_by(|&(ra, &a), &(rb, &b)| {
            (ra as f64 + 0.8 * ranks[a] as f64).total_cmp(&(rb as f64 + 0.8 * ranks[b] as f64))
        })
        .map(|(_, i)| *i)
        .unwrap_or(pop.len() - 1);
    pop.remove(remove);
}

fn select(pop: &[State], rng: &mut Random, separate: bool) -> usize {
    if !separate {
        return rng.index(pop.len()).min(rng.index(pop.len()));
    }
    let feasible = rng.index(2) == 0;
    let class: Vec<_> = pop
        .iter()
        .enumerate()
        .filter(|(_, s)| s.feasible() == feasible)
        .map(|(i, _)| i)
        .collect();
    if class.is_empty() {
        rng.index(pop.len()).min(rng.index(pop.len()))
    } else {
        class[rng.index(class.len()).min(rng.index(class.len()))]
    }
}

type Mask = [u64; 4];
#[derive(Clone)]
struct Column {
    mask: Mask,
    jobs: Vec<usize>,
    cost: f64,
    stamp: usize,
}
#[derive(Default)]
struct Archive {
    columns: HashMap<Mask, Column>,
    stamp: usize,
}
impl Archive {
    fn observe(&mut self, state: &State) {
        for r in &state.routes {
            if r.jobs.is_empty() || !r.score.feasible() {
                continue;
            }
            let mut mask = [0; 4];
            for &j in &r.jobs {
                mask[j / 64] |= 1u64 << (j % 64);
            }
            if self
                .columns
                .get(&mask)
                .is_none_or(|old| r.score.cost < old.cost - EPS)
            {
                self.stamp += 1;
                self.columns.insert(
                    mask,
                    Column {
                        mask,
                        jobs: r.jobs.clone(),
                        cost: r.score.cost,
                        stamp: self.stamp,
                    },
                );
            }
        }
        if self.columns.len() > 2304 {
            let cutoff = self.stamp.saturating_sub(2048);
            self.columns.retain(|_, v| v.stamp >= cutoff);
        }
    }
}
struct Cover<'a> {
    columns: &'a [Column],
    adj: Vec<Vec<usize>>,
    prices: Vec<f64>,
    full: Mask,
    best_cost: f64,
    best: Option<Vec<usize>>,
    selected: Vec<usize>,
    deadline: Instant,
    max_routes: usize,
    nodes: usize,
}
impl Cover<'_> {
    fn visit(&mut self, covered: Mask, bound: f64, cost: f64) {
        self.nodes += 1;
        if bound >= self.best_cost - EPS
            || (self.nodes % 32 == 0 && Instant::now() >= self.deadline)
        {
            return;
        }
        if covered == self.full {
            self.best_cost = cost;
            self.best = Some(self.selected.clone());
            return;
        }
        if self.selected.len() >= self.max_routes {
            return;
        }
        let mut chosen = NONE;
        let mut alternatives = usize::MAX;
        for j in 0..self.prices.len() {
            if covered[j / 64] & (1u64 << (j % 64)) != 0 {
                continue;
            }
            let mut count = 0;
            for &c in &self.adj[j] {
                if self.columns[c]
                    .mask
                    .iter()
                    .zip(covered)
                    .all(|(a, b)| a & b == 0)
                {
                    count += 1;
                    if count >= alternatives {
                        break;
                    }
                }
            }
            if count == 0 {
                return;
            }
            if count < alternatives {
                alternatives = count;
                chosen = j;
                if count == 1 {
                    break;
                }
            }
        }
        if chosen == NONE {
            return;
        }
        for k in 0..self.adj[chosen].len() {
            let c = self.adj[chosen][k];
            let column = &self.columns[c];
            if column.mask.iter().zip(covered).any(|(a, b)| a & b != 0) {
                continue;
            }
            let mut next = covered;
            for (a, b) in next.iter_mut().zip(column.mask) {
                *a |= b;
            }
            let reduced = column.cost - column.jobs.iter().map(|&j| self.prices[j]).sum::<f64>();
            let next_bound = bound + reduced;
            if next_bound >= self.best_cost - EPS {
                continue;
            }
            let next_cost = cost + column.cost;
            self.selected.push(c);
            self.visit(next, next_bound, next_cost);
            self.selected.pop();
            if Instant::now() >= self.deadline {
                return;
            }
        }
    }
}
/// Restricted route-set partitioning, not an exact solver for the whole VRP.
/// Increasing a customer dual by the minimum slack of its incident columns
/// maintains every column inequality. Thus sum of uncovered duals is an
/// admissible lower bound for every residual disjoint exact cover.
fn recombine(
    data: &Data<'_>,
    archive: &Archive,
    best: &State,
    deadline: Instant,
    stats: &mut Stats,
) -> Option<State> {
    stats.cover_attempts += 1;
    if Instant::now() >= deadline {
        return None;
    }
    let mut map = archive.columns.clone();
    if Instant::now() >= deadline {
        return None;
    }
    for r in &best.routes {
        if Instant::now() >= deadline {
            return None;
        }
        if r.jobs.is_empty() {
            continue;
        }
        let mut mask = [0; 4];
        for &j in &r.jobs {
            mask[j / 64] |= 1u64 << (j % 64);
        }
        if map
            .get(&mask)
            .is_none_or(|old| r.score.cost < old.cost - EPS)
        {
            map.insert(
                mask,
                Column {
                    mask,
                    jobs: r.jobs.clone(),
                    cost: r.score.cost,
                    stamp: usize::MAX,
                },
            );
        }
    }
    let mut columns: Vec<_> = map.into_values().collect();
    // HashMap's process-random ordering must not change a seeded trajectory.
    columns.sort_unstable_by_key(|a| a.mask);
    if Instant::now() >= deadline {
        return None;
    }
    let (selected, nodes) = run_cover(
        &columns,
        data.p.jobs.len(),
        data.p.vehicles.len(),
        best.cost(),
        deadline,
    )?;
    stats.cover_nodes += nodes;
    let selected = selected?;
    stats.cover_bests += 1;
    Some(State::new(
        data,
        selected.iter().map(|&i| columns[i].jobs.clone()).collect(),
    ))
}
fn run_cover(
    columns: &[Column],
    n: usize,
    max_routes: usize,
    incumbent: f64,
    deadline: Instant,
) -> Option<(Option<Vec<usize>>, usize)> {
    let mut adj = vec![vec![]; n];
    for (c, col) in columns.iter().enumerate() {
        if c % 64 == 0 && Instant::now() >= deadline {
            return None;
        }
        for &j in &col.jobs {
            adj[j].push(c);
        }
    }
    if adj.iter().any(Vec::is_empty) {
        return None;
    }
    let mut prices = vec![0.; n];
    let mut slack: Vec<_> = columns.iter().map(|c| c.cost).collect();
    let mut order: Vec<_> = (0..n).collect();
    order.sort_unstable_by_key(|&j| adj[j].len());
    for j in order {
        if Instant::now() >= deadline {
            return None;
        }
        let increment = adj[j]
            .iter()
            .map(|&c| slack[c])
            .fold(f64::INFINITY, f64::min)
            .max(0.);
        prices[j] += increment;
        for &c in &adj[j] {
            slack[c] -= increment;
        }
    }
    for edges in &mut adj {
        if Instant::now() >= deadline {
            return None;
        }
        edges.sort_unstable_by(|&a, &b| {
            slack[a]
                .total_cmp(&slack[b])
                .then_with(|| columns[a].cost.total_cmp(&columns[b].cost))
        });
    }
    let mut full = [0; 4];
    for j in 0..n {
        full[j / 64] |= 1u64 << (j % 64);
    }
    let bound = prices.iter().sum();
    let mut search = Cover {
        columns,
        adj,
        prices,
        full,
        best_cost: incumbent,
        best: None,
        selected: vec![],
        deadline,
        max_routes,
        nodes: 0,
    };
    search.visit([0; 4], bound, 0.);
    Some((search.best, search.nodes))
}

fn construct(data: &Data<'_>, rng: &mut Random, kind: usize, deadline: Instant) -> Option<State> {
    let n = data.p.jobs.len();
    let mut order: Vec<_> = (0..n).collect();
    rng.shuffle(&mut order);
    match kind % 4 {
        0 => order.sort_by(|&a, &b| data.nodes[a].late.total_cmp(&data.nodes[b].late)),
        1 => order.sort_by(|&a, &b| {
            let rank = |j| data.edge(data.start.last, j).0 + data.edge(j, data.end.first).0;
            rank(b).total_cmp(&rank(a))
        }),
        2 => order.sort_by(|&a, &b| data.nodes[a].early.total_cmp(&data.nodes[b].early)),
        _ => {}
    }
    let mut s = State::new(data, vec![]);
    for job in order {
        if Instant::now() >= deadline {
            return None;
        }
        let empty = s.routes.iter().position(|r| r.jobs.is_empty());
        let mut best = f64::INFINITY;
        let mut target = None;
        for (v, r) in s.routes.iter().enumerate() {
            if r.jobs.is_empty() && Some(v) != empty {
                continue;
            }
            for gap in 0..=r.jobs.len() {
                let score = data.finish(
                    r.label(0, gap, false)
                        .then(data.nodes[job], data)
                        .then(r.label(gap, r.jobs.len(), false), data),
                );
                if !score.feasible() {
                    continue;
                }
                let delta = score.cost - r.score.cost;
                if delta < best - EPS {
                    best = delta;
                    target = Some((v, gap));
                }
            }
        }
        let (v, gap) = target?;
        let mut jobs = s.routes[v].jobs.clone();
        jobs.insert(gap, job);
        s.routes[v] = CachedRoute::new(data, jobs, 0);
    }
    for v in 0..s.routes.len() {
        s.positions(v);
    }
    Some(s)
}

pub fn supports(p: &Problem) -> bool {
    penalized_population::supports(p) && p.resources.len() <= DIM
}
pub fn improve(p: &Problem, routes: &mut [Route], deadline: Instant, config: Config) -> Stats {
    improve_seeded(p, routes, deadline, config, p.config.seed)
}
pub fn improve_seeded(
    p: &Problem,
    routes: &mut [Route],
    deadline: Instant,
    config: Config,
    worker_seed: u64,
) -> Stats {
    let started = Instant::now();
    let mut stats = Stats::default();
    if started >= deadline
        || p.validate().is_err()
        || !supports(p)
        || routes.len() != p.vehicles.len()
        || !(2..=64).contains(&config.population)
        || config.education_ms == 0
        || routes
            .iter()
            .zip(&p.vehicles)
            .any(|(r, v)| r.vehicle_id != v.id)
        || verify(p, &solution(p, routes.to_vec())).is_err()
    {
        return stats;
    }
    let floor: f64 = routes.iter().map(|r| r.objective_cost).sum();
    let original: Vec<_> = routes
        .iter()
        .map(|r| r.stops.iter().map(|s| s.job).collect())
        .collect();
    let mut seen = vec![false; p.jobs.len()];
    for &j in original.iter().flatten() {
        if j >= seen.len() || seen[j] {
            return stats;
        }
        seen[j] = true;
    }
    if seen.iter().any(|v| !*v) {
        return stats;
    }
    let Some(data) = Data::new(p, deadline) else {
        return stats;
    };
    stats.supported = true;
    let mut best = State::new(&data, original);
    let mut bootstrap = routes.to_vec();
    static_search::improve(
        p,
        &mut bootstrap,
        deadline.min(Instant::now() + Duration::from_millis(config.bootstrap_ms)),
    );
    let seed = State::new(
        &data,
        bootstrap
            .iter()
            .map(|r| r.stops.iter().map(|s| s.job).collect())
            .collect(),
    );
    capture(&seed, &mut best, &mut stats);
    let mut walk = seed.clone();
    let mut history = vec![walk.cost(); 32];
    let mut history_position = 0usize;
    let mut archive = Archive::default();
    archive.observe(&best);
    archive.observe(&seed);
    let mut pop = vec![seed];
    let mut w = data.normalized.clone();
    let mut rng = Random(worker_seed.max(1));
    let mut observations = 0;
    let mut feasible = [0usize; DIM + 1];
    let stop = deadline
        .checked_sub(Duration::from_millis(4))
        .unwrap_or(started);
    while Instant::now() < stop {
        pop.sort_unstable_by(|a, b| a.penalized(&w).total_cmp(&b.penalized(&w)));
        let a = select(&pop, &mut rng, config.separate_pools);
        let mut b = rng.index(pop.len());
        if b == a && pop.len() > 1 {
            b = (b + 1 + rng.index(pop.len() - 1)) % pop.len();
        }
        let is_ruin = config.ruin_regret && stats.offspring % 4 == 3;
        let mut child =
            if config.diverse_construction && (stats.offspring < 8 || stats.offspring % 32 == 0) {
                stats.constructions += 1;
                let Some(s) = construct(&data, &mut rng, stats.constructions, stop) else {
                    continue;
                };
                s
            } else if is_ruin {
                stats.ruin_attempts += 1;
                let parent = if config.late_acceptance && stats.ruin_attempts % 3 == 0 {
                    &walk
                } else if stats.ruin_attempts % 2 == 0 {
                    &best
                } else {
                    &pop[a]
                };
                let Some(s) = ruin_regret(&data, parent, &w, &mut rng, stop) else {
                    continue;
                };
                s
            } else if config.route_crossover && pop.len() > 1 && stats.offspring % 3 == 0 {
                stats.route_crossovers += 1;
                route_cross(&data, &pop[a], &pop[b], &mut rng)
            } else {
                let order = order_cross(&pop[a], &pop[b], &mut rng);
                let Some(s) = split(&data, &order, &w, stop) else {
                    continue;
                };
                s
            };
        stats.offspring += 1;
        educate(
            &data,
            &mut child,
            &w,
            (
                stop.min(Instant::now() + Duration::from_millis(config.education_ms)),
                config.rich_moves,
                config.swap_star,
            ),
            &mut rng,
            &mut best,
            &mut stats,
        );
        if config.late_acceptance && is_ruin && child.feasible() {
            if child.cost() <= history[history_position] + EPS || child.cost() < walk.cost() - EPS {
                walk = child.clone();
                stats.late_accepted += 1;
            }
            history[history_position] = walk.cost();
            history_position = (history_position + 1) % history.len();
        }
        observations += 1;
        for (d, v) in feasible.iter_mut().enumerate().take(p.resources.len()) {
            if child.routes.iter().all(|r| r.score.excess[d] <= EPS) {
                *v += 1;
            }
        }
        if child.routes.iter().all(|r| r.score.warp <= EPS) {
            feasible[DIM] += 1;
        }
        if !child.feasible() && stats.offspring % 2 == 0 && Instant::now() < stop {
            let mut repair = child.clone();
            stats.repair_attempts += 1;
            educate(
                &data,
                &mut repair,
                &w.scale(10.),
                (
                    stop.min(Instant::now() + Duration::from_millis(config.education_ms / 2 + 1)),
                    config.rich_moves,
                    config.swap_star,
                ),
                &mut rng,
                &mut best,
                &mut stats,
            );
            if repair.feasible() {
                stats.repair_successes += 1;
                if config.route_cover {
                    archive.observe(&repair);
                }
                add(
                    &mut pop,
                    repair,
                    &w,
                    config.population,
                    config.separate_pools,
                );
            }
        }
        if config.route_cover {
            archive.observe(&child);
        }
        add(
            &mut pop,
            child,
            &w,
            config.population,
            config.separate_pools,
        );
        if config.route_cover && stats.offspring % 16 == 0 && Instant::now() < stop {
            if let Some(candidate) = recombine(
                &data,
                &archive,
                &best,
                stop.min(Instant::now() + Duration::from_millis(3)),
                &mut stats,
            ) {
                capture(&candidate, &mut best, &mut stats);
                archive.observe(&candidate);
                add(
                    &mut pop,
                    candidate,
                    &w,
                    config.population,
                    config.separate_pools,
                );
            }
        }
        if observations == 16 {
            let factor = |n: usize| {
                if n < 4 {
                    1.3
                } else if n > 7 {
                    0.85
                } else {
                    1.
                }
            };
            for (d, x) in w.capacity.iter_mut().enumerate().take(p.resources.len()) {
                *x = (*x * factor(feasible[d])).clamp(
                    data.normalized.capacity[d] * 0.01,
                    data.normalized.capacity[d] * 1000.,
                );
            }
            w.warp = (w.warp * factor(feasible[DIM]))
                .clamp(data.normalized.warp * 0.01, data.normalized.warp * 1000.);
            observations = 0;
            feasible = [0; DIM + 1];
            stats.penalty_updates += 1;
        }
    }
    if best.cost() < floor - EPS && best.feasible() {
        let net = Network::new(p);
        let scheduled: Option<Vec<_>> = best
            .routes
            .iter()
            .enumerate()
            .map(|(v, r)| {
                let stops: Vec<_> = r
                    .jobs
                    .iter()
                    .map(|&job| StopRef { job, activity: 0 })
                    .collect();
                schedule(p, &net, v, &stops, None).ok()
            })
            .collect();
        if let Some(candidate) = scheduled {
            let solution = solution(p, candidate.clone());
            if solution.objective_cost <= floor + EPS && verify(p, &solution).is_ok() {
                routes.clone_from_slice(&candidate);
            } else {
                stats.replay_rejections += 1;
            }
        } else {
            stats.replay_rejections += 1;
        }
    }
    stats.elapsed_ms = started.elapsed().as_millis();
    stats
}
fn solution(p: &Problem, routes: Vec<Route>) -> Solution {
    let routes: Vec<_> = routes.into_iter().filter(|r| !r.stops.is_empty()).collect();
    Solution {
        schema_version: 1,
        status: "complete_feasible".into(),
        dispatchable: true,
        termination: "experimental_dynamic_memetic".into(),
        total_distance_m: routes.iter().map(|r| r.distance_m).sum(),
        total_duration_s: routes.iter().map(|r| r.duration_s).sum(),
        total_fuel_used_l: routes.iter().map(|r| r.fuel_used_l).sum(),
        objective_cost: routes.iter().map(|r| r.objective_cost).sum(),
        routes,
        unassigned: vec![],
        unassigned_priority: 0,
        statistics: Statistics::default(),
        data: p.provenance.clone(),
        warnings: vec![],
    }
}

/// Diagnostic score for exhaustive independent directed-window arithmetic tests.
#[allow(dead_code)]
pub fn diagnostic_score(p: &Problem, order: &[usize]) -> Option<(f64, f64, Vec<f64>)> {
    if !supports(p) || p.validate().is_err() {
        return None;
    }
    let data = Data::new(p, Instant::now() + Duration::from_secs(1))?;
    let mut label = Label::EMPTY;
    let mut seen = vec![false; p.jobs.len()];
    for &j in order {
        if j >= seen.len() || seen[j] {
            return None;
        }
        seen[j] = true;
        label = label.then(data.nodes[j], &data);
    }
    let score = data.finish(label);
    Some((
        score.cost,
        score.warp,
        score.excess[..p.resources.len()].to_vec(),
    ))
}

#[cfg(test)]
#[allow(dead_code)]
pub fn diagnostic_exchange(
    p: &Problem,
    routes: Vec<Vec<usize>>,
    jobs: [usize; 2],
    weights: &penalized_population::Penalties,
) -> Option<Vec<Vec<usize>>> {
    if !supports(p) || p.validate().is_err() {
        return None;
    }
    let data = Data::new(p, Instant::now() + Duration::from_secs(1))?;
    let s = State::new(&data, routes);
    let (a, i, b, j) = (
        s.owner[jobs[0]],
        s.position[jobs[0]],
        s.owner[jobs[1]],
        s.position[jobs[1]],
    );
    if a == b || a == NONE || b == NONE {
        return None;
    }
    let mut capacity = [0.; DIM];
    for (x, &y) in capacity.iter_mut().zip(&weights.capacity) {
        *x = y;
    }
    let w = Weights {
        capacity,
        warp: weights.time_warp,
    };
    let mut stats = Stats::default();
    let (left, _) = best_exchange(&data, &s, a, i, f(b, j, j + 1), &w, &mut stats);
    let (right, _) = best_exchange(&data, &s, b, j, f(a, i, i + 1), &w, &mut stats);
    let mut result: Vec<_> = s.routes.iter().map(|r| r.jobs.clone()).collect();
    result[a] = materialize(&s, &left);
    result[b] = materialize(&s, &right);
    Some(result)
}

#[cfg(test)]
#[allow(dead_code)]
pub fn diagnostic_cover(
    n: usize,
    columns: &[(Vec<usize>, f64)],
    fleet: usize,
    incumbent: f64,
    deadline: Instant,
) -> Option<(f64, Vec<usize>)> {
    if n == 0 || n > 256 || fleet == 0 {
        return None;
    }
    let mut converted = vec![];
    for (jobs, &cost) in columns.iter().map(|(a, b)| (a, b)) {
        if jobs.is_empty() || !cost.is_finite() || cost < 0. {
            return None;
        }
        let mut mask = [0; 4];
        for &j in jobs {
            if j >= n || mask[j / 64] & (1u64 << (j % 64)) != 0 {
                return None;
            }
            mask[j / 64] |= 1u64 << (j % 64);
        }
        converted.push(Column {
            mask,
            jobs: jobs.clone(),
            cost,
            stamp: 0,
        });
    }
    let (selected, _) = run_cover(&converted, n, fleet, incumbent, deadline)?;
    let selected = selected?;
    let cost = selected.iter().map(|&i| converted[i].cost).sum();
    Some((cost, selected))
}
