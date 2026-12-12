use crate::{
    model::*,
    schedule::{compatible, place_compatible, schedule},
    travel::{Network, SharedMatrix},
};
use rayon::prelude::*;
use std::{
    cell::OnceCell,
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

#[path = "coverage_backbone.rs"]
mod coverage_backbone;
#[path = "coverage_pair.rs"]
mod coverage_pair;
#[path = "decomposition.rs"]
mod decomposition;
#[path = "fleet_kernel.rs"]
mod fleet_kernel;
pub use fleet_kernel::RouteTimer;
#[path = "worker_recombination.rs"]
mod worker_recombination;

#[derive(Clone)]
struct State {
    routes: Vec<Route>,
    unassigned: Vec<usize>,
}
impl State {
    fn missing_required(&self, p: &Problem) -> usize {
        let required = protected_ids(p);
        self.unassigned
            .iter()
            .filter(|&&job| required.contains(p.jobs[job].id.as_str()))
            .count()
    }
    fn priority(&self, p: &Problem) -> u64 {
        self.unassigned.iter().map(|&j| p.jobs[j].priority).sum()
    }
    fn cost(&self) -> f64 {
        self.routes.iter().map(|r| r.objective_cost).sum()
    }
    fn compare(&self, other: &Self, p: &Problem) -> Ordering {
        self.missing_required(p)
            .cmp(&other.missing_required(p))
            .then(self.priority(p).cmp(&other.priority(p)))
            .then(self.unassigned.len().cmp(&other.unassigned.len()))
            .then_with(|| self.cost().total_cmp(&other.cost()))
    }
    /// `compare` with the price of reassigned jobs added to the cost.
    fn compare_staying(
        &self,
        other: &Self,
        p: &Problem,
        stay: Option<&fleet_kernel::Stay>,
    ) -> Ordering {
        let price = |state: &Self| stay.map_or(0., |s| s.cost(&state.routes));
        self.missing_required(p)
            .cmp(&other.missing_required(p))
            .then(self.priority(p).cmp(&other.priority(p)))
            .then(self.unassigned.len().cmp(&other.unassigned.len()))
            .then_with(|| (self.cost() + price(self)).total_cmp(&(other.cost() + price(other))))
    }
}

fn protected_ids(p: &Problem) -> HashSet<&str> {
    p.required_job_ids
        .iter()
        .map(String::as_str)
        .chain(p.vehicles.iter().flat_map(|vehicle| {
            vehicle
                .locked_prefix
                .iter()
                .map(|activity| activity.job_id.as_str())
        }))
        .collect()
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0.max(1);
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn index(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() as usize) % n
        }
    }
    fn shuffle<T>(&mut self, x: &mut [T]) {
        for i in (1..x.len()).rev() {
            let j = self.index(i + 1);
            x.swap(i, j);
        }
    }
}
/// What an inner search reads from its caller's thread: the replan
/// preference and the transfer pairs that must ride distinct vehicles. Pool
/// threads start without either, so every worker runs inside the captured
/// context.
struct CallerContext {
    stay: Option<fleet_kernel::Stay>,
    pairs: Vec<(String, String)>,
}
impl CallerContext {
    fn capture() -> Self {
        Self {
            stay: fleet_kernel::Stay::current(),
            pairs: crate::transfers::kernel_pairs(),
        }
    }
    fn run<T>(&self, f: impl FnOnce() -> T) -> T {
        fleet_kernel::Stay::scoped(self.stay.clone(), || {
            crate::transfers::with_kernel_pairs(self.pairs.clone(), f)
        })
    }
}
struct Candidate {
    vehicle: usize,
    route: Route,
    delta: f64,
}
struct Proposal {
    job: usize,
    best: Option<Candidate>,
    regret: f64,
}
struct CoverageRoute {
    tail: usize,
    available_s: f64,
    depot_pickup: Option<DepotPickup>,
    pair_index: OnceCell<Option<coverage_pair::RouteIndex>>,
}
struct DepotPickup {
    gap: usize,
    peak_load: Vec<f64>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum CoverageOrder {
    MarginalCost,
    EarliestFinish,
}
/// Why the pass returned; actual coverage remains in `State::unassigned`.
#[derive(Debug, PartialEq, Eq)]
enum CoverageOutcome {
    Finished,
    BudgetExhausted,
}
struct Search<'a> {
    p: &'a Problem,
    net: Network<'a>,
    deadline: Instant,
    evaluations: usize,
    granular_evaluations: usize,
    rich_scheduled: usize,
    rich_accepted: usize,
    suffix_evaluations: usize,
    suffix_improvements: usize,
    eligible: &'a [Arc<[usize]>],
    protected: Vec<bool>,
    /// Observed custody and accepted prefixes cannot enter temporary ruin.
    /// Future mandatory service may, provided repair restores coverage.
    frozen: Vec<bool>,
    order_variant: usize,
    fast_mode: bool,
    rng: Rng,
}

/// Eligible vehicles per job (static compatibility), as the search uses them;
/// the input `RouteTimer` needs.
/// Whether the fleet kernel can plan every job of `p` (reloads need it).
/// Whether this request runs one of the fleet-kernel modes.
pub(crate) fn kernel_enabled(p: &Problem) -> bool {
    fleet_kernel::mode(p).is_some()
}

pub(crate) fn kernel_supports(p: &Problem) -> bool {
    fleet_kernel::supported(p)
}

pub fn vehicle_eligibility(p: &Problem) -> Vec<Arc<[usize]>> {
    eligibility(p)
}

// Eligibility repeats across thousands of otherwise different delivery jobs.
// Share the immutable lists across jobs and workers instead of V * J vectors.
fn eligibility(p: &Problem) -> Vec<Arc<[usize]>> {
    let mut cache = HashMap::<String, Arc<[usize]>>::new();
    let mut lists = HashSet::<Arc<[usize]>>::new();
    let driver_groups = crate::drivers::vehicle_group_bits(p);
    let by_id: HashMap<_, _> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(index, vehicle)| (vehicle.id.as_str(), index))
        .collect();
    p.jobs
        .iter()
        .map(|job| {
            let mut key = serde_json::to_value(job).expect("validated serialisable job");
            let object = key.as_object_mut().expect("job object");
            for field in ["id", "priority", "precedence", "max_ride_time_s"] {
                object.remove(field);
            }
            // Only observed custody affects vehicle compatibility. Exposure
            // bounds are enforced during scheduling and must not split an
            // otherwise shared O(V) eligibility list for every consignment.
            object.remove("cargo_exposure");
            if let Some(carry) = job.cargo_exposure.as_ref().and_then(|e| e.carry.as_ref()) {
                object.insert(
                    "cargo_custodian".into(),
                    serde_json::json!(carry.vehicle_id),
                );
            }
            if let Some(activities) = object.get_mut("activities").and_then(|x| x.as_array_mut()) {
                for activity in activities {
                    let activity = activity.as_object_mut().expect("activity object");
                    activity.remove("id");
                    if let Some(places) = activity.get_mut("places").and_then(|x| x.as_array_mut())
                    {
                        for place in places {
                            let place = place.as_object_mut().expect("place object");
                            for field in ["location", "service_s", "windows"] {
                                place.remove(field);
                            }
                        }
                    }
                }
            }
            let key = serde_json::to_string(&key).expect("eligibility key");
            cache
                .entry(key)
                .or_insert_with(|| {
                    let mut candidates: Vec<_> = if let Some(ids) = &job.allowed_vehicle_ids {
                        ids.iter()
                            .filter_map(|id| by_id.get(id.as_str()).copied())
                            .collect()
                    } else {
                        (0..p.vehicles.len()).collect()
                    };
                    candidates.sort_unstable();
                    candidates.dedup();
                    let group =
                        crate::schedule::passenger_group(p, job).map_or(0, |g| 1u8 << g.index());
                    candidates.retain(|&index| {
                        compatible(p, &p.vehicles[index], job)
                            && driver_groups[index] & group == group
                    });
                    // Different quantities can produce the same compatible
                    // fleet. Share only lists whose actual contents are equal.
                    if let Some(shared) = lists.get(candidates.as_slice()) {
                        shared.clone()
                    } else {
                        let shared: Arc<[usize]> = candidates.into();
                        lists.insert(shared.clone());
                        shared
                    }
                })
                .clone()
        })
        .collect()
}

/// Reserve a temporal constructor only when at least a tenth of the jobs have
/// a narrow activity. Summed window durations conservatively bound their union.
fn temporal_portfolio_needed(p: &Problem, eligible: &[Arc<[usize]>]) -> bool {
    let mut spans = HashMap::new();
    let tight = p
        .jobs
        .iter()
        .zip(eligible)
        .filter(|(job, vehicles)| {
            let span = *spans.entry(vehicles.as_ptr() as usize).or_insert_with(|| {
                vehicles
                    .iter()
                    .map(|&vehicle| {
                        let shift = p.vehicles[vehicle].shift;
                        shift.end_s - shift.start_s
                    })
                    .fold(f64::INFINITY, f64::min)
            });
            span.is_finite()
                && span > 0.
                && job.activities.iter().any(|activity| {
                    activity.places.iter().all(|place| {
                        place
                            .windows
                            .iter()
                            .map(|window| window.end_s - window.start_s)
                            .sum::<f64>()
                            < span / 2.
                    })
                })
        })
        .count();
    !p.jobs.is_empty() && tight.saturating_mul(10) >= p.jobs.len()
}

fn detailed_pair_search(config: &Config, failed: usize, current_and_untried: usize) -> bool {
    // Earlier misses remain unresolved work even near the end of the pass.
    let batch = config
        .candidate_vehicles
        .max(1)
        .saturating_mul(config.regret_batch.max(1));
    failed.saturating_add(current_and_untried) <= batch
}

fn defer_outside_focus(
    pending: &mut Vec<usize>,
    active: &HashSet<usize>,
    frozen: &[bool],
) -> Vec<usize> {
    let mut deferred = Vec::new();
    pending.retain(|job| {
        if active.contains(job) || frozen[*job] {
            true
        } else {
            deferred.push(*job);
            false
        }
    });
    deferred
}

fn coverage_repair_deadline(now: Instant, end: Instant, reserve_ejection: bool) -> Instant {
    if reserve_ejection && now < end {
        now + end.saturating_duration_since(now) * 2 / 3
    } else {
        end
    }
}

#[derive(Clone, Copy)]
struct Neighbour {
    vehicle: usize,
    rank: f64,
}
impl PartialEq for Neighbour {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Neighbour {}
impl PartialOrd for Neighbour {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Neighbour {
    fn cmp(&self, other: &Self) -> Ordering {
        self.rank
            .total_cmp(&other.rank)
            .then(self.vehicle.cmp(&other.vehicle))
    }
}

fn empty_route(id: &str) -> Route {
    Route {
        vehicle_id: id.into(),
        stops: vec![],
        visits: vec![],
        distance_m: 0.,
        duration_s: 0.,
        fuel_used_l: 0.,
        fuel_added_l: 0.,
        objective_cost: 0.,
    }
}
fn activity_location(p: &Problem, s: StopRef) -> usize {
    p.jobs[s.job].activities[s.activity].places[0].location
}

impl<'a> Search<'a> {
    fn expired(&self) -> bool {
        Instant::now() >= self.deadline
    }
    fn cvrp_construction(&mut self) -> Option<State> {
        let p = self.p;
        let depot = p.vehicles[0].start;
        let vehicle = &p.vehicles[0];
        let n = p.jobs.len();
        if p.has_advanced_constraints()
            || n == 0
            || p.resources.len() != 1
            || !p.conditions.is_empty()
            || p.objective.per_duration_s > 0.
            || p.vehicles.iter().any(|v| {
                v.fuel.is_some()
                    || v.capacity != vehicle.capacity
                    || v.shift != vehicle.shift
                    || self.net.distance(v.start, depot) > EPS
                    || self.net.distance(v.end, depot) > EPS
            })
        {
            return None;
        }
        if p.jobs.iter().enumerate().any(|(i, j)| {
            self.eligible[i].len() != p.vehicles.len()
                || j.activities.len() != 1
                || j.activities[0].kind != ActivityKind::Delivery
                || j.activities[0].places.len() != 1
                || j.activities[0].places[0]
                    .windows
                    .iter()
                    .all(|w| w.start_s > vehicle.shift.start_s || w.end_s < vehicle.shift.end_s)
        }) {
            return None;
        }
        let locations: Vec<_> = p
            .jobs
            .iter()
            .map(|j| j.activities[0].places[0].location)
            .collect();
        // Static planar metrics admit an exact nearest-unused index. Keep the
        // directed matrix path and its ordering unchanged for every other model.
        let geometric = match &p.travel {
            TravelData::SyntheticEuclidean {
                coordinates_m,
                distance_rounding_m,
                ..
            } => Some((
                locations
                    .iter()
                    .map(|&i| coordinates_m[i])
                    .collect::<Vec<_>>(),
                *distance_rounding_m,
            )),
            _ => None,
        };
        let demands: Vec<_> = p.jobs.iter().map(|j| j.initial(0)).collect();
        let capacity = vehicle.capacity[0];
        if capacity <= 0. || demands.iter().any(|x| *x > capacity + EPS) {
            return None;
        }
        let lower = (demands.iter().sum::<f64>() / capacity).ceil() as usize;
        let kmax = p.vehicles.len().min(n).min(lower + 10.max(lower / 10));
        if lower > kmax {
            return None;
        }
        let until = self
            .deadline
            .min(Instant::now() + Duration::from_millis((p.config.time_limit_ms / 4).min(8000)));
        let mut best: Option<State> = None;
        for variant in 0..if n <= 2000 { 12 } else { 1 } {
            if Instant::now() >= until {
                break;
            }
            let mut order = Vec::with_capacity(n);
            let mut used = vec![false; n];
            let mut active = geometric
                .as_ref()
                .and_then(|(points, _)| crate::spatial::ActiveIndex::new(points));
            let mut current = if variant == 0 {
                (0..n)
                    .max_by(|&a, &b| {
                        self.net
                            .distance(depot, locations[a])
                            .total_cmp(&self.net.distance(depot, locations[b]))
                    })
                    .unwrap()
            } else {
                self.rng.index(n)
            };
            for _ in 0..n {
                used[current] = true;
                if let Some(index) = &mut active {
                    index.remove(current);
                }
                order.push(current);
                if order.len() == n {
                    break;
                }
                if Instant::now() >= until {
                    return best;
                }
                current = active
                    .as_mut()
                    .and_then(|index| {
                        let (points, rounding) = geometric.as_ref()?;
                        index.take_nearest_ranked(points[current], *rounding, false)
                    })
                    .unwrap_or_else(|| {
                        (0..n)
                            .filter(|&i| !used[i])
                            .min_by(|&a, &b| {
                                self.net
                                    .distance(locations[current], locations[a])
                                    .total_cmp(&self.net.distance(locations[current], locations[b]))
                            })
                            .unwrap()
                    });
            }
            let mut demand = vec![0.; n + 1];
            let mut chain = vec![0.; n];
            for i in 0..n {
                demand[i + 1] = demand[i] + demands[order[i]];
                if i > 0 {
                    chain[i] = chain[i - 1]
                        + self
                            .net
                            .distance(locations[order[i - 1]], locations[order[i]]);
                }
            }
            let mut previous = vec![f64::INFINITY; n + 1];
            previous[0] = 0.;
            let mut predecessors = vec![vec![u32::MAX; n + 1]; kmax + 1];
            let mut choice = None;
            let mut value = f64::INFINITY;
            for (k, pred) in predecessors.iter_mut().enumerate().skip(1) {
                let mut next = vec![f64::INFINITY; n + 1];
                for end in k..=n {
                    if end % 128 == 0 && Instant::now() >= until {
                        return best;
                    }
                    if demand[end] > k as f64 * capacity + EPS {
                        continue;
                    }
                    for start in (k - 1..end).rev() {
                        if demand[end] - demand[start] > capacity + EPS {
                            break;
                        }
                        if !previous[start].is_finite() {
                            continue;
                        }
                        let route_distance = self.net.distance(depot, locations[order[start]])
                            + chain[end - 1]
                            - chain[start]
                            + self.net.distance(locations[order[end - 1]], depot);
                        let cost = previous[start]
                            + route_distance * p.objective.per_distance_m
                            + p.objective.per_vehicle;
                        if cost < next[end] {
                            next[end] = cost;
                            pred[end] = start as u32;
                        }
                    }
                }
                if next[n] < value {
                    value = next[n];
                    choice = Some(k);
                }
                previous = next;
            }
            let Some(mut k) = choice else {
                continue;
            };
            let mut chunks = Vec::new();
            let mut end = n;
            while k > 0 {
                let start = predecessors[k][end] as usize;
                chunks.push((start, end));
                end = start;
                k -= 1;
            }
            chunks.reverse();
            let mut state = State {
                routes: p.vehicles.iter().map(|v| empty_route(&v.id)).collect(),
                unassigned: vec![],
            };
            let mut valid = true;
            for (v, (start, end)) in chunks.into_iter().enumerate() {
                let seq: Vec<_> = order[start..end]
                    .iter()
                    .map(|&job| StopRef { job, activity: 0 })
                    .collect();
                match schedule(p, &self.net, v, &seq, Some(until)) {
                    Ok(route) => state.routes[v] = route,
                    Err(_) => {
                        valid = false;
                        break;
                    }
                }
            }
            if valid
                && best
                    .as_ref()
                    .is_none_or(|old| state.compare(old, p) == Ordering::Less)
            {
                best = Some(state);
            }
        }
        best
    }
    fn local_improve(&mut self, state: &mut State) {
        let until = self.deadline.min(
            Instant::now()
                + Duration::from_millis(if self.p.jobs.len() <= 200 { 1500 } else { 300 }),
        );
        self.rich_improve(state, until);
        if Instant::now() < until
            && (self.protected.iter().any(|&required| required)
                || self
                    .p
                    .vehicles
                    .iter()
                    .any(|vehicle| !vehicle.locked_prefix.is_empty()))
        {
            // Rotate bounded vehicle selection across workers instead of
            // repeatedly polishing the first few vehicles in a huge fleet.
            let offset = self.rng.index(state.routes.len());
            let affected: Vec<_> = (0..state.routes.len())
                .map(|i| (i + offset) % state.routes.len())
                .filter(|&i| {
                    state.routes[i].stops.len() > self.p.vehicles[i].locked_prefix.len() + 1
                })
                .take(64)
                .map(|i| state.routes[i].vehicle_id.clone())
                .collect();
            if !affected.is_empty() {
                let stats = crate::suffix_descent::improve_affected(
                    self.p,
                    &mut state.routes,
                    until,
                    &affected,
                );
                self.evaluations += stats.evaluations;
                self.suffix_evaluations += stats.evaluations;
                self.suffix_improvements += stats.improvements;
            }
        }
        let evaluated = crate::granular::improve(self.p, &mut state.routes, until);
        self.evaluations += evaluated;
        self.granular_evaluations += evaluated;
        if self.p.jobs.len() > 200 {
            self.relocate_jobs(
                state,
                until.min(Instant::now() + Duration::from_millis(150)),
            );
        }
        for _ in 0..8 {
            let mut changed = false;
            for v in 0..state.routes.len() {
                let n = state.routes[v].stops.len();
                'route_search: for i in self.p.vehicles[v].locked_prefix.len()..n {
                    for j in i + 1..n {
                        if Instant::now() >= until {
                            return;
                        }
                        let old = &state.routes[v];
                        let mut seq = old.stops.clone();
                        seq[i..=j].reverse();
                        if self.approximate(v, &seq) + EPS >= self.approximate(v, &old.stops) {
                            continue;
                        }
                        self.evaluations += 1;
                        if let Ok(route) = schedule(self.p, &self.net, v, &seq, Some(until)) {
                            if route.objective_cost + EPS < old.objective_cost {
                                state.routes[v] = route;
                                changed = true;
                                break 'route_search;
                            }
                        }
                    }
                }
            }
            // Whole suffix exchanges and individual swaps retain coverage and
            // expose improvements that a small removal set can miss. Full
            // scheduling rejects split jobs, incompatibility and overload.
            if self.p.jobs.len() <= 200 {
                let used: Vec<_> = state
                    .routes
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| !r.stops.is_empty())
                    .map(|(i, _)| i)
                    .collect();
                'pair_search: for (aidx, &a) in used.iter().enumerate() {
                    for &b in &used[aidx + 1..] {
                        for i in 0..=state.routes[a].stops.len() {
                            for j in 0..=state.routes[b].stops.len() {
                                if Instant::now() >= until {
                                    return;
                                }
                                let left = &state.routes[a];
                                let right = &state.routes[b];
                                for swap in [false, true] {
                                    let (mut x, mut y) = (left.stops.clone(), right.stops.clone());
                                    if swap {
                                        if i == x.len() || j == y.len() {
                                            continue;
                                        }
                                        std::mem::swap(&mut x[i], &mut y[j]);
                                    } else {
                                        x.splice(i.., right.stops[j..].iter().copied());
                                        y.splice(j.., left.stops[i..].iter().copied());
                                    }
                                    if x == left.stops && y == right.stops {
                                        continue;
                                    }
                                    if self.approximate(a, &x) + self.approximate(b, &y) + EPS
                                        >= self.approximate(a, &left.stops)
                                            + self.approximate(b, &right.stops)
                                    {
                                        continue;
                                    }
                                    self.evaluations += 2;
                                    if let (Ok(l), Ok(r)) = (
                                        schedule(self.p, &self.net, a, &x, Some(until)),
                                        schedule(self.p, &self.net, b, &y, Some(until)),
                                    ) {
                                        if l.objective_cost + r.objective_cost + EPS
                                            < left.objective_cost + right.objective_cost
                                        {
                                            state.routes[a] = l;
                                            state.routes[b] = r;
                                            changed = true;
                                            break 'pair_search;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if self.p.jobs.len() <= 50 && used.len() <= 8 {
                    'cycle_search: for (ai, &a) in used.iter().enumerate() {
                        for (bi, &b) in used.iter().enumerate().skip(ai + 1) {
                            for &c in used.iter().skip(bi + 1) {
                                for i in 0..state.routes[a].stops.len() {
                                    for j in 0..state.routes[b].stops.len() {
                                        for k in 0..state.routes[c].stops.len() {
                                            if Instant::now() >= until {
                                                return;
                                            }
                                            for reverse in [false, true] {
                                                let (mut x, mut y, mut z) = (
                                                    state.routes[a].stops.clone(),
                                                    state.routes[b].stops.clone(),
                                                    state.routes[c].stops.clone(),
                                                );
                                                let items = [x[i], y[j], z[k]];
                                                if reverse {
                                                    (x[i], y[j], z[k]) =
                                                        (items[2], items[0], items[1]);
                                                } else {
                                                    (x[i], y[j], z[k]) =
                                                        (items[1], items[2], items[0]);
                                                }
                                                if self.approximate(a, &x)
                                                    + self.approximate(b, &y)
                                                    + self.approximate(c, &z)
                                                    + EPS
                                                    >= self.approximate(a, &state.routes[a].stops)
                                                        + self
                                                            .approximate(b, &state.routes[b].stops)
                                                        + self
                                                            .approximate(c, &state.routes[c].stops)
                                                {
                                                    continue;
                                                }
                                                self.evaluations += 3;
                                                if let (Ok(l), Ok(m), Ok(r)) = (
                                                    schedule(self.p, &self.net, a, &x, Some(until)),
                                                    schedule(self.p, &self.net, b, &y, Some(until)),
                                                    schedule(self.p, &self.net, c, &z, Some(until)),
                                                ) {
                                                    if l.objective_cost
                                                        + m.objective_cost
                                                        + r.objective_cost
                                                        + EPS
                                                        < state.routes[a].objective_cost
                                                            + state.routes[b].objective_cost
                                                            + state.routes[c].objective_cost
                                                    {
                                                        state.routes[a] = l;
                                                        state.routes[b] = m;
                                                        state.routes[c] = r;
                                                        changed = true;
                                                        break 'cycle_search;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }
    fn rich_improve(&mut self, state: &mut State, until: Instant) {
        let stats = crate::rich_descent::improve(self.p, &mut state.routes, until);
        self.evaluations += stats.scheduled;
        self.rich_scheduled += stats.scheduled;
        self.rich_accepted += stats.accepted;
    }
    fn relocate_jobs(&mut self, state: &mut State, until: Instant) {
        let deadline = self.deadline;
        self.deadline = deadline.min(until);
        let mut sources: Vec<_> = state
            .routes
            .iter()
            .enumerate()
            .filter(|(_, route)| !route.stops.is_empty())
            .map(|(vehicle, route)| (vehicle, route.stops.len()))
            .collect();
        sources.sort_by_key(|&(vehicle, length)| (length, vehicle));
        for (source, _) in sources.into_iter().take(128) {
            let mut jobs: Vec<_> = state.routes[source]
                .stops
                .iter()
                .map(|stop| stop.job)
                .filter(|&job| !self.frozen[job])
                .collect::<HashSet<_>>()
                .into_iter()
                .collect();
            jobs.sort_unstable();
            for job in jobs {
                if self.expired() {
                    self.deadline = deadline;
                    return;
                }
                let kept: Vec<_> = state.routes[source]
                    .stops
                    .iter()
                    .filter(|stop| stop.job != job)
                    .copied()
                    .collect();
                self.evaluations += 1;
                let Ok(remainder) = schedule(self.p, &self.net, source, &kept, Some(self.deadline))
                else {
                    continue;
                };
                let mut best: Option<Candidate> = None;
                for target in self.nearby_routes(state, job, 6) {
                    if target == source || self.expired() {
                        continue;
                    }
                    if let Some(candidate) = self.on_route(target, &state.routes[target], job) {
                        let delta = remainder.objective_cost - state.routes[source].objective_cost
                            + candidate.delta;
                        if delta < -EPS
                            && best.as_ref().is_none_or(|old| candidate.delta < old.delta)
                        {
                            best = Some(candidate);
                        }
                    }
                }
                if let Some(candidate) = best {
                    state.routes[source] = remainder;
                    state.routes[candidate.vehicle] = candidate.route;
                }
            }
        }
        self.deadline = deadline;
    }
    fn approximate(&self, vehicle: usize, stops: &[StopRef]) -> f64 {
        if stops.is_empty() {
            return 0.;
        }
        let v = &self.p.vehicles[vehicle];
        let mut from = v.start;
        let mut sum = 0.;
        for &s in stops {
            let to = activity_location(self.p, s);
            sum += self.net.distance(from, to);
            from = to;
        }
        sum + self.net.distance(from, v.end)
    }
    fn sequences(&self, vehicle: usize, old: &[StopRef], job: usize) -> Vec<Vec<StopRef>> {
        let request = &self.p.jobs[job];
        let edges = request.edges();
        let mut beam = vec![(
            old.to_vec(),
            Vec::<usize>::new(),
            self.approximate(vehicle, old),
        )];
        for _ in 0..request.activities.len() {
            if self.expired() {
                return vec![];
            }
            let mut next = Vec::new();
            for (route, placed, _) in &beam {
                for a in 0..request.activities.len() {
                    if placed.contains(&a)
                        || edges
                            .iter()
                            .any(|[pred, succ]| *succ == a && !placed.contains(pred))
                    {
                        continue;
                    }
                    let lower = edges
                        .iter()
                        .filter(|[_, b]| *b == a)
                        .filter_map(|[pred, _]| {
                            route
                                .iter()
                                .position(|s| s.job == job && s.activity == *pred)
                                .map(|i| i + 1)
                        })
                        .max()
                        .unwrap_or(0);
                    let mut positions: Vec<_> = (lower..=route.len())
                        .map(|pos| {
                            let from = if pos == 0 {
                                self.p.vehicles[vehicle].start
                            } else {
                                activity_location(self.p, route[pos - 1])
                            };
                            let to = if pos == route.len() {
                                self.p.vehicles[vehicle].end
                            } else {
                                activity_location(self.p, route[pos])
                            };
                            let insert = request.activities[a]
                                .places
                                .iter()
                                .map(|x| {
                                    self.net.distance(from, x.location)
                                        + self.net.distance(x.location, to)
                                })
                                .fold(f64::INFINITY, f64::min);
                            (pos, insert - self.net.distance(from, to))
                        })
                        .collect();
                    positions.sort_by(|x, y| x.1.total_cmp(&y.1));
                    positions.truncate(self.p.config.insertion_positions);
                    // Geometric pruning must retain temporal extremes: the
                    // closest slot can be after an otherwise reachable deadline.
                    if !positions.iter().any(|(pos, _)| *pos == lower) {
                        positions.push((lower, 0.));
                    }
                    // Always retain an end insertion: it often separates passenger
                    // groups even if a short interleaving is incompatible.
                    if !positions.iter().any(|(pos, _)| *pos == route.len()) {
                        positions.push((route.len(), 0.));
                    }
                    for (pos, _) in positions {
                        let mut candidate = route.clone();
                        candidate.insert(pos, StopRef { job, activity: a });
                        let mut added = placed.clone();
                        added.push(a);
                        let value = self.approximate(vehicle, &candidate);
                        next.push((candidate, added, value));
                    }
                }
            }
            next.sort_by(|a, b| a.2.total_cmp(&b.2));
            // Equal sequences reach the beam through several insertion
            // orders; copies would crowd out distinct candidates. The rest of
            // the route keeps its order, so the job's positions identify one.
            let mut seen = HashSet::new();
            next.retain(|(route, _, _)| {
                let placed: Vec<_> = route
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.job == job)
                    .map(|(i, s)| (i, s.activity))
                    .collect();
                seen.insert(placed)
            });
            next.truncate(self.p.config.insertion_beam);
            beam = next;
        }
        beam.into_iter().map(|x| x.0).collect()
    }
    fn job_block(&self, job: usize) -> Vec<StopRef> {
        let request = &self.p.jobs[job];
        let edges = request.edges();
        let mut order = Vec::<usize>::new();
        while order.len() < request.activities.len() {
            if self.expired() {
                return vec![];
            }
            let Some(next) = (0..request.activities.len()).find(|a| {
                !order.contains(a)
                    && edges
                        .iter()
                        .filter(|[_, b]| b == a)
                        .all(|[a, _]| order.contains(a))
            }) else {
                return vec![];
            };
            order.push(next);
        }
        order
            .into_iter()
            .map(|activity| StopRef { job, activity })
            .collect()
    }
    fn block_sequences(&self, vehicle: usize, previous: &Route, job: usize) -> Vec<Vec<StopRef>> {
        let old = previous.stops.as_slice();
        let request = &self.p.jobs[job];
        let block = self.job_block(job);
        if block.is_empty() {
            return vec![];
        }
        let mut ranked: Vec<_> = (0..=old.len())
            .map(|position| {
                let from = if position == 0 {
                    self.p.vehicles[vehicle].start
                } else {
                    activity_location(self.p, old[position - 1])
                };
                let to = if position == old.len() {
                    self.p.vehicles[vehicle].end
                } else {
                    activity_location(self.p, old[position])
                };
                let score = self.net.distance(from, activity_location(self.p, block[0]))
                    + self
                        .net
                        .distance(activity_location(self.p, *block.last().unwrap()), to)
                    - self.net.distance(from, to);
                (position, score)
            })
            .collect();
        ranked.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut positions: Vec<_> = ranked
            .iter()
            .take(2)
            .map(|(position, _)| *position)
            .collect();
        positions.extend([0, old.len()]);
        let times: Vec<_> = previous
            .visits
            .iter()
            .filter(|visit| visit.job_id.is_some() && visit.activity_id.is_some())
            .map(|visit| visit.service_start_s)
            .collect();
        if times.len() == old.len() && request.activities.len() > 1 {
            let shift = &self.p.vehicles[vehicle].shift;
            for place in &request.activities[block[0].activity].places {
                if !place_compatible(&self.p.vehicles[vehicle], place) {
                    continue;
                }
                for window in &place.windows {
                    if window.end_s < shift.start_s || window.start_s > shift.end_s {
                        continue;
                    }
                    // Geometrically cheap slots need not lie in the time gap
                    // that can serve this window. Keep both temporal boundaries
                    // and their preceding gaps; scheduling remains authoritative.
                    for target in [window.start_s, window.end_s] {
                        let position = times.partition_point(|&time| time < target);
                        positions.extend([position, position.saturating_sub(1)]);
                    }
                }
            }
        }
        positions.sort_unstable();
        positions.dedup();
        positions
            .into_iter()
            .map(|position| {
                let mut sequence = old.to_vec();
                sequence.splice(position..position, block.iter().copied());
                sequence
            })
            .collect()
    }
    /// Actual route boundaries support cheap ranking, never scheduling admission.
    fn coverage_route(&self, vehicle: usize, route: &Route) -> CoverageRoute {
        let v = &self.p.vehicles[vehicle];
        let activities: Vec<_> = route
            .visits
            .iter()
            .filter(|visit| visit.kind == "activity")
            .collect();
        let depot_pickup = if activities.len() == route.stops.len() {
            let gap = activities
                .iter()
                .zip(&route.stops)
                .take_while(|(visit, stop)| {
                    visit.location == v.start
                        && self.p.jobs[stop.job].activities[stop.activity].kind
                            == ActivityKind::Pickup
                })
                .count();
            if gap > 0 && gap >= v.locked_prefix.len() && gap < activities.len() {
                let mut peak_load = vec![0_f64; self.p.resources.len()];
                // The new depot pickup stays onboard from this boundary to
                // the appended delivery. Earlier loads do not constrain it.
                for visit in &activities[gap - 1..] {
                    for (peak, load) in peak_load.iter_mut().zip(&visit.load_after) {
                        *peak = peak.max(*load);
                    }
                }
                Some(DepotPickup { gap, peak_load })
            } else {
                None
            }
        } else {
            None
        };
        let (tail, available_s) = route
            .visits
            .iter()
            .rev()
            .find(|visit| visit.kind == "activity")
            .map_or((v.start, v.shift.start_s), |visit| {
                (visit.location, visit.departure_s)
            });
        CoverageRoute {
            tail,
            available_s,
            depot_pickup,
            pair_index: OnceCell::new(),
        }
    }
    fn coverage_delta(
        &self,
        vehicle: usize,
        old: &Route,
        cache: &CoverageRoute,
        block: &[StopRef],
        coalesce: bool,
    ) -> f64 {
        let v = &self.p.vehicles[vehicle];
        let o = v.rates(&self.p.objective);
        let mut from = cache.tail;
        let mut distance = 0.;
        let mut duration = 0.;
        let local_cost = |place: &Place, d: f64, t: f64| {
            let elapsed = t + place.service_s;
            let fuel = v.fuel.as_ref().map_or(0., |f| {
                d * f.litres_per_km / 1000. + elapsed * f.idle_litres_per_hour / 3600.
            });
            d * o.per_distance_m + elapsed * o.per_duration_s + fuel * o.per_fuel_l
        };
        let path = if coalesce { &block[1..] } else { block };
        for stop in path {
            if self.expired() {
                return f64::INFINITY;
            }
            let Some((place, (d, t))) = self.p.jobs[stop.job].activities[stop.activity]
                .places
                .iter()
                .take_while(|_| !self.expired())
                .filter(|place| place_compatible(v, place))
                .filter_map(|place| self.net.base(from, place.location).map(|leg| (place, leg)))
                .min_by(|a, b| {
                    local_cost(a.0, a.1.0, a.1.1)
                        .total_cmp(&local_cost(b.0, b.1.0, b.1.1))
                        .then(a.1.0.total_cmp(&b.1.0))
                })
            else {
                return f64::INFINITY;
            };
            distance += d;
            duration += t + place.service_s;
            from = place.location;
        }
        let Some((d, t)) = self.net.base(from, v.end) else {
            return f64::INFINITY;
        };
        distance += d;
        duration += t;
        if !old.stops.is_empty() {
            if let Some((d, t)) = self.net.base(cache.tail, v.end) {
                distance -= d;
                duration -= t;
            }
        }
        if coalesce {
            duration += self.p.jobs[block[0].job].activities[block[0].activity].places[0].service_s;
        }
        let fuel = v.fuel.as_ref().map_or(0., |f| {
            distance * f.litres_per_km / 1000. + duration * f.idle_litres_per_hour / 3600.
        });
        let cost = distance * o.per_distance_m
            + duration * o.per_duration_s
            + fuel * o.per_fuel_l
            + if old.stops.is_empty() {
                o.per_vehicle
            } else {
                0.
            };
        if cost.is_finite() {
            cost
        } else {
            f64::INFINITY
        }
    }
    fn coverage_owner_rank(
        &self,
        vehicle: usize,
        old: &Route,
        cache: &CoverageRoute,
        block: &[StopRef],
        plans: &[coverage_pair::PairPlan],
        order: CoverageOrder,
    ) -> f64 {
        match order {
            CoverageOrder::MarginalCost => plans.iter().map(|plan| plan.estimate).fold(
                self.coverage_delta(vehicle, old, cache, block, false),
                f64::min,
            ),
            CoverageOrder::EarliestFinish => {
                let v = &self.p.vehicles[vehicle];
                let first = block[0];
                let append_hint = cache.available_s
                    + self.p.jobs[first.job].activities[first.activity]
                        .places
                        .iter()
                        .take_while(|_| !self.expired())
                        .filter(|place| place_compatible(v, place))
                        .filter_map(|place| {
                            self.net
                                .base(cache.tail, place.location)
                                .map(|(_, time)| time + place.service_s)
                        })
                        .min_by(f64::total_cmp)
                        .unwrap_or(f64::INFINITY);
                plans
                    .iter()
                    .map(|plan| cache.available_s.max(plan.finish_hint_s))
                    .fold(append_hint, f64::min)
            }
        }
    }
    fn coverage_candidate(
        &mut self,
        vehicle: usize,
        old: &Route,
        sequence: &[StopRef],
    ) -> Option<Candidate> {
        if self.expired() {
            return None;
        }
        self.evaluations += 1;
        schedule(self.p, &self.net, vehicle, sequence, Some(self.deadline))
            .ok()
            .map(|route| Candidate {
                vehicle,
                delta: route.objective_cost - old.objective_cost,
                route,
            })
    }
    /// Cover the fleet using bounded cost or absolute-finish owner ranking.
    /// Every committed sequence passes the full rich scheduler.
    fn append_construct(&mut self, state: &mut State, order: CoverageOrder) -> CoverageOutcome {
        let mut pending = std::mem::take(&mut state.unassigned);
        let pending_count = pending.len();
        let diagnostics = std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some();
        let mut started_count = 0usize;
        let mut never_started_count = 0usize;
        let mut generic_fallback_trials = 0usize;
        let mut depot_fallback_trials = 0usize;
        let mut first_started_unassigned = None;
        let keys: Vec<_> = self
            .p
            .jobs
            .iter()
            .enumerate()
            .map(|(j, job)| {
                let deadline = job
                    .activities
                    .iter()
                    .map(|a| {
                        a.places
                            .iter()
                            .flat_map(|p| &p.windows)
                            .map(|w| w.end_s)
                            .fold(f64::NEG_INFINITY, f64::max)
                    })
                    .fold(f64::INFINITY, f64::min);
                (
                    self.frozen[j],
                    self.protected[j],
                    job.priority,
                    self.eligible[j].len(),
                    deadline,
                )
            })
            .collect();
        pending.sort_by(|&a, &b| {
            keys[b]
                .0
                .cmp(&keys[a].0)
                .then(keys[b].1.cmp(&keys[a].1))
                .then(keys[b].2.cmp(&keys[a].2))
                .then(keys[a].3.cmp(&keys[b].3))
                .then(keys[a].4.total_cmp(&keys[b].4))
                .then(a.cmp(&b))
        });
        let mut caches: Vec<_> = state
            .routes
            .iter()
            .enumerate()
            .map(|(v, route)| self.coverage_route(v, route))
            .collect();
        let mut failed = Vec::new();
        let limit = self.p.config.candidate_vehicles.clamp(1, 4);
        // In this strict subset every traveled edge is the selected direct
        // oracle edge. With one place per activity, no fuel/driver detours and
        // no duration/fuel price, the priced insertion edge delta is exact.
        // A feasible equal-cost
        // candidate therefore cannot lose to a later, higher-ranked owner.
        let exact_distance_estimate = self.p.vehicles.iter().all(|v| {
            let o = v.rates(&self.p.objective);
            o.per_duration_s == 0. && o.per_fuel_l == 0. && v.fuel.is_none()
        }) && self
            .p
            .driver_policy
            .assignments
            .iter()
            .all(|a| a.handovers.is_empty())
            && self
                .p
                .jobs
                .iter()
                .all(|j| j.activities.iter().all(|a| a.places.len() == 1));
        for (position, job) in pending.into_iter().enumerate() {
            if self.expired() {
                if diagnostics {
                    never_started_count += 1;
                }
                failed.push(job);
                continue;
            }
            if diagnostics {
                started_count += 1;
            }
            let pair_budget = coverage_pair::PairBudget {
                deadline: self.deadline,
                per_window: detailed_pair_search(
                    &self.p.config,
                    failed.len(),
                    pending_count - position,
                ),
            };
            let block = self.job_block(job);
            if block.is_empty() {
                if diagnostics {
                    first_started_unassigned.get_or_insert(job);
                }
                failed.push(job);
                continue;
            }
            let request = &self.p.jobs[job];
            let simple_pair = block.len() == 2
                && request.activities[block[0].activity].kind == ActivityKind::Pickup
                && request.activities[block[1].activity].kind == ActivityKind::Delivery
                && request.activities.iter().all(|a| a.places.len() == 1)
                && (0..self.p.resources.len()).all(|d| request.initial(d) <= EPS);
            let compare =
                |a: &(usize, f64, f64, usize, Vec<coverage_pair::PairPlan>),
                 b: &(usize, f64, f64, usize, Vec<coverage_pair::PairPlan>)| {
                    a.1.total_cmp(&b.1)
                        .then(a.2.total_cmp(&b.2))
                        .then(a.3.cmp(&b.3))
                        .then(a.0.cmp(&b.0))
                };
            let mut owners = Vec::with_capacity(self.eligible[job].len());
            let mut empty = None;
            let mut depot_fallbacks = Vec::new();
            let mut generic_hints = HashMap::new();
            let mut generic_empty_fallbacks = Vec::new();
            for &vehicle in self.eligible[job].iter() {
                if self.expired() {
                    break;
                }
                let old = &state.routes[vehicle];
                let v = &self.p.vehicles[vehicle];
                if v.max_stops
                    .is_some_and(|n| old.stops.len() + block.len() > n)
                {
                    continue;
                }
                let wide_depot_pair = simple_pair
                    && request.activities[block[0].activity].places[0].location == v.start
                    && block.iter().all(|stop| {
                        request.activities[stop.activity].places[0]
                            .windows
                            .iter()
                            .any(|window| {
                                window.start_s <= v.shift.start_s && window.end_s >= v.shift.end_s
                            })
                    });
                let pair_plans = if old.stops.is_empty() {
                    // There is only one pair sequence on an empty route.
                    Vec::new()
                } else if wide_depot_pair {
                    // Wide depot pairs need only constant-size owner ranking.
                    // This bounded neighborhood keeps the leading pickups
                    // together and appends the drop. Scheduling is authoritative.
                    caches[vehicle]
                        .depot_pickup
                        .as_ref()
                        .filter(|pickup| {
                            pickup
                                .peak_load
                                .iter()
                                .zip(&request.activities[block[0].activity].load_change)
                                .zip(&v.capacity)
                                .all(|((peak, change), capacity)| peak + change <= capacity + EPS)
                        })
                        .map_or_else(Vec::new, |pickup| {
                            let drop = &request.activities[block[1].activity].places[0];
                            vec![coverage_pair::PairPlan {
                                pickup_gap: pickup.gap,
                                delivery_gap: old.stops.len(),
                                estimate: self.coverage_delta(
                                    vehicle,
                                    old,
                                    &caches[vehicle],
                                    &block,
                                    true,
                                ),
                                finish_hint_s: caches[vehicle].available_s
                                    + request.activities[block[0].activity].places[0].service_s
                                    + self
                                        .net
                                        .base(caches[vehicle].tail, drop.location)
                                        .map_or(f64::INFINITY, |(_, time)| time)
                                    + drop.service_s,
                            }]
                        })
                } else if simple_pair {
                    if let Some(index) = caches[vehicle]
                        .pair_index
                        .get_or_init(|| coverage_pair::RouteIndex::new(self.p, vehicle, old))
                        .as_ref()
                    {
                        generic_hints.insert(
                            vehicle,
                            index.owner_hint(self.p, &self.net, vehicle, &block, self.deadline),
                        );
                    }
                    Vec::new()
                } else {
                    Vec::new()
                };
                let estimate = self.coverage_owner_rank(
                    vehicle,
                    old,
                    &caches[vehicle],
                    &block,
                    &pair_plans,
                    order,
                );
                let item = (
                    vehicle,
                    estimate,
                    caches[vehicle].available_s,
                    old.stops.len(),
                    pair_plans,
                );
                if wide_depot_pair && !old.stops.is_empty() {
                    depot_fallbacks.push((
                        vehicle,
                        estimate,
                        caches[vehicle].available_s,
                        old.stops.len(),
                    ));
                }
                if simple_pair && !wide_depot_pair && old.stops.is_empty() {
                    generic_empty_fallbacks.push((vehicle, estimate));
                }
                if old.stops.is_empty()
                    && empty
                        .as_ref()
                        .is_none_or(|prior| compare(&item, prior) == Ordering::Less)
                {
                    empty = Some(item.clone());
                }
                owners.push(item);
            }
            let mut generic_fallbacks: Vec<_> = generic_hints
                .iter()
                .map(|(&vehicle, &hint)| (vehicle, hint))
                .collect();
            if !generic_fallbacks.is_empty() {
                generic_fallbacks.sort_by(|a, b| {
                    a.1.estimate
                        .total_cmp(&b.1.estimate)
                        .then(a.1.proximity_s.total_cmp(&b.1.proximity_s))
                        .then(a.0.cmp(&b.0))
                });
                let mut selected: HashSet<_> = generic_fallbacks
                    .iter()
                    .take(limit)
                    .map(|item| item.0)
                    .collect();
                let mut temporal = generic_fallbacks.clone();
                temporal.sort_by(|a, b| {
                    a.1.proximity_s
                        .total_cmp(&b.1.proximity_s)
                        .then(a.1.finish_hint_s.total_cmp(&b.1.finish_hint_s))
                        .then(a.1.estimate.total_cmp(&b.1.estimate))
                        .then(a.0.cmp(&b.0))
                });
                selected.extend(temporal.iter().take(limit).map(|item| item.0));
                owners.retain(|item| {
                    !generic_hints.contains_key(&item.0) || selected.contains(&item.0)
                });
                for item in &mut owners {
                    let vehicle = item.0;
                    if !generic_hints.contains_key(&vehicle) || self.expired() {
                        continue;
                    }
                    let old = &state.routes[vehicle];
                    item.4 = caches[vehicle]
                        .pair_index
                        .get()
                        .and_then(Option::as_ref)
                        .map_or_else(Vec::new, |index| {
                            index.plans(self.p, &self.net, vehicle, &block, pair_budget)
                        });
                    item.1 = self.coverage_owner_rank(
                        vehicle,
                        old,
                        &caches[vehicle],
                        &block,
                        &item.4,
                        order,
                    );
                }
                if order == CoverageOrder::EarliestFinish {
                    generic_fallbacks = temporal;
                }
            }
            if owners.len() > limit {
                owners.select_nth_unstable_by(limit, compare);
                owners.truncate(limit);
            }
            owners.sort_by(compare);
            if let Some(item) = empty {
                if !owners.iter().any(|candidate| candidate.0 == item.0) {
                    if (!generic_fallbacks.is_empty() || !generic_empty_fallbacks.is_empty())
                        && owners.len() == limit
                    {
                        owners.pop();
                    }
                    owners.push(item);
                }
            }
            let mut accepted: Option<Candidate> = None;
            let mut generic_tried = HashSet::new();
            'owners: for (vehicle, ranked_estimate, _, _, pair_plans) in owners {
                if self.expired() {
                    break;
                }
                // This is a bounded ranking heuristic, not a lower-bound proof.
                // Preserve coverage fallback while avoiding clearly expensive
                // owner trials after a cost-competitive full schedule succeeds.
                if order == CoverageOrder::MarginalCost
                    && accepted.as_ref().is_some_and(|best| {
                        ranked_estimate > best.delta + best.delta.abs() * 0.1 + EPS
                    })
                {
                    continue;
                }
                let old = &state.routes[vehicle];
                if generic_hints.contains_key(&vehicle)
                    || generic_empty_fallbacks.iter().any(|item| item.0 == vehicle)
                {
                    generic_tried.insert(vehicle);
                }
                let mut owner_feasible = false;
                let mut sequences = Vec::with_capacity(5);
                for plan in pair_plans {
                    let mut sequence = old.stops.clone();
                    sequence.insert(plan.delivery_gap, block[1]);
                    sequence.insert(plan.pickup_gap, block[0]);
                    let estimate = if order == CoverageOrder::MarginalCost {
                        plan.estimate
                    } else {
                        0.
                    };
                    sequences.push((sequence, estimate));
                }
                let mut append = old.stops.clone();
                append.extend_from_slice(&block);
                if !sequences.iter().any(|(sequence, _)| sequence == &append) {
                    let estimate = if order == CoverageOrder::MarginalCost {
                        self.coverage_delta(vehicle, old, &caches[vehicle], &block, false)
                    } else {
                        0.
                    };
                    sequences.push((append, estimate));
                }
                if order == CoverageOrder::MarginalCost {
                    sequences.sort_by(|a, b| a.1.total_cmp(&b.1));
                }
                for (sequence, estimate) in sequences {
                    if self.expired() {
                        break 'owners;
                    }
                    if order == CoverageOrder::MarginalCost
                        && accepted.as_ref().is_some_and(|best| {
                            estimate > best.delta + best.delta.abs() * 0.1 + EPS
                        })
                    {
                        continue;
                    }
                    if let Some(candidate) = self.coverage_candidate(vehicle, old, &sequence) {
                        owner_feasible = true;
                        let delta = candidate.delta;
                        if accepted
                            .as_ref()
                            .is_none_or(|best| delta + EPS < best.delta)
                        {
                            accepted = Some(candidate);
                        }
                        if order == CoverageOrder::EarliestFinish
                            || (exact_distance_estimate && delta <= ranked_estimate + EPS)
                        {
                            break 'owners;
                        }
                    }
                }
                if !owner_feasible && block.len() > 2 {
                    // Split jobs get a bounded temporal block insertion only
                    // after this shortlisted owner's append fails.
                    for sequence in self.block_sequences(vehicle, old, job) {
                        if self.expired() {
                            break 'owners;
                        }
                        if sequence.ends_with(&block) {
                            continue;
                        }
                        if let Some(candidate) = self.coverage_candidate(vehicle, old, &sequence) {
                            if accepted
                                .as_ref()
                                .is_none_or(|best| candidate.delta + EPS < best.delta)
                            {
                                accepted = Some(candidate);
                            }
                            if order == CoverageOrder::EarliestFinish {
                                break 'owners;
                            }
                        }
                    }
                }
            }
            if accepted.is_none() {
                // Wide windows do not remove ride, exposure or route limits.
                // Only after fast owner trials fail, try interior pair gaps.
                depot_fallbacks.sort_by(|a, b| {
                    a.1.total_cmp(&b.1)
                        .then(a.2.total_cmp(&b.2))
                        .then(a.3.cmp(&b.3))
                        .then(a.0.cmp(&b.0))
                });
                // Include owners omitted by either nomination or refinement.
                // Large backlogs try at most four additional untried owners;
                // a small unresolved batch retains the full fallback search.
                generic_empty_fallbacks.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
                let generic_limit = if pair_budget.per_window {
                    usize::MAX
                } else {
                    limit
                };
                let fallback_vehicles = depot_fallbacks
                    .into_iter()
                    .map(|item| (item.0, true))
                    .chain(
                        generic_fallbacks
                            .into_iter()
                            .map(|item| item.0)
                            .chain(generic_empty_fallbacks.into_iter().map(|item| item.0))
                            .filter(|vehicle| !generic_tried.contains(vehicle))
                            .take(generic_limit)
                            .map(|vehicle| (vehicle, false)),
                    );
                'fallback: for (vehicle, depot) in fallback_vehicles {
                    if self.expired() {
                        break;
                    }
                    if diagnostics {
                        if depot {
                            depot_fallback_trials += 1;
                        } else {
                            generic_fallback_trials += 1;
                        }
                    }
                    let old = &state.routes[vehicle];
                    let plans = if old.stops.is_empty() {
                        Vec::new()
                    } else {
                        caches[vehicle]
                            .pair_index
                            .get_or_init(|| coverage_pair::RouteIndex::new(self.p, vehicle, old))
                            .as_ref()
                            .map_or_else(Vec::new, |index| {
                                index.plans(
                                    self.p,
                                    &self.net,
                                    vehicle,
                                    &block,
                                    coverage_pair::PairBudget {
                                        // Broad-depot failure rescue retains
                                        // its existing detailed neighborhood.
                                        per_window: depot || pair_budget.per_window,
                                        ..pair_budget
                                    },
                                )
                            })
                    };
                    for plan in plans {
                        if self.expired() {
                            break 'fallback;
                        }
                        let mut sequence = old.stops.clone();
                        sequence.insert(plan.delivery_gap, block[1]);
                        sequence.insert(plan.pickup_gap, block[0]);
                        if let Some(candidate) = self.coverage_candidate(vehicle, old, &sequence) {
                            accepted = Some(candidate);
                            break 'fallback;
                        }
                    }
                    let mut append = old.stops.clone();
                    append.extend_from_slice(&block);
                    if let Some(candidate) = self.coverage_candidate(vehicle, old, &append) {
                        accepted = Some(candidate);
                        break 'fallback;
                    }
                }
            }
            if let Some(candidate) = accepted {
                caches[candidate.vehicle] =
                    self.coverage_route(candidate.vehicle, &candidate.route);
                state.routes[candidate.vehicle] = candidate.route;
            } else {
                if diagnostics {
                    first_started_unassigned.get_or_insert(job);
                }
                failed.push(job);
            }
        }
        if diagnostics {
            let accepted_count = pending_count - failed.len();
            eprintln!(
                "{}",
                serde_json::json!({"event":"coverage_constructor_work",
                "order":if order == CoverageOrder::MarginalCost {"marginal_cost"} else {"earliest_finish"},
                "pending":pending_count,"started":started_count,"accepted":accepted_count,
                "unassigned":failed.len(),
                "started_unassigned":started_count - accepted_count,"never_started":never_started_count,
                "first_started_unassigned_job":first_started_unassigned.map(|job| &self.p.jobs[job].id),
                "generic_fallback_owner_trials":generic_fallback_trials,
                "depot_fallback_owner_trials":depot_fallback_trials})
            );
        }
        state.unassigned = failed;
        if self.expired() {
            CoverageOutcome::BudgetExhausted
        } else {
            CoverageOutcome::Finished
        }
    }
    fn proposal(&mut self, state: &State, job: usize) -> Proposal {
        let mut shortlist = BinaryHeap::<Neighbour>::new();
        let expanded_limit = self
            .p
            .config
            .candidate_vehicles
            .saturating_mul(4)
            .min(64)
            .max(self.p.config.candidate_vehicles);
        let mut empty = None;
        let loc = activity_location(self.p, StopRef { job, activity: 0 });
        for &v in self.eligible[job].iter() {
            let route = &state.routes[v];
            let vehicle = &self.p.vehicles[v];
            // A zero-travel lower bound is safe even for directed matrices,
            // closures and alternative places. Do not let an incompatible
            // shift occupy a slot ahead of a feasible, more distant vehicle.
            if self.p.jobs[job].activities.iter().any(|activity| {
                !activity.places.iter().any(|place| {
                    place_compatible(vehicle, place)
                        && place.windows.iter().any(|window| {
                            let start = vehicle.shift.start_s.max(window.start_s);
                            start <= window.end_s + EPS
                                && start + place.service_s <= vehicle.shift.end_s + EPS
                        })
                })
            }) {
                continue;
            }
            if vehicle
                .max_stops
                .is_some_and(|n| route.stops.len() + self.p.jobs[job].activities.len() > n)
            {
                continue;
            }
            if route.visits.first().is_some_and(|start| {
                start
                    .load_after
                    .iter()
                    .enumerate()
                    .any(|(d, load)| load + self.p.jobs[job].initial(d) > vehicle.capacity[d] + EPS)
            }) {
                continue;
            }
            let mut near = self.net.distance(vehicle.start, loc);
            for &s in &route.stops {
                near = near.min(self.net.distance(activity_location(self.p, s), loc));
            }
            let item = Neighbour {
                vehicle: v,
                rank: near
                    + if route.stops.is_empty() {
                        vehicle.rates(&self.p.objective).per_vehicle
                    } else {
                        0.
                    },
            };
            if route.stops.is_empty() && empty.is_none_or(|best: Neighbour| item < best) {
                empty = Some(item);
            }
            if shortlist.len() < expanded_limit {
                shortlist.push(item);
            } else if shortlist.peek().is_some_and(|worst| item < *worst) {
                shortlist.pop();
                shortlist.push(item);
            }
        }
        let mut vehicles: Vec<_> = shortlist
            .into_sorted_vec()
            .into_iter()
            .map(|x| (x.vehicle, x.rank))
            .collect();
        // Coarse shortlist is a quality/runtime knob. Keep an empty eligible
        // vehicle even when occupied nearby routes fill the shortlist.
        if let Some(v) = empty.map(|x| x.vehicle) {
            if !vehicles.iter().any(|x| x.0 == v) {
                vehicles.push((v, 0.));
            }
        }
        // Regret is between VEHICLES, not between two permutations on the same
        // vehicle. The latter hides scarce assignments and strands tight jobs.
        let mut best: Option<Candidate> = None;
        let mut second = f64::INFINITY;
        let initial_limit = self.p.config.candidate_vehicles;
        if let Some(v) = empty.map(|x| x.vehicle) {
            if let Some(index) = vehicles.iter().position(|item| item.0 == v) {
                let empty_item = vehicles.remove(index);
                vehicles.insert(initial_limit.min(vehicles.len()), empty_item);
            }
        }
        for (index, &(vehicle, _)) in vehicles.iter().enumerate() {
            if self.expired() || (index > initial_limit && best.is_some()) {
                break;
            }
            if let Some(candidate) = self.on_route(vehicle, &state.routes[vehicle], job) {
                if best.as_ref().is_none_or(|old| candidate.delta < old.delta) {
                    if let Some(old) = &best {
                        second = second.min(old.delta);
                    }
                    best = Some(candidate);
                } else {
                    second = second.min(candidate.delta);
                }
            }
        }
        let regret = best.as_ref().map_or(-1., |b| {
            if second.is_finite() {
                second - b.delta
            } else {
                1e15
            }
        });
        Proposal { job, best, regret }
    }
    fn on_route(&mut self, vehicle: usize, old: &Route, job: usize) -> Option<Candidate> {
        if self.p.vehicles[vehicle]
            .max_stops
            .is_some_and(|n| old.stops.len() + self.p.jobs[job].activities.len() > n)
        {
            return None;
        }
        let mut best: Option<Candidate> = None;
        if self.fast_mode {
            for sequence in self.block_sequences(vehicle, old, job) {
                if self.expired() {
                    return best;
                }
                self.evaluations += 1;
                if let Ok(route) =
                    schedule(self.p, &self.net, vehicle, &sequence, Some(self.deadline))
                {
                    let delta = route.objective_cost - old.objective_cost;
                    if best.as_ref().is_none_or(|old| delta < old.delta) {
                        best = Some(Candidate {
                            vehicle,
                            route,
                            delta,
                        });
                    }
                }
            }
            if best.is_some() {
                return best;
            }
        }
        for fallback in [false, true] {
            if fallback && (best.is_some() || self.p.jobs[job].activities.len() < 2) {
                break;
            }
            let sequences = if fallback {
                self.block_sequences(vehicle, old, job)
            } else {
                self.sequences(vehicle, &old.stops, job)
            };
            for seq in sequences {
                if self.expired() {
                    return best;
                }
                self.evaluations += 1;
                if let Ok(route) = schedule(self.p, &self.net, vehicle, &seq, Some(self.deadline)) {
                    let delta = route.objective_cost - old.objective_cost;
                    if best.as_ref().is_none_or(|old| delta < old.delta) {
                        best = Some(Candidate {
                            vehicle,
                            route,
                            delta,
                        });
                    }
                }
            }
        }
        best
    }
    fn repair(
        &mut self,
        state: &mut State,
        randomized: bool,
        fast_construction: bool,
        focus: Option<&[usize]>,
    ) {
        let mut pending = std::mem::take(&mut state.unassigned);
        let mut deferred = Vec::new();
        if self.p.jobs.len() > 2000 {
            if let Some(focus) = focus {
                let selected: HashSet<_> = focus.iter().copied().collect();
                let points: Vec<_> = focus
                    .iter()
                    .map(|&job| activity_location(self.p, StopRef { job, activity: 0 }))
                    .collect();
                let mut neighbors: Vec<_> = pending
                    .iter()
                    .filter(|job| !selected.contains(job))
                    .copied()
                    .collect();
                neighbors.sort_by(|&a, &b| {
                    self.protected[b]
                        .cmp(&self.protected[a])
                        .then_with(|| {
                            let proximity = |job| {
                                points
                                    .iter()
                                    .map(|&point| {
                                        self.net.distance(
                                            point,
                                            activity_location(self.p, StopRef { job, activity: 0 }),
                                        )
                                    })
                                    .fold(f64::INFINITY, f64::min)
                            };
                            proximity(a).total_cmp(&proximity(b))
                        })
                        .then(a.cmp(&b))
                });
                let budget = focus.len().saturating_mul(2).clamp(32, 256);
                neighbors.truncate(budget);
                let active: HashSet<_> =
                    neighbors.into_iter().chain(focus.iter().copied()).collect();
                // Required future jobs outside this repair neighborhood stay
                // unassigned, rather than expanding every focused repair.
                // Observed custody remains active and cannot be deferred.
                deferred = defer_outside_focus(&mut pending, &active, &self.frozen);
                if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
                    eprintln!(
                        "{}",
                        serde_json::json!({"event":"focused_repair_work",
                        "active_pending":pending.len(),"deferred":deferred.len()})
                    );
                }
            }
        }
        if randomized {
            self.rng.shuffle(&mut pending);
        }
        let variant = self.order_variant;
        pending.sort_by(|&a, &b| {
            self.protected[b]
                .cmp(&self.protected[a])
                .then(self.p.jobs[b].priority.cmp(&self.p.jobs[a].priority))
                .then_with(|| {
                    if variant != 1 {
                        return Ordering::Equal;
                    }
                    let latest = |job: usize| {
                        self.p.jobs[job]
                            .activities
                            .iter()
                            .map(|activity| {
                                activity
                                    .places
                                    .iter()
                                    .flat_map(|place| &place.windows)
                                    .map(|window| window.end_s)
                                    .fold(f64::NEG_INFINITY, f64::max)
                            })
                            .fold(f64::INFINITY, f64::min)
                    };
                    latest(a).total_cmp(&latest(b))
                })
                .then_with(|| {
                    self.eligible[a]
                        .len()
                        .max(1)
                        .cmp(&self.eligible[b].len().max(1))
                })
                .then_with(|| {
                    let width = |j: usize| {
                        self.p.jobs[j]
                            .activities
                            .iter()
                            .flat_map(|a| &a.places)
                            .flat_map(|p| &p.windows)
                            .map(|w| w.end_s - w.start_s)
                            .fold(f64::INFINITY, f64::min)
                    };
                    width(a)
                        .total_cmp(&width(b))
                        .then_with(|| {
                            if variant == 3 {
                                return Ordering::Equal;
                            }
                            let deadline = |j: usize| {
                                self.p.jobs[j]
                                    .activities
                                    .iter()
                                    .map(|activity| {
                                        activity
                                            .places
                                            .iter()
                                            .flat_map(|place| &place.windows)
                                            .map(|window| window.end_s)
                                            .fold(f64::NEG_INFINITY, f64::max)
                                    })
                                    .fold(f64::INFINITY, f64::min)
                            };
                            deadline(a).total_cmp(&deadline(b))
                        })
                        .then_with(|| {
                            let quantity = |j: usize| {
                                self.p.jobs[j].initial_load.iter().sum::<f64>()
                                    + self.p.jobs[j]
                                        .activities
                                        .iter()
                                        .flat_map(|a| &a.load_change)
                                        .filter(|x| **x > 0.)
                                        .sum::<f64>()
                            };
                            if randomized || variant == 3 {
                                quantity(b).total_cmp(&quantity(a))
                            } else {
                                Ordering::Equal
                            }
                        })
                })
        });
        let mut failed = Vec::new();
        while !pending.is_empty() && !self.expired() {
            let batch_size = if fast_construction {
                1
            } else {
                self.p.config.regret_batch
            };
            let take = batch_size.min(pending.len());
            let batch: Vec<_> = pending.drain(..take).collect();
            let mut active = batch;
            let mut cached = HashMap::<usize, Proposal>::new();
            while !active.is_empty() && !self.expired() {
                for &job in &active {
                    cached
                        .entry(job)
                        .or_insert_with(|| self.proposal(state, job));
                }
                let Some(&chosen_job) = active
                    .iter()
                    .filter(|job| cached[job].best.is_some())
                    .min_by(|a, b| {
                        self.p.jobs[**b]
                            .priority
                            .cmp(&self.p.jobs[**a].priority)
                            .then_with(|| cached[b].regret.total_cmp(&cached[a].regret))
                    })
                else {
                    failed.append(&mut active);
                    break;
                };
                let chosen = cached.remove(&chosen_job).expect("active proposal");
                let candidate = chosen.best.expect("feasible proposal");
                let changed = candidate.vehicle;
                state.routes[candidate.vehicle] = candidate.route;
                active.retain(|&j| j != chosen.job);
                // An unchanged route cannot alter a job's shortlist or regret.
                // Invalidate against its ENTIRE eligible set, including routes
                // outside the previous shortlist and previously failed options.
                cached.retain(|&job, _| self.eligible[job].binary_search(&changed).is_err());
            }
            failed.append(&mut active);
        }
        failed.append(&mut pending);
        failed.append(&mut deferred);
        state.unassigned = failed;
    }
    fn nearby_routes(&self, state: &State, job: usize, limit: usize) -> Vec<usize> {
        let location = activity_location(self.p, StopRef { job, activity: 0 });
        let mut heap = BinaryHeap::<Neighbour>::new();
        for &vehicle in self.eligible[job].iter() {
            let route = &state.routes[vehicle];
            if route.stops.is_empty() {
                continue;
            }
            let rank = route
                .stops
                .iter()
                .map(|&stop| self.net.distance(location, activity_location(self.p, stop)))
                .fold(f64::INFINITY, f64::min);
            let item = Neighbour { vehicle, rank };
            if heap.len() < limit {
                heap.push(item);
            } else if heap.peek().is_some_and(|old| item < *old) {
                heap.pop();
                heap.push(item);
            }
        }
        heap.into_sorted_vec()
            .into_iter()
            .map(|item| item.vehicle)
            .collect()
    }
    fn rollback(state: &mut State, changes: &mut Vec<(usize, Route)>, checkpoint: usize) {
        while changes.len() > checkpoint {
            let (vehicle, previous) = changes.pop().expect("recorded route change");
            state.routes[vehicle] = previous;
        }
    }
    fn replace(state: &mut State, changes: &mut Vec<(usize, Route)>, candidate: Candidate) {
        let previous = std::mem::replace(&mut state.routes[candidate.vehicle], candidate.route);
        changes.push((candidate.vehicle, previous));
    }
    // A transaction changes only the routes it touches. An ejected request is
    // committed only after every displaced whole job has found another route.
    // Intermediate states may omit a job; published and accepted states cannot.
    fn eject_insert(
        &mut self,
        state: &mut State,
        job: usize,
        depth: usize,
        tabu: &mut HashSet<usize>,
        changes: &mut Vec<(usize, Route)>,
    ) -> bool {
        if self.expired() || !tabu.insert(job) {
            return false;
        }
        if let Some(candidate) = self.proposal(state, job).best {
            Self::replace(state, changes, candidate);
            tabu.remove(&job);
            return true;
        }
        if depth == 0 {
            tabu.remove(&job);
            return false;
        }
        let location = activity_location(self.p, StopRef { job, activity: 0 });
        let vehicles = self.nearby_routes(state, job, if depth > 1 { 8 } else { 4 });
        for pair_pass in [false, true] {
            if pair_pass && depth < 2 {
                break;
            }
            for &vehicle in &vehicles {
                let mut blockers: Vec<_> = state.routes[vehicle]
                    .stops
                    .iter()
                    .map(|s| s.job)
                    .filter(|&blocker| !self.frozen[blocker] && !tabu.contains(&blocker))
                    .collect::<HashSet<_>>()
                    .into_iter()
                    .collect();
                blockers.sort_by(|&a, &b| {
                    // Move flexible blockers first, keeping scarce requests in place.
                    self.eligible[b]
                        .len()
                        .cmp(&self.eligible[a].len())
                        .then_with(|| {
                            self.net
                                .distance(
                                    location,
                                    activity_location(
                                        self.p,
                                        StopRef {
                                            job: a,
                                            activity: 0,
                                        },
                                    ),
                                )
                                .total_cmp(&self.net.distance(
                                    location,
                                    activity_location(
                                        self.p,
                                        StopRef {
                                            job: b,
                                            activity: 0,
                                        },
                                    ),
                                ))
                        })
                        .then(a.cmp(&b))
                });
                blockers.truncate(if depth > 1 { 6 } else { 4 });
                if !pair_pass {
                    for &blocker in &blockers {
                        if self.expired() {
                            tabu.remove(&job);
                            return false;
                        }
                        let kept: Vec<_> = state.routes[vehicle]
                            .stops
                            .iter()
                            .filter(|s| s.job != blocker)
                            .copied()
                            .collect();
                        self.evaluations += 1;
                        let Ok(route) =
                            schedule(self.p, &self.net, vehicle, &kept, Some(self.deadline))
                        else {
                            continue;
                        };
                        let checkpoint = changes.len();
                        Self::replace(
                            state,
                            changes,
                            Candidate {
                                vehicle,
                                delta: 0.,
                                route,
                            },
                        );
                        if let Some(candidate) = self.on_route(vehicle, &state.routes[vehicle], job)
                        {
                            Self::replace(state, changes, candidate);
                            if self.eject_insert(state, blocker, depth - 1, tabu, changes) {
                                tabu.remove(&job);
                                return true;
                            }
                            if !self.protected[blocker]
                                && (self.protected[job]
                                    || self.p.jobs[job].priority > self.p.jobs[blocker].priority)
                            {
                                // A newly mandatory or more valuable request may replace
                                // optional work. The outer transaction checks the full
                                // chain's lexicographic coverage before committing it.
                                state.unassigned.push(blocker);
                                tabu.remove(&job);
                                return true;
                            }
                        }
                        Self::rollback(state, changes, checkpoint);
                    }
                }
                if pair_pass {
                    // Some requests need two simultaneous releases before they
                    // fit. Keep this after singles and within the same six-blocker
                    // shortlist: at most fifteen whole-job pairs per vehicle.
                    for left in 0..blockers.len() {
                        for right in left + 1..blockers.len() {
                            if self.expired() {
                                tabu.remove(&job);
                                return false;
                            }
                            let first = blockers[left];
                            let second = blockers[right];
                            let kept: Vec<_> = state.routes[vehicle]
                                .stops
                                .iter()
                                .filter(|stop| stop.job != first && stop.job != second)
                                .copied()
                                .collect();
                            self.evaluations += 1;
                            let Ok(route) =
                                schedule(self.p, &self.net, vehicle, &kept, Some(self.deadline))
                            else {
                                continue;
                            };
                            let checkpoint = changes.len();
                            let unassigned_checkpoint = state.unassigned.len();
                            Self::replace(
                                state,
                                changes,
                                Candidate {
                                    vehicle,
                                    delta: 0.,
                                    route,
                                },
                            );
                            if let Some(candidate) =
                                self.on_route(vehicle, &state.routes[vehicle], job)
                            {
                                Self::replace(state, changes, candidate);
                                if self.eject_insert(state, first, depth - 1, tabu, changes) {
                                    // Restoring the second job cannot evict the
                                    // first one again and hide an incomplete chain.
                                    tabu.insert(first);
                                    let restored =
                                        self.eject_insert(state, second, depth - 1, tabu, changes);
                                    tabu.remove(&first);
                                    if restored {
                                        tabu.remove(&job);
                                        return true;
                                    }
                                }
                            }
                            Self::rollback(state, changes, checkpoint);
                            state.unassigned.truncate(unassigned_checkpoint);
                        }
                    }
                }
            }
        }
        tabu.remove(&job);
        false
    }
    fn ejection_repair(&mut self, state: &mut State) {
        if state.unassigned.is_empty() || self.expired() {
            return;
        }
        let deadline = self.deadline;
        let allocation = (self.p.config.time_limit_ms / 8).clamp(10, 1500);
        self.deadline = deadline.min(Instant::now() + Duration::from_millis(allocation));
        let mut pending = state.unassigned.clone();
        pending.sort_by(|&a, &b| {
            self.protected[b]
                .cmp(&self.protected[a])
                .then(self.p.jobs[b].priority.cmp(&self.p.jobs[a].priority))
                .then(self.eligible[a].len().cmp(&self.eligible[b].len()))
                .then(a.cmp(&b))
        });
        if pending.len() > 64 {
            pending.truncate(64);
        }
        let mut changes = Vec::new();
        for job in pending {
            if self.expired() {
                break;
            }
            let before = state.unassigned.clone();
            let before_key = (
                state.missing_required(self.p),
                state.priority(self.p),
                before.len(),
            );
            if self.eject_insert(state, job, 2, &mut HashSet::new(), &mut changes) {
                state.unassigned.retain(|&other| other != job);
                let after_key = (
                    state.missing_required(self.p),
                    state.priority(self.p),
                    state.unassigned.len(),
                );
                if after_key < before_key {
                    changes.clear();
                } else {
                    Self::rollback(state, &mut changes, 0);
                    state.unassigned = before;
                }
            } else {
                Self::rollback(state, &mut changes, 0);
                state.unassigned = before;
            }
        }
        self.deadline = deadline;
    }
    fn destroy(&mut self, state: &State, operator: usize, stagnation: usize) -> State {
        let mut assigned: Vec<_> = state
            .routes
            .iter()
            .flat_map(|r| r.stops.iter().map(|s| s.job))
            .filter(|&job| !self.frozen[job])
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        assigned.sort_unstable();
        if assigned.is_empty() {
            return state.clone();
        }
        let fraction = self.p.config.destroy_fraction;
        let fraction_size = (assigned.len() as f64 * fraction).ceil() as usize;
        let adaptive_cap = if self.p.jobs.len() > 2000 {
            (16usize << (stagnation / 12).min(3)).min(128)
        } else {
            assigned.len()
        };
        let q = fraction_size.min(adaptive_cap).max(1).min(assigned.len());
        let mut selected = assigned.clone();
        match operator {
            0 => self.rng.shuffle(&mut selected),
            1 => {
                let anchor = selected[self.rng.index(selected.len())];
                let a = activity_location(
                    self.p,
                    StopRef {
                        job: anchor,
                        activity: 0,
                    },
                );
                selected.sort_by(|&i, &j| {
                    self.net
                        .distance(
                            a,
                            activity_location(
                                self.p,
                                StopRef {
                                    job: i,
                                    activity: 0,
                                },
                            ),
                        )
                        .total_cmp(&self.net.distance(
                            a,
                            activity_location(
                                self.p,
                                StopRef {
                                    job: j,
                                    activity: 0,
                                },
                            ),
                        ))
                });
            }
            2 => {
                // High marginal travel jobs first. Distance-only ranking never
                // bypasses subsequent hard scheduling checks.
                let mut savings = vec![0.; self.p.jobs.len()];
                for (v, r) in state.routes.iter().enumerate() {
                    for (i, &s) in r.stops.iter().enumerate() {
                        let a = if i == 0 {
                            self.p.vehicles[v].start
                        } else {
                            activity_location(self.p, r.stops[i - 1])
                        };
                        let b = if i + 1 == r.stops.len() {
                            self.p.vehicles[v].end
                        } else {
                            activity_location(self.p, r.stops[i + 1])
                        };
                        let x = activity_location(self.p, s);
                        savings[s.job] += self.net.distance(a, x) + self.net.distance(x, b)
                            - self.net.distance(a, b);
                    }
                }
                selected.sort_by(|&a, &b| savings[b].total_cmp(&savings[a]));
            }
            3 => {
                let used: Vec<_> = state
                    .routes
                    .iter()
                    .filter(|r| !r.stops.is_empty())
                    .collect();
                let chosen = used[self.rng.index(used.len())];
                let jobs: HashSet<_> = chosen.stops.iter().map(|s| s.job).collect();
                selected.sort_by_key(|j| !jobs.contains(j));
            }
            _ => {
                if !state.unassigned.is_empty() {
                    let root = state.unassigned[self.rng.index(state.unassigned.len())];
                    let nearby: HashSet<_> =
                        self.nearby_routes(state, root, 4).into_iter().collect();
                    let mut rank = vec![false; self.p.jobs.len()];
                    for vehicle in nearby {
                        for stop in &state.routes[vehicle].stops {
                            rank[stop.job] = true;
                        }
                    }
                    let point = activity_location(
                        self.p,
                        StopRef {
                            job: root,
                            activity: 0,
                        },
                    );
                    selected.sort_by(|&a, &b| {
                        rank[b]
                            .cmp(&rank[a])
                            .then_with(|| {
                                self.net
                                    .distance(
                                        point,
                                        activity_location(
                                            self.p,
                                            StopRef {
                                                job: a,
                                                activity: 0,
                                            },
                                        ),
                                    )
                                    .total_cmp(&self.net.distance(
                                        point,
                                        activity_location(
                                            self.p,
                                            StopRef {
                                                job: b,
                                                activity: 0,
                                            },
                                        ),
                                    ))
                            })
                            .then(a.cmp(&b))
                    });
                } else {
                    self.rng.shuffle(&mut selected);
                }
            }
        }
        selected.truncate(q);
        let removed: HashSet<_> = selected.iter().copied().collect();
        let mut next = state.clone();
        next.unassigned.extend(selected);
        for (v, route) in next.routes.iter_mut().enumerate() {
            if route.stops.iter().any(|s| removed.contains(&s.job)) {
                let kept: Vec<_> = route
                    .stops
                    .iter()
                    .filter(|s| !removed.contains(&s.job))
                    .copied()
                    .collect();
                // Removing work can alter timing and idle fuel. Re-evaluate it,
                // rather than assuming that a shortened route is still feasible.
                *route = match schedule(self.p, &self.net, v, &kept, Some(self.deadline)) {
                    Ok(route) => route,
                    Err(_) => {
                        // Removing a job can invalidate a time-dependent route.
                        // Never erase authentic custody or an accepted prefix.
                        // Future mandatory jobs are restored by the repair phase.
                        if route.stops.iter().any(|s| self.frozen[s.job]) {
                            return state.clone();
                        }
                        next.unassigned.extend(kept.iter().map(|s| s.job));
                        empty_route(&self.p.vehicles[v].id)
                    }
                };
            }
        }
        next.unassigned.sort_unstable();
        next.unassigned.dedup();
        next
    }
}

/// Rebuild a hint using stable visit identifiers, never stale timings, costs or
/// indices. A changed bad job does not erase the other valid jobs on its route.
fn seeded_state(p: &Problem, seed: Option<&Solution>) -> Result<State, Vec<String>> {
    let net = Network::new(p);
    let jobs: HashMap<_, _> = p
        .jobs
        .iter()
        .enumerate()
        .map(|(i, job)| (job.id.as_str(), i))
        .collect();
    let vehicles: HashMap<_, _> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(i, vehicle)| (vehicle.id.as_str(), i))
        .collect();
    let mut state = State {
        routes: p
            .vehicles
            .iter()
            .map(|vehicle| empty_route(&vehicle.id))
            .collect(),
        unassigned: Vec::new(),
    };
    let mut owner = vec![None; p.jobs.len()];
    let mut locked_failures = Vec::new();
    for (vehicle_index, vehicle) in p.vehicles.iter().enumerate() {
        if vehicle.locked_prefix.is_empty() {
            continue;
        }
        let mut sequence = Vec::new();
        let mut locked_jobs = Vec::new();
        for locked in &vehicle.locked_prefix {
            let Some(&job) = jobs.get(locked.job_id.as_str()) else {
                return Err(vec![format!("unknown locked job {}", locked.job_id)]);
            };
            let Some(activity) = p.jobs[job]
                .activities
                .iter()
                .position(|activity| activity.id == locked.activity_id)
            else {
                return Err(vec![format!(
                    "unknown locked activity {}",
                    locked.activity_id
                )]);
            };
            sequence.push(StopRef { job, activity });
            if !locked_jobs.contains(&job) {
                locked_jobs.push(job);
            }
        }
        // The scheduler accepts whole jobs. Append their remaining activities
        // in topological order after the fixed prefix before considering extras.
        for &job in &locked_jobs {
            let edges = p.jobs[job].edges();
            while sequence.iter().filter(|stop| stop.job == job).count()
                < p.jobs[job].activities.len()
            {
                let next = (0..p.jobs[job].activities.len()).find(|&activity| {
                    !sequence.contains(&StopRef { job, activity })
                        && edges
                            .iter()
                            .filter(|[_, b]| *b == activity)
                            .all(|[a, _]| sequence.contains(&StopRef { job, activity: *a }))
                });
                let Some(activity) = next else {
                    return Err(vec!["locked activities violate precedence".into()]);
                };
                sequence.push(StopRef { job, activity });
            }
        }
        let route = match schedule(p, &net, vehicle_index, &sequence, None) {
            Ok(route) => route,
            Err(failure) => {
                // A bounded scheduler can fail on a shortened sequence even
                // when the full hint has a feasible temporal arrangement.
                // Give that independently rescheduled full route a chance.
                locked_failures.push(format!(
                    "locked obligations on {} could not be scheduled: {} ({})",
                    vehicle.id, failure.code, failure.detail
                ));
                continue;
            }
        };
        for job in locked_jobs {
            if owner[job].is_some() {
                return Err(vec![format!(
                    "locked job {} has multiple owners",
                    p.jobs[job].id
                )]);
            }
            owner[job] = Some(vehicle_index);
        }
        state.routes[vehicle_index] = route;
    }
    if let Some(seed) = seed {
        for hint in &seed.routes {
            let Some(&vehicle) = vehicles.get(hint.vehicle_id.as_str()) else {
                continue;
            };
            let has_ids = hint
                .visits
                .iter()
                .any(|visit| visit.job_id.is_some() && visit.activity_id.is_some());
            let mapped: Vec<_> = if has_ids {
                hint.visits
                    .iter()
                    .filter_map(|visit| {
                        let job = *jobs.get(visit.job_id.as_deref()?)?;
                        let activity = p.jobs[job].activities.iter().position(|activity| {
                            Some(activity.id.as_str()) == visit.activity_id.as_deref()
                        })?;
                        Some(StopRef { job, activity })
                    })
                    .collect()
            } else {
                // Minimal hints from the dynamic adapter already use current
                // indices and may intentionally omit stale visit metadata.
                hint.stops
                    .iter()
                    .filter(|stop| {
                        stop.job < p.jobs.len() && stop.activity < p.jobs[stop.job].activities.len()
                    })
                    .copied()
                    .collect()
            };
            let mut counts = HashMap::<usize, HashSet<usize>>::new();
            let mut duplicates = HashSet::new();
            for stop in &mapped {
                if !counts.entry(stop.job).or_default().insert(stop.activity) {
                    duplicates.insert(stop.job);
                }
            }
            let mut accepted: HashSet<_> = counts
                .iter()
                .filter(|(job, activities)| {
                    activities.len() == p.jobs[**job].activities.len()
                        && !duplicates.contains(job)
                        && owner[**job].is_none_or(|previous| previous == vehicle)
                })
                .map(|(&job, _)| job)
                .collect();
            accepted.extend(state.routes[vehicle].stops.iter().map(|stop| stop.job));
            let mut sequence: Vec<_> = mapped
                .into_iter()
                .filter(|stop| accepted.contains(&stop.job))
                .collect();
            for &stop in &state.routes[vehicle].stops {
                if !sequence.contains(&stop) {
                    sequence.push(stop);
                }
            }
            if sequence.is_empty() {
                continue;
            }
            if let Ok(route) = schedule(p, &net, vehicle, &sequence, None) {
                for &job in &accepted {
                    owner[job] = Some(vehicle);
                }
                state.routes[vehicle] = route;
                continue;
            }
            let mut order = Vec::new();
            for stop in &sequence {
                if !order.contains(&stop.job) {
                    order.push(stop.job);
                }
            }
            let protected = protected_ids(p);
            order.sort_by_key(|&job| !protected.contains(p.jobs[job].id.as_str()));
            let mut retained: HashSet<_> = state.routes[vehicle]
                .stops
                .iter()
                .map(|stop| stop.job)
                .collect();
            for job in order {
                if retained.contains(&job) {
                    continue;
                }
                let candidate: Vec<_> = sequence
                    .iter()
                    .filter(|stop| stop.job == job || retained.contains(&stop.job))
                    .copied()
                    .collect();
                if let Ok(route) = schedule(p, &net, vehicle, &candidate, None) {
                    state.routes[vehicle] = route;
                    retained.insert(job);
                    owner[job] = Some(vehicle);
                }
            }
        }
    }
    if p.vehicles.iter().enumerate().any(|(vehicle, definition)| {
        !definition.locked_prefix.is_empty() && state.routes[vehicle].stops.is_empty()
    }) {
        return Err(if locked_failures.is_empty() {
            vec!["a locked prefix could not be reconstructed from the current problem".into()]
        } else {
            locked_failures
        });
    }
    state.unassigned = owner
        .iter()
        .enumerate()
        .filter(|(_, owner)| owner.is_none())
        .map(|(job, _)| job)
        .collect();
    Ok(state)
}

// Jobs connect exactly those vehicles on which they can be served. Distinct
// connected components share neither jobs nor route resources in this model;
// the objective and unassigned penalties are additive. Therefore their best
// worker fragments can be combined without sacrificing any component.
fn recombine_components(
    p: &Problem,
    eligible: &[Arc<[usize]>],
    results: &[(State, usize, usize)],
    stay: Option<&fleet_kernel::Stay>,
) -> Option<State> {
    if results.len() < 2 || p.vehicles.len() < 2 {
        return None;
    }
    fn root(parents: &mut [usize], mut vertex: usize) -> usize {
        while parents[vertex] != vertex {
            parents[vertex] = parents[parents[vertex]];
            vertex = parents[vertex];
        }
        vertex
    }
    let mut parents: Vec<_> = (0..p.vehicles.len()).collect();
    let mut seen = HashSet::new();
    for vehicles in eligible {
        let Some(&first) = vehicles.first() else {
            continue;
        };
        if !seen.insert(vehicles.as_ptr() as usize) {
            continue;
        }
        for &vehicle in vehicles.iter().skip(1) {
            let a = root(&mut parents, first);
            let b = root(&mut parents, vehicle);
            parents[b] = a;
        }
    }
    let roots: Vec<_> = (0..parents.len())
        .map(|vehicle| root(&mut parents, vehicle))
        .collect();
    let mut components = HashMap::new();
    let mut vehicle_component = Vec::with_capacity(roots.len());
    for root in roots {
        let next = components.len();
        vehicle_component.push(*components.entry(root).or_insert(next));
    }
    if components.len() == 1 {
        return None;
    }
    let job_component: Vec<_> = eligible
        .iter()
        .map(|vehicles| vehicles.first().map(|&vehicle| vehicle_component[vehicle]))
        .collect();
    let required = protected_ids(p);
    #[derive(Clone, Default)]
    struct Fragment {
        required: usize,
        priority: u64,
        count: usize,
        cost: f64,
    }
    impl Fragment {
        fn cmp(&self, other: &Self) -> Ordering {
            self.required
                .cmp(&other.required)
                .then(self.priority.cmp(&other.priority))
                .then(self.count.cmp(&other.count))
                .then_with(|| self.cost.total_cmp(&other.cost))
        }
    }
    let mut scores = vec![vec![Fragment::default(); components.len()]; results.len()];
    let mut missing = vec![vec![false; p.jobs.len()]; results.len()];
    for (worker, (state, _, _)) in results.iter().enumerate() {
        for (vehicle, route) in state.routes.iter().enumerate() {
            scores[worker][vehicle_component[vehicle]].cost +=
                route.objective_cost + stay.map_or(0., |s| s.route_cost(vehicle, route));
        }
        for &job in &state.unassigned {
            missing[worker][job] = true;
            if let Some(component) = job_component[job] {
                let score = &mut scores[worker][component];
                score.required += usize::from(required.contains(p.jobs[job].id.as_str()));
                score.priority += p.jobs[job].priority;
                score.count += 1;
            }
        }
    }
    let choice: Vec<_> = (0..components.len())
        .map(|component| {
            (0..results.len())
                .min_by(|&a, &b| scores[a][component].cmp(&scores[b][component]))
                .unwrap()
        })
        .collect();
    Some(State {
        routes: vehicle_component
            .iter()
            .enumerate()
            .map(|(vehicle, &component)| results[choice[component]].0.routes[vehicle].clone())
            .collect(),
        unassigned: job_component
            .iter()
            .enumerate()
            .filter_map(|(job, component)| {
                component.map_or(Some(job), |component| {
                    missing[choice[component]][job].then_some(job)
                })
            })
            .collect(),
    })
}

fn worker(
    p: &Problem,
    eligible: &[Arc<[usize]>],
    deadline: Instant,
    seed: u64,
    incumbent: Option<&State>,
) -> (State, usize, usize) {
    let construction_started = Instant::now();
    let final_deadline = deadline;
    let deadline = deadline
        .checked_sub(Duration::from_millis(polish_ms(p)))
        .unwrap_or(deadline);
    let mut search = Search {
        p,
        net: Network::new(p),
        deadline,
        evaluations: 0,
        granular_evaluations: 0,
        rich_scheduled: 0,
        rich_accepted: 0,
        suffix_evaluations: 0,
        suffix_improvements: 0,
        eligible,
        protected: {
            let required = protected_ids(p);
            p.jobs
                .iter()
                .map(|job| required.contains(job.id.as_str()))
                .collect()
        },
        frozen: {
            let committed: HashSet<_> = p
                .vehicles
                .iter()
                .flat_map(|vehicle| vehicle.locked_prefix.iter().map(|a| a.job_id.as_str()))
                .collect();
            p.jobs
                .iter()
                .map(|job| job.already_onboard || committed.contains(job.id.as_str()))
                .collect()
        },
        order_variant: seed.wrapping_sub(p.config.seed) as usize % 4,
        fast_mode: false,
        rng: Rng(seed),
    };
    let mut current = incumbent
        .cloned()
        .or_else(|| search.cvrp_construction())
        .unwrap_or_else(|| State {
            routes: p.vehicles.iter().map(|v| empty_route(&v.id)).collect(),
            unassigned: (0..p.jobs.len()).collect(),
        });
    let hybrid =
        fleet_kernel::mode(p) == Some(fleet_kernel::Mode::Hybrid) && fleet_kernel::supported(p);
    if !current.unassigned.is_empty() {
        let rich_construction = p.has_advanced_constraints();
        let repair_deadline = search.deadline;
        let construction_deadline = if rich_construction {
            let now = Instant::now();
            let remaining = repair_deadline.saturating_duration_since(now);
            let append_deadline = now + remaining / 2;
            let temporal_portfolio = temporal_portfolio_needed(p, eligible);
            let marginal_deadline = if temporal_portfolio {
                now + remaining / 4
            } else {
                append_deadline
            };
            let operational_initial = current.clone();
            if !detailed_pair_search(&p.config, 0, current.unassigned.len()) && temporal_portfolio {
                search.deadline = append_deadline;
                if let Some(backbone) = coverage_backbone::construct(&mut search, &current) {
                    if backbone.compare(&current, p) == Ordering::Less {
                        current = backbone;
                    }
                }
            }
            search.deadline = marginal_deadline;
            let marginal_outcome = if current.unassigned.is_empty() {
                CoverageOutcome::Finished
            } else {
                search.append_construct(&mut current, CoverageOrder::MarginalCost)
            };
            // A cheap assignment can consume the only useful temporal owner
            // of later work. Retry a distinct ordering from the same observed
            // state after a clean partial pass. A timed-out pass instead keeps
            // its assigned work and completes the remaining jobs. Tight fleets
            // reserve half of the same append allocation for this alternate;
            // broad windows retain the original marginal construction budget.
            if !current.unassigned.is_empty() && Instant::now() < append_deadline {
                let marginal_missing = current.unassigned.len();
                let continued_marginal = marginal_outcome == CoverageOutcome::BudgetExhausted;
                let mut alternate = if continued_marginal {
                    current.clone()
                } else {
                    operational_initial
                };
                search.deadline = append_deadline;
                search.append_construct(&mut alternate, CoverageOrder::EarliestFinish);
                let selected_alternate = alternate.compare(&current, p) == Ordering::Less;
                if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
                    eprintln!(
                        "{}",
                        serde_json::json!({"event":"coverage_construction_portfolio",
                        "marginal_unassigned":marginal_missing,
                        "earliest_finish_unassigned":alternate.unassigned.len(),
                        "continued_marginal":continued_marginal,
                        "selected_earliest_finish":selected_alternate,
                        "shared_append_elapsed_ms":now.elapsed().as_millis()})
                    );
                }
                if selected_alternate {
                    current = alternate;
                }
            }
            now + remaining * 3 / 4
        } else {
            repair_deadline
        };
        // Hybrid: keep the path-cover construction, hand residual coverage and
        // ejection search to the fast kernel for the rest of the allocation.
        if hybrid {
            let result = hybrid_search(p, eligible, &current, final_deadline, seed);
            return (
                result.state,
                result.iterations,
                search.evaluations + result.evaluations,
            );
        }
        // An incomplete rich repair cannot consume the later ejection slice.
        search.deadline = coverage_repair_deadline(
            Instant::now(),
            construction_deadline,
            rich_construction && !current.unassigned.is_empty(),
        );
        search.fast_mode = p.jobs.len() > 2000 && matches!(search.order_variant, 1 | 2);
        if p.jobs.len() > 2000 && !rich_construction {
            // Construction is not allowed to spend the entire large-instance
            // budget before any reassignment or coverage repair is attempted.
            let reserve = Duration::from_millis((p.config.time_limit_ms / 5).min(2000));
            search.deadline = search
                .deadline
                .checked_sub(reserve)
                .unwrap_or(search.deadline);
        }
        search.repair(
            &mut current,
            seed != p.config.seed,
            p.jobs.len() > 2000 && p.config.regret_batch > 4,
            None,
        );
        search.deadline = construction_deadline;
        search.fast_mode = false;
        search.ejection_repair(&mut current);
        search.deadline = repair_deadline;
    }
    // Only the kernel prices reassignments: with a stability preference it
    // also continues from a plan that is already complete.
    if hybrid && p.config.max_iterations > 0 && fleet_kernel::Stay::current().is_some() {
        let result = hybrid_search(p, eligible, &current, final_deadline, seed);
        return (
            result.state,
            result.iterations,
            search.evaluations + result.evaluations,
        );
    }
    let no_ruin_neighbors =
        current.unassigned.is_empty() && search.frozen.iter().all(|&fixed| fixed);
    if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
        eprintln!(
            "{}",
            serde_json::json!({"event":"construction_completed","seed":seed,
            "elapsed_ms":construction_started.elapsed().as_millis(),"unassigned":current.unassigned.len(),
            "cost":current.cost()})
        );
    }
    // For the supported static profile, incremental route labels make millions
    // of complete-job moves affordable. Spend the remaining shared budget on
    // that backend instead of repeatedly rebuilding rich insertion beams.
    if current.unassigned.is_empty()
        && !no_ruin_neighbors
        && (500..=1500).contains(&p.config.time_limit_ms)
        && p.config.max_iterations > 0
        && crate::dynamic_memetic::supports(p)
        && !search.expired()
    {
        let stats = crate::dynamic_memetic::improve_seeded(
            p,
            &mut current.routes,
            final_deadline,
            crate::dynamic_memetic::Config::default(),
            seed,
        );
        if stats.supported {
            if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
                eprintln!(
                    "{}",
                    serde_json::json!({"event":"dynamic_memetic_completed", "seed":seed,
                    "statistics":stats})
                );
            }
            return (
                current,
                stats.offspring,
                search.evaluations + stats.evaluations,
            );
        }
    }
    if current.unassigned.is_empty()
        && !no_ruin_neighbors
        && (500..=1500).contains(&p.config.time_limit_ms)
        && p.config.max_iterations > 0
        && crate::penalized_population::supports(p)
        && !search.expired()
    {
        let stats = crate::penalized_population::improve_seeded(
            p,
            &mut current.routes,
            final_deadline,
            seed,
        );
        if stats.supported {
            if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
                eprintln!(
                    "{}",
                    serde_json::json!({"event":"penalized_population_completed", "seed":seed,
                    "statistics":stats})
                );
            }
            return (
                current,
                stats.offspring,
                search.evaluations + stats.education_evaluations,
            );
        }
    }
    if current.unassigned.is_empty()
        && p.jobs.len() > 16
        && p.config.max_iterations > 0
        && p.config.time_limit_ms >= 1500
        && p.jobs.iter().any(|j| {
            j.activities
                .iter()
                .any(|a| a.places.iter().any(|place| place.windows.len() > 1))
        })
        && crate::route_pool::supports(p)
        && !search.expired()
    {
        let stats = crate::route_pool::improve(p, &mut current.routes, final_deadline);
        if stats.supported {
            if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
                eprintln!(
                    "{}",
                    serde_json::json!({"event":"route_pool_completed", "seed":seed,
                    "dp_calls":stats.dp_calls,"dp_labels":stats.dp_labels,"accepted_moves":stats.accepted_moves,
                    "pool_improvements":stats.pool_improvements,"cyclic_improvements":stats.cyclic_improvements,
                    "assignment_improvements":stats.assignment_improvements,"aborted_routes":stats.aborted_routes})
                );
            }
            return (
                current,
                stats.perturbations,
                search.evaluations + stats.dp_labels,
            );
        }
    }
    // Localized mutations keep large, unconstrained geometric CVRP search
    // proportional to the affected routes rather than repeatedly scanning
    // every customer. The kernel certifies its restricted model and preserves
    // the complete canonical incumbent on any refusal or failed repair.
    if current.unassigned.is_empty()
        && p.jobs.len() > 2500
        && p.config.max_iterations > 0
        && p.config.time_limit_ms >= 5000
        && crate::localized_cvrp::supports(p)
        && !search.expired()
    {
        let stats = crate::localized_cvrp::improve_with_settings(
            p,
            &mut current.routes,
            final_deadline,
            seed,
            crate::localized_cvrp::Settings {
                neighbors: 12,
                temperature_factor: 3.0,
                strings: true,
                repartition: true,
                stronger_strings: false,
                cycles: true,
            },
        );
        if stats.supported {
            if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
                eprintln!(
                    "{}",
                    serde_json::json!({"event":"localized_cvrp_completed", "seed":seed,
                    "iterations":stats.iterations,"accepted":stats.accepted,
                    "improvements":stats.improvements,"moves":stats.moves,
                    "candidates":stats.candidates,"repair_failures":stats.repair_failures,
                    "repartitions":stats.repartitions,"cycles":stats.cycles})
                );
            }
            return (
                current,
                stats.iterations,
                search.evaluations + stats.candidates,
            );
        }
    }
    // The road kernel proves every ordering's clock bounds before using
    // constant-time capacity/distance deltas. Rich and binding-window models
    // keep their existing paths; a refused proof falls through unchanged.
    if current.unassigned.is_empty()
        && p.config.max_iterations > 0
        && p.config.time_limit_ms >= 5000
        && (300..=2500).contains(&p.jobs.len())
        && crate::road_memetic::supports(p)
        && !search.expired()
    {
        let stats = crate::road_memetic::improve(
            p,
            &mut current.routes,
            final_deadline,
            seed,
            crate::road_memetic::Config::default(),
        );
        if stats.supported {
            if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
                eprintln!(
                    "{}",
                    serde_json::json!({"event":"road_memetic_completed", "seed":seed,
                    "statistics":stats})
                );
            }
            return (
                current,
                stats.offspring,
                search.evaluations + stats.evaluations,
            );
        }
    }
    if current.unassigned.is_empty()
        && p.jobs.len() > 16
        && p.config.max_iterations > 0
        && crate::static_search::supports(p)
        && !search.expired()
    {
        let stats =
            crate::static_search::improve_seeded(p, &mut current.routes, final_deadline, seed);
        if stats.supported {
            if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
                eprintln!(
                    "{}",
                    serde_json::json!({"event":"static_worker_completed","seed":seed,
                    "candidate_evaluations":stats.candidate_evaluations,"accepted_moves":stats.accepted_moves,
                    "perturbations":stats.perturbations,"ruin_attempts":stats.ruin_attempts,
                    "ruin_successes":stats.ruin_successes,"replay_rejections":stats.replay_rejections})
                );
            }
            return (
                current,
                stats.perturbations + stats.ruin_attempts,
                search.evaluations + stats.candidate_evaluations,
            );
        }
    }
    if p.jobs.len() > 16 && p.config.max_iterations > 0 && !search.expired() {
        let until = search
            .deadline
            .min(Instant::now() + Duration::from_millis((p.config.time_limit_ms / 4).min(3000)));
        let rich_until = if p.jobs.len() > 2000 {
            search
                .deadline
                .min(Instant::now() + Duration::from_millis((p.config.time_limit_ms / 3).min(8000)))
        } else {
            until
        };
        if !current.unassigned.is_empty() && !search.expired() {
            current = coverage_backbone::repair_component_until(&mut search, &current, rich_until);
        }
        search.rich_improve(&mut current, rich_until);
        let evaluated = crate::granular::improve(p, &mut current.routes, until);
        search.evaluations += evaluated;
        search.granular_evaluations += evaluated;
    }
    // For medium instances the pair-exchange neighborhood is affordable;
    // clean construction and periodically intensify the incumbent. Tiny
    // instances retain the deeper three-route cleanup for the final phase.
    let intensify = p.jobs.len() > 50
        && p.jobs.len() <= 200
        && p.conditions.is_empty()
        && p.jobs.iter().all(|job| job.activities.len() == 1);
    if intensify && !no_ruin_neighbors && p.config.max_iterations > 0 {
        search.local_improve(&mut current);
    }
    let mut best = current.clone();
    let mut weights = [1.; 5];
    let mut iterations = 0;
    let mut stagnation = 0;
    let mut temperature = (best.cost() * 0.05).max(1.);
    while !no_ruin_neighbors && iterations < p.config.max_iterations && !search.expired() {
        let draw = search.rng.unit() * weights.iter().sum::<f64>();
        let mut acc = 0.;
        let mut op = 4;
        for (i, w) in weights.iter().enumerate() {
            acc += w;
            if draw <= acc {
                op = i;
                break;
            }
        }
        let mut candidate = search.destroy(&current, op, stagnation);
        let missing: HashSet<_> = current.unassigned.iter().copied().collect();
        let focused: Vec<_> = candidate
            .unassigned
            .iter()
            .filter(|job| !missing.contains(job))
            .copied()
            .collect();
        search.repair(&mut candidate, true, false, Some(&focused));
        if iterations % 4 == 0 {
            search.ejection_repair(&mut candidate);
        }
        iterations += 1;
        stagnation += 1;
        let comparison = candidate.compare(&best, p);
        let mut reward = 0.1;
        if comparison == Ordering::Less {
            best = candidate.clone();
            stagnation = 0;
            reward = 8.;
        }
        let same_coverage = candidate.priority(p) == current.priority(p)
            && candidate.unassigned.len() == current.unassigned.len()
            && candidate.missing_required(p) == current.missing_required(p);
        let accepted = candidate.compare(&current, p) != Ordering::Greater
            || (same_coverage
                && search.rng.unit() < ((current.cost() - candidate.cost()) / temperature).exp());
        if accepted {
            current = candidate;
            reward = f64::max(reward, 2.);
        }
        weights[op] = 0.8 * weights[op] + 0.2 * reward;
        temperature = (temperature * 0.995).max(0.01);
        if iterations % 50 == 0 {
            if intensify {
                search.local_improve(&mut best);
            }
            current = best.clone();
        }
    }
    search.deadline = if no_ruin_neighbors {
        final_deadline.min(Instant::now() + Duration::from_millis(polish_ms(p)))
    } else {
        final_deadline
    };
    if p.config.max_iterations > 0 && !p.jobs.is_empty() {
        search.local_improve(&mut best);
    }
    if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
        eprintln!(
            "{}",
            serde_json::json!({"event":"worker_completed","seed":seed,
            "iterations":iterations,"candidate_evaluations":search.evaluations,
            "rich_scheduled":search.rich_scheduled,"rich_accepted":search.rich_accepted,
            "suffix_evaluations":search.suffix_evaluations,"suffix_improvements":search.suffix_improvements,
            "granular_evaluations":search.granular_evaluations,"served_jobs":p.jobs.len()-best.unassigned.len()})
        );
    }
    (best, iterations, search.evaluations)
}

/// The kernel's search from a hybrid worker's plan, with time kept back for
/// its publication.
fn hybrid_search(
    p: &Problem,
    eligible: &[Arc<[usize]>],
    current: &State,
    deadline: Instant,
    seed: u64,
) -> fleet_kernel::KernelResult {
    let margin = Duration::from_millis(
        (p.config.time_limit_ms / 50).clamp(50, 500) + p.jobs.len() as u64 / 200,
    );
    let end = deadline.checked_sub(margin).unwrap_or(deadline);
    fleet_kernel::solve(p, eligible, Some(current), end, deadline, seed)
}

fn polish_ms(p: &Problem) -> u64 {
    (if p.jobs.len() <= 200 { 1500 } else { 300 }).min(p.config.time_limit_ms / 10)
}

/// The replan preference of the solve on this thread, priced on the routes
/// of a published plan; zero without one.
pub(crate) fn reassignment_price(p: &Problem, routes: &[Route]) -> f64 {
    let Some(stay) = fleet_kernel::Stay::current() else {
        return 0.;
    };
    let vehicles: HashMap<&str, usize> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(v, vehicle)| (vehicle.id.as_str(), v))
        .collect();
    routes
        .iter()
        .filter_map(|route| {
            let v = *vehicles.get(route.vehicle_id.as_str())?;
            Some(stay.route_cost(v, route))
        })
        .sum()
}

/// Kernel re-timing of a fixed sequence and its chosen places for
/// coordinators (see `transfers`).
pub(crate) fn kernel_retime(
    p: &Problem,
    vehicle: usize,
    stops: &[StopRef],
    places: &[usize],
) -> Option<Route> {
    fleet_kernel::retime(p, vehicle, stops, places)
}

pub fn solve(p: &Problem) -> Result<Solution, Vec<String>> {
    solve_seeded(p, None)
}

pub fn solve_seeded(p: &Problem, seed: Option<&Solution>) -> Result<Solution, Vec<String>> {
    solve_preferring(p, seed, None)
}

/// `solve_seeded` for a replan: `seed` is the plan in operation, and jobs
/// prefer their vehicles in it even when the request names no price.
pub fn solve_from_previous(p: &Problem, seed: Option<&Solution>) -> Result<Solution, Vec<String>> {
    solve_preferring(p, seed, Some(REASSIGNMENT_SHARE))
}

fn solve_preferring(
    p: &Problem,
    seed: Option<&Solution>,
    default_share: Option<f64>,
) -> Result<Solution, Vec<String>> {
    let solve = || {
        if !p.transfers.is_empty() {
            return crate::transfers::solve(p, seed);
        }
        solve_uncoupled(p, seed)
    };
    // The outermost call fixes the stability preference from the caller's
    // plan; inner solves (parts, transfer rounds) continue from their own
    // intermediate plans and must not mistake those for it.
    if fleet_kernel::Stay::decided() {
        solve()
    } else {
        fleet_kernel::Stay::scoped(stay_preference(p, seed, default_share), solve)
    }
}

/// Share of the previous plan's mean cost per job that a reassignment costs
/// when a replan names no price (`Config::reassignment_cost`). On the 10,000-
/// stop event revisions of 15 Nov, shares of 0, 0.05, 0.1, 0.25, 0.5 and 1
/// moved 1,589 to 2,409, 56 to 1,278, 11 to 872, 2 to 669, 1 to 595 and 0 to
/// 560 of 5,000 jobs per revision; from 0.25 up the plans cost about 1% more
/// than without a price, at 0.1 at most 0.4% more.
const REASSIGNMENT_SHARE: f64 = 0.1;

/// Price of a changed successor relative to that of a reassigned job (trial
/// `order`). Not measured yet.
const ORDER_SHARE: f64 = 0.25;

/// One in this many parts of the budget is kept back from the workers to
/// combine their routes (trial `pool`).
const RECOMBINATION_PART: u32 = 20;

/// Every activity of `plan` with the one its vehicle serves next.
fn successors(plan: &Solution) -> HashMap<fleet_kernel::ActivityRef, fleet_kernel::ActivityRef> {
    let activity = |s: &StopRef| (s.job as u32, s.activity as u16);
    plan.routes
        .iter()
        .flat_map(|route| {
            let next = route
                .stops
                .iter()
                .skip(1)
                .map(activity)
                .chain([fleet_kernel::ROUTE_END]);
            route.stops.iter().map(activity).zip(next)
        })
        .collect()
}

/// The caller's previous plan as a preference: every job's vehicle there and
/// the price of serving it elsewhere. Without a price in the request, the
/// price is `default_share` of the plan's mean remaining cost per job, or
/// none.
fn stay_preference(
    p: &Problem,
    seed: Option<&Solution>,
    default_share: Option<f64>,
) -> Option<fleet_kernel::Stay> {
    let seed = seed?;
    if p.config.reassignment_cost.is_none() && default_share.is_none() {
        return None;
    }
    let vehicles: HashMap<&str, u32> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(i, vehicle)| (vehicle.id.as_str(), i as u32))
        .collect();
    let mut home = vec![u32::MAX; p.jobs.len()];
    let (mut jobs, mut remaining_cost) = (0usize, 0f64);
    for route in &seed.routes {
        let Some(&v) = vehicles.get(route.vehicle_id.as_str()) else {
            continue;
        };
        for stop in &route.stops {
            if let Some(slot) = home.get_mut(stop.job) {
                jobs += usize::from(*slot == u32::MAX);
                *slot = v;
            }
        }
        // A live plan's routes still list completed visits; their share of
        // the old route cost is sunk.
        let planned = route.visits.iter().filter(|x| x.kind == "activity").count();
        if planned > 0 && route.objective_cost.is_finite() {
            remaining_cost +=
                route.objective_cost * (route.stops.len().min(planned) as f64 / planned as f64);
        }
    }
    let price = p
        .config
        .reassignment_cost
        .unwrap_or(default_share.unwrap_or(0.) * remaining_cost / jobs.max(1) as f64);
    (jobs > 0 && price.is_finite() && price > 0.).then(|| fleet_kernel::Stay {
        order: fleet_kernel::Trials::current()
            .order
            .then(|| fleet_kernel::Order {
                price: ORDER_SHARE * price,
                next: std::sync::Arc::new(successors(seed)),
            }),
        price,
        home: home.into(),
    })
}

/// Internal entry after the transfer coordinator has fixed rendezvous constraints.
pub(crate) fn solve_uncoupled(
    p: &Problem,
    seed: Option<&Solution>,
) -> Result<Solution, Vec<String>> {
    p.validate()?;
    if seed.is_none() {
        if let Some(result) = crate::exact::solve_if_supported(p) {
            return result;
        }
    }
    let start = Instant::now();
    let deadline = start
        .checked_add(Duration::from_millis(p.config.time_limit_ms))
        .ok_or_else(|| vec!["time_limit_ms overflows the monotonic clock".into()])?;
    let mut workers = p.config.parallelism;
    let eligible = eligibility(p);
    let incumbent = if seed.is_some()
        || p.vehicles
            .iter()
            .any(|vehicle| !vehicle.locked_prefix.is_empty())
    {
        Some(seeded_state(p, seed)?)
    } else {
        None
    };
    let kernel =
        fleet_kernel::mode(p) == Some(fleet_kernel::Mode::Pure) && fleet_kernel::supported(p);
    // A caller's previous plan is an annealed plan too: restarting cooler
    // moved 40 to 60% fewer jobs to another vehicle per event on the 10k-stop
    // revisions of 13 Nov, at slightly lower distance and equal coverage.
    let warm_seed = seed.is_some();
    let stay = fleet_kernel::Stay::current();
    // Independent compatibility components are solved in parallel; with the
    // kernel enabled each derived component runs the kernel itself.
    let decomposed = decomposition::solve(p, &eligible, incumbent.as_ref(), deadline);
    let component_search = decomposed.is_some();
    // A mid-size matrix request on several workers: when parallel parts
    // construct a plan for every job within a tenth of the budget, the fleet
    // has slack and the request continues pure, in parts, from that plan.
    // Otherwise it runs as chosen above, without parts.
    let probe = if decomposed.is_none() && fleet_kernel::probes(p) && fleet_kernel::supported(p) {
        decomposition::partition(
            p,
            &eligible,
            incumbent.as_ref(),
            start + Duration::from_millis(p.config.time_limit_ms / 10),
            0,
            false,
            2_000,
            true,
        )
        .filter(|o| o.state.unassigned.is_empty())
    } else {
        None
    };
    let slack = probe.is_some();
    let kernel = kernel || slack;
    let start_plan = probe.as_ref().map(|o| &o.state).or(incumbent.as_ref());
    let matrix = matches!(p.travel, TravelData::Matrix { .. });
    // Requests that search (13 Nov, planar mixed fleets of 1,000 to 25,000
    // jobs, 16 workers): parts of about 500 jobs led one kernel from 2,000
    // jobs up by 1 to 4% in equal time, and did not at 1,000 jobs. A matrix
    // request forms them from that size only with slack. Construction-only
    // requests keep the threshold of the 24 Oct ladder.
    let part_jobs = if p.config.max_iterations > 0 && (!matrix || slack) {
        2_000
    } else {
        fleet_kernel::MATRIX_PARTS_JOBS
    };
    // Large fleets with several workers: two rounds of parallel spatial parts
    // with moved borders, then the kernel repairs and improves the merged plan
    // across parts.
    let partitioned = if kernel && decomposed.is_none() {
        let base = Instant::now();
        let total = deadline.saturating_duration_since(base);
        let first = decomposition::partition(
            p,
            &eligible,
            start_plan,
            base + total.mul_f64(0.45),
            0,
            warm_seed,
            part_jobs,
            false,
        );
        match first {
            Some(o) if p.config.max_iterations == 0 && o.state.unassigned.is_empty() => Some(o),
            // Work left unserved after a round on a travel matrix: the
            // parts' fleets are tight, and one kernel over the whole fleet
            // takes the remaining time instead of a second round (on the
            // 4,853-job road request of 15 Nov, forced into parts: 188 jobs
            // unserved instead of 225).
            Some(o) if matrix && !o.state.unassigned.is_empty() => Some(o),
            Some(o) => {
                let second = decomposition::partition(
                    p,
                    &eligible,
                    Some(&o.state),
                    base + total.mul_f64(0.75),
                    1,
                    true,
                    part_jobs,
                    false,
                );
                Some(match second {
                    Some(mut s)
                        if s.state.compare_staying(&o.state, p, stay.as_ref())
                            != Ordering::Greater =>
                    {
                        s.iterations += o.iterations;
                        s.evaluations += o.evaluations;
                        s
                    }
                    _ => o,
                })
            }
            None => None,
        }
    } else {
        None
    };
    // Time the kernel keeps back from its search for publication.
    let mut reserved_ms = 0u128;
    let results = if let Some(result) = decomposed {
        workers = result.workers;
        vec![(result.state, result.iterations, result.evaluations)]
    } else if kernel {
        // Leave room for publication and independent verification, which grow
        // with the plan size: the kernel times and replays every route, then
        // the verifier replays the plan again. Together they took 24 to 37 us
        // per paired job on the mixed fleets of 13 Nov (50k to 500k jobs); the
        // kernel keeps back more when the host proves slower (`solve`).
        let margin = Duration::from_millis((p.config.time_limit_ms / 50).clamp(50, 500))
            + Duration::from_micros(40 * p.jobs.len() as u64);
        reserved_ms = margin.as_millis();
        let search_deadline = deadline.checked_sub(margin).unwrap_or(deadline);
        // Re-timing every merged route costs about 15 us per job; without time
        // for that the verified parts are published as merged.
        let setup = Duration::from_micros(15 * p.jobs.len() as u64 + 1_000_000);
        match partitioned {
            Some(o)
                if (p.config.max_iterations == 0 && o.state.unassigned.is_empty())
                    || search_deadline.saturating_duration_since(Instant::now()) < setup =>
            {
                workers = o.workers;
                vec![(o.state, o.iterations, o.evaluations)]
            }
            Some(o) => {
                workers = o.workers;
                fleet_kernel::WARM_START.with(|w| w.set(true));
                let result = fleet_kernel::solve(
                    p,
                    &eligible,
                    Some(&o.state),
                    search_deadline,
                    deadline,
                    p.config.seed,
                );
                fleet_kernel::WARM_START.with(|w| w.set(false));
                vec![(
                    result.state,
                    result.iterations + o.iterations,
                    result.evaluations + o.evaluations,
                )]
            }
            None => {
                fleet_kernel::WARM_START.with(|w| w.set(warm_seed));
                let result = fleet_kernel::solve(
                    p,
                    &eligible,
                    start_plan,
                    search_deadline,
                    deadline,
                    p.config.seed,
                );
                fleet_kernel::WARM_START.with(|w| w.set(false));
                vec![(result.state, result.iterations, result.evaluations)]
            }
        }
    } else if workers == 1 {
        vec![worker(
            p,
            &eligible,
            deadline,
            p.config.seed,
            incumbent.as_ref(),
        )]
    } else {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(workers)
            .build()
            .map_err(|e| vec![e.to_string()])?;
        let context = CallerContext::capture();
        // Every worker's kernel reads one copy of the travel matrix.
        let matrix = fleet_kernel::mode(p)
            .filter(|_| fleet_kernel::supported(p))
            .and_then(|_| SharedMatrix::of(p));
        let recombine = fleet_kernel::Trials::current().pool;
        let search_deadline = if recombine {
            deadline
                .checked_sub(Duration::from_millis(p.config.time_limit_ms) / RECOMBINATION_PART)
                .unwrap_or(deadline)
        } else {
            deadline
        };
        let mut results = pool.install(|| {
            (0..workers)
                .into_par_iter()
                .map(|i| {
                    let search = || {
                        worker(
                            p,
                            &eligible,
                            search_deadline,
                            p.config
                                .seed
                                .wrapping_add((i as u64).wrapping_mul(0x9e3779b97f4a7c15)),
                            incumbent.as_ref(),
                        )
                    };
                    context.run(|| SharedMatrix::scoped(matrix.clone(), search))
                })
                .collect::<Vec<_>>()
        });
        if recombine {
            let states: Vec<&State> = results.iter().map(|r| &r.0).collect();
            let combined = SharedMatrix::scoped(matrix, || {
                worker_recombination::recombine(p, &eligible, &states, stay.as_ref(), deadline)
            });
            results.extend(combined);
        }
        results
    };
    let search_elapsed = start.elapsed().as_millis();
    let iterations = results.iter().map(|r| r.1).sum();
    let evaluations = results.iter().map(|r| r.2).sum();
    // Workers and recombined components compete in the order their searches
    // used: coverage, then cost with the price of reassigned jobs.
    let combined = recombine_components(p, &eligible, &results, stay.as_ref());
    let (mut best, _, _) = results
        .into_iter()
        .min_by(|a, b| a.0.compare_staying(&b.0, p, stay.as_ref()))
        .expect("at least one worker");
    if let Some(combined) = combined {
        if combined.compare_staying(&best, p, stay.as_ref()) == Ordering::Less {
            best = combined;
        }
    }
    let unassigned_priority = best.priority(p);
    let missing_required = best.missing_required(p);
    let full = best.unassigned.is_empty();
    let unassigned=best.unassigned.iter().map(|&j|{
        let eligible=!eligible[j].is_empty();
        Unassigned{job_id:p.jobs[j].id.clone(),code:if eligible{"no_feasible_insertion_found"}else{"no_eligible_vehicle"}.into(),detail:if eligible{"The bounded search did not find a feasible insertion; this is not a proof of mathematical infeasibility."}else{"Vehicle eligibility, per-activity capacity, skills or passenger restrictions exclude every vehicle."}.into()}
    }).collect();
    let mut warnings = Vec::new();
    if matches!(p.travel, TravelData::SyntheticEuclidean { .. }) {
        warnings.push(
            "Synthetic planar travel model: these distances are not road-network routing.".into(),
        );
    }
    if !p
        .conditions
        .iter()
        .any(|c| c.kind == ConditionKind::Traffic)
    {
        warnings.push("No traffic profile supplied; baseline durations were used.".into());
    }
    if !p
        .conditions
        .iter()
        .any(|c| c.kind == ConditionKind::Weather)
    {
        warnings.push("No weather profile supplied; weather was not inferred.".into());
    }
    if p.provenance
        .valid_until_s
        .is_some_and(|until| p.vehicles.iter().any(|v| v.shift.end_s > until + EPS))
    {
        warnings.push("Some shifts exceed the supplied data validity horizon.".into());
    }
    let routes: Vec<_> = best
        .routes
        .into_iter()
        .filter(|r| !r.stops.is_empty())
        .collect();
    let mut solution = Solution {
        schema_version: 1,
        status: if full {
            "complete_feasible"
        } else {
            "partial_feasible"
        }
        .into(),
        dispatchable: missing_required == 0 && (full || p.config.allow_partial),
        termination: if component_search {
            "independent_components"
        } else if search_elapsed + reserved_ms
            >= p.config.time_limit_ms.saturating_sub(polish_ms(p)) as u128
        {
            "search_time_limit"
        } else {
            "iteration_limit"
        }
        .into(),
        total_distance_m: routes.iter().map(|r| r.distance_m).sum(),
        total_duration_s: routes.iter().map(|r| r.duration_s).sum(),
        total_fuel_used_l: routes.iter().map(|r| r.fuel_used_l).sum(),
        objective_cost: routes.iter().map(|r| r.objective_cost).sum(),
        routes,
        unassigned,
        unassigned_priority,
        statistics: Statistics {
            elapsed_ms: 0,
            search_elapsed_ms: search_elapsed,
            iterations,
            candidate_evaluations: evaluations,
            workers,
            seed: p.config.seed,
        },
        data: p.provenance.clone(),
        warnings,
    };
    crate::verify::verify(p, &solution)?;
    solution.statistics.elapsed_ms = start.elapsed().as_millis();
    Ok(solution)
}

#[cfg(test)]
mod component_tests {
    use super::*;
    use serde_json::json;

    fn allocation_problem(jobs: usize) -> Problem {
        serde_json::from_value(json!({
            "locations":["depot","drop"],"resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.]],"speed_mps":1.},
            "vehicles":[
                {"id":"short","start":0,"end":0,"capacity":[3.],"shift":{"start_s":0.,"end_s":100.}},
                {"id":"long","start":0,"end":0,"capacity":[3.],"shift":{"start_s":0.,"end_s":200.}}
            ],
            "jobs":(0..jobs).map(|i|json!({"id":format!("j{i}"),"initial_load":[1.],"activities":[
                {"id":"drop","kind":"delivery","load_change":[-1.],"places":[
                    {"location":1,"windows":[{"start_s":0.,"end_s":100.}]}
                ]}
            ]})).collect::<Vec<_>>()
        })).unwrap()
    }

    fn construction_search<'a>(
        p: &'a Problem,
        eligible: &'a [Arc<[usize]>],
        deadline: Instant,
    ) -> Search<'a> {
        Search {
            p,
            net: Network::new(p),
            deadline,
            evaluations: 0,
            granular_evaluations: 0,
            rich_scheduled: 0,
            rich_accepted: 0,
            suffix_evaluations: 0,
            suffix_improvements: 0,
            eligible,
            protected: vec![false; p.jobs.len()],
            frozen: vec![false; p.jobs.len()],
            order_variant: 0,
            fast_mode: false,
            rng: Rng(p.config.seed),
        }
    }

    #[test]
    fn detailed_pair_budget_counts_earlier_misses_as_unresolved_work() {
        let mut config = Config {
            candidate_vehicles: 4,
            regret_batch: 2,
            ..Config::default()
        };
        assert!(detailed_pair_search(&config, 0, 8));
        assert!(!detailed_pair_search(&config, 1, 8));
        assert!(!detailed_pair_search(&config, 8, 1));
        assert!(detailed_pair_search(&config, 7, 1));
        // Default allocation keeps a 94-job pending batch in detailed mode.
        assert!(detailed_pair_search(&Config::default(), 0, 94));
        config.candidate_vehicles = 0;
        config.regret_batch = 0;
        assert!(detailed_pair_search(&config, 0, 1));
        assert!(!detailed_pair_search(&config, 1, 1));
    }

    #[test]
    fn expired_construction_preserves_work_for_temporal_completion() {
        let p = allocation_problem(3);
        let eligible = eligibility(&p);
        let old_stop = StopRef {
            job: 0,
            activity: 0,
        };
        let route = schedule(&p, &Network::new(&p), 0, &[old_stop], None).unwrap();
        let mut current = State {
            routes: vec![route, empty_route("long")],
            unassigned: vec![1, 2],
        };
        let before = current.clone();
        let mut search = construction_search(&p, &eligible, Instant::now());
        assert_eq!(
            search.append_construct(&mut current, CoverageOrder::MarginalCost),
            CoverageOutcome::BudgetExhausted
        );
        assert_eq!(current.compare(&before, &p), Ordering::Equal);
        assert_eq!(current.routes[0].stops, vec![old_stop]);
        search.deadline = Instant::now() + Duration::from_secs(60);
        assert_eq!(
            search.append_construct(&mut current, CoverageOrder::EarliestFinish),
            CoverageOutcome::Finished
        );
        assert!(current.unassigned.is_empty());
        assert!(current.routes[0].stops.contains(&old_stop));
        let members: HashSet<_> = current
            .routes
            .iter()
            .flat_map(|route| route.stops.iter().map(|stop| stop.job))
            .collect();
        assert_eq!(members, HashSet::from([0, 1, 2]));
        for (vehicle, route) in current.routes.iter().enumerate() {
            schedule(&p, &search.net, vehicle, &route.stops, None).unwrap();
        }
    }

    #[test]
    fn clean_partial_pass_reports_finished_for_an_independent_retry() {
        let mut p = allocation_problem(1);
        p.jobs[0].activities[0].places[0].windows[0].end_s = 0.;
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut current = State {
            routes: p
                .vehicles
                .iter()
                .map(|vehicle| empty_route(&vehicle.id))
                .collect(),
            unassigned: vec![0],
        };
        let mut search =
            construction_search(&p, &eligible, Instant::now() + Duration::from_secs(60));
        assert_eq!(
            search.append_construct(&mut current, CoverageOrder::MarginalCost),
            CoverageOutcome::Finished
        );
        assert_eq!(current.unassigned, vec![0]);
    }

    #[test]
    fn temporal_reserve_requires_significant_narrow_work() {
        let mut p = allocation_problem(100);
        let eligible = eligibility(&p);
        assert!(!temporal_portfolio_needed(&p, &eligible));
        // A few fixed transfer appointments must not alter broad-road budgets.
        for job in p.jobs.iter_mut().take(2) {
            job.activities[0].places[0].windows[0].end_s = 0.;
        }
        assert!(!temporal_portfolio_needed(&p, &eligible));
        for job in p.jobs.iter_mut().take(10) {
            job.activities[0].places[0].windows = vec![
                Window {
                    start_s: 0.,
                    end_s: 10.,
                },
                Window {
                    start_s: 80.,
                    end_s: 90.,
                },
            ];
        }
        assert!(temporal_portfolio_needed(&p, &eligible));
        // A broad alternative makes this job flexible again: only9% stay tight.
        let mut broad = p.jobs[0].activities[0].places[0].clone();
        broad.windows = vec![Window {
            start_s: 0.,
            end_s: 100.,
        }];
        p.jobs[0].activities[0].places.push(broad);
        assert!(!temporal_portfolio_needed(&p, &eligible));
        // Use the shortest eligible shift, rather than the longest vehicle's.
        for job in &mut p.jobs {
            for place in &mut job.activities[0].places {
                place.windows = vec![Window {
                    start_s: 0.,
                    end_s: 60.,
                }];
            }
        }
        assert!(!temporal_portfolio_needed(&p, &eligible));
    }

    #[test]
    fn focused_required_backlog_is_deferred_without_hiding_missing_work() {
        let mut p = allocation_problem(4);
        p.required_job_ids = p.jobs.iter().map(|job| job.id.clone()).collect();
        let before = State {
            routes: p.vehicles.iter().map(|v| empty_route(&v.id)).collect(),
            unassigned: vec![0, 1, 2, 3],
        };
        let mut pending = before.unassigned.clone();
        let deferred = defer_outside_focus(
            &mut pending,
            &HashSet::from([0]),
            &[false, false, true, false],
        );
        assert_eq!(pending, vec![0, 2]);
        assert_eq!(deferred, vec![1, 3]);
        let mut after = before.clone();
        pending.extend(deferred);
        after.unassigned = pending;
        assert_eq!(after.missing_required(&p), 4);
        assert_eq!(after.compare(&before, &p), Ordering::Equal);
    }

    #[test]
    fn ejection_reservation_stays_inside_the_construction_deadline() {
        let now = Instant::now();
        let end = now + Duration::from_millis(300);
        assert_eq!(coverage_repair_deadline(now, end, false), end);
        assert_eq!(
            coverage_repair_deadline(now, end, true),
            now + Duration::from_millis(200)
        );
        assert_eq!(coverage_repair_deadline(end, now, true), now);
    }

    #[test]
    fn equal_eligibility_lists_share_storage_without_merging_capacity_rules() {
        let p: Problem = serde_json::from_value(json!({
            "locations":["depot","drop"], "resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.]],"speed_mps":1.},
            "vehicles":[{"id":"v","start":0,"end":0,"capacity":[3.],"shift":{"start_s":0.,"end_s":100.}}],
            "jobs":(1..=4).map(|q|json!({"id":format!("j{q}"),"initial_load":[q],
                "activities":[{"id":"drop","kind":"delivery","load_change":[-q],"places":[{"location":1,"windows":[{"start_s":0.,"end_s":100.}]}]}]})).collect::<Vec<_>>()
        })).unwrap();
        p.validate().unwrap();
        let lists = eligibility(&p);
        assert_eq!(&*lists[0], &[0]);
        assert!(Arc::ptr_eq(&lists[0], &lists[1]));
        assert!(Arc::ptr_eq(&lists[0], &lists[2]));
        assert!(lists[3].is_empty());
    }

    #[test]
    fn individual_lifetime_bounds_share_eligibility_but_observed_custody_does_not() {
        let mut p: Problem = serde_json::from_value(json!({
            "locations":["depot","drop"], "resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.]],"speed_mps":1.},
            "vehicles":(0..2).map(|i|json!({"id":format!("v{i}"),"start":0,"end":0,"capacity":[3.],"shift":{"start_s":0.,"end_s":100.}})).collect::<Vec<_>>(),
            "jobs":(0..3).map(|i|json!({"id":format!("j{i}"),"initial_load":[1.],
                "cargo_exposure":{"resource":"kg","max_duration_s":10.+i as f64,"max_distance_m":20.+i as f64},
                "activities":[{"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":1,"windows":[{"start_s":0.,"end_s":100.}]}]}]})).collect::<Vec<_>>()
        })).unwrap();
        p.validate().unwrap();
        let lists = eligibility(&p);
        assert!(Arc::ptr_eq(&lists[0], &lists[1]));
        assert!(Arc::ptr_eq(&lists[0], &lists[2]));
        p.jobs[2].already_onboard = true;
        p.jobs[2].cargo_exposure.as_mut().unwrap().carry = Some(CargoCarry {
            observed_at_s: 0.,
            vehicle_id: "v1".into(),
            vehicle_distance_m: 0.,
            cohorts: vec![CargoCohort {
                quantity: 1.,
                loaded_at_s: 0.,
                distance_m: 0.,
            }],
        });
        let lists = eligibility(&p);
        assert_eq!(&*lists[2], &[1]);
        assert!(!Arc::ptr_eq(&lists[0], &lists[2]));
    }

    #[test]
    fn disconnected_eligibility_components_combine_complementary_coverage() {
        let p: Problem = serde_json::from_value(json!({
            "locations":["depot","a","b"], "resources":["load"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.],[2.,0.]],"speed_mps":1.},
            "vehicles":(0..2).map(|i|json!({"id":format!("v{i}"),"start":0,"end":0,"capacity":[1.],"shift":{"start_s":0.,"end_s":100.}})).collect::<Vec<_>>(),
            "jobs":(0..2).map(|i|json!({"id":format!("j{i}"),"allowed_vehicle_ids":[format!("v{i}")],"initial_load":[1.],"activities":[{"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":i+1,"windows":[{"start_s":0.,"end_s":100.}]}]}]})).collect::<Vec<_>>()
        })).unwrap();
        let net = Network::new(&p);
        let a = schedule(
            &p,
            &net,
            0,
            &[StopRef {
                job: 0,
                activity: 0,
            }],
            None,
        )
        .unwrap();
        let b = schedule(
            &p,
            &net,
            1,
            &[StopRef {
                job: 1,
                activity: 0,
            }],
            None,
        )
        .unwrap();
        let states = vec![
            (
                State {
                    routes: vec![a, empty_route("v1")],
                    unassigned: vec![1],
                },
                0,
                0,
            ),
            (
                State {
                    routes: vec![empty_route("v0"), b],
                    unassigned: vec![0],
                },
                0,
                0,
            ),
        ];
        let combined = recombine_components(&p, &eligibility(&p), &states, None).unwrap();
        assert!(combined.unassigned.is_empty());
        for (vehicle, route) in combined.routes.iter().enumerate() {
            assert_eq!(route.stops.len(), 1);
            assert_eq!(route.stops[0].job, vehicle);
            schedule(&p, &net, vehicle, &route.stops, None).unwrap();
        }
    }

    #[test]
    fn pool_workers_see_their_callers_replan_preference_and_transfer_pairs() {
        let pairs = vec![("farm-hub".to_string(), "hub-shop".to_string())];
        let stay = fleet_kernel::Stay {
            order: None,
            price: 7.,
            home: Arc::from(vec![1u32]),
        };
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(3)
            .build()
            .unwrap();
        let seen = || {
            (
                fleet_kernel::Stay::current().map(|s| (s.price, s.home.to_vec())),
                crate::transfers::kernel_pairs(),
            )
        };
        let expected = (Some((7., vec![1])), pairs.clone());
        crate::transfers::with_kernel_pairs(pairs, || {
            fleet_kernel::Stay::scoped(Some(stay), || {
                let context = CallerContext::capture();
                let workers: Vec<_> = pool.install(|| {
                    (0..8)
                        .into_par_iter()
                        .map(|_| (context.run(seen), seen()))
                        .collect()
                });
                for (inside, after) in workers {
                    assert_eq!(inside, expected);
                    // A pool thread keeps nothing of the caller afterwards.
                    assert_eq!(after, (None, vec![]));
                }
            })
        });
        assert_eq!(seen(), (None, vec![]));
    }

    /// Trucks v0 and v1 may serve jobs j0 and j1, truck v2 only job j2. One
    /// worker keeps the previous owners; the other swaps j0 and j1 for one
    /// unit less.
    #[test]
    fn worker_reduction_and_recombination_price_reassigned_jobs() {
        let p: Problem = serde_json::from_value(serde_json::json!({
            "locations":["depot","left","right","up"],"resources":["load"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[-10.,0.],[10.,0.],[0.,10.]],"speed_mps":1.},
            "vehicles":(0..3).map(|i| serde_json::json!({"id":format!("v{i}"),"start":0,"end":0,
                "capacity":[1.],"shift":{"start_s":0.,"end_s":100.}})).collect::<Vec<_>>(),
            "jobs":(0..3).map(|i| serde_json::json!({"id":format!("j{i}"),
                "initial_load":[1.],"activities":[{"id":"drop","kind":"delivery","load_change":[-1.],
                "places":[{"location":i + 1,"windows":[{"start_s":0.,"end_s":100.}]}]}]})).collect::<Vec<_>>()
        }))
        .unwrap();
        let net = Network::new(&p);
        let route = |v: usize, job: usize| {
            schedule(&p, &net, v, &[StopRef { job, activity: 0 }], None).unwrap()
        };
        let stayed = State {
            routes: vec![route(0, 0), route(1, 1), route(2, 2)],
            unassigned: vec![],
        };
        let mut swapped = State {
            routes: vec![route(0, 1), route(1, 0), route(2, 2)],
            unassigned: vec![],
        };
        swapped.routes[0].objective_cost -= 1.;
        let stay = fleet_kernel::Stay {
            order: None,
            price: 5.,
            home: Arc::from(vec![0u32, 1, 2]),
        };
        assert_eq!(swapped.compare(&stayed, &p), Ordering::Less);
        assert_eq!(
            swapped.compare_staying(&stayed, &p, Some(&stay)),
            Ordering::Greater
        );
        let eligible: Vec<Arc<[usize]>> = vec![
            Arc::from([0usize, 1]),
            Arc::from([0usize, 1]),
            Arc::from([2usize]),
        ];
        let results = vec![(swapped.clone(), 0, 0), (stayed.clone(), 0, 0)];
        let owners =
            |state: &State| -> Vec<usize> { state.routes.iter().map(|r| r.stops[0].job).collect() };
        let free = recombine_components(&p, &eligible, &results, None).unwrap();
        assert_eq!(owners(&free), [1, 0, 2]);
        let kept = recombine_components(&p, &eligible, &results, Some(&stay)).unwrap();
        assert_eq!(owners(&kept), [0, 1, 2]);
        fleet_kernel::Stay::scoped(Some(stay), || {
            assert_eq!(reassignment_price(&p, &stayed.routes), 0.);
            assert_eq!(reassignment_price(&p, &swapped.routes), 10.);
        });
        assert_eq!(reassignment_price(&p, &swapped.routes), 0.);
    }
}
