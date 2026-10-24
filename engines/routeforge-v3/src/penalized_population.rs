//! Original bounded penalized-population experiment for static homogeneous TW.
//! Internal violations guide search only. Publication always uses the rich
//! scheduler and independent replay, with the verified feasible incumbent floor.
use crate::{
    model::*, schedule::schedule, split_population, static_search, travel::Network, verify::verify,
};
use serde::Serialize;
use std::time::{Duration, Instant};

const NONE: usize = usize::MAX;

#[derive(Clone, Debug, Serialize)]
pub struct Penalties {
    pub capacity: Vec<f64>,
    pub time_warp: f64,
}
impl Penalties {
    fn valid(&self, dimensions: usize) -> bool {
        self.capacity.len() == dimensions
            && self.capacity.iter().all(|v| v.is_finite() && *v > 0.)
            && self.time_warp.is_finite()
            && self.time_warp > 0.
    }
    fn multiplied(&self, factor: f64) -> Self {
        Self {
            capacity: self.capacity.iter().map(|v| v * factor).collect(),
            time_warp: self.time_warp * factor,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct RouteScore {
    pub distance: f64,
    pub base_cost: f64,
    pub capacity_excess: Vec<f64>,
    pub time_warp: f64,
}
impl RouteScore {
    pub fn feasible(&self) -> bool {
        self.base_cost.is_finite()
            && self.time_warp <= EPS
            && self.capacity_excess.iter().all(|v| *v <= EPS)
    }
    pub fn penalized(&self, penalties: &Penalties) -> f64 {
        self.base_cost
            + self.time_warp * penalties.time_warp
            + self
                .capacity_excess
                .iter()
                .zip(&penalties.capacity)
                .map(|(a, b)| a * b)
                .sum::<f64>()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PopulationConfig {
    pub population_size: usize,
    pub bootstrap_ms: u64,
    pub education_ms: u64,
    pub repair_ms: u64,
    pub swap_star: bool,
}
impl Default for PopulationConfig {
    fn default() -> Self {
        Self {
            population_size: 16,
            bootstrap_ms: 80,
            education_ms: 12,
            repair_ms: 8,
            swap_star: false,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct SearchStats {
    pub supported: bool,
    pub offspring: usize,
    pub education_evaluations: usize,
    pub swap_star_evaluations: usize,
    pub swap_star_accepted: usize,
    pub accepted_moves: usize,
    pub infeasible_accepted: usize,
    pub feasible_bests: usize,
    pub repair_attempts: usize,
    pub repair_successes: usize,
    pub penalty_updates: usize,
    pub replay_rejections: usize,
    pub population_peak: usize,
    pub elapsed_ms: u128,
}

/// The narrower experimental guard additionally rejects stop/distance bounds,
/// since those are not soft-penalty dimensions in this implementation.
pub fn supports(p: &Problem) -> bool {
    split_population::supports(p)
        && p.vehicles
            .iter()
            .all(|v| v.max_stops.is_none() && v.max_distance_m.is_none())
}

struct Data<'a> {
    p: &'a Problem,
    distance: Vec<Vec<f64>>,
    duration: Vec<Vec<f64>>,
    near: Vec<Vec<usize>>,
    start: usize,
    end: usize,
    normalized: Penalties,
}
impl<'a> Data<'a> {
    fn new(p: &'a Problem, deadline: Instant) -> Option<Self> {
        let n = p.jobs.len();
        let net = Network::new(p);
        let mut locations: Vec<_> = p
            .jobs
            .iter()
            .map(|j| j.activities[0].places[0].location)
            .collect();
        locations.extend([p.vehicles[0].start, p.vehicles[0].end]);
        let mut distance = vec![vec![0.; n + 2]; n + 2];
        let mut duration = distance.clone();
        let (mut sum_distance, mut sum_duration, mut count) = (0.0_f64, 0.0_f64, 0.0_f64);
        for (a, &from) in locations.iter().enumerate() {
            if Instant::now() >= deadline {
                return None;
            }
            for (b, &to) in locations.iter().enumerate() {
                let (d, t) = if from == to {
                    (0., 0.)
                } else {
                    net.base(from, to).unwrap_or((f64::INFINITY, f64::INFINITY))
                };
                distance[a][b] = d;
                duration[a][b] = t;
                if a < n && b < n && a != b && d.is_finite() && t.is_finite() {
                    sum_distance += d * p.objective.per_distance_m;
                    sum_duration += t;
                    count += 1.;
                }
            }
        }
        let scale = (sum_distance / count.max(1.) + p.objective.per_vehicle / n as f64).max(EPS);
        let time_scale = (sum_duration / count.max(1.)).max(EPS);
        let capacity = (0..p.resources.len())
            .map(|d| {
                let positive: Vec<_> = p
                    .jobs
                    .iter()
                    .map(|j| j.initial(d))
                    .filter(|v| *v > EPS)
                    .collect();
                let mean = positive.iter().sum::<f64>() / (positive.len().max(1) as f64);
                0.1 * scale / if mean > EPS { mean } else { 1. }
            })
            .collect();
        let normalized = Penalties {
            capacity,
            time_warp: 0.5 * scale / time_scale,
        };
        let mut near = vec![Vec::new(); n];
        for a in 0..n {
            if Instant::now() >= deadline {
                return None;
            }
            let from = &p.jobs[a].activities[0].places[0];
            let mut order: Vec<_> = (0..n).filter(|&b| b != a).collect();
            let rank = |b: usize| {
                distance[a][b] * p.objective.per_distance_m
                    + (from.windows[0].start_s + from.service_s + duration[a][b]
                        - p.jobs[b].activities[0].places[0].windows[0].end_s)
                        .max(0.)
                        * normalized.time_warp
                        * 0.1
            };
            order.sort_unstable_by(|&a, &b| rank(a).total_cmp(&rank(b)));
            order.truncate(32.min(n - 1));
            near[a] = order;
        }
        Some(Self {
            p,
            distance,
            duration,
            near,
            start: n,
            end: n + 1,
            normalized,
        })
    }
    fn score(&self, jobs: &[usize]) -> RouteScore {
        let v = &self.p.vehicles[0];
        let mut result = RouteScore {
            distance: 0.,
            base_cost: 0.,
            capacity_excess: vec![0.; v.capacity.len()],
            time_warp: 0.,
        };
        if jobs.is_empty() {
            return result;
        }
        let mut load = vec![0.; v.capacity.len()];
        let mut from = self.start;
        let mut time = v.shift.start_s;
        for &job in jobs {
            let place = &self.p.jobs[job].activities[0].places[0];
            result.distance += self.distance[from][job];
            time += self.duration[from][job];
            time = time.max(place.windows[0].start_s);
            // Warp back only the lateness at this service-start upper bound;
            // later violations are measured against the corrected clock. This
            // avoids counting the same initial lateness again at every stop.
            if time > place.windows[0].end_s {
                result.time_warp += time - place.windows[0].end_s;
                time = place.windows[0].end_s;
            }
            time += place.service_s;
            for (d, value) in load.iter_mut().enumerate() {
                *value += self.p.jobs[job].initial(d);
            }
            from = job;
        }
        result.distance += self.distance[from][self.end];
        time += self.duration[from][self.end];
        result.time_warp += (time - v.shift.end_s).max(0.);
        for (d, value) in load.iter().enumerate() {
            result.capacity_excess[d] = (value - v.capacity[d]).max(0.);
        }
        result.base_cost =
            result.distance * self.p.objective.per_distance_m + self.p.objective.per_vehicle;
        result
    }
    fn split(&self, order: &[usize], penalties: &Penalties, deadline: Instant) -> Option<State> {
        let n = order.len();
        let v = &self.p.vehicles[0];
        let mut arcs = vec![Vec::new(); n];
        for i in 0..n {
            if Instant::now() >= deadline {
                return None;
            }
            let (mut distance, mut time, mut warp, mut from) =
                (0., v.shift.start_s, 0., self.start);
            let mut load = vec![0.; v.capacity.len()];
            for (offset, &job) in order[i..].iter().enumerate() {
                let place = &self.p.jobs[job].activities[0].places[0];
                distance += self.distance[from][job];
                time += self.duration[from][job];
                if !distance.is_finite() || !time.is_finite() {
                    break;
                }
                time = time.max(place.windows[0].start_s);
                if time > place.windows[0].end_s {
                    warp += time - place.windows[0].end_s;
                    time = place.windows[0].end_s;
                }
                time += place.service_s;
                for (d, value) in load.iter_mut().enumerate() {
                    *value += self.p.jobs[job].initial(d);
                }
                let mut cost = (distance + self.distance[job][self.end])
                    * self.p.objective.per_distance_m
                    + self.p.objective.per_vehicle;
                cost += (warp + (time + self.duration[job][self.end] - v.shift.end_s).max(0.))
                    * penalties.time_warp;
                cost += load
                    .iter()
                    .zip(&v.capacity)
                    .zip(&penalties.capacity)
                    .map(|((&a, &b), &lambda)| (a - b).max(0.) * lambda)
                    .sum::<f64>();
                if cost.is_finite() {
                    arcs[i].push((i + offset + 1, cost));
                }
                from = job;
            }
        }
        let mut cost = vec![f64::INFINITY; n + 1];
        let mut previous = vec![NONE; n + 1];
        cost[0] = 0.;
        for i in 0..n {
            for &(end, arc) in &arcs[i] {
                if cost[i] + arc < cost[end] - EPS {
                    cost[end] = cost[i] + arc;
                    previous[end] = i;
                }
            }
        }
        if !cost[n].is_finite() {
            return None;
        }
        let mut routes = Vec::new();
        let mut end = n;
        while end > 0 {
            let begin = previous[end];
            routes.push(order[begin..end].to_vec());
            end = begin;
        }
        // Limited fleets remain a hard model restriction. This first decoder
        // skips an over-fleet partition rather than dropping routes/jobs or
        // pretending to solve the bounded soft-Split problem optimally.
        if routes.len() > self.p.vehicles.len() {
            return None;
        }
        routes.reverse();
        routes.resize(self.p.vehicles.len(), vec![]);
        Some(State::new(self, routes))
    }
}

#[derive(Clone)]
struct State {
    routes: Vec<Vec<usize>>,
    scores: Vec<RouteScore>,
}
impl State {
    fn new(data: &Data<'_>, routes: Vec<Vec<usize>>) -> Self {
        let scores = routes.iter().map(|r| data.score(r)).collect();
        Self { routes, scores }
    }
    fn cost(&self) -> f64 {
        self.scores.iter().map(|s| s.base_cost).sum()
    }
    fn penalized(&self, p: &Penalties) -> f64 {
        self.scores.iter().map(|s| s.penalized(p)).sum()
    }
    fn feasible(&self) -> bool {
        self.scores.iter().all(RouteScore::feasible)
    }
    fn successors(&self, n: usize) -> Vec<usize> {
        let mut result = vec![NONE; n];
        for r in &self.routes {
            for w in r.windows(2) {
                result[w[0]] = w[1];
            }
        }
        result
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

fn capture(state: &State, best: &mut Option<State>, stats: &mut SearchStats) {
    if state.feasible()
        && best
            .as_ref()
            .is_none_or(|old| state.cost() < old.cost() - EPS)
    {
        *best = Some(state.clone());
        stats.feasible_bests += 1;
    }
}
fn commit(
    data: &Data<'_>,
    state: &mut State,
    pair: (usize, usize),
    left: Vec<usize>,
    right: Vec<usize>,
    penalties: &Penalties,
    stats: &mut SearchStats,
) -> bool {
    let (a, b) = pair;
    stats.education_evaluations += 1;
    let x = data.score(&left);
    let y = if a == b {
        None
    } else {
        Some(data.score(&right))
    };
    let proposed = x.penalized(penalties) + y.as_ref().map_or(0., |s| s.penalized(penalties));
    let old = state.scores[a].penalized(penalties)
        + if a == b {
            0.
        } else {
            state.scores[b].penalized(penalties)
        };
    if !proposed.is_finite() || proposed >= old - EPS {
        return false;
    }
    state.routes[a] = left;
    state.scores[a] = x;
    if let Some(y) = y {
        state.routes[b] = right;
        state.scores[b] = y;
    }
    stats.accepted_moves += 1;
    if !state.feasible() {
        stats.infeasible_accepted += 1;
    }
    true
}
fn explore(
    data: &Data<'_>,
    state: &mut State,
    positions: (usize, usize, usize, usize),
    penalties: &Penalties,
    stats: &mut SearchStats,
) -> bool {
    let (a, i, b, j) = positions;
    if a == b {
        for count in 1..=2 {
            if i + count > state.routes[a].len() {
                break;
            }
            for gap in [j, j + 1] {
                if (i..=i + count).contains(&gap) {
                    continue;
                }
                let mut left = state.routes[a].clone();
                let block: Vec<_> = left.drain(i..i + count).collect();
                let position = if gap > i { gap - count } else { gap };
                left.splice(position..position, block);
                if commit(data, state, (a, a), left, vec![], penalties, stats) {
                    return true;
                }
            }
        }
        let mut left = state.routes[a].clone();
        left[i.min(j)..=i.max(j)].reverse();
        return commit(data, state, (a, a), left, vec![], penalties, stats);
    }
    for count in 1..=2 {
        if i + count > state.routes[a].len() {
            break;
        }
        for gap in [j, j + 1] {
            let mut left = state.routes[a].clone();
            let block: Vec<_> = left.drain(i..i + count).collect();
            let mut right = state.routes[b].clone();
            right.splice(gap..gap, block);
            if commit(data, state, (a, b), left, right, penalties, stats) {
                return true;
            }
        }
    }
    let mut left = state.routes[a].clone();
    let mut right = state.routes[b].clone();
    std::mem::swap(&mut left[i], &mut right[j]);
    if commit(data, state, (a, b), left, right, penalties, stats) {
        return true;
    }
    let mut left = state.routes[a][..=i].to_vec();
    left.extend_from_slice(&state.routes[b][j + 1..]);
    let mut right = state.routes[b][..=j].to_vec();
    right.extend_from_slice(&state.routes[a][i + 1..]);
    commit(data, state, (a, b), left, right, penalties, stats)
}
// Two destinations are independent once the exchanged jobs are removed.
// Enumerating every gap in each route is exact for the additive penalized
// objective, even when time-window cost makes distance-best gaps misleading.
fn best_gap(
    data: &Data<'_>,
    original: &[usize],
    remove: usize,
    incoming: usize,
    penalties: &Penalties,
    deadline: Instant,
    stats: &mut SearchStats,
) -> Option<(Vec<usize>, RouteScore)> {
    if original.len() > 64 {
        return None;
    }
    let mut base = original.to_vec();
    base.remove(remove);
    let mut best: Option<(Vec<usize>, RouteScore)> = None;
    for gap in 0..=base.len() {
        if Instant::now() >= deadline {
            return None;
        }
        let mut candidate = base.clone();
        candidate.insert(gap, incoming);
        let score = data.score(&candidate);
        stats.swap_star_evaluations += 1;
        if best
            .as_ref()
            .is_none_or(|(_, old)| score.penalized(penalties) < old.penalized(penalties) - EPS)
        {
            best = Some((candidate, score));
        }
    }
    best
}
fn swap_star(
    data: &Data<'_>,
    state: &mut State,
    positions: (usize, usize, usize, usize),
    penalties: &Penalties,
    deadline: Instant,
    stats: &mut SearchStats,
) -> bool {
    let (a, i, b, j) = positions;
    if a == b {
        return false;
    }
    let Some((left, x)) = best_gap(
        data,
        &state.routes[a],
        i,
        state.routes[b][j],
        penalties,
        deadline,
        stats,
    ) else {
        return false;
    };
    let Some((right, y)) = best_gap(
        data,
        &state.routes[b],
        j,
        state.routes[a][i],
        penalties,
        deadline,
        stats,
    ) else {
        return false;
    };
    let proposed = x.penalized(penalties) + y.penalized(penalties);
    let old = state.scores[a].penalized(penalties) + state.scores[b].penalized(penalties);
    if !proposed.is_finite() || proposed >= old - EPS {
        return false;
    }
    state.routes[a] = left;
    state.scores[a] = x;
    state.routes[b] = right;
    state.scores[b] = y;
    stats.accepted_moves += 1;
    stats.swap_star_accepted += 1;
    if !state.feasible() {
        stats.infeasible_accepted += 1;
    }
    true
}

/// Exact independent full-gap exchanged-job placement for arithmetic tests.
/// Returned job vectors may be infeasible; they are never dispatchable plans.
pub fn swap_star_candidate(
    p: &Problem,
    routes: &[Vec<usize>],
    jobs: [usize; 2],
    penalties: &Penalties,
    deadline: Instant,
) -> Option<Vec<Vec<usize>>> {
    if Instant::now() >= deadline
        || p.validate().is_err()
        || !supports(p)
        || !complete(p, routes)
        || !penalties.valid(p.resources.len())
    {
        return None;
    }
    let data = Data::new(p, deadline)?;
    let mut position = [(NONE, NONE); 2];
    for (v, route) in routes.iter().enumerate() {
        for (i, &job) in route.iter().enumerate() {
            for (k, &target) in jobs.iter().enumerate() {
                if job == target {
                    position[k] = (v, i);
                }
            }
        }
    }
    let [(a, i), (b, j)] = position;
    if a == NONE || b == NONE || a == b {
        return None;
    }
    let mut stats = SearchStats::default();
    let (left, _) = best_gap(
        &data, &routes[a], i, jobs[1], penalties, deadline, &mut stats,
    )?;
    let (right, _) = best_gap(
        &data, &routes[b], j, jobs[0], penalties, deadline, &mut stats,
    )?;
    let mut result = routes.to_vec();
    result[a] = left;
    result[b] = right;
    Some(result)
}

fn educate(
    data: &Data<'_>,
    state: &mut State,
    penalties: &Penalties,
    settings: (Instant, bool),
    rng: &mut Random,
    best: &mut Option<State>,
    stats: &mut SearchStats,
) {
    let (deadline, swap_enabled) = settings;
    let n = data.p.jobs.len();
    let mut swap_phase = false;
    let mut order: Vec<_> = (0..n).collect();
    capture(state, best, stats);
    loop {
        let old = stats.accepted_moves;
        rng.shuffle(&mut order);
        'jobs: for &job in &order {
            if Instant::now() >= deadline {
                return;
            }
            let mut owner = vec![0; n];
            let mut position = vec![0; n];
            for (v, r) in state.routes.iter().enumerate() {
                for (i, &j) in r.iter().enumerate() {
                    owner[j] = v;
                    position[j] = i;
                }
            }
            // Repair may require more occupied routes than the soft Split
            // initially selected. Customer-neighbor moves cannot discover an
            // empty destination, so explicitly allow opening one here.
            if !swap_phase && let Some(empty) = state.routes.iter().position(Vec::is_empty) {
                let a = owner[job];
                let i = position[job];
                let mut moved = false;
                for count in 1..=2 {
                    if i + count > state.routes[a].len() {
                        break;
                    }
                    let mut left = state.routes[a].clone();
                    let right = left.drain(i..i + count).collect();
                    if commit(data, state, (a, empty), left, right, penalties, stats) {
                        capture(state, best, stats);
                        moved = true;
                        break;
                    }
                }
                if moved {
                    continue;
                }
            }
            for &other in &data.near[job] {
                if Instant::now() >= deadline {
                    return;
                }
                let positions = (owner[job], position[job], owner[other], position[other]);
                let accepted = if swap_phase {
                    swap_star(data, state, positions, penalties, deadline, stats)
                } else {
                    explore(data, state, positions, penalties, stats)
                };
                if accepted {
                    capture(state, best, stats);
                    if swap_phase {
                        break 'jobs;
                    }
                    break;
                }
            }
        }
        if stats.accepted_moves == old {
            if swap_enabled && !swap_phase {
                swap_phase = true;
            } else {
                return;
            }
        } else {
            swap_phase = false;
        }
    }
}

fn complete(p: &Problem, routes: &[Vec<usize>]) -> bool {
    if routes.len() > p.vehicles.len() {
        return false;
    }
    let mut seen = vec![false; p.jobs.len()];
    for &j in routes.iter().flatten() {
        if j >= seen.len() || seen[j] {
            return false;
        }
        seen[j] = true;
    }
    seen.iter().all(|v| *v)
}
fn emitted(p: &Problem, routes: Vec<Route>) -> Solution {
    let routes: Vec<_> = routes.into_iter().filter(|r| !r.stops.is_empty()).collect();
    Solution {
        schema_version: 1,
        status: "complete_feasible".into(),
        dispatchable: true,
        termination: "experimental_penalized_population".into(),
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
fn replay(data: &Data<'_>, state: &State) -> Option<Vec<Route>> {
    if !state.feasible() {
        return None;
    }
    let net = Network::new(data.p);
    let routes: Option<Vec<_>> = state
        .routes
        .iter()
        .enumerate()
        .map(|(v, jobs)| {
            let stops: Vec<_> = jobs
                .iter()
                .map(|&job| StopRef { job, activity: 0 })
                .collect();
            schedule(data.p, &net, v, &stops, None).ok()
        })
        .collect();
    let routes = routes?;
    verify(data.p, &emitted(data.p, routes.clone())).ok()?;
    Some(routes)
}

/// Exposes penalty arithmetic for independent oracle tests. A subset route may
/// be infeasible; the returned score is not a dispatchable plan.
pub fn score_route(p: &Problem, order: &[usize], penalties: &Penalties) -> Option<RouteScore> {
    if p.validate().is_err() || !supports(p) || !penalties.valid(p.resources.len()) {
        return None;
    }
    let mut seen = vec![false; p.jobs.len()];
    for &j in order {
        if j >= seen.len() || seen[j] {
            return None;
        }
        seen[j] = true;
    }
    let data = Data::new(p, Instant::now() + Duration::from_secs(1))?;
    Some(data.score(order))
}

/// Diagnostic initial weights in objective-cost units, scaled by current
/// demand and travel units. This does not access any future observations.
pub fn normalized_penalties(p: &Problem) -> Option<Penalties> {
    if p.validate().is_err() || !supports(p) {
        return None;
    }
    Some(Data::new(p, Instant::now() + Duration::from_secs(1))?.normalized)
}

#[derive(Debug, Serialize)]
pub struct EducationResult {
    pub feasible_routes: Option<Vec<Route>>,
    pub statistics: SearchStats,
}

/// Bounded experiment starting with a complete possibly-infeasible assignment.
/// Any returned feasible_routes have passed scheduling AND independent replay.
pub fn educate_candidate(
    p: &Problem,
    routes: &[Vec<usize>],
    penalties: &Penalties,
    deadline: Instant,
) -> Option<EducationResult> {
    if Instant::now() >= deadline
        || p.validate().is_err()
        || !supports(p)
        || !complete(p, routes)
        || !penalties.valid(p.resources.len())
    {
        return None;
    }
    let data = Data::new(p, deadline)?;
    let mut jobs = routes.to_vec();
    jobs.resize(p.vehicles.len(), vec![]);
    let mut state = State::new(&data, jobs);
    let mut best = None;
    let mut stats = SearchStats {
        supported: true,
        ..SearchStats::default()
    };
    educate(
        &data,
        &mut state,
        penalties,
        (deadline, false),
        &mut Random(p.config.seed.max(1)),
        &mut best,
        &mut stats,
    );
    let feasible_routes = best.as_ref().and_then(|s| replay(&data, s));
    Some(EducationResult {
        feasible_routes,
        statistics: stats,
    })
}

fn crossover(a: &State, b: &State, rng: &mut Random, n: usize, round: usize) -> Vec<usize> {
    let mut a_indices: Vec<_> = (0..a.routes.len())
        .filter(|&i| !a.routes[i].is_empty())
        .collect();
    rng.shuffle(&mut a_indices);
    let mut b_indices: Vec<_> = (0..b.routes.len())
        .filter(|&i| !b.routes[i].is_empty())
        .collect();
    rng.shuffle(&mut b_indices);
    let mut first: Vec<_> = a_indices
        .iter()
        .flat_map(|&i| a.routes[i].iter().copied())
        .collect();
    let second: Vec<_> = b_indices
        .iter()
        .flat_map(|&i| b.routes[i].iter().copied())
        .collect();
    if round % 3 == 0 {
        let route = &a.routes[a_indices[0]];
        let mut selected = vec![false; n];
        for &j in route {
            selected[j] = true;
        }
        first = route
            .iter()
            .copied()
            .chain(second.into_iter().filter(|&j| !selected[j]))
            .collect();
    } else if round % 3 == 1 {
        let (x, y) = (rng.index(n), rng.index(n));
        let (lo, hi) = (x.min(y), x.max(y) + 1);
        let mut selected = vec![false; n];
        for &j in &first[lo..hi] {
            selected[j] = true;
        }
        let mut fill = second.into_iter().filter(|&j| !selected[j]);
        for (i, value) in first.iter_mut().enumerate() {
            if i < lo || i >= hi {
                *value = fill.next().unwrap();
            }
        }
    }
    if round % 4 == 0 {
        let (x, y) = (rng.index(n), rng.index(n));
        first.swap(x, y);
    } else if round % 4 == 1 {
        let (x, y) = (rng.index(n), rng.index(n));
        let job = first.remove(x);
        first.insert(y, job);
    }
    first
}

fn add(population: &mut Vec<State>, candidate: State, penalties: &Penalties, n: usize, max: usize) {
    let signature = candidate.successors(n);
    if population.iter().any(|s| s.successors(n) == signature) {
        return;
    }
    population.push(candidate);
    population.sort_unstable_by(|a, b| a.penalized(penalties).total_cmp(&b.penalized(penalties)));
    if population.len() <= max {
        return;
    }
    let signatures: Vec<_> = population.iter().map(|s| s.successors(n)).collect();
    let diversity: Vec<_> = signatures
        .iter()
        .enumerate()
        .map(|(i, a)| {
            signatures
                .iter()
                .enumerate()
                .filter(|(j, _)| i != *j)
                .map(|(_, b)| a.iter().zip(b).filter(|(x, y)| x != y).count())
                .min()
                .unwrap()
        })
        .collect();
    let mut rank: Vec<_> = (0..population.len()).collect();
    rank.sort_unstable_by_key(|&i| std::cmp::Reverse(diversity[i]));
    let mut diversity_rank = vec![0; population.len()];
    for (r, &i) in rank.iter().enumerate() {
        diversity_rank[i] = r;
    }
    let remove = (1..population.len())
        .max_by(|&a, &b| {
            (a as f64 + 0.7 * diversity_rank[a] as f64)
                .total_cmp(&(b as f64 + 0.7 * diversity_rank[b] as f64))
        })
        .unwrap();
    population.remove(remove);
}

pub fn improve(p: &Problem, routes: &mut [Route], deadline: Instant) -> SearchStats {
    improve_seeded(p, routes, deadline, p.config.seed)
}

/// An independent worker can vary its search trajectory without cloning or
/// modifying the Problem. Incumbent verification and publication are identical
/// to the compatibility entry point, which uses Problem.config.seed.
pub fn improve_seeded(
    p: &Problem,
    routes: &mut [Route],
    deadline: Instant,
    seed: u64,
) -> SearchStats {
    improve_with_config_seeded(p, routes, deadline, PopulationConfig::default(), seed)
}
pub fn improve_with_config(
    p: &Problem,
    routes: &mut [Route],
    deadline: Instant,
    config: PopulationConfig,
) -> SearchStats {
    improve_with_config_seeded(p, routes, deadline, config, p.config.seed)
}

pub fn improve_with_config_seeded(
    p: &Problem,
    routes: &mut [Route],
    deadline: Instant,
    config: PopulationConfig,
    seed: u64,
) -> SearchStats {
    let started = Instant::now();
    let mut stats = SearchStats::default();
    if started >= deadline
        || p.validate().is_err()
        || !supports(p)
        || routes.len() != p.vehicles.len()
        || !(2..=64).contains(&config.population_size)
        || config.education_ms == 0
        || config.repair_ms == 0
        || routes
            .iter()
            .zip(&p.vehicles)
            .any(|(r, v)| r.vehicle_id != v.id)
        || verify(p, &emitted(p, routes.to_vec())).is_err()
    {
        return stats;
    }
    let Some(data) = Data::new(p, deadline) else {
        return stats;
    };
    stats.supported = true;
    let initial: Vec<_> = routes
        .iter()
        .map(|r| r.stops.iter().map(|s| s.job).collect())
        .collect();
    if !complete(p, &initial) {
        return SearchStats::default();
    }
    let floor: f64 = routes.iter().map(|r| r.objective_cost).sum();
    let mut best = Some(State::new(&data, initial));
    let mut bootstrap = routes.to_vec();
    let until =
        deadline.min(Instant::now() + Duration::from_millis(config.bootstrap_ms.min(10_000)));
    static_search::improve(p, &mut bootstrap, until);
    let candidate = State::new(
        &data,
        bootstrap
            .iter()
            .map(|r| r.stops.iter().map(|s| s.job).collect())
            .collect(),
    );
    capture(&candidate, &mut best, &mut stats);
    let mut population = vec![candidate];
    let mut penalties = data.normalized.clone();
    let mut rng = Random(seed.max(1));
    let (mut observations, mut feasible_capacity, mut feasible_time) =
        (0usize, vec![0usize; p.resources.len()], 0usize);
    let search_deadline = deadline
        .checked_sub(Duration::from_millis(3))
        .unwrap_or(started);
    while Instant::now() < search_deadline {
        population
            .sort_unstable_by(|a, b| a.penalized(&penalties).total_cmp(&b.penalized(&penalties)));
        let a = rng.index(population.len()).min(rng.index(population.len()));
        let b = rng.index(population.len());
        let order = crossover(
            &population[a],
            &population[b],
            &mut rng,
            p.jobs.len(),
            stats.offspring,
        );
        stats.offspring += 1;
        let Some(mut child) = data.split(&order, &penalties, search_deadline) else {
            continue;
        };
        let until = search_deadline
            .min(Instant::now() + Duration::from_millis(config.education_ms.min(10_000)));
        educate(
            &data,
            &mut child,
            &penalties,
            (until, config.swap_star),
            &mut rng,
            &mut best,
            &mut stats,
        );
        observations += 1;
        for (d, count) in feasible_capacity.iter_mut().enumerate() {
            if child.scores.iter().all(|s| s.capacity_excess[d] <= EPS) {
                *count += 1;
            }
        }
        if child.scores.iter().all(|s| s.time_warp <= EPS) {
            feasible_time += 1;
        }
        if !child.feasible() && stats.offspring % 2 == 0 && Instant::now() < search_deadline {
            let mut repair = child.clone();
            stats.repair_attempts += 1;
            let until = search_deadline
                .min(Instant::now() + Duration::from_millis(config.repair_ms.min(10_000)));
            educate(
                &data,
                &mut repair,
                &penalties.multiplied(10.),
                (until, config.swap_star),
                &mut rng,
                &mut best,
                &mut stats,
            );
            if repair.feasible() {
                stats.repair_successes += 1;
                add(
                    &mut population,
                    repair,
                    &penalties,
                    p.jobs.len(),
                    config.population_size,
                );
            }
        }
        add(
            &mut population,
            child,
            &penalties,
            p.jobs.len(),
            config.population_size,
        );
        stats.population_peak = stats.population_peak.max(population.len());
        if observations == 8 {
            for (d, lambda) in penalties.capacity.iter_mut().enumerate() {
                let ratio = feasible_capacity[d] as f64 / observations as f64;
                *lambda = (*lambda
                    * if ratio < 0.25 {
                        1.3
                    } else if ratio > 0.4 {
                        0.85
                    } else {
                        1.
                    })
                .clamp(
                    data.normalized.capacity[d] * 0.01,
                    data.normalized.capacity[d] * 1000.,
                );
            }
            let ratio = feasible_time as f64 / observations as f64;
            penalties.time_warp = (penalties.time_warp
                * if ratio < 0.25 {
                    1.3
                } else if ratio > 0.4 {
                    0.85
                } else {
                    1.
                })
            .clamp(
                data.normalized.time_warp * 0.01,
                data.normalized.time_warp * 1000.,
            );
            observations = 0;
            feasible_capacity.fill(0);
            feasible_time = 0;
            stats.penalty_updates += 1;
        }
    }
    if let Some(best) = best
        && best.cost() < floor - EPS
    {
        if let Some(output) = replay(&data, &best)
            && output.iter().map(|r| r.objective_cost).sum::<f64>() < floor - EPS
        {
            routes.clone_from_slice(&output);
        } else {
            stats.replay_rejections += 1;
        }
    }
    stats.elapsed_ms = started.elapsed().as_millis();
    stats
}
