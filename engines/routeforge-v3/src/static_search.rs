//! Original segment-based static delivery local search.
//!
//! Algorithmic references and guard derivation: research/competitive-static.md.
//! No source from the inspected MIT PyVRP/HGS implementations is copied here.
//! A segment maps arrival `t` to `max(t + elapsed, earliest_end)` on the domain
//! `t <= latest_start`. Composition is associative, including directed arcs.
use crate::{model::*, schedule::schedule, travel::Network};
use std::{collections::HashSet, time::Instant};

const DIM: usize = 4;
const NONE: usize = usize::MAX;

#[derive(Clone, Copy, Debug, Default)]
pub struct SearchStats {
    pub supported: bool,
    pub candidate_evaluations: usize,
    pub accepted_moves: usize,
    pub perturbations: usize,
    pub restarts: usize,
    pub replay_rejections: usize,
    pub ruin_attempts: usize,
    pub ruin_successes: usize,
}

#[derive(Clone, Copy, Debug)]
struct Segment {
    first: usize,
    last: usize,
    elapsed: f64,
    earliest_end: f64,
    latest_start: f64,
    distance: f64,
    load: [f64; DIM],
    count: usize,
    valid: bool,
}
impl Segment {
    const EMPTY: Self = Self {
        first: NONE,
        last: NONE,
        elapsed: 0.,
        earliest_end: f64::NEG_INFINITY,
        latest_start: f64::INFINITY,
        distance: 0.,
        load: [0.; DIM],
        count: 0,
        valid: true,
    };
    fn node(location: usize, window: Window, service: f64) -> Self {
        Self {
            first: location,
            last: location,
            elapsed: service,
            earliest_end: window.start_s + service,
            latest_start: window.end_s,
            ..Self::EMPTY
        }
    }
    fn job(p: &Problem, job: usize) -> Self {
        let j = &p.jobs[job];
        let place = &j.activities[0].places[0];
        let mut s = Self::node(place.location, place.windows[0], place.service_s);
        s.count = 1;
        for d in 0..p.resources.len() {
            s.load[d] = j.initial(d);
        }
        s
    }
    fn join(self, rhs: Self, arcs: &Arcs<'_>) -> Self {
        if self.first == NONE {
            return rhs;
        }
        if rhs.first == NONE {
            return self;
        }
        let (distance, travel) = arcs.edge(self.last, rhs.first);
        let mut load = self.load;
        for (x, y) in load.iter_mut().zip(rhs.load) {
            *x += y;
        }
        Self {
            first: self.first,
            last: rhs.last,
            elapsed: self.elapsed + travel + rhs.elapsed,
            earliest_end: (self.earliest_end + travel + rhs.elapsed).max(rhs.earliest_end),
            latest_start: self
                .latest_start
                .min(rhs.latest_start - travel - self.elapsed),
            distance: self.distance + distance + rhs.distance,
            load,
            count: self.count + rhs.count,
            valid: self.valid
                && rhs.valid
                && distance.is_finite()
                && travel.is_finite()
                && self.earliest_end + travel <= rhs.latest_start + EPS,
        }
    }
}

struct Arcs<'a> {
    net: Network<'a>,
    dense: Vec<(f64, f64)>,
    size: usize,
}
impl<'a> Arcs<'a> {
    fn new(p: &'a Problem, deadline: Instant) -> Self {
        let net = Network::new(p);
        let size = p.locations.len();
        let mut dense = Vec::new();
        // Cache synthetic square roots and borrowed-matrix bounds checks only
        // when memory and setup are small. Large instances remain sparse.
        if size <= 1800 {
            dense.reserve(size * size);
            'rows: for a in 0..size {
                if Instant::now() >= deadline {
                    dense.clear();
                    break 'rows;
                }
                for b in 0..size {
                    dense.push(net.base(a, b).unwrap_or((f64::INFINITY, f64::INFINITY)));
                }
            }
        }
        Self { net, dense, size }
    }
    #[inline]
    fn edge(&self, a: usize, b: usize) -> (f64, f64) {
        if self.dense.is_empty() {
            self.net
                .base(a, b)
                .unwrap_or((f64::INFINITY, f64::INFINITY))
        } else {
            self.dense[a * self.size + b]
        }
    }
}

struct CachedRoute {
    jobs: Vec<usize>,
    size: usize,
    forward: Vec<Segment>,
    reverse: Vec<Segment>,
    cost: f64,
    prefix: Vec<Segment>,
    suffix: Vec<Segment>,
}
impl CachedRoute {
    fn new(p: &Problem, arcs: &Arcs<'_>, vehicle: usize, jobs: Vec<usize>) -> Option<Self> {
        let size = jobs.len().next_power_of_two().max(1);
        let mut forward = vec![Segment::EMPTY; 2 * size];
        let mut reverse = forward.clone();
        for (i, &j) in jobs.iter().enumerate() {
            forward[size + i] = Segment::job(p, j);
            reverse[size + i] = forward[size + i];
        }
        for i in (1..size).rev() {
            forward[i] = forward[i * 2].join(forward[i * 2 + 1], arcs);
            reverse[i] = reverse[i * 2 + 1].join(reverse[i * 2], arcs);
        }
        let cost = route_cost(p, arcs, vehicle, forward[1])?;
        // Most move assemblies contain endpoint fragments and blocks <=3.
        // Their exact aggregate labels avoid repeated logarithmic tree scans.
        // Trees still cover arbitrary forward/reverse middle fragments.
        let mut prefix = vec![Segment::EMPTY; jobs.len() + 1];
        let mut suffix = prefix.clone();
        for i in 0..jobs.len() {
            prefix[i + 1] = prefix[i].join(forward[size + i], arcs);
        }
        for i in (0..jobs.len()).rev() {
            suffix[i] = forward[size + i].join(suffix[i + 1], arcs);
        }
        Some(Self {
            jobs,
            size,
            forward,
            reverse,
            cost,
            prefix,
            suffix,
        })
    }
    fn range(&self, lo: usize, hi: usize, reversed: bool, arcs: &Arcs<'_>) -> Segment {
        if !reversed && lo == 0 {
            return self.prefix[hi];
        }
        if !reversed && hi == self.jobs.len() {
            return self.suffix[lo];
        }
        if hi - lo <= 3 {
            let mut result = Segment::EMPTY;
            for i in lo..hi {
                result = if reversed {
                    self.forward[self.size + i].join(result, arcs)
                } else {
                    result.join(self.forward[self.size + i], arcs)
                };
            }
            return result;
        }
        self.tree_range(lo, hi, reversed, arcs)
    }
    fn tree_range(&self, mut lo: usize, mut hi: usize, reversed: bool, arcs: &Arcs<'_>) -> Segment {
        let mut left = Segment::EMPTY;
        let mut right = Segment::EMPTY;
        lo += self.size;
        hi += self.size;
        while lo < hi {
            if lo & 1 == 1 {
                left = if reversed {
                    self.reverse[lo].join(left, arcs)
                } else {
                    left.join(self.forward[lo], arcs)
                };
                lo += 1;
            }
            if hi & 1 == 1 {
                hi -= 1;
                right = if reversed {
                    right.join(self.reverse[hi], arcs)
                } else {
                    self.forward[hi].join(right, arcs)
                };
            }
            lo /= 2;
            hi /= 2;
        }
        if reversed {
            right.join(left, arcs)
        } else {
            left.join(right, arcs)
        }
    }
}

fn route_cost(p: &Problem, arcs: &Arcs<'_>, vehicle: usize, middle: Segment) -> Option<f64> {
    if middle.count == 0 {
        return Some(0.);
    }
    let v = &p.vehicles[vehicle];
    if v.max_stops.is_some_and(|n| middle.count > n)
        || v.max_places.is_some_and(|n| middle.count > n)
        || v.capacity
            .iter()
            .enumerate()
            .any(|(d, &q)| middle.load[d] > q + EPS)
    {
        return None;
    }
    let all = Segment::node(v.start, v.shift, 0.)
        .join(middle, arcs)
        .join(Segment::node(v.end, v.shift, 0.), arcs);
    if !all.valid || all.latest_start < v.shift.start_s - EPS {
        return None;
    }
    let departure = if v.fixed_start {
        v.shift.start_s
    } else {
        all.latest_start
    };
    let duration = all.elapsed.max(all.earliest_end - departure);
    if v.max_distance_m.is_some_and(|n| all.distance > n + EPS)
        || v.max_route_duration_s.is_some_and(|n| duration > n + EPS)
    {
        return None;
    }
    let cost = all.distance * p.objective.per_distance_m
        + duration * p.objective.per_duration_s
        + p.objective.per_vehicle;
    cost.is_finite().then_some(cost)
}

#[derive(Clone, Copy)]
struct Piece {
    route: usize,
    lo: usize,
    hi: usize,
    reversed: bool,
}
impl Piece {
    const EMPTY: Self = Self {
        route: 0,
        lo: 0,
        hi: 0,
        reversed: false,
    };
    fn new(route: usize, lo: usize, hi: usize) -> Self {
        Self {
            route,
            lo,
            hi,
            reversed: false,
        }
    }
    fn reversed(route: usize, lo: usize, hi: usize) -> Self {
        Self {
            route,
            lo,
            hi,
            reversed: true,
        }
    }
}
#[derive(Clone, Copy)]
struct Assembly {
    pieces: [Piece; 5],
    len: usize,
}
impl Assembly {
    const EMPTY: Self = Self {
        pieces: [Piece::EMPTY; 5],
        len: 0,
    };
    fn new(parts: &[Piece]) -> Self {
        let mut x = Self::EMPTY;
        for &part in parts {
            if part.lo < part.hi {
                x.pieces[x.len] = part;
                x.len += 1;
            }
        }
        x
    }
    fn segment(self, routes: &[CachedRoute], arcs: &Arcs<'_>) -> Segment {
        self.pieces[..self.len].iter().fold(Segment::EMPTY, |s, p| {
            s.join(routes[p.route].range(p.lo, p.hi, p.reversed, arcs), arcs)
        })
    }
    fn collect(self, routes: &[CachedRoute]) -> Vec<usize> {
        let mut result = Vec::new();
        for p in &self.pieces[..self.len] {
            let part = &routes[p.route].jobs[p.lo..p.hi];
            if p.reversed {
                result.extend(part.iter().rev().copied());
            } else {
                result.extend_from_slice(part);
            }
        }
        result
    }
}
#[derive(Clone, Copy)]
struct Move {
    a: usize,
    b: usize,
    left: Assembly,
    right: Assembly,
    delta: f64,
}

struct Search<'a> {
    p: &'a Problem,
    arcs: Arcs<'a>,
    routes: Vec<CachedRoute>,
    neighbours: Vec<Vec<usize>>,
    owner: Vec<usize>,
    position: Vec<usize>,
    stats: SearchStats,
    random: u64,
}
impl Search<'_> {
    fn rand(&mut self, upper: usize) -> usize {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        self.random as usize % upper.max(1)
    }
    fn indices(&mut self, vehicle: usize) {
        for (pos, &j) in self.routes[vehicle].jobs.iter().enumerate() {
            self.owner[j] = vehicle;
            self.position[j] = pos;
        }
    }
    fn evaluate(&mut self, a: usize, b: usize, left: Assembly, right: Assembly) -> Option<Move> {
        self.stats.candidate_evaluations += 1;
        let lc = route_cost(
            self.p,
            &self.arcs,
            a,
            left.segment(&self.routes, &self.arcs),
        )?;
        let rc = if a == b {
            0.
        } else {
            route_cost(
                self.p,
                &self.arcs,
                b,
                right.segment(&self.routes, &self.arcs),
            )?
        };
        let old = self.routes[a].cost + if a == b { 0. } else { self.routes[b].cost };
        Some(Move {
            a,
            b,
            left,
            right,
            delta: lc + rc - old,
        })
    }
    fn consider(
        &mut self,
        a: usize,
        b: usize,
        left: Assembly,
        right: Assembly,
        best: &mut Option<Move>,
    ) {
        if let Some(m) = self.evaluate(a, b, left, right)
            && m.delta < -1e-7
            && best.is_none_or(|old| m.delta < old.delta - 1e-9)
        {
            *best = Some(m);
        }
    }
    fn commit(&mut self, m: Move) -> bool {
        let left = m.left.collect(&self.routes);
        let right = m.right.collect(&self.routes);
        let Some(a) = CachedRoute::new(self.p, &self.arcs, m.a, left) else {
            return false;
        };
        let b = if m.a == m.b {
            None
        } else {
            let Some(r) = CachedRoute::new(self.p, &self.arcs, m.b, right) else {
                return false;
            };
            Some(r)
        };
        // Independent rich replay is paid only for the accepted move, never for
        // its thousands of rejected constant-size segment proposals.
        let p = self.p;
        let a_stops: Vec<_> = a
            .jobs
            .iter()
            .map(|&job| StopRef { job, activity: 0 })
            .collect();
        let Ok(ar) = schedule(p, &self.arcs.net, m.a, &a_stops, None) else {
            self.stats.replay_rejections += 1;
            return false;
        };
        let mut actual = ar.objective_cost;
        if let Some(r) = &b {
            let stops: Vec<_> = r
                .jobs
                .iter()
                .map(|&job| StopRef { job, activity: 0 })
                .collect();
            let Ok(br) = schedule(p, &self.arcs.net, m.b, &stops, None) else {
                self.stats.replay_rejections += 1;
                return false;
            };
            actual += br.objective_cost;
        }
        let expected = a.cost + b.as_ref().map_or(0., |r| r.cost);
        if (actual - expected).abs() > 1e-5 * (1. + expected.abs()) {
            self.stats.replay_rejections += 1;
            return false;
        }
        self.routes[m.a] = a;
        if let Some(b) = b {
            self.routes[m.b] = b;
        }
        self.indices(m.a);
        if m.a != m.b {
            self.indices(m.b);
        }
        true
    }
    fn relocate(&self, a: usize, i: usize, len: usize, b: usize, j: usize) -> (Assembly, Assembly) {
        let n = self.routes[a].jobs.len();
        let m = self.routes[b].jobs.len();
        let piece = Piece::new(a, i, i + len);
        if a != b {
            (
                Assembly::new(&[Piece::new(a, 0, i), Piece::new(a, i + len, n)]),
                Assembly::new(&[Piece::new(b, 0, j), piece, Piece::new(b, j, m)]),
            )
        } else if j <= i {
            (
                Assembly::new(&[
                    Piece::new(a, 0, j),
                    piece,
                    Piece::new(a, j, i),
                    Piece::new(a, i + len, n),
                ]),
                Assembly::EMPTY,
            )
        } else {
            (
                Assembly::new(&[
                    Piece::new(a, 0, i),
                    Piece::new(a, i + len, j),
                    piece,
                    Piece::new(a, j, n),
                ]),
                Assembly::EMPTY,
            )
        }
    }
    fn removed_inserted(
        &self,
        a: usize,
        remove: usize,
        b: usize,
        take: usize,
        gap: usize,
    ) -> Assembly {
        let n = self.routes[a].jobs.len();
        let incoming = Piece::new(b, take, take + 1);
        if gap <= remove {
            Assembly::new(&[
                Piece::new(a, 0, gap),
                incoming,
                Piece::new(a, gap, remove),
                Piece::new(a, remove + 1, n),
            ])
        } else {
            Assembly::new(&[
                Piece::new(a, 0, remove),
                Piece::new(a, remove + 1, gap),
                incoming,
                Piece::new(a, gap, n),
            ])
        }
    }
    fn insertion_gaps(&self, job: usize, vehicle: usize, remove: usize) -> Vec<usize> {
        let r = &self.routes[vehicle];
        let v = &self.p.vehicles[vehicle];
        let loc = |j: usize| self.p.jobs[j].activities[0].places[0].location;
        let at = loc(job);
        let mut ranked = [(f64::INFINITY, 0usize); 3];
        for gap in 0..=r.jobs.len() {
            if gap == remove || gap == remove + 1 {
                continue;
            }
            let before = if gap == 0 {
                v.start
            } else {
                loc(r.jobs[gap - 1])
            };
            let after = if gap == r.jobs.len() {
                v.end
            } else {
                loc(r.jobs[gap])
            };
            let delta = self.arcs.edge(before, at).0 + self.arcs.edge(at, after).0
                - self.arcs.edge(before, after).0;
            if delta < ranked[2].0 {
                ranked[2] = (delta, gap);
                ranked.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            }
        }
        let mut gaps = vec![remove];
        gaps.extend(ranked.into_iter().filter(|x| x.0.is_finite()).map(|x| x.1));
        gaps
    }
    fn descent(&mut self, deadline: Instant) {
        let n = self.p.jobs.len();
        for pass in 0..1000 {
            let mut changes = 0;
            let start = self.rand(n);
            for offset in 0..n {
                if Instant::now() >= deadline {
                    return;
                }
                let u = (start + offset) % n;
                let a = self.owner[u];
                if a == NONE {
                    continue;
                }
                let i = self.position[u];
                let alen = self.routes[a].jobs.len();
                let mut best = None;
                // Copying this tiny fixed neighbor list permits mutable counters,
                // while route candidate sequences stay allocation-free.
                let adjacent = self.neighbours[u].clone();
                for v in adjacent {
                    let b = self.owner[v];
                    if b == NONE {
                        continue;
                    }
                    let j = self.position[v];
                    let blen = self.routes[b].jobs.len();
                    for len in 1..=3.min(alen - i) {
                        for gap in [j, j + 1] {
                            if a == b && gap >= i && gap <= i + len {
                                continue;
                            }
                            let (left, right) = self.relocate(a, i, len, b, gap);
                            self.consider(a, b, left, right, &mut best);
                        }
                    }
                    if a == b {
                        let lo = i.min(j);
                        let hi = i.max(j) + 1;
                        if hi > lo + 1 {
                            self.consider(
                                a,
                                a,
                                Assembly::new(&[
                                    Piece::new(a, 0, lo),
                                    Piece::reversed(a, lo, hi),
                                    Piece::new(a, hi, alen),
                                ]),
                                Assembly::EMPTY,
                                &mut best,
                            );
                        }
                    } else {
                        for x in 1..=2.min(alen - i) {
                            for y in 1..=2.min(blen - j) {
                                self.consider(
                                    a,
                                    b,
                                    Assembly::new(&[
                                        Piece::new(a, 0, i),
                                        Piece::new(b, j, j + y),
                                        Piece::new(a, i + x, alen),
                                    ]),
                                    Assembly::new(&[
                                        Piece::new(b, 0, j),
                                        Piece::new(a, i, i + x),
                                        Piece::new(b, j + y, blen),
                                    ]),
                                    &mut best,
                                );
                            }
                        }
                        // Both cut orientations, including empty tails.
                        for (cut_a, cut_b) in [(i, j), (i + 1, j + 1)] {
                            self.consider(
                                a,
                                b,
                                Assembly::new(&[
                                    Piece::new(a, 0, cut_a),
                                    Piece::new(b, cut_b, blen),
                                ]),
                                Assembly::new(&[
                                    Piece::new(b, 0, cut_b),
                                    Piece::new(a, cut_a, alen),
                                ]),
                                &mut best,
                            );
                        }
                        // SWAP*: jobs need not occupy each other's old position.
                        // Top distance gaps plus each new removal bridge are a
                        // bounded neighborhood; exact TW feasibility is checked.
                        if pass % 2 == 0 {
                            let left_gaps = self.insertion_gaps(v, a, i);
                            let right_gaps = self.insertion_gaps(u, b, j);
                            let left = left_gaps
                                .into_iter()
                                .filter_map(|g| {
                                    let seq = self.removed_inserted(a, i, b, j, g);
                                    route_cost(
                                        self.p,
                                        &self.arcs,
                                        a,
                                        seq.segment(&self.routes, &self.arcs),
                                    )
                                    .map(|c| (c, seq))
                                })
                                .min_by(|x, y| x.0.total_cmp(&y.0));
                            let right = right_gaps
                                .into_iter()
                                .filter_map(|g| {
                                    let seq = self.removed_inserted(b, j, a, i, g);
                                    route_cost(
                                        self.p,
                                        &self.arcs,
                                        b,
                                        seq.segment(&self.routes, &self.arcs),
                                    )
                                    .map(|c| (c, seq))
                                })
                                .min_by(|x, y| x.0.total_cmp(&y.0));
                            if let (Some((_, left)), Some((_, right))) = (left, right) {
                                self.consider(a, b, left, right, &mut best);
                            }
                        }
                    }
                }
                if let Some(m) = best
                    && self.commit(m)
                {
                    self.stats.accepted_moves += 1;
                    changes += 1;
                }
            }
            if changes == 0 {
                return;
            }
        }
    }
    fn perturb(&mut self, strength: usize, deadline: Instant) -> bool {
        let mut changed = false;
        let mut accepted = 0;
        for _ in 0..strength * 500 {
            if Instant::now() >= deadline {
                break;
            }
            let u = self.rand(self.owner.len());
            let a = self.owner[u];
            if a == NONE || self.neighbours[u].is_empty() {
                continue;
            }
            let ni = self.rand(self.neighbours[u].len());
            let v = self.neighbours[u][ni];
            let b = self.owner[v];
            if b == NONE {
                continue;
            }
            let i = self.position[u];
            let j = self.position[v];
            let mode = self.rand(5);
            let (left, right) = if mode <= 1 {
                if a == b && (j == i || j == i + 1) {
                    continue;
                }
                self.relocate(a, i, 1, b, j)
            } else if mode == 2 && a != b {
                (
                    Assembly::new(&[
                        Piece::new(a, 0, i),
                        Piece::new(b, j, self.routes[b].jobs.len()),
                    ]),
                    Assembly::new(&[
                        Piece::new(b, 0, j),
                        Piece::new(a, i, self.routes[a].jobs.len()),
                    ]),
                )
            } else if a == b {
                if i == j {
                    continue;
                }
                let lo = i.min(j);
                let hi = i.max(j) + 1;
                (
                    Assembly::new(&[
                        Piece::new(a, 0, lo),
                        Piece::reversed(a, lo, hi),
                        Piece::new(a, hi, self.routes[a].jobs.len()),
                    ]),
                    Assembly::EMPTY,
                )
            } else {
                (
                    self.removed_inserted(a, i, b, j, i),
                    self.removed_inserted(b, j, a, i, j),
                )
            };
            if let Some(m) = self.evaluate(a, b, left, right)
                && self.commit(m)
            {
                self.stats.perturbations += 1;
                changed = true;
                accepted += 1;
                if accepted >= strength {
                    break;
                }
            }
        }
        changed
    }

    fn restore(&mut self, saved: &[Vec<usize>]) {
        for (v, jobs) in saved.iter().enumerate() {
            self.routes[v] = CachedRoute::new(self.p, &self.arcs, v, jobs.clone())
                .expect("saved feasible route");
            self.indices(v);
        }
    }

    fn ruin_recreate(&mut self, strength: usize, deadline: Instant) -> bool {
        if Instant::now() >= deadline {
            return false;
        }
        self.stats.ruin_attempts += 1;
        let n = self.p.jobs.len();
        let mut anchor = NONE;
        for _ in 0..n {
            let j = self.rand(n);
            if self.owner[j] != NONE {
                anchor = j;
                break;
            }
        }
        if anchor == NONE {
            return false;
        }
        let saved: Vec<_> = self.routes.iter().map(|r| r.jobs.clone()).collect();
        let mut pool = self.routes[self.owner[anchor]].jobs.clone();
        pool.extend(
            self.neighbours[anchor]
                .iter()
                .copied()
                .filter(|&j| self.owner[j] != NONE),
        );
        pool.sort_unstable();
        pool.dedup();
        // Vary spatially related removals. The anchor route is not always
        // destroyed in its entirety, retaining useful time-window structure.
        for i in (1..pool.len()).rev() {
            let j = self.rand(i + 1);
            pool.swap(i, j);
        }
        pool.truncate(strength.min(pool.len()));
        if pool.is_empty() {
            return false;
        }
        let mut removed = vec![false; n];
        let mut vehicles = Vec::new();
        for &j in &pool {
            removed[j] = true;
            vehicles.push(self.owner[j]);
        }
        for &j in &pool {
            vehicles.extend(
                self.neighbours[j]
                    .iter()
                    .filter_map(|&q| (self.owner[q] != NONE).then_some(self.owner[q])),
            );
        }
        vehicles.extend(
            self.routes
                .iter()
                .enumerate()
                .filter(|(_, r)| r.jobs.is_empty())
                .take(4)
                .map(|(v, _)| v),
        );
        vehicles.sort_unstable();
        vehicles.dedup();
        let mut changed = Vec::new();
        for (v, jobs) in saved.iter().enumerate() {
            if !jobs.iter().any(|&j| removed[j]) {
                continue;
            }
            let remaining = jobs.iter().copied().filter(|&j| !removed[j]).collect();
            let Some(route) = CachedRoute::new(self.p, &self.arcs, v, remaining) else {
                self.restore(&saved);
                return false;
            };
            self.routes[v] = route;
            changed.push(v);
        }
        for &j in &pool {
            self.owner[j] = NONE;
        }
        while !pool.is_empty() && Instant::now() < deadline {
            let mut chosen: Option<(usize, f64, f64, usize, usize)> = None;
            for (index, &job) in pool.iter().enumerate() {
                let node = Segment::job(self.p, job);
                let mut best = (f64::INFINITY, NONE, 0);
                let mut second = f64::INFINITY;
                for &v in &vehicles {
                    let route = &self.routes[v];
                    let mut route_best = (f64::INFINITY, 0);
                    for gap in 0..=route.jobs.len() {
                        self.stats.candidate_evaluations += 1;
                        let segment = route
                            .range(0, gap, false, &self.arcs)
                            .join(node, &self.arcs)
                            .join(
                                route.range(gap, route.jobs.len(), false, &self.arcs),
                                &self.arcs,
                            );
                        if let Some(cost) = route_cost(self.p, &self.arcs, v, segment) {
                            let delta = cost - route.cost;
                            if delta < route_best.0 {
                                route_best = (delta, gap);
                            }
                        }
                    }
                    if route_best.0 < best.0 {
                        second = best.0;
                        best = (route_best.0, v, route_best.1);
                    } else if route_best.0 < second {
                        second = route_best.0;
                    }
                }
                if best.1 == NONE {
                    continue;
                }
                let regret = if second.is_finite() {
                    second - best.0
                } else {
                    1e12
                };
                if chosen.is_none_or(|old| {
                    regret > old.1 + EPS || ((regret - old.1).abs() <= EPS && best.0 < old.2)
                }) {
                    chosen = Some((index, regret, best.0, best.1, best.2));
                }
            }
            let Some((index, _, _, vehicle, gap)) = chosen else {
                break;
            };
            let job = pool.swap_remove(index);
            let mut jobs = self.routes[vehicle].jobs.clone();
            jobs.insert(gap, job);
            self.routes[vehicle] =
                CachedRoute::new(self.p, &self.arcs, vehicle, jobs).expect("checked insertion");
            self.owner[job] = vehicle;
            changed.push(vehicle);
        }
        if !pool.is_empty() {
            self.restore(&saved);
            return false;
        }
        changed.sort_unstable();
        changed.dedup();
        for &v in &changed {
            let stops: Vec<_> = self.routes[v]
                .jobs
                .iter()
                .map(|&job| StopRef { job, activity: 0 })
                .collect();
            let actual = schedule(self.p, &self.arcs.net, v, &stops, None);
            let invalid = match actual {
                Ok(r) => {
                    (r.objective_cost - self.routes[v].cost).abs()
                        > 1e-5 * (1. + r.objective_cost.abs())
                }
                Err(_) => true,
            };
            if invalid {
                self.stats.replay_rejections += 1;
                self.restore(&saved);
                return false;
            }
        }
        for v in changed {
            self.indices(v);
        }
        self.stats.ruin_successes += 1;
        true
    }
}

/// Exact profile guard for this specialized backend. No rich feature is omitted.
/// The caller must validate the complete problem before indexing its model.
pub fn supports(p: &Problem) -> bool {
    !p.has_advanced_constraints() && !p.jobs.is_empty() && !p.vehicles.is_empty() && p.resources.len() <= DIM
        && p.conditions.is_empty() && p.seat_dimension().is_none()
        && p.vehicles.iter().all(|v| v.fuel.is_none() && v.locked_prefix.is_empty()
            && v.visited_locations.is_empty() && v.depot_loading_allowed && !v.no_mixed_passengers)
        && p.jobs.iter().all(|j| !j.already_onboard && j.max_ride_time_s.is_none()
            && j.allowed_vehicle_ids.is_none() && j.forbidden_vehicle_ids.is_empty()
            && j.required_skills.is_empty() && j.activities.len() == 1
            && j.activities[0].places.len() == 1
            && j.activities[0].places[0].windows.len() == 1
            && j.activities[0].places[0].allowed_vehicle_ids.is_none()
            && matches!(j.activities[0].kind, ActivityKind::Delivery | ActivityKind::Visit)
            && (0..p.resources.len()).all(|d| (j.activities[0].load_change[d] + j.initial(d)).abs() <= EPS))
        // Counting places as jobs is exact only for unique customer locations,
        // or when every place bound is provably nonbinding.
        && (p.vehicles.iter().all(|v| v.max_places.is_none_or(|n| n >= p.jobs.len()))
            || p.jobs.iter().map(|j| j.activities[0].places[0].location).collect::<HashSet<_>>().len() == p.jobs.len())
}

fn neighbours(p: &Problem, arcs: &Arcs<'_>, deadline: Instant) -> Vec<Vec<usize>> {
    let n = p.jobs.len();
    // Paired static probes favor a wider neighborhood at medium scale; keep
    // small-instance and large sparse-search work bounds unchanged.
    let k = n
        .saturating_sub(1)
        .min(if (500..=2000).contains(&n) { 48 } else { 32 });
    let locations: Vec<_> = p
        .jobs
        .iter()
        .map(|j| j.activities[0].places[0].location)
        .collect();
    // At large geometric scales an x-rank strip omits nearby customers in
    // other y bands. Exact planar neighbors keep linear index storage; small
    // problems and arbitrary directed matrices retain the existing policy.
    let points: Vec<_> = match &p.travel {
        TravelData::SyntheticEuclidean { coordinates_m, .. } if n > 2500 => locations
            .iter()
            .map(|&location| coordinates_m[location])
            .collect(),
        _ => vec![],
    };
    let spatial = if points.is_empty() {
        None
    } else {
        crate::spatial::KdTree::new(&points)
    };
    let mut order: Vec<_> = (0..n).collect();
    if let TravelData::SyntheticEuclidean { coordinates_m, .. } = &p.travel {
        order.sort_unstable_by(|&a, &b| {
            coordinates_m[locations[a]][0].total_cmp(&coordinates_m[locations[b]][0])
        });
    } else if n > 2500 {
        order.sort_unstable_by(|&a, &b| {
            arcs.edge(p.vehicles[0].start, locations[a])
                .0
                .total_cmp(&arcs.edge(p.vehicles[0].start, locations[b]).0)
        });
    }
    let mut position = vec![0; n];
    for (i, &j) in order.iter().enumerate() {
        position[j] = i;
    }
    let mut result = vec![Vec::new(); n];
    for u in 0..n {
        if Instant::now() >= deadline {
            break;
        }
        let mut candidates: Vec<_> = if let Some(tree) = &spatial {
            tree.nearest(points[u], Some(u), k)
        } else if n <= 2500 {
            (0..n).filter(|&v| v != u).collect()
        } else {
            order[position[u].saturating_sub(96)..(position[u] + 97).min(n)]
                .iter()
                .copied()
                .filter(|&v| v != u)
                .collect()
        };
        let loc = locations[u];
        let rank = |v: usize| {
            let place = &p.jobs[v].activities[0].places[0];
            let other = &p.jobs[u].activities[0].places[0];
            let (distance, travel) = arcs.edge(loc, locations[v]);
            // Static directed spatial proximity plus time incompatibility.
            distance
                + (other.windows[0].start_s + other.service_s + travel - place.windows[0].end_s)
                    .max(0.)
                    * 0.1
        };
        if candidates.len() > k {
            candidates.select_nth_unstable_by(k, |&a, &b| rank(a).total_cmp(&rank(b)));
            candidates.truncate(k);
        }
        candidates.sort_unstable_by(|&a, &b| rank(a).total_cmp(&rank(b)));
        result[u] = candidates;
    }
    result
}

/// Improve a verified full-fleet-indexed incumbent without changing its served
/// job set. Unsupported rich profiles return immediately. The final publication
/// is independently rescheduled and never increases actual incumbent cost.
pub fn improve(p: &Problem, routes: &mut [Route], deadline: Instant) -> SearchStats {
    improve_seeded(p, routes, deadline, p.config.seed)
}

/// Explicit worker RNG stream without cloning or changing the input problem.
/// All profile guards, served-set invariants and canonical incumbent floors
/// match `improve`; callers can diversify parallel workers with distinct seeds.
pub fn improve_seeded(
    p: &Problem,
    routes: &mut [Route],
    deadline: Instant,
    seed: u64,
) -> SearchStats {
    let mut stats = SearchStats::default();
    if Instant::now() >= deadline
        || p.validate().is_err()
        || !supports(p)
        || routes.len() != p.vehicles.len()
    {
        return stats;
    }
    let mut owner = vec![NONE; p.jobs.len()];
    for (v, r) in routes.iter().enumerate() {
        if r.vehicle_id != p.vehicles[v].id {
            return stats;
        }
        for s in &r.stops {
            if s.job >= p.jobs.len() || s.activity != 0 || owner[s.job] != NONE {
                return stats;
            }
            owner[s.job] = v;
        }
    }
    let arcs = Arcs::new(p, deadline);
    let initial: Option<Vec<_>> = routes
        .iter()
        .enumerate()
        .map(|(v, r)| CachedRoute::new(p, &arcs, v, r.stops.iter().map(|s| s.job).collect()))
        .collect();
    let Some(initial) = initial else {
        return stats;
    };
    let net = &arcs.net;
    let baseline: Option<Vec<_>> = routes
        .iter()
        .enumerate()
        .map(|(v, r)| schedule(p, net, v, &r.stops, None).ok())
        .collect();
    let Some(baseline) = baseline else {
        return stats;
    };
    let floor: f64 = baseline.iter().map(|r| r.objective_cost).sum();
    let near = neighbours(p, &arcs, deadline);
    let mut search = Search {
        p,
        arcs,
        routes: initial,
        neighbours: near,
        owner,
        position: vec![0; p.jobs.len()],
        stats: SearchStats {
            supported: true,
            ..stats
        },
        random: seed.max(1),
    };
    for v in 0..search.routes.len() {
        search.indices(v);
    }
    let mut best_cost = search.routes.iter().map(|r| r.cost).sum::<f64>();
    let mut best: Vec<_> = search.routes.iter().map(|r| r.jobs.clone()).collect();
    let mut stagnation: usize = 0;
    while Instant::now() < deadline {
        search.descent(deadline);
        let cost = search.routes.iter().map(|r| r.cost).sum::<f64>();
        if cost < best_cost - 1e-6 {
            best_cost = cost;
            best = search.routes.iter().map(|r| r.jobs.clone()).collect();
            stagnation = 0;
        } else {
            stagnation += 1;
        }
        if Instant::now() >= deadline {
            break;
        }
        if stagnation & 3 == 0 {
            search.restore(&best);
            search.stats.restarts += 1;
        }
        let strength = 2 + (stagnation / 3).min(10);
        if stagnation & 1 == 1 || !search.perturb(strength, deadline) {
            search.ruin_recreate(6 + (stagnation % 4) * 4, deadline);
        }
    }
    stats = search.stats;
    let replay: Option<Vec<_>> = best
        .into_iter()
        .enumerate()
        .map(|(v, jobs)| {
            let stops: Vec<_> = jobs
                .into_iter()
                .map(|job| StopRef { job, activity: 0 })
                .collect();
            schedule(p, &search.arcs.net, v, &stops, None).ok()
        })
        .collect();
    if let Some(replay) = replay
        && replay.iter().map(|r| r.objective_cost).sum::<f64>() < floor - 1e-6
    {
        routes.clone_from_slice(&replay);
    }
    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endpoint_and_short_block_labels_match_tree_and_directed_window_replay() {
        let mut p = problem();
        p.vehicles[0].fixed_start = true;
        let arcs = Arcs::new(&p, Instant::now() + std::time::Duration::from_secs(1));
        let route = CachedRoute::new(&p, &arcs, 0, vec![0, 1, 2]).unwrap();
        for lo in 0..=3 {
            for hi in lo..=3 {
                for reversed in [false, true] {
                    let cached = route.range(lo, hi, reversed, &arcs);
                    let mut jobs: Vec<_> = route.jobs[lo..hi].to_vec();
                    if reversed {
                        jobs.reverse();
                    }
                    let sequential = jobs
                        .iter()
                        .fold(Segment::EMPTY, |s, &j| s.join(Segment::job(&p, j), &arcs));
                    assert_segment_equal(cached, sequential);
                    assert_segment_equal(cached, route.tree_range(lo, hi, reversed, &arcs));
                    let stops: Vec<_> = jobs
                        .into_iter()
                        .map(|job| StopRef { job, activity: 0 })
                        .collect();
                    let replay = schedule(&p, &arcs.net, 0, &stops, None);
                    let cost = route_cost(&p, &arcs, 0, cached);
                    assert_eq!(cost.is_some(), replay.is_ok());
                    if let (Some(cost), Ok(replay)) = (cost, replay) {
                        assert!((cost - replay.objective_cost).abs() < EPS);
                    }
                }
            }
        }
        // A longer directed route exercises arbitrary non-endpoint tree ranges
        // as well as exact short blocks, loads and both reversed orientations.
        let mut broad = p.clone();
        broad.vehicles[0].capacity[0] = 100.;
        broad.vehicles[0].shift.end_s = 100000.;
        for j in &mut broad.jobs {
            j.activities[0].places[0].windows = vec![Window {
                start_s: 0.,
                end_s: 100000.,
            }];
        }
        let arcs = Arcs::new(&broad, Instant::now() + std::time::Duration::from_secs(1));
        let route = CachedRoute::new(&broad, &arcs, 0, (0..30).map(|i| i % 3).collect()).unwrap();
        for lo in 0..=30 {
            for hi in lo..=30 {
                for reversed in [false, true] {
                    let got = route.range(lo, hi, reversed, &arcs);
                    assert_segment_equal(got, route.tree_range(lo, hi, reversed, &arcs));
                    let mut jobs = route.jobs[lo..hi].to_vec();
                    if reversed {
                        jobs.reverse();
                    }
                    let sequential = jobs.into_iter().fold(Segment::EMPTY, |s, j| {
                        s.join(Segment::job(&broad, j), &arcs)
                    });
                    assert_segment_equal(got, sequential);
                }
            }
        }
    }
    fn assert_segment_equal(a: Segment, b: Segment) {
        assert_eq!(
            (a.first, a.last, a.count, a.valid),
            (b.first, b.last, b.count, b.valid)
        );
        for (x, y) in [
            (a.distance, b.distance),
            (a.elapsed, b.elapsed),
            (a.earliest_end, b.earliest_end),
            (a.latest_start, b.latest_start),
        ] {
            assert!(x == y || (x - y).abs() < EPS);
        }
        assert_eq!(a.load, b.load);
    }
    fn problem() -> Problem {
        serde_json::from_value(serde_json::json!({"locations":["d","a","b","c"],"resources":["kg"],"travel":{"kind":"matrix","distances_m":[[0,7,12,9],[8,0,5,11],[6,2,0,3],[4,10,6,0]],"durations_s":[[0,7,12,9],[8,0,5,11],[6,2,0,3],[4,10,6,0]]},"vehicles":[{"id":"v","start":0,"end":0,"shift":{"start_s":0,"end_s":100},"capacity":[3]}],"jobs":[{"id":"a","initial_load":[1],"activities":[{"id":"a","kind":"delivery","load_change":[-1],"places":[{"location":1,"service_s":2,"windows":[{"start_s":10,"end_s":30}]}]}]},{"id":"b","initial_load":[1],"activities":[{"id":"b","kind":"delivery","load_change":[-1],"places":[{"location":2,"service_s":3,"windows":[{"start_s":18,"end_s":45}]}]}]},{"id":"c","initial_load":[1],"activities":[{"id":"c","kind":"delivery","load_change":[-1],"places":[{"location":3,"service_s":1,"windows":[{"start_s":25,"end_s":60}]}]}]}],"objective":{"per_distance_m":1,"per_duration_s":2,"per_vehicle":5}})).unwrap()
    }
    #[test]
    fn associative_maps_match_independent_forward_schedule_for_all_permutations() {
        let p = problem();
        let arcs = Arcs::new(&p, Instant::now() + std::time::Duration::from_secs(1));
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let [a, b, c] = order.map(|j| Segment::job(&p, j));
            let x = a.join(b, &arcs).join(c, &arcs);
            let y = a.join(b.join(c, &arcs), &arcs);
            assert_eq!(x.valid, y.valid);
            assert!((x.elapsed - y.elapsed).abs() < EPS);
            assert!((x.earliest_end - y.earliest_end).abs() < EPS);
            assert!((x.latest_start - y.latest_start).abs() < EPS);
            for start in 0..75 {
                let mut t = start as f64;
                let mut valid = true;
                let mut previous = None;
                for &j in &order {
                    let place = &p.jobs[j].activities[0].places[0];
                    if let Some(loc) = previous {
                        t += arcs.edge(loc, place.location).1;
                    }
                    t = t.max(place.windows[0].start_s);
                    valid &= t <= place.windows[0].end_s + EPS;
                    t += place.service_s;
                    previous = Some(place.location);
                }
                assert_eq!(valid, x.valid && start as f64 <= x.latest_start + EPS);
                if valid {
                    assert!((t - (start as f64 + x.elapsed).max(x.earliest_end)).abs() < EPS);
                }
            }
        }
    }
    #[test]
    fn every_forward_and_reverse_tree_range_matches_sequential_composition() {
        let mut p = problem();
        p.vehicles[0].capacity[0] = 99.;
        p.vehicles[0].shift.end_s = 4000.;
        for job in &mut p.jobs {
            job.activities[0].places[0].windows[0] = Window {
                start_s: 0.,
                end_s: 3000.,
            };
        }
        let arcs = Arcs::new(&p, Instant::now() + std::time::Duration::from_secs(1));
        let r = CachedRoute::new(&p, &arcs, 0, vec![0, 1, 2, 1, 0, 2, 0, 2, 1]).unwrap();
        for lo in 0..=r.jobs.len() {
            for hi in lo..=r.jobs.len() {
                for reverse in [false, true] {
                    let mut expected = Segment::EMPTY;
                    let mut jobs: Vec<_> = r.jobs[lo..hi].to_vec();
                    if reverse {
                        jobs.reverse();
                    }
                    for j in jobs {
                        expected = expected.join(Segment::job(&p, j), &arcs);
                    }
                    let actual = r.range(lo, hi, reverse, &arcs);
                    assert_eq!(actual.valid, expected.valid);
                    assert_eq!(actual.first, expected.first);
                    assert_eq!(actual.last, expected.last);
                    assert!((actual.distance - expected.distance).abs() < EPS);
                    assert!((actual.elapsed - expected.elapsed).abs() < EPS);
                }
            }
        }
    }

    #[test]
    fn duration_capacity_and_directed_cost_match_integer_departure_enumeration() {
        // All time data are integers; the exact feasible-duration optimum has
        // an integer departure breakpoint, so exhaustive starts are an oracle.
        // This reference reads raw matrix entries, not the production network,
        // scheduler, label concatenation or route_cost recurrence.
        let mut rng = 17u64;
        let mut random = || {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            (rng >> 32) as usize
        };
        for _ in 0..64 {
            let mut p = problem();
            if let TravelData::Matrix {
                distances_m,
                durations_s,
            } = &mut p.travel
            {
                for a in 0..4 {
                    for b in 0..4 {
                        if a != b {
                            distances_m[a][b] = Some((1 + random() % 19) as f64);
                            durations_s[a][b] = Some((1 + random() % 12) as f64);
                        }
                    }
                }
            }
            for job in &mut p.jobs {
                let a = random() % 60;
                let b = a + 5 + random() % 35;
                job.activities[0].places[0].windows[0] = Window {
                    start_s: a as f64,
                    end_s: b as f64,
                };
            }
            p.vehicles[0].capacity[0] = (1 + random() % 3) as f64;
            p.vehicles[0].max_distance_m = Some((30 + random() % 50) as f64);
            for fixed in [false, true] {
                for limited in [false, true] {
                    p.vehicles[0].fixed_start = fixed;
                    p.vehicles[0].max_route_duration_s = limited.then_some(45.);
                    let arcs = Arcs::new(&p, Instant::now() + std::time::Duration::from_secs(1));
                    for order in [
                        [0, 1, 2],
                        [0, 2, 1],
                        [1, 0, 2],
                        [1, 2, 0],
                        [2, 0, 1],
                        [2, 1, 0],
                    ] {
                        let segment = order
                            .iter()
                            .fold(Segment::EMPTY, |s, &j| s.join(Segment::job(&p, j), &arcs));
                        let actual = route_cost(&p, &arcs, 0, segment);
                        let TravelData::Matrix {
                            distances_m,
                            durations_s,
                        } = &p.travel
                        else {
                            unreachable!()
                        };
                        let mut expected: Option<f64> = None;
                        for departure in 0..=if fixed { 0 } else { 100 } {
                            let mut clock = departure as f64;
                            let mut distance = 0.;
                            let mut previous = 0;
                            let mut feasible = true;
                            for &job in &order {
                                let place = &p.jobs[job].activities[0].places[0];
                                clock += durations_s[previous][place.location].unwrap();
                                distance += distances_m[previous][place.location].unwrap();
                                clock = clock.max(place.windows[0].start_s);
                                feasible &= clock <= place.windows[0].end_s + EPS;
                                clock += place.service_s;
                                previous = place.location;
                            }
                            clock += durations_s[previous][0].unwrap();
                            distance += distances_m[previous][0].unwrap();
                            let duration = clock - departure as f64;
                            feasible &= clock <= 100. + EPS
                                && p.vehicles[0].capacity[0] >= 3.
                                && distance <= p.vehicles[0].max_distance_m.unwrap() + EPS
                                && (!limited || duration <= 45. + EPS);
                            if feasible {
                                let cost = distance + 2. * duration + 5.;
                                expected = Some(expected.map_or(cost, |c| c.min(cost)));
                            }
                        }
                        assert_eq!(
                            actual.is_some(),
                            expected.is_some(),
                            "order={order:?}, fixed={fixed}, limited={limited}"
                        );
                        if let (Some(a), Some(b)) = (actual, expected) {
                            assert!((a - b).abs() < EPS, "{a} != {b}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn failed_nonmetric_ruin_restores_every_job_and_required_assignment() {
        let mut p = problem();
        p.required_job_ids = vec!["a".into()];
        for j in &mut p.jobs {
            j.activities[0].places[0].windows[0] = Window {
                start_s: 0.,
                end_s: 90.,
            };
        }
        // The only complete route is d-a-b-c-d. No singleton can return;
        // reconstruction must fail safely, rather than publish dropped jobs.
        if let TravelData::Matrix {
            distances_m,
            durations_s,
        } = &mut p.travel
        {
            for a in 0..4 {
                for b in 0..4 {
                    let edge = if a == b {
                        Some(0.)
                    } else if (a + 1) % 4 == b {
                        Some(1.)
                    } else {
                        None
                    };
                    distances_m[a][b] = edge;
                    durations_s[a][b] = edge;
                }
            }
        }
        p.validate().unwrap();
        let deadline = Instant::now() + std::time::Duration::from_secs(1);
        let arcs = Arcs::new(&p, deadline);
        let route = CachedRoute::new(&p, &arcs, 0, vec![0, 1, 2]).unwrap();
        let mut search = Search {
            p: &p,
            arcs,
            routes: vec![route],
            neighbours: vec![vec![]; 3],
            owner: vec![0; 3],
            position: vec![0, 1, 2],
            stats: SearchStats::default(),
            random: 42,
        };
        let before = search.routes[0].cost;
        assert!(!search.ruin_recreate(3, deadline));
        assert_eq!(search.routes[0].jobs, vec![0, 1, 2]);
        assert_eq!(search.owner, vec![0; 3]);
        assert_eq!(search.position, vec![0, 1, 2]);
        assert_eq!(search.routes[0].cost, before);
        assert_eq!(search.stats.ruin_successes, 0);
    }
}
