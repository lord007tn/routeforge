//! Experimental original giant-tour population with an exact fixed-order Split.
//!
//! This is a bounded static, homogeneous-fleet experiment, not an online-state
//! compiler. Infeasible individuals are rejected; no soft constraint may reach
//! a published plan. General asymmetric time windows use a quadratic DAG DP,
//! without assuming the Monge properties of the linear CVRP Split algorithm.
use crate::{model::*, schedule::schedule, static_search, travel::Network, verify::verify};
use serde::Serialize;
use std::time::{Duration, Instant};

const MAX_JOBS: usize = 256;
const NONE: usize = usize::MAX;

#[derive(Clone, Debug, Serialize)]
pub struct SplitResult {
    pub routes: Vec<Vec<usize>>,
    pub objective_cost: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct PopulationConfig {
    pub population_size: usize,
    pub education_ms: u64,
    pub bootstrap_ms: u64,
}
impl Default for PopulationConfig {
    fn default() -> Self {
        Self {
            population_size: 12,
            education_ms: 20,
            bootstrap_ms: 80,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct SearchStats {
    pub supported: bool,
    pub split_calls: usize,
    pub split_edges: usize,
    pub offspring: usize,
    pub educated: usize,
    pub accepted: usize,
    pub replay_rejections: usize,
    pub population_peak: usize,
    pub elapsed_ms: u128,
}

/// Includes every restriction used by the exact segment-feasibility DP.
/// Inputs must still pass Problem::validate, which checks dimensions/finiteness.
pub fn supports(p: &Problem) -> bool {
    let Some(v) = p.vehicles.first() else {
        return false;
    };
    (2..=MAX_JOBS).contains(&p.jobs.len())
        && static_search::supports(p)
        && p.objective.per_distance_m > EPS
        && p.objective.per_duration_s == 0.
        && p.objective.per_fuel_l == 0.
        && p.vehicles.iter().all(|other| {
            other.start == v.start
                && other.end == v.end
                && other.shift == v.shift
                && other.capacity == v.capacity
                && other.max_stops == v.max_stops
                && other.max_distance_m == v.max_distance_m
                // Shift feasibility implies this duration bound, so retaining
                // it does not change the feasible segment set.
                && other.max_route_duration_s.is_none_or(|limit| {
                    limit >= other.shift.end_s - other.shift.start_s
                })
                && other.max_places.is_none_or(|limit| limit >= p.jobs.len())
        })
        && p.jobs.iter().all(|j| {
            j.activities[0].kind == ActivityKind::Delivery
                && j.activities[0]
                    .load_change
                    .iter()
                    .enumerate()
                    .all(|(d, &q)| (q + j.initial(d)).abs() <= EPS)
        })
}

struct Data<'a> {
    p: &'a Problem,
    distance: Vec<Vec<f64>>,
    duration: Vec<Vec<f64>>,
    start: usize,
    end: usize,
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
        for (a, &from) in locations.iter().enumerate() {
            if Instant::now() >= deadline {
                return None;
            }
            for (b, &to) in locations.iter().enumerate() {
                let arc = if from == to {
                    (0., 0.)
                } else {
                    net.base(from, to).unwrap_or((f64::INFINITY, f64::INFINITY))
                };
                distance[a][b] = arc.0;
                duration[a][b] = arc.1;
            }
        }
        Some(Self {
            p,
            distance,
            duration,
            start: n,
            end: n + 1,
        })
    }

    fn split(
        &self,
        order: &[usize],
        deadline: Instant,
        stats: &mut SearchStats,
    ) -> Option<SplitResult> {
        stats.split_calls += 1;
        let n = order.len();
        let vehicle = &self.p.vehicles[0];
        let mut arcs = vec![Vec::new(); n];
        for begin in 0..n {
            if Instant::now() >= deadline {
                return None;
            }
            let mut last = self.start;
            let mut time = vehicle.shift.start_s;
            let mut distance = 0.;
            let mut load = vec![0.; self.p.resources.len()];
            for (offset, &job) in order[begin..].iter().enumerate() {
                let end = begin + offset + 1;
                if vehicle.max_stops.is_some_and(|limit| offset + 1 > limit) {
                    break;
                }
                for (dimension, value) in load.iter_mut().enumerate() {
                    *value += self.p.jobs[job].initial(dimension);
                }
                if load
                    .iter()
                    .zip(&vehicle.capacity)
                    .any(|(&a, &b)| a > b + EPS)
                {
                    break;
                }
                let place = &self.p.jobs[job].activities[0].places[0];
                distance += self.distance[last][job];
                time = (time + self.duration[last][job]).max(place.windows[0].start_s);
                if !time.is_finite() || time > place.windows[0].end_s + EPS {
                    break;
                }
                time += place.service_s;
                if time > vehicle.shift.end_s + EPS {
                    break;
                }
                let total_distance = distance + self.distance[job][self.end];
                if total_distance.is_finite()
                    && time + self.duration[job][self.end] <= vehicle.shift.end_s + EPS
                    && vehicle
                        .max_distance_m
                        .is_none_or(|limit| total_distance <= limit + EPS)
                {
                    arcs[begin].push((
                        end,
                        total_distance * self.p.objective.per_distance_m
                            + self.p.objective.per_vehicle,
                    ));
                    stats.split_edges += 1;
                }
                // An infeasible depot return is NOT a break: directed matrices
                // need not satisfy the triangle inequality, and a later node
                // can offer a shorter reachable return.
                last = job;
            }
        }
        let mut cost = vec![f64::INFINITY; n + 1];
        let mut previous = vec![NONE; n + 1];
        let mut counts = vec![NONE; n + 1];
        cost[0] = 0.;
        counts[0] = 0;
        for begin in 0..n {
            for &(end, arc) in &arcs[begin] {
                let proposed = cost[begin] + arc;
                if proposed < cost[end] - EPS
                    || ((proposed - cost[end]).abs() <= EPS && counts[begin] + 1 < counts[end])
                {
                    cost[end] = proposed;
                    previous[end] = begin;
                    counts[end] = counts[begin] + 1;
                }
            }
        }
        if !cost[n].is_finite() {
            return None;
        }
        if counts[n] <= self.p.vehicles.len() {
            let mut routes = Vec::new();
            let mut end = n;
            while end > 0 {
                let begin = previous[end];
                routes.push(order[begin..end].to_vec());
                end = begin;
            }
            routes.reverse();
            return Some(SplitResult {
                routes,
                objective_cost: cost[n],
            });
        }
        // Exact limited-fleet fallback: shortest path layered by route count.
        let max_routes = self.p.vehicles.len().min(n);
        let mut pred = vec![vec![NONE; n + 1]; max_routes + 1];
        let mut old = vec![f64::INFINITY; n + 1];
        old[0] = 0.;
        let mut best = (f64::INFINITY, 0);
        for (used, layer) in pred.iter_mut().enumerate().take(max_routes + 1).skip(1) {
            if Instant::now() >= deadline {
                return None;
            }
            let mut next = vec![f64::INFINITY; n + 1];
            for begin in 0..n {
                if !old[begin].is_finite() {
                    continue;
                }
                for &(end, arc) in &arcs[begin] {
                    if old[begin] + arc < next[end] - EPS {
                        next[end] = old[begin] + arc;
                        layer[end] = begin;
                    }
                }
            }
            if next[n] < best.0 {
                best = (next[n], used);
            }
            old = next;
        }
        if !best.0.is_finite() {
            return None;
        }
        let (mut end, mut used) = (n, best.1);
        let mut routes = Vec::new();
        while end > 0 {
            let begin = pred[used][end];
            routes.push(order[begin..end].to_vec());
            end = begin;
            used -= 1;
        }
        routes.reverse();
        Some(SplitResult {
            routes,
            objective_cost: best.0,
        })
    }
}

/// Optimal contiguous partition of one complete job permutation for the guarded
/// profile; this does not claim optimal customer ordering or global VRP cost.
pub fn split_fixed_order(p: &Problem, order: &[usize], deadline: Instant) -> Option<SplitResult> {
    if Instant::now() >= deadline || p.validate().is_err() || !supports(p) {
        return None;
    }
    let mut seen = vec![false; p.jobs.len()];
    if order.len() != seen.len()
        || order.iter().any(|&j| {
            if j >= seen.len() || seen[j] {
                true
            } else {
                seen[j] = true;
                false
            }
        })
    {
        return None;
    }
    Data::new(p, deadline)?.split(order, deadline, &mut SearchStats::default())
}

fn emitted(p: &Problem, routes: &[Route]) -> Solution {
    let routes: Vec<_> = routes
        .iter()
        .filter(|r| !r.stops.is_empty())
        .cloned()
        .collect();
    Solution {
        schema_version: 1,
        status: "complete_feasible".into(),
        dispatchable: true,
        termination: "experimental_split_population".into(),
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

#[derive(Clone)]
struct Individual {
    routes: Vec<Vec<usize>>,
    cost: f64,
    successors: Vec<usize>,
}
impl Individual {
    fn new(routes: &[Route], n: usize) -> Self {
        let routes: Vec<Vec<_>> = routes
            .iter()
            .filter(|r| !r.stops.is_empty())
            .map(|r| r.stops.iter().map(|s| s.job).collect())
            .collect();
        let mut successors = vec![NONE; n];
        for route in &routes {
            for pair in route.windows(2) {
                successors[pair[0]] = pair[1];
            }
        }
        Self {
            routes,
            cost: 0.,
            successors,
        }
    }
    fn from_routes(routes: &[Route], n: usize) -> Self {
        let mut result = Self::new(routes, n);
        result.cost = routes.iter().map(|r| r.objective_cost).sum();
        result
    }
    fn difference(&self, other: &Self) -> usize {
        self.successors
            .iter()
            .zip(&other.successors)
            .filter(|(a, b)| a != b)
            .count()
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
    fn shuffle<T>(&mut self, values: &mut [T]) {
        for i in (1..values.len()).rev() {
            values.swap(i, self.index(i + 1));
        }
    }
}

fn ordered(parent: &Individual, rng: &mut Random) -> Vec<usize> {
    let mut indices: Vec<_> = (0..parent.routes.len()).collect();
    rng.shuffle(&mut indices);
    indices
        .into_iter()
        .flat_map(|i| parent.routes[i].iter().copied())
        .collect()
}

fn offspring(
    a: &Individual,
    b: &Individual,
    rng: &mut Random,
    round: usize,
    p: &Problem,
) -> Vec<usize> {
    let mut first = ordered(a, rng);
    let second = ordered(b, rng);
    let n = first.len();
    if round % 3 == 0 {
        // Route-preserving crossover: selected complete routes are fixed as
        // chunks; remaining jobs retain the other parent's relative ordering.
        let mut chosen = vec![false; n];
        let route = &a.routes[rng.index(a.routes.len())];
        for &j in route {
            chosen[j] = true;
        }
        first = route
            .iter()
            .copied()
            .chain(second.into_iter().filter(|&j| !chosen[j]))
            .collect();
    } else if round % 3 == 1 {
        // Order crossover with an explicit permutation membership mask.
        let x = rng.index(n);
        let y = rng.index(n);
        let (lo, hi) = (x.min(y), x.max(y) + 1);
        let mut chosen = vec![false; n];
        for &j in &first[lo..hi] {
            chosen[j] = true;
        }
        let mut fill = second.into_iter().filter(|&j| !chosen[j]);
        for (i, value) in first.iter_mut().enumerate() {
            if i < lo || i >= hi {
                *value = fill.next().expect("complete parent permutation");
            }
        }
    }
    if round % 11 == 0 {
        first.sort_unstable_by(|&a, &b| {
            p.jobs[a].activities[0].places[0].windows[0]
                .start_s
                .total_cmp(&p.jobs[b].activities[0].places[0].windows[0].start_s)
        });
    } else if round % 4 == 0 {
        let x = rng.index(n);
        let y = rng.index(n);
        first.swap(x, y);
    } else if round % 4 == 1 {
        let x = rng.index(n);
        let y = rng.index(n);
        let job = first.remove(x);
        first.insert(y, job);
    }
    first
}

fn add_population(population: &mut Vec<Individual>, candidate: Individual, max: usize) {
    if population.iter().any(|old| old.difference(&candidate) == 0) {
        return;
    }
    population.push(candidate);
    population.sort_unstable_by(|a, b| a.cost.total_cmp(&b.cost));
    if population.len() <= max {
        return;
    }
    let diversity: Vec<_> = population
        .iter()
        .enumerate()
        .map(|(i, a)| {
            population
                .iter()
                .enumerate()
                .filter(|(j, _)| i != *j)
                .map(|(_, b)| a.difference(b))
                .min()
                .unwrap()
        })
        .collect();
    let mut by_diversity: Vec<_> = (0..population.len()).collect();
    by_diversity.sort_unstable_by_key(|&i| std::cmp::Reverse(diversity[i]));
    let mut rank = vec![0; population.len()];
    for (r, &i) in by_diversity.iter().enumerate() {
        rank[i] = r;
    }
    // Keep the cost-best individual unconditionally; remove worst combined
    // cost/diversity rank rather than merely truncating to near-identical plans.
    let remove = (1..population.len())
        .max_by(|&a, &b| {
            (a as f64 + 0.7 * rank[a] as f64).total_cmp(&(b as f64 + 0.7 * rank[b] as f64))
        })
        .unwrap();
    population.remove(remove);
}

/// Full-fleet-aligned, independently verified complete incumbents only. No
/// caller route is changed until the best complete result passes final replay.
pub fn improve(p: &Problem, routes: &mut [Route], deadline: Instant) -> SearchStats {
    improve_with_config(p, routes, deadline, PopulationConfig::default())
}

pub fn improve_with_config(
    p: &Problem,
    routes: &mut [Route],
    deadline: Instant,
    config: PopulationConfig,
) -> SearchStats {
    let started = Instant::now();
    let mut stats = SearchStats::default();
    if started >= deadline
        || p.validate().is_err()
        || !supports(p)
        || routes.len() != p.vehicles.len()
        || !(2..=64).contains(&config.population_size)
        || config.education_ms == 0
        || config.bootstrap_ms == 0
        || routes
            .iter()
            .zip(&p.vehicles)
            .any(|(r, v)| r.vehicle_id != v.id)
        || verify(p, &emitted(p, routes)).is_err()
    {
        return stats;
    }
    let Some(data) = Data::new(p, deadline) else {
        return stats;
    };
    stats.supported = true;
    let mut best = routes.to_vec();
    let floor: f64 = best.iter().map(|r| r.objective_cost).sum();
    let mut best_cost = floor;
    let mut rng = Random(p.config.seed.max(1));
    let mut population = vec![Individual::from_routes(&best, p.jobs.len())];
    let mut bootstrap = best.clone();
    let until =
        deadline.min(Instant::now() + Duration::from_millis(config.bootstrap_ms.min(10_000)));
    static_search::improve(p, &mut bootstrap, until);
    stats.educated += 1;
    let initial = Individual::from_routes(&bootstrap, p.jobs.len());
    if initial.cost < best_cost - EPS {
        best_cost = initial.cost;
        best = bootstrap;
        stats.accepted += 1;
    }
    add_population(&mut population, initial, config.population_size);
    let net = Network::new(p);
    let mut round = 0;
    while Instant::now() < deadline {
        let a = rng.index(population.len()).min(rng.index(population.len()));
        let b = rng.index(population.len());
        let order = offspring(&population[a], &population[b], &mut rng, round, p);
        round += 1;
        stats.offspring += 1;
        let Some(split) = data.split(&order, deadline, &mut stats) else {
            continue;
        };
        let mut candidate = Vec::with_capacity(p.vehicles.len());
        let mut okay = true;
        for vehicle in 0..p.vehicles.len() {
            let stops: Vec<_> = split
                .routes
                .get(vehicle)
                .into_iter()
                .flatten()
                .map(|&job| StopRef { job, activity: 0 })
                .collect();
            if let Ok(route) = schedule(p, &net, vehicle, &stops, Some(deadline)) {
                candidate.push(route);
            } else {
                okay = false;
                break;
            }
        }
        if !okay {
            stats.replay_rejections += 1;
            continue;
        }
        let until =
            deadline.min(Instant::now() + Duration::from_millis(config.education_ms.min(10_000)));
        static_search::improve(p, &mut candidate, until);
        stats.educated += 1;
        let individual = Individual::from_routes(&candidate, p.jobs.len());
        if individual.cost < best_cost - EPS {
            best_cost = individual.cost;
            best = candidate;
            stats.accepted += 1;
        }
        add_population(&mut population, individual, config.population_size);
        stats.population_peak = stats.population_peak.max(population.len());
    }
    if best_cost < floor - EPS {
        if verify(p, &emitted(p, &best)).is_ok() {
            routes.clone_from_slice(&best);
        } else {
            stats.replay_rejections += 1;
        }
    }
    stats.elapsed_ms = started.elapsed().as_millis();
    stats
}
