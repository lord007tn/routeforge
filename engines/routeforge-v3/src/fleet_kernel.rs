//! Coverage-first search kernel for rich pickup/delivery fleets.
//!
//! Search decisions use an allocation-free greedy replay of the exact
//! scheduler's earliest label: driver-calendar travel, alternative windows,
//! multi-dimensional loads, passenger and cargo occupancy, ride time and FIFO
//! cargo exposure. Construction inserts whole jobs in release order. Guided
//! ejection search (Nagata and Bräysy, 2009) then places remaining obligations
//! by ejecting jobs with low accumulated penalties. Fuel vehicles refuel in the
//! replay (one station stop per leg, full refill, as the verifier replays it).
//! Published routes are timed by the same replay and checked by the
//! independent verifier; a route that fails falls back to `schedule`.

use super::{State, empty_route};
use crate::{drivers::DriverContext, model::*, schedule::schedule, travel::Network};
use std::{sync::Arc, time::Instant};

#[path = "kernel_moves.rs"]
mod moves;
use moves::Touched;
pub(super) use moves::Trials;

const MAXD: usize = 4;
const NONE: u32 = u32::MAX;
/// Empty vehicles tried when no position on a used route takes a job.
const EMPTY_TRIES: usize = 4;
/// Eligible fleets up to this size are screened route by route (`nearby`).
const EXHAUSTIVE_VEHICLES: usize = 300;
/// Rest areas tried per leg, by least detour, and areas allowed on one leg.
const REST_AREA_CANDIDATES: usize = 4;
const REST_AREA_HOPS: u8 = 2;

/// One activity at one of its permitted places (`place` indexes `places`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Stop {
    job: u32,
    act: u16,
    place: u16,
}

/// A permitted place of an activity with alternatives.
struct Site {
    loc: usize,
    service: f64,
    windows: Vec<(f64, f64)>,
    /// Sorted vehicle indices allowed here; `None` allows every vehicle.
    vehicles: Option<Vec<u32>>,
}

impl Site {
    fn allows(&self, v: usize) -> bool {
        self.vehicles
            .as_ref()
            .is_none_or(|ids| ids.binary_search(&(v as u32)).is_ok())
    }
}

/// `loc`, `service` and `windows` describe the first place; `alts` lists every
/// place when the activity has alternatives. `latest_end` covers all places.
struct Act {
    loc: usize,
    service: f64,
    windows: Vec<(f64, f64)>,
    load: [f64; MAXD],
    kind: ActivityKind,
    latest_end: f64,
    alts: Vec<Site>,
}

struct Exposure {
    dim: usize,
    max_t: f64,
    max_d: f64,
    carry: Vec<(f64, f64, f64)>,
}

struct JobC {
    acts: Vec<Act>,
    edges: Vec<[usize; 2]>,
    initial: [f64; MAXD],
    has_initial: bool,
    group: Option<usize>,
    cargo: Option<(usize, usize)>,
    ride: Option<f64>,
    exposure: Option<Exposure>,
    /// Insertion patterns: block A after one node, block B after a later node.
    patterns: Vec<(Vec<u16>, Vec<u16>)>,
    /// Load carried between the end of block A and the start of block B.
    carry_qty: [f64; MAXD],
    /// A single block of an initially loaded job is carried from the depot.
    carry_from_start: bool,
    release: f64,
    /// The goods are on the vehicle already (`Job::already_onboard`).
    onboard: bool,
    /// Depot goods with a cargo class, lifetime or passenger group load at
    /// the start of the route only, never at a reload.
    start_only: bool,
}

struct Veh<'a> {
    drivers: DriverContext<'a>,
    cap: [f64; MAXD],
    max_dist: f64,
    max_dur: f64,
    max_stops: usize,
    max_places: Option<usize>,
    locked: Vec<Stop>,
    no_mixed_passengers: bool,
    no_mixed_classes: bool,
    /// Routes with pending driver handovers are decided by the exact scheduler.
    exact_only: bool,
    /// The objective rates of this vehicle's route (`Vehicle::rates`).
    rates: Objective,
    /// Screened insertions are exact here: static travel, no fuel, rest
    /// rules, driver calendars, place limits or reloads (see `candidates`).
    screen_exact: bool,
    /// Reload location, loading time and trips per route (`Vehicle::reload`).
    reload: Option<(usize, f64, usize)>,
    depot_loading: bool,
    /// The fixed cost exceeds this vehicle's cost of 10 km and 1,000 s of
    /// driving: insertion ranks its empty route far behind used routes.
    dear_to_open: bool,
}

#[derive(Clone, Copy, Debug)]
enum Fail {
    /// Job and the minimal pickup service start that would satisfy the limit.
    Ride(u32, f64),
    Exposure(u32, f64),
    /// No refuelling plan with one station stop on some leg.
    Fuel,
    Other(&'static str),
}

#[derive(Clone, Copy, Debug)]
struct Outcome {
    cost: f64,
    fuel_used: f64,
    fuel_added: f64,
}

/// Fuel state of one replay.
#[derive(Clone, Copy, Debug)]
struct Tank {
    fuel: f64,
    used: f64,
    added: f64,
}

/// Fuel lookahead for the leg into a stop: the stop, the estimated litres
/// needed after it to finish without refuelling, and the burn per metre with
/// the load it leaves with.
#[derive(Clone, Copy)]
struct Look<'b> {
    windows: &'b [(f64, f64)],
    service: f64,
    rest: f64,
    per_m: f64,
}

/// One refuelling stop between two route nodes.
struct Refuel {
    station: usize,
    leg1: crate::travel::Leg,
    dep1: f64,
    start: f64,
    finish: f64,
    added: f64,
    leg2: crate::travel::Leg,
    dep2: f64,
}

/// One travel step: the direct leg (and its departure), or via a station.
enum Way {
    Direct(crate::travel::Leg, f64),
    Station(Refuel),
}

impl Way {
    fn driving(&self) -> f64 {
        match self {
            Way::Direct(leg, _) => leg.driving_s,
            Way::Station(r) => r.leg1.driving_s + r.leg2.driving_s,
        }
    }
    /// Apply the step, started by a driver ready at `t`, to its rest clocks:
    /// parked waits of at least a break count as rest, station work does not.
    /// False when a driving limit is exceeded.
    fn drive(
        &self,
        rules: &crate::drivers::RestRules,
        clock: &mut crate::drivers::RestClock,
        t: f64,
    ) -> bool {
        match self {
            Way::Direct(leg, dep) => {
                rules.credit(clock, dep - t);
                rules.drive(clock, leg.driving_s)
            }
            Way::Station(r) => {
                rules.credit(clock, r.dep1 - t);
                if !rules.drive(clock, r.leg1.driving_s) {
                    return false;
                }
                rules.credit(clock, r.dep2 - r.finish);
                rules.drive(clock, r.leg2.driving_s)
            }
        }
    }
}

/// Per-route arrays used to discard most insertion positions without replay.
/// Node 0 is the start depot, nodes 1..=n the stops and node n+1 the end.
#[derive(Clone, Default)]
struct Cache {
    loc: Vec<usize>,
    arr: Vec<f64>,
    st: Vec<f64>,
    dep: Vec<f64>,
    load: Vec<[f64; MAXD]>,
    gmask: Vec<u8>,
    cmask: Vec<u64>,
    latest: Vec<f64>,
    wait_after: Vec<f64>,
    /// Distance and travel-time bound from node k to node k + 1.
    edge_d: Vec<f64>,
    edge_t: Vec<f64>,
    /// Distance from the start to node k, and the largest load on nodes 0..=k.
    cum_d: Vec<f64>,
    peak: Vec<[f64; MAXD]>,
    dist: f64,
}

struct Scratch {
    slot: Vec<u32>,
    mark: Vec<u32>,
    stamp: u32,
    jobs: Vec<u32>,
    own: Vec<[f64; MAXD]>,
    seen: Vec<u32>,
    ride_dep: Vec<f64>,
    cargo_on: Vec<bool>,
    floor: Vec<f64>,
    pick_start: Vec<f64>,
    batches: Vec<(u32, f64, f64, f64)>,
    place_mark: Vec<u32>,
    place_stamp: u32,
    /// Litres needed after each stop to finish the route (fuel vehicles).
    rest: Vec<f64>,
    /// Keep a station within reach after every stop.
    fuel_strict: bool,
    /// Per job (stamped), the trip whose start loads its depot goods.
    trip: Vec<u16>,
    trip_mark: Vec<u32>,
    /// Stop indices preceded by a reload, in order.
    starts: Vec<usize>,
    /// Reload before these stop indices instead of splitting greedily
    /// (`RouteTimer::time_trips`).
    forced: Option<Vec<usize>>,
}

impl Scratch {
    fn new(jobs: usize, locations: usize) -> Self {
        Self {
            slot: vec![0; jobs],
            mark: vec![0; jobs],
            stamp: 0,
            jobs: Vec::new(),
            own: Vec::new(),
            seen: Vec::new(),
            ride_dep: Vec::new(),
            cargo_on: Vec::new(),
            floor: Vec::new(),
            pick_start: Vec::new(),
            batches: Vec::new(),
            place_mark: vec![0; locations],
            place_stamp: 0,
            rest: Vec::new(),
            fuel_strict: false,
            trip: vec![0; jobs],
            trip_mark: vec![0; jobs],
            starts: Vec::new(),
            forced: None,
        }
    }
    fn reset_slots(&mut self) {
        self.pick_start.clear();
    }
    fn reset(&mut self) {
        self.reset_slots();
        self.stamp = self.stamp.wrapping_add(1);
        if self.stamp == 0 {
            self.mark.iter_mut().for_each(|m| *m = 0);
            self.trip_mark.iter_mut().for_each(|m| *m = 0);
            self.stamp = 1;
        }
        self.jobs.clear();
        self.own.clear();
        self.seen.clear();
        self.ride_dep.clear();
        self.cargo_on.clear();
        self.floor.clear();
        self.batches.clear();
        self.starts.clear();
    }
    fn slot_of(&mut self, job: u32) -> (usize, bool) {
        let j = job as usize;
        if self.mark[j] == self.stamp {
            return (self.slot[j] as usize, false);
        }
        self.mark[j] = self.stamp;
        let s = self.jobs.len();
        self.slot[j] = s as u32;
        self.jobs.push(job);
        self.own.push([0.; MAXD]);
        self.seen.push(0);
        self.ride_dep.push(f64::NAN);
        self.cargo_on.push(false);
        self.floor.push(0.);
        self.pick_start.push(f64::NAN);
        (s, true)
    }
    fn existing(&self, job: u32) -> Option<usize> {
        let j = job as usize;
        (self.mark[j] == self.stamp).then(|| self.slot[j] as usize)
    }
}

struct Ctx<'a> {
    p: &'a Problem,
    net: Network<'a>,
    jobs: Vec<JobC>,
    vehs: Vec<Veh<'a>>,
    dims: usize,
    seats: Option<usize>,
    conflicts: Vec<u64>,
    factor: f64,
    eligible: &'a [Arc<[usize]>],
    frozen: Vec<bool>,
    evaluations: usize,
    fallbacks: usize,
    /// Evaluations rejected because one station stop per leg was not enough.
    fuel_misses: usize,
    /// No job has a ride limit, cargo lifetime, cargo class or passenger
    /// group: exact-screen routes replay with `sim_plain`.
    plain_jobs: bool,
    /// Replan stability (see `Stay`): each job's previous vehicle when it may
    /// still ride it, the price of leaving it, and that price per stop of the
    /// job. Empty and zero without a preference.
    home: Vec<u32>,
    stay: f64,
    away: Vec<f64>,
    order: Option<Order>,
    /// Metres that one second between release times weighs in `relatedness`:
    /// what the fleet drives in a third of it, so that the ranking does not
    /// depend on the unit of time or on how fast the fleet is.
    gap_m_per_s: f64,
    /// The travel matrix has no road between some places (`Search::link`).
    roads_missing: bool,
    /// `candidates` tries every combination of permitted places (up to
    /// `PLACE_COMBOS`) instead of the cheapest place per activity.
    wide: bool,
}

fn job_supported(job: &Job) -> bool {
    if job.activities.iter().any(|a| {
        a.places.is_empty()
            || a.places.len() > u8::MAX as usize
            || a.places.iter().any(|pl| pl.windows.is_empty())
    }) {
        return false;
    }
    let pickups = job
        .activities
        .iter()
        .filter(|a| a.kind == ActivityKind::Pickup)
        .count();
    let deliveries = job
        .activities
        .iter()
        .filter(|a| a.kind == ActivityKind::Delivery)
        .count();
    let visits = job.activities.len() - pickups - deliveries;
    (visits == 0 && pickups <= 3 && deliveries <= 3 && pickups + deliveries >= 1)
        || (visits == 1 && job.activities.len() == 1)
}

thread_local! {
    /// Partition workers run the pure kernel on their part whatever its size.
    pub(super) static FORCE_PURE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The supplied plan is the result of an earlier search: a later
    /// partition round, the pass over merged parts, or a caller's previous
    /// plan.
    pub(super) static WARM_START: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Replan stability of the solve on this thread. `None`: not decided yet
    /// (the outermost `solve_seeded` decides); `Some(None)`: no preference.
    pub(super) static STAY: std::cell::RefCell<Option<Option<Stay>>> =
        const { std::cell::RefCell::new(None) };
}

/// A caller's previous plan as a preference (`Config::reassignment_cost`):
/// the search pays `price` for every job it serves on another vehicle than
/// `home`. Published route costs never include it.
#[derive(Clone)]
pub(super) struct Stay {
    pub price: f64,
    /// Per job, its vehicle in the previous plan; `u32::MAX` without one.
    pub home: Arc<[u32]>,
    /// The order of stops, when changing it has a price too (trial `order`).
    pub order: Option<Order>,
}

/// An activity as job and activity index.
pub(super) type ActivityRef = (u32, u16);
/// The successor of a route's last stop.
pub(super) const ROUTE_END: ActivityRef = (NONE, 0);

/// Each activity's successor in the previous plan, and the price of serving
/// it before another one.
#[derive(Clone)]
pub(super) struct Order {
    pub price: f64,
    /// By job and activity; activities without a comparable successor are
    /// absent.
    pub next: Arc<std::collections::HashMap<ActivityRef, ActivityRef>>,
}

impl Order {
    fn cost(&self, stops: impl Iterator<Item = ActivityRef>) -> f64 {
        let mut changed = 0usize;
        let mut previous: Option<ActivityRef> = None;
        for stop in stops.chain([ROUTE_END]) {
            if let Some(before) = previous {
                changed += usize::from(self.next.get(&before).is_some_and(|x| *x != stop));
            }
            previous = Some(stop);
        }
        self.price * changed as f64
    }
}

impl Stay {
    /// The preference of the solve on this thread.
    pub(super) fn current() -> Option<Stay> {
        STAY.with(|s| s.borrow().clone().flatten())
    }
    /// Whether an enclosing solve already decided this thread's preference.
    pub(super) fn decided() -> bool {
        STAY.with(|s| s.borrow().is_some())
    }
    /// Run `f` with `stay` as this thread's preference (workers of a pool do
    /// not see their caller's), restoring what was set before.
    pub(super) fn scoped<T>(stay: Option<Stay>, f: impl FnOnce() -> T) -> T {
        let before = STAY.with(|s| s.replace(Some(stay)));
        let out = f();
        STAY.with(|s| *s.borrow_mut() = before);
        out
    }
    /// The price of the jobs of `routes`, one per vehicle, that are not on
    /// their home vehicle.
    pub(super) fn cost(&self, routes: &[Route]) -> f64 {
        routes
            .iter()
            .enumerate()
            .map(|(v, route)| self.route_cost(v, route))
            .sum()
    }
    /// `cost` of vehicle `v` serving `route`.
    pub(super) fn route_cost(&self, v: usize, route: &Route) -> f64 {
        let mut jobs: Vec<usize> = route.stops.iter().map(|s| s.job).collect();
        jobs.sort_unstable();
        jobs.dedup();
        let moved = jobs
            .iter()
            .filter(|&&j| {
                let home = self.home.get(j).copied().unwrap_or(NONE);
                home != NONE && home != v as u32
            })
            .count();
        self.price * moved as f64
            + self.order.as_ref().map_or(0., |order| {
                order.cost(
                    route
                        .stops
                        .iter()
                        .map(|s| (s.job as u32, s.activity as u16)),
                )
            })
    }
    /// The same preference for a derived problem that keeps `jobs` and
    /// `vehicles` (ascending) of this one, in that order.
    pub(super) fn restricted(&self, jobs: &[usize], vehicles: &[usize]) -> Stay {
        let local = |(j, a): ActivityRef| {
            jobs.binary_search(&(j as usize))
                .ok()
                .map(|x| (x as u32, a))
        };
        Stay {
            price: self.price,
            order: self.order.as_ref().map(|order| Order {
                price: order.price,
                next: Arc::new(
                    order
                        .next
                        .iter()
                        .filter_map(|(&from, &to)| {
                            let to = if to == ROUTE_END { Some(to) } else { local(to) };
                            Some((local(from)?, to?))
                        })
                        .collect(),
                ),
            }),
            home: jobs
                .iter()
                .map(|&j| match self.home[j] {
                    NONE => NONE,
                    home => vehicles
                        .binary_search(&(home as usize))
                        .map_or(NONE, |local| local as u32),
                })
                .collect(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mode {
    /// Kernel construction and search.
    Pure,
    /// Path-cover construction, then kernel search.
    Hybrid,
}

/// The `ROUTEFORGE_KERNEL` setting; `auto` when unset.
fn setting() -> String {
    std::env::var("ROUTEFORGE_KERNEL").unwrap_or_else(|_| "auto".into())
}

/// `ROUTEFORGE_KERNEL`: `auto` (also when unset), `1` pure, `hybrid`, or `0`
/// for the scheduler path alone. Auto uses hybrid up to 15,000 jobs and the
/// pure kernel above, or when at least 5% of activities have alternative
/// places, which the path-cover construction handles poorly. Both thresholds
/// come from the 24 Oct serial benchmarks on road matrices: hybrid led at
/// 12,128 jobs and pure at 24,253; with alternatives on about 10% of
/// activities pure led at 4,853 and 12,128 jobs. Planar requests that the
/// kernel indexes (`NEAR_INDEX_JOBS`) are pure as well: on the mixed fleets of
/// 13 Nov it cost 1 to 16% less than hybrid from 2,000 to 12,500 jobs, on one
/// worker and on sixteen. On several workers a matrix request of that size
/// is pure when its fleet has slack (see `probes`).
pub(super) fn mode(p: &Problem) -> Option<Mode> {
    // Reloads and rest areas are planned by the kernel only.
    if FORCE_PURE.with(|f| f.get()) || p.has_reloads() || !p.rest_areas.is_empty() {
        return Some(Mode::Pure);
    }
    match setting().as_str() {
        "1" => Some(Mode::Pure),
        "hybrid" => Some(Mode::Hybrid),
        "auto" => {
            let (all, alternative) = p
                .jobs
                .iter()
                .flat_map(|j| &j.activities)
                .fold((0usize, 0usize), |(n, k), a| {
                    (n + 1, k + usize::from(a.places.len() > 1))
                });
            let alternatives = alternative * 20 >= all.max(1);
            let indexed = p.jobs.len() >= NEAR_INDEX_JOBS
                && matches!(p.travel, TravelData::SyntheticEuclidean { .. });
            Some(if p.jobs.len() <= 15_000 && !alternatives && !indexed {
                Mode::Hybrid
            } else {
                Mode::Pure
            })
        }
        _ => None,
    }
}

/// A matrix request that searches on several workers and is large enough for
/// parallel parts, yet below the size from which parts are always formed:
/// the caller first lets the parts construct without searching. Where they
/// serve every job the fleet has slack, and the pure kernel in parts is the
/// better search: on the generated matrix fleets of 15 Nov (12,500 and 25,000
/// jobs, half of the fleet's stops unused, sixteen workers) it cost 14 to 17%
/// less than one pure kernel and 23% less than hybrid. Where they do not, the
/// fleet is tight and nothing changes: on the two road requests of that day
/// (2,428 and 4,853 jobs) parts left 60 to 225 jobs unserved, one pure kernel
/// 70 to 130, hybrid none to two. An explicit `hybrid` is never probed.
pub(super) fn probes(p: &Problem) -> bool {
    matches!(p.travel, TravelData::Matrix { .. })
        && p.config.parallelism >= 2
        && p.config.max_iterations > 0
        && (NEAR_INDEX_JOBS..MATRIX_PARTS_JOBS).contains(&p.jobs.len())
        && !FORCE_PURE.with(|f| f.get())
        && matches!(setting().as_str(), "auto" | "1")
}

/// Jobs from which a matrix request is always searched in parts (24 Oct).
pub(super) const MATRIX_PARTS_JOBS: usize = 60_000;

pub(super) fn supported(p: &Problem) -> bool {
    p.resources.len() <= MAXD
        && p.cargo_policy.classes.len() <= 64
        && p.jobs.iter().all(job_supported)
}

fn permutations(items: &[u16]) -> Vec<Vec<u16>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for (i, &x) in items.iter().enumerate() {
        let mut rest = items.to_vec();
        rest.remove(i);
        for mut tail in permutations(&rest) {
            tail.insert(0, x);
            out.push(tail);
        }
    }
    out
}

/// A `candidates` place choice left to the cheapest permitted place.
const FREE: u8 = u8::MAX;
/// Most place combinations one wide insertion screen tries per vehicle.
const PLACE_COMBOS: usize = 64;

/// Most orders outside the grouped pickup/delivery patterns that one job with
/// an explicit precedence keeps.
const EXTRA_ORDERS: usize = 24;

/// Whether visiting `order` keeps the job's own load within zero and the
/// largest vehicle capacity after every activity.
fn loads_admissible(order: &[u16], acts: &[Act], dims: usize, cap_max: &[f64; MAXD]) -> bool {
    let mut load = [0f64; MAXD];
    for &a in order {
        for d in 0..dims {
            load[d] += acts[a as usize].load[d];
            if load[d] < -EPS || load[d] > cap_max[d] + EPS {
                return false;
            }
        }
    }
    true
}

/// Whether no activity of `order` must start, at its earliest window opening
/// over every place, after the window of a later activity has closed.
/// Travel and service are nonnegative, so such an order is never feasible.
fn clock_consistent(order: &[u16], acts: &[Act], job: &Job) -> bool {
    let opens = |a: u16| {
        job.activities[a as usize]
            .places
            .iter()
            .flat_map(|pl| pl.windows.iter().map(|w| w.start_s))
            .fold(f64::INFINITY, f64::min)
    };
    order.iter().enumerate().all(|(i, &a)| {
        let open = opens(a);
        order[i + 1..]
            .iter()
            .all(|&b| open <= acts[b as usize].latest_end + EPS)
    })
}

fn topological(order: &[u16], edges: &[[usize; 2]]) -> bool {
    edges.iter().all(|[a, b]| {
        let pa = order.iter().position(|&x| x as usize == *a);
        let pb = order.iter().position(|&x| x as usize == *b);
        matches!((pa, pb), (Some(x), Some(y)) if x < y)
    })
}

impl<'a> Ctx<'a> {
    fn new(p: &'a Problem, eligible: &'a [Arc<[usize]>], frozen: Vec<bool>) -> Self {
        let dims = p.resources.len();
        let seats = p.seat_dimension();
        let classes: Vec<&str> = p.cargo_policy.classes.iter().map(String::as_str).collect();
        let class_index = |name: &str| classes.iter().position(|c| *c == name);
        let mut conflicts = vec![0u64; classes.len().max(1)];
        for [a, b] in &p.cargo_policy.incompatible_pairs {
            if let (Some(x), Some(y)) = (class_index(a), class_index(b)) {
                conflicts[x] |= 1 << y;
                conflicts[y] |= 1 << x;
            }
        }
        let vehicle_index: std::collections::HashMap<&str, u32> = p
            .vehicles
            .iter()
            .enumerate()
            .map(|(i, v)| (v.id.as_str(), i as u32))
            .collect();
        let mut cap_max = [0f64; MAXD];
        for v in &p.vehicles {
            for (c, x) in cap_max.iter_mut().zip(&v.capacity).take(dims) {
                *c = c.max(*x);
            }
        }
        let sorted_windows = |place: &Place| {
            let mut windows: Vec<_> = place.windows.iter().map(|w| (w.start_s, w.end_s)).collect();
            windows.sort_by(|x, y| x.0.total_cmp(&y.0));
            windows
        };
        let jobs: Vec<JobC> = p
            .jobs
            .iter()
            .map(|job| {
                let acts: Vec<Act> = job
                    .activities
                    .iter()
                    .map(|a| {
                        let place = &a.places[0];
                        let mut load = [0.; MAXD];
                        load[..dims].copy_from_slice(&a.load_change[..dims]);
                        let windows = sorted_windows(place);
                        let alts: Vec<Site> = if a.places.len() > 1 {
                            a.places
                                .iter()
                                .map(|pl| Site {
                                    loc: pl.location,
                                    service: pl.service_s,
                                    windows: sorted_windows(pl),
                                    vehicles: pl.allowed_vehicle_ids.as_ref().map(|ids| {
                                        let mut v: Vec<u32> = ids
                                            .iter()
                                            .filter_map(|id| {
                                                vehicle_index.get(id.as_str()).copied()
                                            })
                                            .collect();
                                        v.sort_unstable();
                                        v
                                    }),
                                })
                                .collect()
                        } else {
                            Vec::new()
                        };
                        let latest_end = a
                            .places
                            .iter()
                            .flat_map(|pl| pl.windows.iter().map(|w| w.end_s))
                            .fold(f64::NEG_INFINITY, f64::max);
                        Act {
                            loc: place.location,
                            service: place.service_s,
                            latest_end,
                            windows,
                            load,
                            kind: a.kind,
                            alts,
                        }
                    })
                    .collect();
                let mut initial = [0.; MAXD];
                for (d, x) in initial.iter_mut().enumerate().take(dims) {
                    *x = job.initial(d);
                }
                let has_initial = initial.iter().any(|x| *x > EPS);
                let group = crate::schedule::passenger_group(p, job).map(|g| g.index());
                let cargo = job.cargo.as_ref().and_then(|c| {
                    let dim = p.resources.iter().position(|r| r == &c.resource)?;
                    Some((class_index(&c.class_id)?, dim))
                });
                let exposure = job.cargo_exposure.as_ref().and_then(|e| {
                    let dim = p.resources.iter().position(|r| r == &e.resource)?;
                    let carry = if let Some(c) = &e.carry {
                        c.cohorts
                            .iter()
                            .map(|b| (b.quantity, b.loaded_at_s, -b.distance_m))
                            .collect()
                    } else {
                        Vec::new()
                    };
                    Some(Exposure {
                        dim,
                        max_t: e.max_duration_s.unwrap_or(f64::INFINITY),
                        max_d: e.max_distance_m.unwrap_or(f64::INFINITY),
                        carry,
                    })
                });
                let edges = job.edges();
                let pickups: Vec<u16> = (0..acts.len())
                    .filter(|&a| acts[a].kind == ActivityKind::Pickup)
                    .map(|a| a as u16)
                    .collect();
                let deliveries: Vec<u16> = (0..acts.len())
                    .filter(|&a| acts[a].kind == ActivityKind::Delivery)
                    .map(|a| a as u16)
                    .collect();
                let mut patterns = Vec::new();
                let mut carry_qty = [0.; MAXD];
                let mut carry_from_start = false;
                if !pickups.is_empty() && !deliveries.is_empty() && !has_initial {
                    for a in permutations(&pickups) {
                        for b in permutations(&deliveries) {
                            let mut order = a.clone();
                            order.extend(&b);
                            if topological(&order, &edges) {
                                patterns.push((a.clone(), b));
                            }
                        }
                    }
                    for &a in &pickups {
                        for (q, l) in carry_qty.iter_mut().zip(&acts[a as usize].load).take(dims) {
                            *q += l;
                        }
                    }
                }
                if !patterns.is_empty() && job.precedence.is_some() {
                    // An explicit partial order can admit orders that do not
                    // group pickups before deliveries, and the grouped ones
                    // can all miss the clock (collections and drops that
                    // alternate in time). Add those orders as contiguous
                    // blocks when the job's own prefix loads stay admissible
                    // and no activity must start after a later one's window
                    // closes.
                    let all: Vec<u16> = (0..acts.len() as u16).collect();
                    let mut extra = 0;
                    for order in permutations(&all) {
                        if extra >= EXTRA_ORDERS {
                            break;
                        }
                        let split = order
                            .iter()
                            .position(|&a| acts[a as usize].kind != ActivityKind::Pickup)
                            .unwrap_or(order.len());
                        let grouped = order[split..]
                            .iter()
                            .all(|&a| acts[a as usize].kind == ActivityKind::Delivery);
                        if !grouped
                            && topological(&order, &edges)
                            && loads_admissible(&order, &acts, dims, &cap_max)
                            && clock_consistent(&order, &acts, job)
                        {
                            patterns.push((order, Vec::new()));
                            extra += 1;
                        }
                    }
                }
                if patterns.is_empty() {
                    // Explicit partial orders such as alternating collections
                    // (p1, d1, p2, d2) have no pickup/delivery split; insert
                    // the job as one contiguous block in any topological order.
                    let all: Vec<u16> = (0..acts.len() as u16).collect();
                    for order in permutations(&all) {
                        if topological(&order, &edges) {
                            patterns.push((order, Vec::new()));
                        }
                    }
                    carry_qty = initial;
                    carry_from_start = has_initial;
                }
                let first = patterns.first().map(|(a, _)| a[0] as usize).unwrap_or(0);
                let release = acts
                    .get(first)
                    .and_then(|a| a.windows.first())
                    .map_or(0., |w| w.0);
                JobC {
                    onboard: job.already_onboard,
                    start_only: cargo.is_some() || exposure.is_some() || group.is_some(),
                    acts,
                    edges,
                    initial,
                    has_initial,
                    group,
                    cargo,
                    ride: job.max_ride_time_s,
                    exposure,
                    patterns,
                    carry_qty,
                    carry_from_start,
                    release,
                }
            })
            .collect();
        let job_index: std::collections::HashMap<&str, usize> = p
            .jobs
            .iter()
            .enumerate()
            .map(|(i, j)| (j.id.as_str(), i))
            .collect();
        let driver_index = crate::drivers::DriverIndex::new(p);
        let vehs = p
            .vehicles
            .iter()
            .map(|v| {
                let mut cap = [0.; MAXD];
                cap[..dims].copy_from_slice(&v.capacity[..dims]);
                let locked = v
                    .locked_prefix
                    .iter()
                    .filter_map(|l| {
                        let j = *job_index.get(l.job_id.as_str())?;
                        let a = p.jobs[j]
                            .activities
                            .iter()
                            .position(|x| x.id == l.activity_id)?;
                        Some(Stop {
                            job: j as u32,
                            act: a as u16,
                            place: l.place_index as u16,
                        })
                    })
                    .collect();
                let drivers = driver_index.context(v);
                let exact_only = drivers.assignment.is_some_and(|a| !a.handovers.is_empty());
                let screen_exact = p.conditions.is_empty()
                    && p.driver_policy.is_empty()
                    && v.fuel.is_none()
                    && v.max_places.is_none()
                    && v.reload.is_none()
                    && drivers.rest(0).is_none()
                    && !exact_only;
                Veh {
                    drivers,
                    cap,
                    max_dist: v.max_distance_m.unwrap_or(f64::INFINITY),
                    max_dur: v.max_route_duration_s.unwrap_or(f64::INFINITY),
                    max_stops: v.max_stops.unwrap_or(usize::MAX),
                    max_places: v.max_places,
                    locked,
                    no_mixed_passengers: v.no_mixed_passengers,
                    no_mixed_classes: v.cargo.as_ref().is_some_and(|c| c.no_mixed_classes),
                    exact_only,
                    rates: v.rates(&p.objective),
                    screen_exact,
                    reload: v.reload.as_ref().map(|r| {
                        (
                            r.location.unwrap_or(v.start),
                            r.service_s,
                            r.max_trips.unwrap_or(usize::MAX),
                        )
                    }),
                    depot_loading: v.depot_loading_allowed,
                    dear_to_open: {
                        let o = v.rates(&p.objective);
                        o.per_vehicle > 10_000. * o.per_distance_m + 1_000. * o.per_duration_s
                    },
                }
            })
            .collect();
        let factor = global_factor(p);
        let plain_jobs = jobs.iter().all(|j| {
            j.ride.is_none() && j.exposure.is_none() && j.cargo.is_none() && j.group.is_none()
        });
        Self {
            p,
            plain_jobs,
            net: Network::with_flat_matrix(p),
            jobs,
            vehs,
            dims,
            seats,
            conflicts,
            factor,
            eligible,
            frozen,
            evaluations: 0,
            fallbacks: 0,
            fuel_misses: 0,
            home: Vec::new(),
            stay: 0.,
            away: Vec::new(),
            order: None,
            gap_m_per_s: mean_speed(p) / 3.,
            roads_missing: matches!(&p.travel, TravelData::Matrix { distances_m, .. }
                if distances_m.iter().flatten().any(Option::is_none)),
            wide: false,
        }
    }

    /// Search price of the jobs on `seq` that left their previous vehicle,
    /// and of changed successors.
    fn away(&self, v: usize, seq: &[Stop]) -> f64 {
        if self.away.is_empty() {
            return 0.;
        }
        let order = self.order.as_ref().map_or(0., |order| {
            let stops = self.vehs[v].locked.iter().chain(seq);
            order.cost(stops.map(|s| (s.job, s.act)))
        });
        let moved: f64 = seq
            .iter()
            .filter(|s| {
                let home = self.home[s.job as usize];
                home != NONE && home != v as u32
            })
            .map(|s| self.away[s.job as usize])
            .sum();
        moved + order
    }

    /// Distance between two places in the shorter direction: a stop can go
    /// before or after its neighbour, and one direction may have no road.
    fn between(&self, a: usize, b: usize) -> f64 {
        self.dist(a, b).min(self.dist_to(b, a))
    }

    /// Lower-bound travel time used only for discarding positions.
    fn tlb(&self, a: usize, b: usize) -> f64 {
        if a == b {
            return 0.;
        }
        self.net
            .base(a, b)
            .map_or(f64::INFINITY, |(_, t)| t * self.factor)
    }
    fn dist(&self, a: usize, b: usize) -> f64 {
        if a == b {
            return 0.;
        }
        self.net.distance(a, b)
    }
    /// `tlb` and `dist` for loops over origins towards one destination.
    fn tlb_to(&self, a: usize, b: usize) -> f64 {
        if a == b {
            return 0.;
        }
        self.net
            .base_to(a, b)
            .map_or(f64::INFINITY, |(_, t)| t * self.factor)
    }
    fn dist_to(&self, a: usize, b: usize) -> f64 {
        if a == b {
            return 0.;
        }
        self.net.base_to(a, b).map_or(f64::INFINITY, |(d, _)| d)
    }

    /// Location, service and windows of a stop's chosen place.
    fn site(&self, s: Stop) -> (usize, f64, &[(f64, f64)]) {
        let a = &self.jobs[s.job as usize].acts[s.act as usize];
        match a.alts.get(s.place as usize) {
            Some(x) => (x.loc, x.service, &x.windows),
            None => (a.loc, a.service, &a.windows),
        }
    }

    /// First place of each activity of job `j` that vehicle `v` may use.
    fn default_places(&self, v: usize, j: usize) -> [u8; 8] {
        let mut out = [0u8; 8];
        for (a, act) in self.jobs[j].acts.iter().enumerate() {
            out[a] = act.alts.iter().position(|x| x.allows(v)).unwrap_or(0) as u8;
        }
        out
    }

    /// First feasible departure under the driver calendar, as the scheduler.
    fn travel(
        &self,
        v: usize,
        from: usize,
        to: usize,
        t: f64,
        load: &[f64],
    ) -> Option<(crate::travel::Leg, f64)> {
        let vehicle = &self.p.vehicles[v];
        let drivers = &self.vehs[v].drivers;
        let try_dep = |dep: f64| -> Option<(crate::travel::Leg, f64)> {
            let leg = self.net.leg(from, to, dep, vehicle, load)?;
            if leg.arrival_s > dep + EPS && !drivers.available(0, dep, leg.arrival_s) {
                return None;
            }
            Some((leg, dep))
        };
        if drivers.id(0).is_none() {
            return try_dep(t);
        }
        if from == to {
            if let Some(x) = try_dep(t) {
                return Some(x);
            }
        }
        for w in drivers.calendar(0) {
            if w.end_s + EPS >= t {
                if let Some(x) = try_dep(t.max(w.start_s)) {
                    return Some(x);
                }
            }
        }
        None
    }

    fn visit_template(
        &self,
        v: usize,
        kind: &str,
        location: usize,
        time: f64,
        load: &[f64],
        fuel: Option<f64>,
    ) -> Visit {
        Visit {
            kind: kind.into(),
            driver_id: self.vehs[v].drivers.id(0).map(str::to_owned),
            handover_id: None,
            location,
            job_id: None,
            activity_id: None,
            station_id: None,
            rest_area_id: None,
            place_index: None,
            arrival_s: time,
            service_start_s: time,
            departure_s: time,
            load_after: load.to_vec(),
            fuel_after_l: fuel,
            fuel_added_l: 0.,
            distance_from_previous_m: 0.,
            driving_from_previous_s: 0.,
            closure_wait_from_previous_s: 0.,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn wait_visit(
        &self,
        v: usize,
        at: usize,
        from: f64,
        until: f64,
        load: &[f64],
        fuel: Option<f64>,
    ) -> Visit {
        let mut w = self.visit_template(v, "driver_wait", at, from, load, fuel);
        w.departure_s = until;
        w
    }

    /// A break or daily rest at `at` from `from` until `until` (engine off).
    #[allow(clippy::too_many_arguments)]
    fn rest_visit(
        &self,
        v: usize,
        at: usize,
        from: f64,
        until: f64,
        load: &[f64],
        fuel: Option<f64>,
    ) -> Visit {
        let mut w = self.visit_template(v, "rest", at, from, load, fuel);
        w.departure_s = until;
        w
    }

    /// Consume litres, keeping the declared reserve.
    fn burn(f: &Fuel, tank: &mut Tank, litres: f64) -> bool {
        let left = tank.fuel - litres;
        if !litres.is_finite() || litres < -EPS || left + EPS < f.reserve_l {
            return false;
        }
        tank.fuel = left;
        tank.used += litres;
        true
    }

    /// Litres per metre at `load`, as `travel::Network::leg` before multipliers.
    fn fuel_rate(f: &Fuel, load: &[f64]) -> f64 {
        (f.litres_per_km
            + f.load_litres_per_km_per_unit
                .iter()
                .zip(load)
                .map(|(a, b)| a * b)
                .sum::<f64>())
            / 1000.
    }

    /// Litres to the closest usable station from `from`.
    fn fuel_to_station(&self, v: usize, from: usize, per_m: f64) -> f64 {
        self.net
            .stations(v)
            .iter()
            .map(|&s| self.dist(from, self.p.fuel_stations[s].location) * per_m)
            .fold(f64::INFINITY, f64::min)
    }

    /// The travel decision from `from` (ready at `t`) to `to`, without side
    /// effects. A fuel vehicle refuels first when the direct leg would breach
    /// the reserve, or when after the stop it could neither finish the route
    /// (estimate with margin) nor reach a station.
    #[allow(clippy::too_many_arguments)]
    fn way(
        &self,
        v: usize,
        from: usize,
        t: f64,
        to: usize,
        load: &[f64],
        tank: Option<&Tank>,
        look: Option<Look<'_>>,
    ) -> Result<Way, Fail> {
        let vehicle = &self.p.vehicles[v];
        let (leg, dep) = self
            .travel(v, from, to, t, load)
            .ok_or(Fail::Other("travel"))?;
        let (Some(f), Some(tk)) = (vehicle.fuel.as_ref(), tank) else {
            return Ok(Way::Direct(leg, dep));
        };
        let idle = f.idle_litres_per_hour / 3600.;
        let wait = if dep > t + EPS { dep - t } else { 0. };
        let after = tk.fuel - idle * wait - leg.fuel_l;
        let reachable = after + EPS >= f.reserve_l;
        let safe = reachable
            && look.is_none_or(|k| {
                let stay = Self::window_start(k.windows, leg.arrival_s)
                    .map_or(0., |s| s - leg.arrival_s)
                    + k.service;
                let left = after - idle * stay;
                left - 1.1 * k.rest + EPS >= f.reserve_l
                    || left - 1.05 * self.fuel_to_station(v, to, k.per_m) + EPS >= f.reserve_l
            });
        if safe {
            return Ok(Way::Direct(leg, dep));
        }
        match self.refuel_plan(v, from, t, to, load, tk.fuel) {
            Some(r) => Ok(Way::Station(r)),
            None if reachable => Ok(Way::Direct(leg, dep)),
            None => Err(Fail::Fuel),
        }
    }

    /// Travel from `from` (ready at `t`) to `to`, writing rests, driver waits
    /// and any refuelling stop to `trace`. Under rest rules, a step that would
    /// exceed a driving limit (a station detour included) is preceded by a
    /// break or daily rest here, as in the exact scheduler. Returns the leg
    /// into `to` and its departure.
    #[allow(clippy::too_many_arguments)]
    fn go(
        &self,
        v: usize,
        from: usize,
        t: f64,
        to: usize,
        load: &[f64],
        tank: &mut Option<Tank>,
        look: Option<Look<'_>>,
        dist: &mut f64,
        trace: &mut Option<&mut Vec<Visit>>,
        rest: &mut Option<crate::drivers::RestClock>,
        hops: u8,
    ) -> Result<(crate::travel::Leg, f64), Fail> {
        let vehicle = &self.p.vehicles[v];
        let veh = &self.vehs[v];
        let mut t = t;
        let mut way = self.way(v, from, t, to, load, tank.as_ref(), look)?;
        let mut split = false;
        if let (Some(rules), Some(clock)) = (veh.drivers.rest(0), rest.as_mut()) {
            let mut c = *clock;
            if way.drive(rules, &mut c, t) {
                *clock = c;
            } else if let Some(pause) = rules.pause_before(clock, way.driving()).flatten() {
                c = *clock;
                rules.credit(&mut c, pause);
                let rested = self.way(v, from, t + pause, to, load, tank.as_ref(), look)?;
                if rested.drive(rules, &mut c, t + pause) {
                    if let Some(tr) = trace.as_deref_mut() {
                        let fuel = tank.as_ref().map(|k| k.fuel);
                        tr.push(self.rest_visit(v, from, t, t + pause, load, fuel));
                    }
                    t += pause;
                    way = rested;
                    *clock = c;
                } else {
                    split = true;
                }
            } else {
                split = true;
            }
        }
        // No pause here makes the leg legal: split it at a rest area.
        if split {
            return self.via_rest_area(v, from, t, to, load, tank, look, dist, trace, rest, hops);
        }
        let r = match way {
            Way::Direct(leg, dep) => {
                if let (Some(f), Some(tk)) = (vehicle.fuel.as_ref(), tank.as_mut()) {
                    if dep > t + EPS {
                        if !Self::burn(f, tk, f.idle_litres_per_hour / 3600. * (dep - t)) {
                            return Err(Fail::Fuel);
                        }
                        if let Some(tr) = trace.as_deref_mut() {
                            tr.push(self.wait_visit(v, from, t, dep, load, Some(tk.fuel)));
                        }
                    }
                    if !Self::burn(f, tk, leg.fuel_l) {
                        return Err(Fail::Fuel);
                    }
                } else if dep > t + EPS {
                    if let Some(tr) = trace.as_deref_mut() {
                        tr.push(self.wait_visit(v, from, t, dep, load, None));
                    }
                }
                *dist += leg.distance_m;
                if *dist > veh.max_dist + EPS || leg.arrival_s > vehicle.shift.end_s + EPS {
                    return Err(Fail::Other("distance_or_shift"));
                }
                return Ok((leg, dep));
            }
            Way::Station(r) => r,
        };
        let (Some(f), Some(tk)) = (vehicle.fuel.as_ref(), tank.as_mut()) else {
            return Err(Fail::Other("station_without_fuel"));
        };
        let idle = f.idle_litres_per_hour / 3600.;
        let station = &self.p.fuel_stations[r.station];
        if r.dep1 > t + EPS {
            if !Self::burn(f, tk, idle * (r.dep1 - t)) {
                return Err(Fail::Fuel);
            }
            if let Some(tr) = trace.as_deref_mut() {
                tr.push(self.wait_visit(v, from, t, r.dep1, load, Some(tk.fuel)));
            }
        }
        if !Self::burn(f, tk, r.leg1.fuel_l)
            || !Self::burn(f, tk, idle * (r.start - r.leg1.arrival_s))
        {
            return Err(Fail::Fuel);
        }
        tk.fuel = f.tank_l;
        tk.added += r.added;
        if let Some(tr) = trace.as_deref_mut() {
            let mut x = self.visit_template(
                v,
                "refuel",
                station.location,
                r.leg1.arrival_s,
                load,
                Some(f.tank_l),
            );
            x.station_id = Some(station.id.clone());
            x.service_start_s = r.start;
            x.departure_s = r.finish;
            x.fuel_added_l = r.added;
            x.distance_from_previous_m = r.leg1.distance_m;
            x.driving_from_previous_s = r.leg1.driving_s;
            x.closure_wait_from_previous_s = r.leg1.closure_wait_s;
            tr.push(x);
        }
        if r.dep2 > r.finish + EPS {
            if !Self::burn(f, tk, idle * (r.dep2 - r.finish)) {
                return Err(Fail::Fuel);
            }
            if let Some(tr) = trace.as_deref_mut() {
                tr.push(self.wait_visit(
                    v,
                    station.location,
                    r.finish,
                    r.dep2,
                    load,
                    Some(tk.fuel),
                ));
            }
        }
        if !Self::burn(f, tk, r.leg2.fuel_l) {
            return Err(Fail::Fuel);
        }
        *dist += r.leg1.distance_m + r.leg2.distance_m;
        if *dist > veh.max_dist + EPS || r.leg2.arrival_s > vehicle.shift.end_s + EPS {
            return Err(Fail::Other("distance_or_shift"));
        }
        Ok((r.leg2, r.dep2))
    }

    /// A leg the rest rules forbid in one go even after a pause at `from`,
    /// split at a declared rest area: drive there (pausing first if needed),
    /// rest as the drive on requires (at least a break), then drive on. Of
    /// the `REST_AREA_CANDIDATES` areas with the least detour, the earliest
    /// arrival at `to` wins; `hops` bounds the areas on one leg.
    #[allow(clippy::too_many_arguments)]
    fn via_rest_area(
        &self,
        v: usize,
        from: usize,
        t: f64,
        to: usize,
        load: &[f64],
        tank: &mut Option<Tank>,
        look: Option<Look<'_>>,
        dist: &mut f64,
        trace: &mut Option<&mut Vec<Visit>>,
        rest: &mut Option<crate::drivers::RestClock>,
        hops: u8,
    ) -> Result<(crate::travel::Leg, f64), Fail> {
        let fail = Err(Fail::Other("rest_rules"));
        if hops == 0 || self.p.rest_areas.is_empty() || self.vehs[v].drivers.rest(0).is_none() {
            return fail;
        }
        let mut areas: Vec<(f64, usize)> = self
            .p
            .rest_areas
            .iter()
            .enumerate()
            .filter(|(_, a)| a.location != from && a.location != to)
            .map(|(i, a)| (self.dist(from, a.location) + self.dist(a.location, to), i))
            .filter(|(d, _)| d.is_finite())
            .collect();
        areas.sort_by(|a, b| a.0.total_cmp(&b.0));
        areas.truncate(REST_AREA_CANDIDATES);
        type Kept = (
            Option<Tank>,
            f64,
            Option<crate::drivers::RestClock>,
            Vec<Visit>,
            crate::travel::Leg,
            f64,
        );
        let mut best: Option<Kept> = None;
        for (_, i) in areas {
            let (mut tk, mut d, mut ck) = (*tank, *dist, *rest);
            let mut visits = Vec::new();
            let mut tr = trace.is_some().then_some(&mut visits);
            let Ok((leg, dep)) = self.rest_at_area(
                v,
                i,
                from,
                t,
                to,
                load,
                &mut tk,
                look,
                &mut d,
                &mut tr,
                &mut ck,
                hops - 1,
            ) else {
                continue;
            };
            if best
                .as_ref()
                .is_none_or(|b| leg.arrival_s < b.4.arrival_s - EPS)
            {
                best = Some((tk, d, ck, visits, leg, dep));
            }
        }
        let Some((tk, d, ck, visits, leg, dep)) = best else {
            return fail;
        };
        (*tank, *dist, *rest) = (tk, d, ck);
        if let Some(tr) = trace.as_deref_mut() {
            tr.extend(visits);
        }
        Ok((leg, dep))
    }

    /// `via_rest_area` through area `area`.
    #[allow(clippy::too_many_arguments)]
    fn rest_at_area(
        &self,
        v: usize,
        area: usize,
        from: usize,
        t: f64,
        to: usize,
        load: &[f64],
        tank: &mut Option<Tank>,
        look: Option<Look<'_>>,
        dist: &mut f64,
        trace: &mut Option<&mut Vec<Visit>>,
        rest: &mut Option<crate::drivers::RestClock>,
        hops: u8,
    ) -> Result<(crate::travel::Leg, f64), Fail> {
        let a = &self.p.rest_areas[area];
        let rules = self.vehs[v]
            .drivers
            .rest(0)
            .ok_or(Fail::Other("rest_rules"))?;
        let (leg, _) = self.go(
            v, from, t, a.location, load, tank, None, dist, trace, rest, hops,
        )?;
        let clock = rest.as_mut().ok_or(Fail::Other("rest_rules"))?;
        let arrival = leg.arrival_s;
        let on = self.way(v, a.location, arrival, to, load, tank.as_ref(), look)?;
        let pause = match rules.pause_before(clock, on.driving()) {
            Some(Some(p)) => p,
            Some(None) => rules.break_s,
            None if hops > 0 => rules.break_s,
            None => return Err(Fail::Other("rest_area_leg")),
        };
        if let Some(tr) = trace.as_deref_mut() {
            let fuel = tank.as_ref().map(|k| k.fuel);
            let mut x = self.rest_visit(v, a.location, arrival, arrival + pause, load, fuel);
            x.rest_area_id = Some(a.id.clone());
            x.distance_from_previous_m = leg.distance_m;
            x.driving_from_previous_s = leg.driving_s;
            x.closure_wait_from_previous_s = leg.closure_wait_s;
            tr.push(x);
        }
        rules.credit(clock, pause);
        self.go(
            v,
            a.location,
            arrival + pause,
            to,
            load,
            tank,
            look,
            dist,
            trace,
            rest,
            hops,
        )
    }

    /// The refuelling stop between `from` (ready at `t` holding `fuel`) and
    /// `to` with the earliest arrival at `to`. Mirrors the exact scheduler's
    /// station step: the `fuel_station_candidates` nearest stations by
    /// detour, a full refill after any parked wait, one station window and
    /// driver availability for the refuelling work.
    #[allow(clippy::too_many_arguments)]
    fn refuel_plan(
        &self,
        v: usize,
        from: usize,
        t: f64,
        to: usize,
        load: &[f64],
        fuel: f64,
    ) -> Option<Refuel> {
        let vehicle = &self.p.vehicles[v];
        let f = vehicle.fuel.as_ref()?;
        let veh = &self.vehs[v];
        let idle = f.idle_litres_per_hour / 3600.;
        let mut stations: Vec<_> = self
            .net
            .stations(v)
            .iter()
            .filter_map(|&s| {
                let at = self.p.fuel_stations[s].location;
                let (leg, dep) = self.travel(v, from, at, t, load)?;
                let fuel = fuel - idle * (dep - t).max(0.) - leg.fuel_l;
                // Unreachable low-detour stations must not exhaust the
                // candidate allowance before a reachable station is examined.
                (fuel + EPS >= f.reserve_l && leg.arrival_s <= vehicle.shift.end_s + EPS)
                    .then(|| (self.dist(from, at) + self.dist(at, to), s, leg, dep, fuel))
            })
            .collect();
        stations.sort_by(|a, b| a.0.total_cmp(&b.0));
        stations.truncate(self.p.config.fuel_station_candidates.max(1));
        let mut best: Option<Refuel> = None;
        for &(_, s, leg1, dep1, fuel1) in &stations {
            let station = &self.p.fuel_stations[s];
            let arrival = leg1.arrival_s;
            let mut slot: Option<(f64, f64, f64)> = None;
            for w in &station.windows {
                let earliest = arrival.max(w.start_s);
                let shifts = veh
                    .drivers
                    .calendar(0)
                    .iter()
                    .map(|c| earliest.max(c.start_s));
                for start in std::iter::once(earliest).chain(shifts) {
                    if slot.is_some_and(|(s0, _, _)| start >= s0 - EPS) {
                        continue;
                    }
                    let left = fuel1 - idle * (start - arrival);
                    if left + EPS < f.reserve_l {
                        continue;
                    }
                    let added = f.tank_l - left;
                    if added <= EPS {
                        continue;
                    }
                    let finish = start + station.setup_s + added / station.litres_per_second;
                    if finish > w.end_s + EPS
                        || finish > vehicle.shift.end_s + EPS
                        || !veh.drivers.available(0, start, finish)
                    {
                        continue;
                    }
                    slot = Some((start, finish, added));
                }
            }
            let Some((start, finish, added)) = slot else {
                continue;
            };
            let Some((leg2, dep2)) = self.travel(v, station.location, to, finish, load) else {
                continue;
            };
            let wait2 = if dep2 > finish + EPS {
                dep2 - finish
            } else {
                0.
            };
            if f.tank_l - idle * wait2 - leg2.fuel_l + EPS < f.reserve_l {
                continue;
            }
            if best
                .as_ref()
                .is_none_or(|b| leg2.arrival_s < b.leg2.arrival_s - EPS)
            {
                best = Some(Refuel {
                    station: s,
                    leg1,
                    dep1,
                    start,
                    finish,
                    added,
                    leg2,
                    dep2,
                });
            }
        }
        best
    }

    /// Greedy earliest-label replay. `floors` raises pickup service starts.
    fn sim(
        &self,
        v: usize,
        seq: &[Stop],
        sc: &mut Scratch,
        floors: &[(u32, f64)],
        mut rec: Option<&mut Cache>,
        mut trace: Option<&mut Vec<Visit>>,
    ) -> Result<Outcome, Fail> {
        let vehicle = &self.p.vehicles[v];
        let veh = &self.vehs[v];
        let dims = self.dims;
        if seq.is_empty() && veh.locked.is_empty() {
            if let Some(c) = rec.as_deref_mut() {
                let t0 = vehicle.shift.start_s;
                c.loc = vec![vehicle.start, vehicle.end];
                c.arr = vec![t0, t0];
                c.st = vec![t0, t0];
                c.dep = vec![t0, t0];
                c.load = vec![[0.; MAXD]; 2];
                c.gmask = vec![0; 2];
                c.cmask = vec![0; 2];
                c.latest = vec![f64::INFINITY, vehicle.shift.end_s.min(t0 + veh.max_dur)];
                c.wait_after = vec![0.; 2];
                c.edge_d = vec![self.dist(vehicle.start, vehicle.end)];
                c.edge_t = vec![self.tlb(vehicle.start, vehicle.end)];
                c.cum_d = vec![0., c.edge_d[0]];
                c.peak = vec![[0.; MAXD]; 2];
                c.dist = 0.;
            }
            return Ok(Outcome {
                cost: 0.,
                fuel_used: 0.,
                fuel_added: 0.,
            });
        }
        if seq.len() > veh.max_stops || veh.locked.len() > seq.len() {
            return Err(Fail::Other("max_stops_or_locked_len"));
        }
        if veh.locked.iter().zip(seq).any(|(a, b)| a != b) {
            return Err(Fail::Other("locked_prefix"));
        }
        sc.reset();
        self.split_trips(v, seq, sc)?;
        let mut load = [0.; MAXD];
        let mut groups = [0.; 3];
        let mut classes = [0u32; 64];
        let mut cmask = 0u64;
        let t0 = vehicle.shift.start_s;
        for s in seq {
            let (slot, fresh) = sc.slot_of(s.job);
            if !fresh {
                continue;
            }
            let job = &self.jobs[s.job as usize];
            let later = veh.reload.is_some() && !job.onboard && sc.trip[s.job as usize] > 0;
            if job.has_initial && !later {
                sc.own[slot] = job.initial;
                for (l, x) in load.iter_mut().zip(&job.initial).take(dims) {
                    *l += x;
                }
                if let (Some(seat), Some(g)) = (self.seats, job.group) {
                    groups[g] += job.initial[seat];
                }
                if let Some((class, dim)) = job.cargo {
                    if job.initial[dim] > EPS {
                        if (veh.no_mixed_classes && cmask & !(1u64 << class) != 0)
                            || cmask & self.conflicts[class] != 0
                        {
                            return Err(Fail::Other("initial_cargo_conflict"));
                        }
                        classes[class] += 1;
                        cmask |= 1 << class;
                        sc.cargo_on[slot] = true;
                    }
                }
            }
            if let Some(e) = &job.exposure {
                if !e.carry.is_empty() {
                    for &(q, at, origin) in &e.carry {
                        sc.batches.push((slot as u32, q, at, origin));
                    }
                } else if job.initial[e.dim] > EPS {
                    sc.batches.push((slot as u32, job.initial[e.dim], t0, 0.));
                }
            }
        }
        for &(job, f) in floors {
            if let Some(slot) = sc.existing(job) {
                sc.floor[slot] = f;
            }
        }
        let gmask = |groups: &[f64; 3]| -> u8 {
            let mut m = 0;
            for (g, &x) in groups.iter().enumerate() {
                if x > EPS {
                    m |= 1 << g;
                }
            }
            m
        };
        let check = |load: &[f64; MAXD], groups: &[f64; 3]| -> bool {
            if load
                .iter()
                .zip(&veh.cap)
                .take(dims)
                .any(|(l, c)| *l < -EPS || *l > c + EPS)
            {
                return false;
            }
            !(veh.no_mixed_passengers && groups.iter().filter(|x| **x > EPS).count() > 1)
        };
        if !check(&load, &groups) {
            return Err(Fail::Other("initial_capacity"));
        }
        let mut places = 0usize;
        if veh.max_places.is_some() {
            sc.place_stamp = sc.place_stamp.wrapping_add(1);
            for &l in &vehicle.visited_locations {
                if sc.place_mark[l] != sc.place_stamp {
                    sc.place_mark[l] = sc.place_stamp;
                    places += 1;
                }
            }
        }
        if let Some(c) = rec.as_deref_mut() {
            c.loc.clear();
            c.arr.clear();
            c.st.clear();
            c.dep.clear();
            c.load.clear();
            c.gmask.clear();
            c.cmask.clear();
            c.loc.push(vehicle.start);
            c.arr.push(t0);
            c.st.push(t0);
            c.dep.push(t0);
            c.load.push(load);
            c.gmask.push(gmask(&groups));
            c.cmask.push(cmask);
        }
        let mut tank = vehicle.fuel.as_ref().map(|f| Tank {
            fuel: f.initial_l,
            used: 0.,
            added: 0.,
        });
        if let Some(tr) = trace.as_deref_mut() {
            tr.clear();
            tr.push(self.visit_template(
                v,
                "start",
                vehicle.start,
                t0,
                &load[..dims],
                tank.map(|k| k.fuel),
            ));
        }
        sc.rest.clear();
        if let Some(f) = vehicle.fuel.as_ref().filter(|_| !sc.fuel_strict) {
            // Litres needed after each stop to finish without refuelling: base
            // distances at the carried load plus idle burn in later services.
            // Waits and travel multipliers are excluded; the lookahead keeps
            // a margin and a strict retry keeps a station in reach.
            let idle = f.idle_litres_per_hour / 3600.;
            let mut carried = load;
            for (i, s) in seq.iter().enumerate() {
                let a = &self.jobs[s.job as usize].acts[s.act as usize];
                for (c, l) in carried.iter_mut().zip(&a.load).take(dims) {
                    *c += l;
                }
                let (next, service) = seq.get(i + 1).map_or((vehicle.end, 0.), |n| {
                    let (l, service, _) = self.site(*n);
                    (l, service)
                });
                sc.rest.push(
                    self.dist(self.site(*s).0, next) * Self::fuel_rate(f, &carried[..dims])
                        + idle * service,
                );
            }
            for i in (0..sc.rest.len().saturating_sub(1)).rev() {
                sc.rest[i] += sc.rest[i + 1];
            }
        }
        let mut t = t0;
        let mut loc = vehicle.start;
        let mut dist = 0.;
        let mut clock = veh.drivers.rest(0).map(crate::drivers::RestRules::clock);
        let mut first_start = None;
        let mut first_arrival_wait = 0.;
        let mut next_trip = 0;
        for (i, s) in seq.iter().enumerate() {
            if let Some((rloc, rservice, _)) =
                veh.reload.filter(|_| sc.starts.get(next_trip) == Some(&i))
            {
                next_trip += 1;
                let (leg, _) = self.go(
                    v,
                    loc,
                    t,
                    rloc,
                    &load[..dims],
                    &mut tank,
                    None,
                    &mut dist,
                    &mut trace,
                    &mut clock,
                    REST_AREA_HOPS,
                )?;
                let arr = leg.arrival_s;
                let start = veh
                    .drivers
                    .work_start(0, arr, rservice, vehicle.shift.end_s)
                    .ok_or(Fail::Other("reload_driver"))?;
                let finish = start + rservice;
                if finish > vehicle.shift.end_s + EPS {
                    return Err(Fail::Other("reload_shift"));
                }
                if let (Some(f), Some(tk)) = (vehicle.fuel.as_ref(), tank.as_mut()) {
                    if !Self::burn(f, tk, f.idle_litres_per_hour / 3600. * (finish - arr)) {
                        return Err(Fail::Fuel);
                    }
                }
                for slot in 0..sc.jobs.len() {
                    let j = sc.jobs[slot] as usize;
                    let job = &self.jobs[j];
                    if job.has_initial && !job.onboard && sc.trip[j] as usize == next_trip {
                        sc.own[slot] = job.initial;
                        for (l, x) in load.iter_mut().zip(&job.initial).take(dims) {
                            *l += x;
                        }
                    }
                }
                if !check(&load, &groups) {
                    return Err(Fail::Other("reload_capacity"));
                }
                if let Some(tr) = trace.as_deref_mut() {
                    let mut x = self.visit_template(
                        v,
                        "reload",
                        rloc,
                        arr,
                        &load[..dims],
                        tank.map(|k| k.fuel),
                    );
                    x.service_start_s = start;
                    x.departure_s = finish;
                    x.distance_from_previous_m = leg.distance_m;
                    x.driving_from_previous_s = leg.driving_s;
                    x.closure_wait_from_previous_s = leg.closure_wait_s;
                    tr.push(x);
                }
                t = finish;
                loc = rloc;
            }
            let job = &self.jobs[s.job as usize];
            let a = &job.acts[s.act as usize];
            if (a.alts.is_empty() && s.place != 0)
                || (!a.alts.is_empty() && a.alts.get(s.place as usize).is_none_or(|x| !x.allows(v)))
            {
                return Err(Fail::Other("place"));
            }
            let (aloc, aservice, awindows) = self.site(*s);
            let slot = sc.existing(s.job).expect("member");
            let bit = 1u32 << s.act;
            if sc.seen[slot] & bit != 0 {
                return Err(Fail::Other("duplicate"));
            }
            for [x, y] in &job.edges {
                if *y == s.act as usize && sc.seen[slot] & (1u32 << *x) == 0 {
                    return Err(Fail::Other("precedence"));
                }
            }
            sc.seen[slot] |= bit;
            let look = vehicle.fuel.as_ref().map(|f| {
                let mut leaving = load;
                for (x, l) in leaving.iter_mut().zip(&a.load).take(dims) {
                    *x += l;
                }
                Look {
                    windows: awindows,
                    service: aservice,
                    rest: sc.rest.get(i).copied().unwrap_or(f64::INFINITY),
                    per_m: Self::fuel_rate(f, &leaving[..dims]),
                }
            });
            let (leg, _) = self.go(
                v,
                loc,
                t,
                aloc,
                &load[..dims],
                &mut tank,
                look,
                &mut dist,
                &mut trace,
                &mut clock,
                REST_AREA_HOPS,
            )?;
            let arr = leg.arrival_s;
            let floor = if a.kind == ActivityKind::Pickup {
                sc.floor[slot]
            } else {
                0.
            };
            let mut chosen: Option<(f64, f64)> = None;
            for &(ws, we) in awindows {
                let earliest = arr.max(ws).max(floor);
                if earliest > we + EPS {
                    continue;
                }
                let Some(start) = veh.drivers.work_start(0, earliest, aservice, we) else {
                    continue;
                };
                if start > we + EPS {
                    continue;
                }
                let finish = start + aservice;
                if finish > vehicle.shift.end_s + EPS {
                    continue;
                }
                if chosen.is_none_or(|(st, _)| start < st) {
                    chosen = Some((start, finish));
                }
            }
            let (start, finish) = chosen.ok_or(Fail::Other("window_or_driver"))?;
            if let (Some(rules), Some(c)) = (veh.drivers.rest(0), clock.as_mut()) {
                if rules.waiting_counts_as_rest {
                    rules.credit(c, start - arr);
                }
            }
            if let (Some(f), Some(tk)) = (vehicle.fuel.as_ref(), tank.as_mut()) {
                // The engine idles from arrival through service.
                if !Self::burn(f, tk, f.idle_litres_per_hour / 3600. * (finish - arr)) {
                    return Err(Fail::Fuel);
                }
            }
            if first_start.is_none() {
                first_start = Some(start);
                first_arrival_wait = start - arr;
            }
            if let Some(limit) = job.ride {
                if a.kind == ActivityKind::Delivery {
                    let d = sc.ride_dep[slot];
                    if d.is_nan() {
                        return Err(Fail::Other("ride_pair"));
                    }
                    sc.ride_dep[slot] = f64::NAN;
                    if start < d - EPS {
                        return Err(Fail::Other("ride_order"));
                    }
                    if start - d > limit + EPS {
                        // Delay the pickup by exactly the excess ride time.
                        let pickup_start = sc.pick_start[slot];
                        return Err(Fail::Ride(s.job, pickup_start + (start - d - limit)));
                    }
                } else if a.kind == ActivityKind::Pickup {
                    sc.ride_dep[slot] = finish;
                    sc.pick_start[slot] = start;
                }
            }
            let mut own = sc.own[slot];
            for d in 0..dims {
                own[d] += a.load[d];
                load[d] += a.load[d];
                if own[d] < -EPS {
                    return Err(Fail::Other("own_load"));
                }
            }
            sc.own[slot] = own;
            if let Some((class, dim)) = job.cargo {
                let active = own[dim] > EPS;
                if active != sc.cargo_on[slot] {
                    if active {
                        if (veh.no_mixed_classes && cmask & !(1u64 << class) != 0)
                            || cmask & self.conflicts[class] != 0
                        {
                            return Err(Fail::Other("cargo_conflict"));
                        }
                        classes[class] += 1;
                        cmask |= 1 << class;
                    } else {
                        classes[class] -= 1;
                        if classes[class] == 0 {
                            cmask &= !(1u64 << class);
                        }
                    }
                    sc.cargo_on[slot] = active;
                }
            }
            if let (Some(seat), Some(g)) = (self.seats, job.group) {
                groups[g] += a.load[seat];
            }
            if !check(&load, &groups) {
                return Err(Fail::Other("capacity_or_mixing"));
            }
            if let Some(e) = &job.exposure {
                let change = a.load[e.dim];
                if change > EPS {
                    sc.batches.push((slot as u32, change, start, dist));
                } else if change < -EPS {
                    let mut remaining = -change;
                    let mut idx = 0;
                    while remaining > EPS {
                        while idx < sc.batches.len() && sc.batches[idx].0 != slot as u32 {
                            idx += 1;
                        }
                        if idx >= sc.batches.len() {
                            return Err(Fail::Other("exposure_fifo"));
                        }
                        let (_, q, at, origin) = sc.batches[idx];
                        if dist - origin > e.max_d + EPS {
                            return Err(Fail::Other("exposure_distance"));
                        }
                        if finish - at > e.max_t + EPS {
                            return Err(Fail::Exposure(s.job, at + (finish - at - e.max_t)));
                        }
                        let take = remaining.min(q);
                        remaining -= take;
                        if q - take <= EPS {
                            sc.batches.remove(idx);
                        } else {
                            sc.batches[idx].1 = q - take;
                            idx += 1;
                        }
                    }
                }
            }
            if let Some(limit) = veh.max_places {
                if sc.place_mark[aloc] != sc.place_stamp {
                    sc.place_mark[aloc] = sc.place_stamp;
                    places += 1;
                    if places > limit {
                        return Err(Fail::Other("max_places"));
                    }
                }
            }
            if let Some(c) = rec.as_deref_mut() {
                c.loc.push(aloc);
                c.arr.push(arr);
                c.st.push(start);
                c.dep.push(finish);
                c.load.push(load);
                c.gmask.push(gmask(&groups));
                c.cmask.push(cmask);
            }
            if let Some(tr) = trace.as_deref_mut() {
                let src = &self.p.jobs[s.job as usize];
                let mut x = self.visit_template(
                    v,
                    "activity",
                    aloc,
                    arr,
                    &load[..dims],
                    tank.map(|k| k.fuel),
                );
                x.job_id = Some(src.id.clone());
                x.activity_id = Some(src.activities[s.act as usize].id.clone());
                x.place_index = Some(s.place as usize);
                x.service_start_s = start;
                x.departure_s = finish;
                x.distance_from_previous_m = leg.distance_m;
                x.driving_from_previous_s = leg.driving_s;
                x.closure_wait_from_previous_s = leg.closure_wait_s;
                tr.push(x);
            }
            t = finish;
            loc = aloc;
        }
        let (leg, _) = self.go(
            v,
            loc,
            t,
            vehicle.end,
            &load[..dims],
            &mut tank,
            None,
            &mut dist,
            &mut trace,
            &mut clock,
            REST_AREA_HOPS,
        )?;
        let arr = leg.arrival_s;
        if let Some(tr) = trace {
            let mut x = self.visit_template(
                v,
                "end",
                vehicle.end,
                arr,
                &load[..dims],
                tank.map(|k| k.fuel),
            );
            x.distance_from_previous_m = leg.distance_m;
            x.driving_from_previous_s = leg.driving_s;
            x.closure_wait_from_previous_s = leg.closure_wait_s;
            tr.push(x);
        }
        if dist > veh.max_dist + EPS || arr > vehicle.shift.end_s + EPS {
            return Err(Fail::Other("return_distance_or_shift"));
        }
        if arr - t0 > veh.max_dur + EPS {
            return Err(Fail::Other("route_duration"));
        }
        if load[..dims].iter().any(|x| x.abs() > 1e-6) {
            return Err(Fail::Other("end_load"));
        }
        let _ = (first_start, first_arrival_wait);
        let o = &veh.rates;
        let (fuel_used, fuel_added) = tank.map_or((0., 0.), |k| (k.used, k.added));
        let cost = dist * o.per_distance_m
            + (arr - t0) * o.per_duration_s
            + fuel_used * o.per_fuel_l
            + o.per_vehicle;
        if let Some(c) = rec {
            c.loc.push(vehicle.end);
            c.arr.push(arr);
            c.st.push(arr);
            c.dep.push(arr);
            c.load.push(load);
            c.gmask.push(gmask(&groups));
            c.cmask.push(cmask);
            c.dist = dist;
            self.finish_cache(v, seq, c);
        }
        Ok(Outcome {
            cost,
            fuel_used,
            fuel_added,
        })
    }

    /// Trips of a reload vehicle's sequence (after `Scratch::reset`): each
    /// trip loads the depot goods of the following jobs, in order, while they
    /// fit with everything already on board; the first that does not opens
    /// the next trip with a reload before its first stop. Loads depend on the
    /// sequence only, so the split precedes timing (fuel burn depends on load).
    /// Without depot loading at the start, the first trip carries none.
    fn split_trips(&self, v: usize, seq: &[Stop], sc: &mut Scratch) -> Result<(), Fail> {
        let veh = &self.vehs[v];
        let Some((_, _, max_trips)) = veh.reload else {
            return Ok(());
        };
        let dims = self.dims;
        let fits = |x: &[f64; MAXD]| {
            x.iter()
                .zip(&veh.cap)
                .take(dims)
                .all(|(l, c)| *l <= c + EPS)
        };
        let mut cur = [0.; MAXD];
        for s in seq {
            let job = &self.jobs[s.job as usize];
            let j = s.job as usize;
            if sc.trip_mark[j] != sc.stamp {
                sc.trip_mark[j] = sc.stamp;
                sc.trip[j] = u16::MAX;
                // Goods on board, and depot goods that load at the start only,
                // ride from the start.
                if job.has_initial && (job.onboard || job.start_only) {
                    if !job.onboard && !veh.depot_loading {
                        return Err(Fail::Other("reload_start_only"));
                    }
                    sc.trip[j] = 0;
                    for (c, x) in cur.iter_mut().zip(&job.initial).take(dims) {
                        *c += x;
                    }
                }
            }
        }
        if let Some(forced) = &sc.forced {
            // A plan's own reload points: each job's goods load when the trip of
            // its first stop starts; the replay checks every load.
            sc.starts
                .extend(forced.iter().copied().filter(|&k| k < seq.len()));
            sc.starts.sort_unstable();
            sc.starts.dedup();
            if sc.starts.len() >= max_trips {
                return Err(Fail::Other("reload_trips"));
            }
            for (k, s) in seq.iter().enumerate() {
                let j = s.job as usize;
                if self.jobs[j].has_initial && sc.trip[j] == u16::MAX {
                    let trip = sc.starts.partition_point(|&x| x <= k);
                    if trip == 0 && !veh.depot_loading {
                        return Err(Fail::Other("reload_start"));
                    }
                    sc.trip[j] = trip as u16;
                }
            }
            return Ok(());
        }
        let mut peak = cur;
        let mut trip = 0usize;
        for (k, s) in seq.iter().enumerate() {
            let j = s.job as usize;
            let job = &self.jobs[j];
            if job.has_initial && sc.trip[j] == u16::MAX {
                let mut grown = peak;
                for (g, x) in grown.iter_mut().zip(&job.initial).take(dims) {
                    *g += x;
                }
                if (trip == 0 && !veh.depot_loading) || !fits(&grown) {
                    trip += 1;
                    if trip >= max_trips || trip >= u16::MAX as usize {
                        return Err(Fail::Other("reload_trips"));
                    }
                    sc.starts.push(k);
                    grown = cur;
                    for (g, x) in grown.iter_mut().zip(&job.initial).take(dims) {
                        *g += x;
                    }
                    if !fits(&grown) {
                        return Err(Fail::Other("reload_capacity"));
                    }
                }
                peak = grown;
                for (c, x) in cur.iter_mut().zip(&job.initial).take(dims) {
                    *c += x;
                }
                sc.trip[j] = trip as u16;
            }
            let a = &job.acts[s.act as usize];
            for d in 0..dims {
                cur[d] += a.load[d];
                peak[d] = peak[d].max(cur[d]);
            }
        }
        Ok(())
    }

    /// `sim` for an exact-screen vehicle when every job is plain (see
    /// `Ctx::plain_jobs`): static travel, no fuel, rest rules, driver
    /// calendars, place limits, floors, cargo classes or passenger groups.
    /// The same checks in the same order, without the general step machinery,
    /// recording each leg for the screening cache as it goes.
    fn sim_plain(
        &self,
        v: usize,
        seq: &[Stop],
        sc: &mut Scratch,
        mut rec: Option<&mut Cache>,
    ) -> Result<Outcome, Fail> {
        let vehicle = &self.p.vehicles[v];
        let veh = &self.vehs[v];
        let dims = self.dims;
        if seq.is_empty() && veh.locked.is_empty() {
            return self.sim(v, seq, sc, &[], rec, None);
        }
        if seq.len() > veh.max_stops || veh.locked.len() > seq.len() {
            return Err(Fail::Other("max_stops_or_locked_len"));
        }
        if veh.locked.iter().zip(seq).any(|(a, b)| a != b) {
            return Err(Fail::Other("locked_prefix"));
        }
        sc.reset();
        let mut load = [0.; MAXD];
        for s in seq {
            let (slot, fresh) = sc.slot_of(s.job);
            let job = &self.jobs[s.job as usize];
            if fresh && job.has_initial {
                sc.own[slot] = job.initial;
                for (l, x) in load.iter_mut().zip(&job.initial).take(dims) {
                    *l += x;
                }
            }
        }
        let fits = |load: &[f64; MAXD]| {
            load.iter()
                .zip(&veh.cap)
                .take(dims)
                .all(|(l, c)| *l >= -EPS && *l <= c + EPS)
        };
        if !fits(&load) {
            return Err(Fail::Other("initial_capacity"));
        }
        let t0 = vehicle.shift.start_s;
        if let Some(c) = rec.as_deref_mut() {
            for x in [
                &mut c.arr,
                &mut c.st,
                &mut c.dep,
                &mut c.edge_d,
                &mut c.edge_t,
            ] {
                x.clear();
            }
            c.loc.clear();
            c.load.clear();
            c.gmask.clear();
            c.cmask.clear();
            c.loc.push(vehicle.start);
            c.arr.push(t0);
            c.st.push(t0);
            c.dep.push(t0);
            c.load.push(load);
            c.gmask.push(0);
            c.cmask.push(0);
        }
        // A static leg as `Network::leg` gives it, then `go`'s limits.
        // Returns the leg's distance, its screening time bound and arrival.
        let leg = |from: usize, to: usize, dist: &mut f64, t: f64| -> Result<[f64; 3], Fail> {
            let (d, time) = match self.net.base(from, to) {
                Some((d, time)) if d.is_finite() && time.is_finite() => {
                    if from == to {
                        (0., 0.)
                    } else {
                        (d, time)
                    }
                }
                _ => return Err(Fail::Other("travel")),
            };
            let arrival = t + time;
            if !arrival.is_finite() {
                return Err(Fail::Other("travel"));
            }
            *dist += d;
            if *dist > veh.max_dist + EPS || arrival > vehicle.shift.end_s + EPS {
                return Err(Fail::Other("distance_or_shift"));
            }
            Ok([d, time * self.factor, arrival])
        };
        let mut t = t0;
        let mut loc = vehicle.start;
        let mut dist = 0.;
        for s in seq {
            let job = &self.jobs[s.job as usize];
            let a = &job.acts[s.act as usize];
            if (a.alts.is_empty() && s.place != 0)
                || (!a.alts.is_empty() && a.alts.get(s.place as usize).is_none_or(|x| !x.allows(v)))
            {
                return Err(Fail::Other("place"));
            }
            let (aloc, aservice, awindows) = self.site(*s);
            let slot = sc.existing(s.job).expect("member");
            let bit = 1u32 << s.act;
            if sc.seen[slot] & bit != 0 {
                return Err(Fail::Other("duplicate"));
            }
            for [x, y] in &job.edges {
                if *y == s.act as usize && sc.seen[slot] & (1u32 << *x) == 0 {
                    return Err(Fail::Other("precedence"));
                }
            }
            sc.seen[slot] |= bit;
            let [d, bound, arr] = leg(loc, aloc, &mut dist, t)?;
            let mut chosen: Option<(f64, f64)> = None;
            for &(ws, we) in awindows {
                let start = arr.max(ws).max(0.);
                if start > we + EPS {
                    continue;
                }
                let finish = start + aservice;
                if finish > vehicle.shift.end_s + EPS {
                    continue;
                }
                if chosen.is_none_or(|(st, _)| start < st) {
                    chosen = Some((start, finish));
                }
            }
            let (start, finish) = chosen.ok_or(Fail::Other("window_or_driver"))?;
            let mut own = sc.own[slot];
            for d in 0..dims {
                own[d] += a.load[d];
                load[d] += a.load[d];
                if own[d] < -EPS {
                    return Err(Fail::Other("own_load"));
                }
            }
            sc.own[slot] = own;
            if !fits(&load) {
                return Err(Fail::Other("capacity_or_mixing"));
            }
            if let Some(c) = rec.as_deref_mut() {
                c.edge_d.push(d);
                c.edge_t.push(bound);
                c.loc.push(aloc);
                c.arr.push(arr);
                c.st.push(start);
                c.dep.push(finish);
                c.load.push(load);
                c.gmask.push(0);
                c.cmask.push(0);
            }
            t = finish;
            loc = aloc;
        }
        let [d, bound, arr] = leg(loc, vehicle.end, &mut dist, t)?;
        if dist > veh.max_dist + EPS || arr > vehicle.shift.end_s + EPS {
            return Err(Fail::Other("return_distance_or_shift"));
        }
        if arr - t0 > veh.max_dur + EPS {
            return Err(Fail::Other("route_duration"));
        }
        if load[..dims].iter().any(|x| x.abs() > 1e-6) {
            return Err(Fail::Other("end_load"));
        }
        let o = &veh.rates;
        let cost = dist * o.per_distance_m + (arr - t0) * o.per_duration_s + o.per_vehicle;
        if let Some(c) = rec {
            c.edge_d.push(d);
            c.edge_t.push(bound);
            c.loc.push(vehicle.end);
            c.arr.push(arr);
            c.st.push(arr);
            c.dep.push(arr);
            c.load.push(load);
            c.gmask.push(0);
            c.cmask.push(0);
            c.dist = dist;
            self.finish_cache_edges(v, seq, c);
        }
        Ok(Outcome {
            cost,
            fuel_used: 0.,
            fuel_added: 0.,
        })
    }

    /// Exact replay with minimal pickup delays. A ride or cargo-lifetime excess
    /// is repaired by starting that pickup later by exactly the excess; delays
    /// only move service later, so the loop is monotone and ends on success,
    /// a window/shift/driver violation or a repeated floor. A fuel dead end is
    /// retried once keeping a station within reach after every stop.
    fn timed(
        &self,
        v: usize,
        seq: &[Stop],
        sc: &mut Scratch,
        mut rec: Option<&mut Cache>,
        mut trace: Option<&mut Vec<Visit>>,
    ) -> Result<Outcome, Fail> {
        if trace.is_none() && self.plain_jobs && self.vehs[v].screen_exact {
            return self.sim_plain(v, seq, sc, rec);
        }
        let mut floors: Vec<(u32, f64)> = Vec::new();
        sc.fuel_strict = false;
        for _ in 0..12 {
            match self.sim(
                v,
                seq,
                sc,
                &floors,
                rec.as_deref_mut(),
                trace.as_deref_mut(),
            ) {
                Ok(o) => return Ok(o),
                Err(Fail::Ride(job, floor)) | Err(Fail::Exposure(job, floor)) => {
                    match floors.iter_mut().find(|(j, _)| *j == job) {
                        Some(entry) if floor > entry.1 + 1e-9 => entry.1 = floor,
                        Some(_) => return Err(Fail::Other("delay_stalled")),
                        None => floors.push((job, floor)),
                    }
                }
                Err(Fail::Fuel) if !sc.fuel_strict => sc.fuel_strict = true,
                Err(other) => return Err(other),
            }
        }
        Err(Fail::Other("delay_rounds"))
    }

    fn exact(&mut self, v: usize, seq: &[Stop]) -> Option<Route> {
        self.fallbacks += 1;
        let stops: Vec<StopRef> = seq
            .iter()
            .map(|s| StopRef {
                job: s.job as usize,
                activity: s.act as usize,
            })
            .collect();
        schedule(self.p, &self.net, v, &stops, None).ok()
    }

    fn eval(&mut self, v: usize, seq: &[Stop], sc: &mut Scratch) -> Option<f64> {
        self.evaluations += 1;
        if self.vehs[v].exact_only && !(seq.is_empty() && self.vehs[v].locked.is_empty()) {
            return self
                .exact(v, seq)
                .map(|r| r.objective_cost + self.away(v, seq));
        }
        match self.timed(v, seq, sc, None, None) {
            Ok(o) => Some(o.cost + self.away(v, seq)),
            Err(Fail::Fuel) => {
                self.fuel_misses += 1;
                None
            }
            Err(_) => None,
        }
    }

    fn record(
        &mut self,
        v: usize,
        seq: &[Stop],
        sc: &mut Scratch,
        cache: &mut Cache,
    ) -> Option<f64> {
        let exact = self.vehs[v].exact_only && !(seq.is_empty() && self.vehs[v].locked.is_empty());
        if !exact {
            match self.timed(v, seq, sc, Some(cache), None) {
                Ok(o) => return Some(o.cost + self.away(v, seq)),
                // An incumbent fuel route may need refuelling the greedy
                // replay does not find; the exact station search decides.
                Err(_) if self.p.vehicles[v].fuel.is_some() && !seq.is_empty() => {}
                Err(_) => return None,
            }
        }
        let route = self.exact(v, seq)?;
        self.cache_from_route(v, seq, &route, cache);
        Some(route.objective_cost + self.away(v, seq))
    }

    /// Publishable route timed by the kernel itself; the independent verifier
    /// checks every published leg, wait, service and resource.
    fn emit(&mut self, v: usize, seq: &[Stop], sc: &mut Scratch) -> Option<Route> {
        if self.vehs[v].exact_only {
            return self.exact(v, seq);
        }
        let mut visits = Vec::new();
        let outcome = self.timed(v, seq, sc, None, Some(&mut visits)).ok()?;
        let distance_m: f64 = visits.iter().map(|x| x.distance_from_previous_m).sum();
        let start = visits.first()?.departure_s;
        let end = visits.last()?.arrival_s;
        let stops = seq
            .iter()
            .map(|s| StopRef {
                job: s.job as usize,
                activity: s.act as usize,
            })
            .collect();
        Some(Route {
            vehicle_id: self.p.vehicles[v].id.clone(),
            stops,
            visits,
            distance_m,
            duration_s: end - start,
            fuel_used_l: outcome.fuel_used,
            fuel_added_l: outcome.fuel_added,
            objective_cost: outcome.cost,
        })
    }

    /// Screening arrays for a route scheduled by the exact scheduler.
    fn cache_from_route(&self, v: usize, seq: &[Stop], route: &Route, c: &mut Cache) {
        let vehicle = &self.p.vehicles[v];
        let dims = self.dims;
        c.loc.clear();
        c.arr.clear();
        c.st.clear();
        c.dep.clear();
        c.load.clear();
        c.gmask.clear();
        c.cmask.clear();
        // Occupancy is time independent; times come from the scheduled visits.
        let mut load = [0.; MAXD];
        let mut groups = [0.; 3];
        let mut active: Vec<(u32, bool, [f64; MAXD])> = Vec::new();
        let mut classes = [0u32; 64];
        let mut cmask = 0u64;
        for s in seq {
            if active.iter().any(|x| x.0 == s.job) {
                continue;
            }
            let job = &self.jobs[s.job as usize];
            let mut on = false;
            if job.has_initial {
                for (l, x) in load.iter_mut().zip(&job.initial).take(dims) {
                    *l += x;
                }
                if let (Some(seat), Some(g)) = (self.seats, job.group) {
                    groups[g] += job.initial[seat];
                }
                if let Some((class, dim)) = job.cargo {
                    if job.initial[dim] > EPS {
                        classes[class] += 1;
                        cmask |= 1 << class;
                        on = true;
                    }
                }
            }
            active.push((s.job, on, job.initial));
        }
        let gm = |groups: &[f64; 3]| -> u8 {
            let mut m = 0;
            for (g, &x) in groups.iter().enumerate() {
                if x > EPS {
                    m |= 1 << g;
                }
            }
            m
        };
        let activity_visits: Vec<&Visit> = route
            .visits
            .iter()
            .filter(|x| x.kind == "activity")
            .collect();
        let start = route
            .visits
            .first()
            .map_or(vehicle.shift.start_s, |x| x.departure_s);
        c.loc.push(vehicle.start);
        c.arr.push(start);
        c.st.push(start);
        c.dep.push(start);
        c.load.push(load);
        c.gmask.push(gm(&groups));
        c.cmask.push(cmask);
        for (k, s) in seq.iter().enumerate() {
            let job = &self.jobs[s.job as usize];
            let a = &job.acts[s.act as usize];
            let entry = active.iter_mut().find(|x| x.0 == s.job).expect("member");
            for (d, l) in load.iter_mut().enumerate().take(dims) {
                entry.2[d] += a.load[d];
                *l += a.load[d];
            }
            if let Some((class, dim)) = job.cargo {
                let now = entry.2[dim] > EPS;
                if now != entry.1 {
                    if now {
                        classes[class] += 1;
                        cmask |= 1 << class;
                    } else {
                        classes[class] -= 1;
                        if classes[class] == 0 {
                            cmask &= !(1u64 << class);
                        }
                    }
                    entry.1 = now;
                }
            }
            if let (Some(seat), Some(g)) = (self.seats, job.group) {
                groups[g] += a.load[seat];
            }
            let visit = activity_visits[k];
            c.loc.push(visit.location);
            c.arr.push(visit.arrival_s);
            c.st.push(visit.service_start_s);
            c.dep.push(visit.departure_s);
            c.load.push(load);
            c.gmask.push(gm(&groups));
            c.cmask.push(cmask);
        }
        let end = route.visits.last().map_or(start, |x| x.arrival_s);
        c.loc.push(vehicle.end);
        c.arr.push(end);
        c.st.push(end);
        c.dep.push(end);
        c.load.push(load);
        c.gmask.push(gm(&groups));
        c.cmask.push(cmask);
        c.dist = route.distance_m;
        self.finish_cache(v, seq, c);
    }

    fn finish_cache(&self, v: usize, seq: &[Stop], c: &mut Cache) {
        let n = c.loc.len();
        c.edge_d.clear();
        c.edge_t.clear();
        for k in 0..n - 1 {
            c.edge_d.push(self.dist(c.loc[k], c.loc[k + 1]));
            c.edge_t.push(self.tlb(c.loc[k], c.loc[k + 1]));
        }
        self.finish_cache_edges(v, seq, c);
    }

    /// `finish_cache` once `edge_d` and `edge_t` hold every leg.
    fn finish_cache_edges(&self, v: usize, seq: &[Stop], c: &mut Cache) {
        let vehicle = &self.p.vehicles[v];
        let veh = &self.vehs[v];
        let n = c.loc.len();
        let t0 = c.dep[0];
        c.latest.clear();
        c.latest.resize(n, f64::INFINITY);
        c.latest[n - 1] = vehicle.shift.end_s.min(t0 + veh.max_dur);
        for k in (1..n - 1).rev() {
            let (_, service, windows) = self.site(seq[k - 1]);
            let latest_dep = c.latest[k + 1] - c.edge_t[k];
            let latest_start = latest_dep - service;
            let mut best = f64::NEG_INFINITY;
            for &(ws, we) in windows {
                if ws <= latest_start + EPS {
                    best = best.max(we.min(latest_start));
                }
            }
            c.latest[k] = best;
        }
        c.wait_after.clear();
        c.wait_after.resize(n, 0.);
        let mut acc = 0.;
        for k in (1..n).rev() {
            acc += (c.st[k] - c.arr[k]).max(0.);
            c.wait_after[k] = acc;
        }
        c.cum_d.clear();
        c.cum_d.push(0.);
        for k in 0..n - 1 {
            let x = c.cum_d[k] + c.edge_d[k];
            c.cum_d.push(x);
        }
        c.peak.clear();
        let mut top = [f64::NEG_INFINITY; MAXD];
        for load in &c.load {
            for (t, l) in top.iter_mut().zip(load) {
                *t = t.max(*l);
            }
            c.peak.push(top);
        }
    }

    /// Distance change of removing node `k` (a stop) from route cache `c`,
    /// when the following node can still be reached in time.
    fn removal(&self, c: &Cache, k: usize) -> Option<f64> {
        let arr = c.dep[k - 1] + self.tlb(c.loc[k - 1], c.loc[k + 1]);
        (arr <= c.latest[k + 1] + EPS)
            .then(|| self.dist(c.loc[k - 1], c.loc[k + 1]) - c.edge_d[k - 1] - c.edge_d[k])
    }

    /// Distance change of serving single-stop job `u` between nodes `k` and
    /// `next` of route cache `c`, one or two nodes apart.
    fn place_detour(&self, c: &Cache, k: usize, u: usize, next: usize) -> f64 {
        let at = self.jobs[u].acts[0].loc;
        self.dist(c.loc[k], at) + self.dist(at, c.loc[next]) - (c.cum_d[next] - c.cum_d[k])
    }

    /// Whether `place_detour` is feasible for local-search job `u` on vehicle
    /// `v`, instead of job `replace` at node `k + 1` when that is set. `u`'s
    /// load rides from the start to its stop, as `candidates` checks it;
    /// times use the cache's latest starts.
    fn place_fits(&self, v: usize, c: &Cache, k: usize, u: usize, replace: Option<usize>) -> bool {
        let veh = &self.vehs[v];
        let job = &self.jobs[u];
        let a = &job.acts[0];
        let next = k + 1 + usize::from(replace.is_some());
        let old = replace.map(|r| &self.jobs[r]);
        (0..self.dims).all(|d| {
            let freed = old.map_or(0., |o| o.initial[d]);
            c.peak[k][d] + job.initial[d] - freed <= veh.cap[d] + EPS
        }) && Self::window_start(&a.windows, c.dep[k] + self.tlb(c.loc[k], a.loc))
            .is_some_and(|st| st + a.service + self.tlb(a.loc, c.loc[next]) <= c.latest[next] + EPS)
    }

    /// Distance change of serving single-stop job `x` between nodes `k` and
    /// `k + 1` of route cache `c` when the next node stays in time; no
    /// capacity check.
    fn place_time(&self, c: &Cache, k: usize, x: usize) -> Option<f64> {
        let a = &self.jobs[x].acts[0];
        let st = Self::window_start(&a.windows, c.dep[k] + self.tlb(c.loc[k], a.loc))?;
        (st + a.service + self.tlb(a.loc, c.loc[k + 1]) <= c.latest[k + 1] + EPS)
            .then(|| self.dist(c.loc[k], a.loc) + self.dist(a.loc, c.loc[k + 1]) - c.edge_d[k])
    }

    /// The three cheapest `place_time` positions of `x` after node `from - 1`
    /// on a route of `n` stops: (distance change, node), infinite when absent.
    fn top3(&self, c: &Cache, n: usize, from: usize, x: usize) -> [(f64, usize); 3] {
        let mut top = [(f64::INFINITY, usize::MAX); 3];
        for k in from..=n {
            if let Some(d) = self.place_time(c, k, x) {
                if d < top[2].0 {
                    top[2] = (d, k);
                    top.sort_by(|a, b| a.0.total_cmp(&b.0));
                }
            }
        }
        top
    }

    /// Whether single-stop jobs `jobs`, visited in this order after node
    /// `from` of route cache `c` (leaving at its departure), still reach node
    /// `to` by its latest start; with the distance from node `from` to `to`.
    fn stretch(&self, c: &Cache, from: usize, jobs: &[u32], to: usize) -> Option<f64> {
        let (mut t, mut loc, mut d) = (c.dep[from], c.loc[from], 0.);
        for &j in jobs {
            let a = &self.jobs[j as usize].acts[0];
            let st = Self::window_start(&a.windows, t + self.tlb(loc, a.loc))?;
            d += self.dist(loc, a.loc);
            t = st + a.service;
            loc = a.loc;
        }
        (t + self.tlb(loc, c.loc[to]) <= c.latest[to] + EPS).then(|| d + self.dist(loc, c.loc[to]))
    }

    /// Earliest feasible service start within sorted `windows` arriving at `arr`.
    fn window_start(windows: &[(f64, f64)], arr: f64) -> Option<f64> {
        for &(ws, we) in windows {
            let s = arr.max(ws);
            if s <= we + EPS {
                return Some(s);
            }
        }
        None
    }

    /// Whether the vehicle can have `job` on board when it leaves node `k`
    /// of its route.
    fn carries(&self, veh: &Veh<'_>, cache: &Cache, k: usize, job: &JobC) -> bool {
        // A reload vehicle may carry depot goods on a later trip.
        let reloadable = veh.reload.is_some() && job.has_initial && !job.onboard && !job.start_only;
        for d in 0..self.dims {
            if !reloadable && cache.load[k][d] + job.carry_qty[d] > veh.cap[d] + EPS {
                return false;
            }
        }
        if veh.no_mixed_passengers {
            if let Some(g) = job.group {
                if cache.gmask[k] & !(1u8 << g) != 0 {
                    return false;
                }
            }
        }
        if let Some((class, _)) = job.cargo {
            let m = cache.cmask[k];
            if m & self.conflicts[class] != 0 || (veh.no_mixed_classes && m & !(1u64 << class) != 0)
            {
                return false;
            }
        }
        true
    }

    /// `carries` at every node from the start to `k`, for goods that ride
    /// from the start.
    fn carried_to(&self, veh: &Veh<'_>, cache: &Cache, k: usize, job: &JobC) -> bool {
        if veh.reload.is_none() && job.group.is_none() && job.cargo.is_none() {
            return (0..self.dims).all(|d| cache.peak[k][d] + job.carry_qty[d] <= veh.cap[d] + EPS);
        }
        (0..=k).all(|k| self.carries(veh, cache, k, job))
    }

    /// The first node of route cache `c` after which a stop that is left no
    /// earlier than `leaves` can be served: latest starts never decrease
    /// along a route, so every earlier position misses its next stop.
    fn first_node(c: &Cache, leaves: f64) -> usize {
        c.latest[1..].partition_point(|&x| x + EPS < leaves)
    }

    /// `screen` for a job of one stop, or of one pickup and one delivery, at
    /// fixed places on a route whose screen is exact, when only the cheapest
    /// positions matter: they are collected in `top`. Distances are compared
    /// first, so that only positions cheaper than those found so far are
    /// timed. `extra` is added to each cost.
    #[allow(clippy::too_many_arguments)]
    fn cheapest(
        &self,
        v: usize,
        c: &Cache,
        route: &[Stop],
        j: usize,
        extra: f64,
        delivery: &mut Vec<(f64, f64)>,
        top: &mut Cheapest,
    ) {
        let (job, veh) = (&self.jobs[j], &self.vehs[v]);
        let (o, n, locked) = (&veh.rates, route.len(), veh.locked.len());
        if n + job.acts.len() > veh.max_stops {
            return;
        }
        let extra = extra + if n == 0 { o.per_vehicle } else { 0. };
        let (pa, pb) = &job.patterns[0];
        let a = &job.acts[pa[0] as usize];
        let open = a.windows[0].0;
        let room = veh.max_dist + EPS - c.dist;
        let cand = |delta: f64, i: usize, k: usize| Cand {
            delta,
            v: v as u32,
            pattern: 0,
            i: i as u32,
            k: k as u32,
            places: [0; 8],
        };
        // The cost of a position `detour` longer that reaches node `k + 1`
        // at `arrival`: waits from there on absorb the push (see `screen`).
        let price = |detour: f64, arrival: f64, k: usize| {
            let push = (arrival - c.st[k + 1]).max(0.);
            detour * o.per_distance_m
                + (push - c.wait_after[k + 1]).max(0.) * o.per_duration_s
                + extra
        };
        // Whether a detour alone leaves a position in the running. False for
        // a missing road, whose cost may be no number.
        let within =
            |d: f64, top: &Cheapest| d * o.per_distance_m + extra < top.bound() && d <= room;
        let first = locked.max(Self::first_node(c, open + a.service));
        if job.carry_from_start && !self.carried_to(veh, c, first.min(n), job) {
            return;
        }
        let Some(&b) = pb.first() else {
            for i in first..=n {
                if c.dep[i] > a.latest_end + EPS || !self.carries(veh, c, i, job) {
                    break;
                }
                let detour =
                    self.dist_to(c.loc[i], a.loc) + self.dist(a.loc, c.loc[i + 1]) - c.edge_d[i];
                if !within(detour, top) {
                    continue;
                }
                let Some(start) =
                    Self::window_start(&a.windows, c.dep[i] + self.tlb_to(c.loc[i], a.loc))
                else {
                    continue;
                };
                let arrival = start + a.service + self.tlb(a.loc, c.loc[i + 1]);
                if arrival <= c.latest[i + 1] + EPS {
                    top.offer(cand(price(detour, arrival, i), i, i));
                }
            }
            return;
        };
        let b = &job.acts[b as usize];
        // Per node `k`: the detour of the delivery after it, and the least
        // such detour from `k` on.
        delivery.clear();
        delivery.resize(n + 2, (f64::INFINITY, f64::INFINITY));
        for k in (first + 1..=n).rev() {
            let d = self.dist_to(c.loc[k], b.loc) + self.dist(b.loc, c.loc[k + 1]) - c.edge_d[k];
            delivery[k] = (d, d.min(delivery[k + 1].1));
        }
        let (ride_d, ride_t) = (self.dist(a.loc, b.loc), self.tlb(a.loc, b.loc));
        for i in first..=n {
            if c.dep[i] > a.latest_end + EPS {
                break;
            }
            let to = self.dist_to(c.loc[i], a.loc);
            let next = self.dist(a.loc, c.loc[i + 1]);
            let close = to + ride_d + self.dist(b.loc, c.loc[i + 1]) - c.edge_d[i];
            let apart = to + next - c.edge_d[i];
            if !within(close.min(apart + delivery[i + 1].1), top) || !self.carries(veh, c, i, job) {
                continue;
            }
            let Some(start) =
                Self::window_start(&a.windows, c.dep[i] + self.tlb_to(c.loc[i], a.loc))
            else {
                continue;
            };
            let left = start + a.service;
            if within(close, top) {
                if let Some(start) = Self::window_start(&b.windows, left + ride_t) {
                    let arrival = start + b.service + self.tlb(b.loc, c.loc[i + 1]);
                    if arrival <= c.latest[i + 1] + EPS {
                        top.offer(cand(price(close, arrival, i), i, i));
                    }
                }
            }
            let mut t = left;
            for k in i + 1..=n {
                if !within(apart + delivery[k].1, top) {
                    break;
                }
                let leg = if k == i + 1 {
                    self.tlb(a.loc, c.loc[k])
                } else {
                    c.edge_t[k - 1]
                };
                let arrival = t + leg;
                if arrival > c.latest[k] + EPS {
                    break;
                }
                let (_, service, windows) = self.site(route[k - 1]);
                let Some(start) = Self::window_start(windows, arrival.max(c.arr[k])) else {
                    break;
                };
                t = start + service;
                if !self.carries(veh, c, k, job) || t > b.latest_end + EPS {
                    break;
                }
                let detour = apart + delivery[k].0;
                if !within(detour, top) {
                    continue;
                }
                let Some(start) = Self::window_start(&b.windows, t + self.tlb_to(c.loc[k], b.loc))
                else {
                    continue;
                };
                let arrival = start + b.service + self.tlb(b.loc, c.loc[k + 1]);
                if arrival <= c.latest[k + 1] + EPS {
                    top.offer(cand(price(detour, arrival, k), i, k));
                }
            }
        }
    }

    /// Screened insertion positions for job `j` on route `v`, ranked by an
    /// approximate cost delta. Each surviving candidate still needs replay.
    /// With `near` (marks and their stamp), single-block insertions are only
    /// screened next to a marked job.
    fn candidates(
        &self,
        v: usize,
        cache: &Cache,
        route: &[Stop],
        j: usize,
        near: Option<(&[u32], u32)>,
        out: &mut Vec<Cand>,
    ) {
        for forced in &self.place_combos(v, j) {
            self.screen(v, cache, route, j, near, forced, out);
        }
    }

    /// `candidates` with the place of each activity fixed by `forced`, or
    /// left to its cheapest permitted place (`FREE`).
    #[allow(clippy::too_many_arguments)]
    fn screen(
        &self,
        v: usize,
        cache: &Cache,
        route: &[Stop],
        j: usize,
        near: Option<(&[u32], u32)>,
        forced: &[u8; 8],
        out: &mut Vec<Cand>,
    ) {
        let job = &self.jobs[j];
        let veh = &self.vehs[v];
        let o = &veh.rates;
        let n = route.len();
        let base_from = veh.locked.len();
        if n + job.acts.len() > veh.max_stops {
            return;
        }
        let cap_ok = |k: usize| self.carries(veh, cache, k, job);
        // Run a block of activities from (time, location) towards `next`;
        // returns departure, last location and distance. An activity with
        // alternatives takes the permitted, window-feasible place with the
        // cheapest objective-weighted detour, recorded in `places`.
        let run_block = |block: &[u16],
                         mut t: f64,
                         mut l: usize,
                         next: usize,
                         places: &mut [u8; 8]|
         -> Option<(f64, usize, f64)> {
            let mut d = 0.;
            for &a in block {
                let act = &job.acts[a as usize];
                let (loc, service, s) = if act.alts.is_empty() {
                    (
                        act.loc,
                        act.service,
                        Self::window_start(&act.windows, t + self.tlb_to(l, act.loc))?,
                    )
                } else {
                    let mut best: Option<(f64, usize, f64, f64)> = None;
                    for (pi, x) in act.alts.iter().enumerate() {
                        if !x.allows(v)
                            || (forced[a as usize] != FREE && forced[a as usize] as usize != pi)
                        {
                            continue;
                        }
                        // A free-flow arrival can choose a closed place over a
                        // reachable alternative. Rank alternatives with the
                        // actual FIFO arrival when this directed leg varies.
                        // Only arrival is used; load-dependent fuel is replayed
                        // with the real prefix load for every surviving move.
                        let arrival = if self.net.is_static(l, x.loc) {
                            t + self.tlb_to(l, x.loc)
                        } else {
                            let Some(leg) = self.net.leg(l, x.loc, t, &self.p.vehicles[v], &[])
                            else {
                                continue;
                            };
                            leg.arrival_s
                        };
                        let Some(s) = Self::window_start(&x.windows, arrival) else {
                            continue;
                        };
                        let metres = self.dist_to(l, x.loc) + self.dist(x.loc, next);
                        let seconds = s + x.service + self.tlb(x.loc, next) - t;
                        let score =
                            metres * o.per_distance_m + seconds * o.per_duration_s + metres * 1e-9;
                        if best.is_none_or(|b| score < b.0) {
                            best = Some((score, pi, s, x.service));
                        }
                    }
                    let (_, pi, s, service) = best?;
                    places[a as usize] = pi as u8;
                    (act.alts[pi].loc, service, s)
                };
                d += self.dist_to(l, loc);
                t = s + service;
                l = loc;
            }
            Some((t, l, d))
        };
        let mut places = self.default_places(v, j);
        let empty_extra = if n == 0 { o.per_vehicle } else { 0. };
        for (pi, (a_block, b_block)) in job.patterns.iter().enumerate() {
            let first_latest = job.acts[a_block[0] as usize].latest_end;
            // A plain pickup and delivery pair: the stops between them take
            // at least their travel bounds and services, and exactly their
            // distance. Once that alone exceeds the ride limit or the cargo
            // lifetime or distance, no later delivery position can pass replay.
            let (mut gap_max_t, mut gap_max_d) = (f64::INFINITY, f64::INFINITY);
            if let ([a], [b]) = (&a_block[..], &b_block[..]) {
                let (pick, drop) = (&job.acts[*a as usize], &job.acts[*b as usize]);
                if pick.kind == ActivityKind::Pickup && drop.kind == ActivityKind::Delivery {
                    if let Some(limit) = job.ride {
                        gap_max_t = limit;
                    }
                    if let Some(e) = job.exposure.as_ref().filter(|e| pick.load[e.dim] > EPS) {
                        gap_max_t = gap_max_t.min(e.max_t);
                        gap_max_d = e.max_d;
                    }
                }
            }
            if job.carry_from_start {
                // Initially loaded single block: carried from the depot.
                for k in 0..base_from {
                    if !cap_ok(k) {
                        return;
                    }
                }
            }
            let leaves = earliest_leave(&job.acts[a_block[0] as usize]);
            let first = base_from.max(Self::first_node(cache, leaves));
            if job.carry_from_start && !(base_from..first.min(n)).all(&cap_ok) {
                continue;
            }
            for i in first..=n {
                if cache.dep[i] > first_latest + EPS {
                    break;
                }
                if job.carry_from_start && !cap_ok(i) {
                    break;
                }
                if let Some((mark, stamp)) = near {
                    let marked =
                        |k: usize| route.get(k).is_some_and(|s| mark[s.job as usize] == stamp);
                    if b_block.is_empty() && n > 0 && !(i > 0 && marked(i - 1)) && !marked(i) {
                        continue;
                    }
                }
                let Some((ta, la, da)) = run_block(
                    a_block,
                    cache.dep[i],
                    cache.loc[i],
                    cache.loc[i + 1],
                    &mut places,
                ) else {
                    continue;
                };
                if b_block.is_empty() {
                    let arr_next = ta + self.tlb(la, cache.loc[i + 1]);
                    if arr_next > cache.latest[i + 1] + EPS {
                        continue;
                    }
                    let detour = da + self.dist(la, cache.loc[i + 1]) - cache.edge_d[i];
                    if cache.dist + detour > veh.max_dist + EPS {
                        continue;
                    }
                    // Waits from node i + 1 on absorb the push. This counts
                    // node i + 1's own wait twice (`push` already starts from
                    // its service start), which ranks positions before waiting
                    // stops, where routes have slack, earlier: more replayed
                    // candidates are then feasible. The exact estimate left
                    // more work unassigned on duration-priced fleet requests
                    // (24 Oct: syn25k 263 against 200, syn100k 13,696 against
                    // 10,831 in 20 s); the replay prices every candidate exactly.
                    let push = (arr_next - cache.st[i + 1]).max(0.);
                    let end_push = (push - cache.wait_after[i + 1]).max(0.);
                    out.push(Cand {
                        delta: detour * o.per_distance_m
                            + end_push * o.per_duration_s
                            + empty_extra,
                        v: v as u32,
                        pattern: pi as u16,
                        i: i as u32,
                        k: i as u32,
                        places,
                    });
                    continue;
                }
                if !cap_ok(i) {
                    continue;
                }
                let b_latest = b_block
                    .iter()
                    .map(|&b| job.acts[b as usize].latest_end)
                    .fold(f64::INFINITY, f64::min);
                // Walk original nodes i+1..=n carrying the job; try B after each.
                let mut tt = ta;
                let mut ll = la;
                let mut extra = da; // distance from loc[i] through A
                let (mut gap_t, mut gap_d) = (0., 0.);
                for k in i..=n {
                    if k > i {
                        let node = k;
                        let leg = if k == i + 1 {
                            self.tlb(ll, cache.loc[node])
                        } else {
                            cache.edge_t[node - 1]
                        };
                        let arr = tt + leg;
                        if arr > cache.latest[node] + EPS {
                            break;
                        }
                        let (_, service, windows) = self.site(route[node - 1]);
                        let Some(s) = Self::window_start(windows, arr.max(cache.arr[node])) else {
                            break;
                        };
                        tt = s + service;
                        gap_t += leg + service;
                        if k == i + 1 {
                            let d = self.dist(ll, cache.loc[node]);
                            extra += d;
                            gap_d += d;
                        } else {
                            gap_d += cache.edge_d[node - 1];
                        }
                        if gap_t > gap_max_t + EPS || gap_d > gap_max_d + EPS {
                            break;
                        }
                        ll = cache.loc[node];
                        if !cap_ok(node) {
                            break;
                        }
                    }
                    if tt > b_latest + EPS {
                        break;
                    }
                    let Some((tb, lb, db)) =
                        run_block(b_block, tt, ll, cache.loc[k + 1], &mut places)
                    else {
                        continue;
                    };
                    let arr_next = tb + self.tlb(lb, cache.loc[k + 1]);
                    if arr_next > cache.latest[k + 1] + EPS {
                        continue;
                    }
                    let detour = if k == i {
                        da + db + self.dist(lb, cache.loc[i + 1]) - cache.edge_d[i]
                    } else {
                        extra - cache.edge_d[i] + db + self.dist(lb, cache.loc[k + 1])
                            - cache.edge_d[k]
                    };
                    if cache.dist + detour > veh.max_dist + EPS {
                        continue;
                    }
                    let push = (arr_next - cache.st[k + 1]).max(0.);
                    let end_push = (push - cache.wait_after[k + 1]).max(0.);
                    out.push(Cand {
                        delta: detour * o.per_distance_m
                            + end_push * o.per_duration_s
                            + empty_extra,
                        v: v as u32,
                        pattern: pi as u16,
                        i: i as u32,
                        k: k as u32,
                        places,
                    });
                }
            }
        }
    }

    /// Place choices `candidates` screens for job `j` on vehicle `v`: one
    /// entry that takes the cheapest place per activity (`FREE`) or, when
    /// `wide`, every combination of the places `v` may use, with the
    /// following activities in view (at most `PLACE_COMBOS`, then the
    /// cheapest-place entry as well).
    fn place_combos(&self, v: usize, j: usize) -> Vec<[u8; 8]> {
        let free = [FREE; 8];
        let job = &self.jobs[j];
        if !self.wide || job.acts.iter().all(|a| a.alts.is_empty()) {
            return vec![free];
        }
        let mut combos = vec![free];
        let mut out = Vec::new();
        for (a, act) in job.acts.iter().enumerate() {
            if act.alts.is_empty() {
                continue;
            }
            let allowed: Vec<u8> = (0..act.alts.len())
                .filter(|&pi| act.alts[pi].allows(v))
                .map(|pi| pi as u8)
                .collect();
            out.clear();
            for c in &combos {
                for &pi in &allowed {
                    let mut c = *c;
                    c[a] = pi;
                    out.push(c);
                }
            }
            if out.len() > PLACE_COMBOS {
                return vec![free];
            }
            std::mem::swap(&mut combos, &mut out);
        }
        combos
    }

    fn build(&self, route: &[Stop], j: usize, c: &Cand, out: &mut Vec<Stop>) {
        let (a, b) = &self.jobs[j].patterns[c.pattern as usize];
        let (i, k) = (c.i as usize, c.k as usize);
        out.clear();
        out.extend_from_slice(&route[..i]);
        let place = |x: u16| c.places[x as usize] as u16;
        out.extend(a.iter().map(|&x| Stop {
            job: j as u32,
            act: x,
            place: place(x),
        }));
        out.extend_from_slice(&route[i..k]);
        out.extend(b.iter().map(|&x| Stop {
            job: j as u32,
            act: x,
            place: place(x),
        }));
        out.extend_from_slice(&route[k..]);
    }
}

/// The `keep` cheapest candidates offered so far, cheapest first.
struct Cheapest {
    keep: usize,
    found: Vec<Cand>,
}

impl Cheapest {
    /// A candidate that costs this much or more does not enter.
    fn bound(&self) -> f64 {
        if self.found.len() < self.keep {
            f64::INFINITY
        } else {
            self.found[self.keep - 1].delta
        }
    }
    fn offer(&mut self, c: Cand) {
        if c.delta < self.bound() {
            let at = self.found.partition_point(|x| x.delta <= c.delta);
            self.found.insert(at, c);
            self.found.truncate(self.keep);
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Cand {
    delta: f64,
    v: u32,
    pattern: u16,
    i: u32,
    k: u32,
    /// Chosen place per activity of the inserted job.
    places: [u8; 8],
}

/// No vehicle leaves activity `a` before this, at any of its places.
fn earliest_leave(a: &Act) -> f64 {
    let leave = |windows: &[(f64, f64)], service: f64| {
        windows.first().map_or(f64::NEG_INFINITY, |w| w.0) + service
    };
    if a.alts.is_empty() {
        return leave(&a.windows, a.service);
    }
    a.alts
        .iter()
        .map(|x| leave(&x.windows, x.service))
        .fold(f64::INFINITY, f64::min)
}

/// Mean speed over the arcs of up to 64 evenly spread origins.
fn mean_speed(p: &Problem) -> f64 {
    let (distances, durations) = match &p.travel {
        TravelData::SyntheticEuclidean { speed_mps, .. } => return *speed_mps,
        TravelData::Matrix {
            distances_m,
            durations_s,
        } => (distances_m, durations_s),
    };
    let (mut metres, mut seconds) = (0., 0.);
    for from in (0..distances.len()).step_by(distances.len().div_ceil(64).max(1)) {
        for (d, t) in distances[from].iter().zip(&durations[from]) {
            if let (Some(d), Some(t)) = (d, t) {
                metres += d;
                seconds += t;
            }
        }
    }
    let speed = metres / seconds;
    if speed.is_finite() && speed > 0. {
        speed
    } else {
        1.
    }
}

/// Minimum product of global duration multipliers over the planning horizon.
fn global_factor(p: &Problem) -> f64 {
    let globals: Vec<&Condition> = p.conditions.iter().filter(|c| c.arc.is_none()).collect();
    if globals.is_empty() {
        return 1.;
    }
    let lo = p
        .vehicles
        .iter()
        .map(|v| v.shift.start_s)
        .fold(f64::INFINITY, f64::min);
    let hi = p
        .vehicles
        .iter()
        .map(|v| v.shift.end_s)
        .fold(f64::NEG_INFINITY, f64::max);
    if !lo.is_finite() || !hi.is_finite() {
        return 1.;
    }
    let mut points = vec![lo, hi];
    for c in &globals {
        if c.start_s > lo && c.start_s < hi {
            points.push(c.start_s);
        }
        if c.end_s > lo && c.end_s < hi {
            points.push(c.end_s);
        }
    }
    points.sort_by(f64::total_cmp);
    let mut best = f64::INFINITY;
    for w in points.windows(2) {
        let t = (w[0] + w[1]) / 2.;
        let m: f64 = globals
            .iter()
            .filter(|c| c.start_s <= t + EPS && t < c.end_s - EPS)
            .map(|c| c.duration_multiplier)
            .product();
        best = best.min(m);
    }
    if best.is_finite() { best.max(1.) } else { 1. }
}

struct Plan {
    routes: Vec<Vec<Stop>>,
    caches: Vec<Cache>,
    costs: Vec<f64>,
    owner: Vec<u32>,
    /// Index of each assigned job's first stop in its route.
    pos: Vec<u32>,
    /// Every job on the route is a local-search job (see `Search::ls_job`).
    plain_route: Vec<bool>,
    /// Incumbent routes the screened replay cannot reproduce stay unchanged.
    opaque: Vec<bool>,
    fixed: Vec<Option<Route>>,
}

/// The kernel's xorshift state for `seed`: the SplitMix64 finalizer, so that
/// every seed starts its own stream (`seed | 1` once made seeds 2 and 3 alike)
/// and the state is never zero. Kernel plans are reproducible per seed within
/// one engine version only.
fn rng_stream(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    if z == 0 { 0x9e37_79b9_7f4a_7c15 } else { z }
}

/// Missing protected jobs, unassigned priority and unassigned count.
pub(super) type Cover = (usize, u64, usize);
/// A plan's coverage, then its search cost.
pub(super) type Key = (Cover, f64);

/// Whether plan key `a` is strictly better than `b`: better coverage, or the
/// same coverage at a lower cost beyond rounding noise.
pub(super) fn better(a: &Key, b: &Key) -> bool {
    a.0 < b.0 || (a.0 == b.0 && a.1 < b.1 - 1e-6)
}

/// Lexicographic worth of covered first-block matching jobs: protected,
/// priority, critical, count (higher is better).
type Worth = [i64; 4];

fn add_worth(sum: &mut Worth, w: Worth, sign: i64) {
    for (s, x) in sum.iter_mut().zip(w) {
        *s += sign * x;
    }
}

pub(super) struct KernelResult {
    pub state: State,
    pub iterations: usize,
    pub evaluations: usize,
}

struct Search<'a> {
    ctx: Ctx<'a>,
    /// Protected work: required ids and locked-prefix jobs.
    required: Vec<bool>,
    /// Synchronized transfer partner: endpoints ride distinct vehicles and
    /// are published together or not at all.
    partner: Vec<Option<usize>>,
    plan: Plan,
    sc: Scratch,
    cands: Vec<Cand>,
    buf: Vec<Stop>,
    best_buf: Vec<Stop>,
    rng: u64,
    /// Per-mille chance that insertion skips a screened candidate (SISR blinks).
    blink: u64,
    /// Interchangeable-vehicle class of each vehicle (see `twins`).
    twin: Vec<u32>,
    /// Per-class stamp of the last `nearby` call that kept an empty member.
    stamp: Vec<u64>,
    epoch: u64,
    /// The candidate in `best_buf` was taken from an exact screen unreplayed.
    unchecked: bool,
    /// Jobs whose unreplayed screen once disagreed with the replay.
    shortcut_off: Vec<bool>,
    screen_misses: usize,
    /// Jobs that `Ctx::cheapest` screens: one stop, or a pickup and a
    /// delivery, at one place each.
    simple: Vec<bool>,
    /// Its delivery detours.
    delivery: Vec<(f64, f64)>,
    /// Per seed job, the `RELATED` most related jobs, nearest first.
    related: Vec<Option<Box<[u32]>>>,
    /// Per job, its `GRANULAR` nearest jobs by proximity (`proximity_list`).
    near: Vec<Option<Box<[u32]>>>,
    /// Jobs and vehicles marked for the granular screen of one insertion.
    near_mark: Vec<u32>,
    veh_mark: Vec<u32>,
    near_stamp: u32,
    /// Granular screening (requests of at most `GRANULAR_JOBS` jobs): 0 off,
    /// 1 positions next to the nearest jobs, 2 every position of their routes.
    granular: u8,
    /// Local search after each recreate (`polish`), and the jobs it may move:
    /// one activity at one place, delivered from the start or a load-free
    /// visit, neither frozen nor synchronized.
    ls: bool,
    ls_job: Vec<bool>,
    /// Every job may ride every vehicle, so moved tails need no check.
    uniform: bool,
    ls_moves: usize,
    ls_reverts: usize,
    /// Neighbours tried by SWAP* when no cheaper move improves (0: off).
    swap_star: usize,
    /// Longest stretch re-timed by a move within one route (0: off).
    within: usize,
    diag: bool,
    /// Large single routes retain a replayed block construction; insertion
    /// enumeration over those routes would be quadratic in their stop count.
    single_block_construction: bool,
    /// Index of job anchors and route stops (see `Near`); absent on small
    /// requests, which rank every job and route instead.
    near_index: Option<Near<'a>>,
    /// Interchangeable-vehicle classes of each job's eligible vehicles, and
    /// whether `nearby_indexed` may serve the job: its list is ascending
    /// (membership by binary search) and holds every member of each class
    /// (any empty member then stands for its class).
    job_classes: Vec<Arc<[u32]>>,
    indexable: Vec<bool>,
    /// Per class, empty vehicles (entries go stale when a route fills; they
    /// are dropped when read), and whether a vehicle is listed.
    class_empties: Vec<Vec<u32>>,
    listed_empty: Vec<bool>,
    /// Stamps and slots of one ring search over jobs and over vehicles.
    seen_job: Vec<u32>,
    seen_veh: Vec<u32>,
    slot_veh: Vec<u32>,
    seen_stamp: u32,
    /// Eligible fleets up to this size are screened route by route.
    exhaustive: usize,
    /// The search starts from an annealed plan (see `WARM_START`).
    warm: bool,
    /// When the caller wants the published plan (`solve`); the final descent
    /// may use a little of the time between the search deadline and this.
    publish_by: Instant,
    /// Local search also tries chains of stops (`best_chain`).
    chains: bool,
}

/// Cells over the first and the last activity of every job, at their first
/// places: point `2 j` and point `2 j + 1`. On large fleets the same cells
/// also list the stops of every replayed route.
struct Near<'a> {
    space: Space<'a>,
    /// Per cell, the vehicle and service start of the route stops there;
    /// empty unless `routes`.
    stops: Vec<Vec<(u32, f32)>>,
    /// Planar travel, per job: first and last anchor, release and
    /// eligibility class, so that ranking a neighbour reads one record.
    jobs: Vec<Anchor>,
    /// Per vehicle, the cells that list its stops.
    cells: Vec<Vec<u32>>,
    routes: bool,
}

/// How `Near` finds what is close to a location.
enum Space<'a> {
    /// Planar travel: a bucket grid walked in square rings.
    Planar {
        grid: crate::spatial::Grid,
        coordinates: &'a [[f64; 2]],
    },
    /// A travel matrix: one cell per location, walked along the location's
    /// closest other locations.
    Table(Table),
}

/// Locations with their distance in metres, nearest first.
type Ranked = Arc<[(u32, f32)]>;

/// Neighbour lists over a travel matrix.
struct Table {
    /// Per location, its `TABLE_NEAR` closest locations (`Ctx::between`),
    /// itself first; ranked on first use.
    near: Vec<Option<Ranked>>,
    /// Per location, the job points anchored there.
    points: Vec<Vec<u32>>,
}

/// Locations ranked per `Table` list. A list ends a walk early; it then holds
/// what lies within reach of an insertion or a ruin anyway.
const TABLE_NEAR: usize = 384;

impl Space<'_> {
    fn cell(&self, location: usize) -> usize {
        match self {
            Space::Planar { grid, coordinates } => grid.index(coordinates[location]),
            Space::Table(_) => location,
        }
    }
    fn cells(&self) -> usize {
        match self {
            Space::Planar { grid, .. } => grid.cells(),
            Space::Table(table) => table.near.len(),
        }
    }
}

impl Table {
    /// The ranked neighbours of `location`.
    fn around(&mut self, location: usize, ctx: &Ctx<'_>) -> Ranked {
        if let Some(list) = &self.near[location] {
            return list.clone();
        }
        let mut all: Vec<(u32, f32)> = (0..self.near.len())
            .filter_map(|other| {
                let apart = ctx.between(location, other);
                apart.is_finite().then_some((other as u32, apart as f32))
            })
            .collect();
        let order = |a: &(u32, f32), b: &(u32, f32)| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0));
        if all.len() > TABLE_NEAR {
            all.select_nth_unstable_by(TABLE_NEAR - 1, order);
            all.truncate(TABLE_NEAR);
        }
        all.sort_by(order);
        let list: Ranked = all.into();
        self.near[location] = Some(list.clone());
        list
    }
}

#[derive(Clone, Copy)]
struct Anchor {
    first: [f64; 2],
    last: [f64; 2],
    release: f64,
    class: usize,
}

/// Requests of at least this many jobs find related jobs and nearby routes
/// through `Near` instead of ranking all of them.
const NEAR_INDEX_JOBS: usize = 2000;
/// With the planar index: eligible fleets up to this size are still screened
/// route by route, larger ones through the `INDEXED_ROUTES` closest routes. On
/// the two road-matrix requests of 15 Nov (2,428 and 4,853 jobs, 150 and 300
/// vehicles) the same short list left 30 to 150 more jobs unserved than the
/// full screen, so a travel matrix keeps the full scan's counts and is
/// indexed only above `EXHAUSTIVE_VEHICLES` vehicles. On the
/// mixed-fleet requests of 13 Nov, 24 routes with a 64-vehicle bound gave the
/// lowest cost in equal search time among 16 to 192 routes (2k to 100k stops)
/// and the cheapest construction among 24, 32 and 48 (10k to 1m stops).
const INDEXED_EXHAUSTIVE_VEHICLES: usize = 64;
const INDEXED_ROUTES: usize = 24;

/// One local-search move of job `u` relative to its neighbour `w`.
#[derive(Clone, Copy, Debug)]
enum Move {
    /// Move `u` next to `w`, before it or after it.
    Relocate { u: usize, w: usize, after: bool },
    /// Exchange the stops of `u` and `w`.
    Swap { u: usize, w: usize },
    /// Exchange route tails so that `w` follows `u` (2-opt*).
    Tails { u: usize, w: usize },
    /// Move `u` next to `w` on their shared route, before or after it.
    Within { u: usize, w: usize, after: bool },
    /// SWAP*: `u` to `w`'s route after node `ku`, `w` to `u`'s after node `kw`.
    SwapStar {
        u: usize,
        w: usize,
        ku: usize,
        kw: usize,
    },
    /// Move `len` consecutive stops from `u` on next to `w`, before or after
    /// it, on the same or another route.
    Chain {
        u: usize,
        w: usize,
        len: usize,
        after: bool,
        reversed: bool,
    },
}

impl Move {
    fn jobs(self) -> (usize, usize) {
        match self {
            Move::Relocate { u, w, .. }
            | Move::Swap { u, w }
            | Move::Tails { u, w }
            | Move::Within { u, w, .. }
            | Move::SwapStar { u, w, .. }
            | Move::Chain { u, w, .. } => (u, w),
        }
    }
}

/// Distance that counts as much in `relatedness` as a different vehicle class.
const OTHER_CLASS_M: f64 = 9000.;
/// Jobs an average ruin removes, and the stops of its longest string.
const RUIN_JOBS: f64 = 13.;
const RUIN_STRING: f64 = 10.;
/// `RUIN_JOBS` where the travel matrix has no road between some places.
const SPARSE_RUIN_JOBS: f64 = 10.;
/// Related jobs kept per ruin seed; string removal walks the nearest
/// `RUIN_NEAR` movable ones.
const RELATED: usize = 128;
const RUIN_NEAR: usize = 64;
/// Granular insertion neighbourhood (Vidal et al. use 40 for VRPTW).
const GRANULAR: usize = 40;
/// Neighbour lists cost O(n) per job; larger requests screen every position.
const GRANULAR_JOBS: usize = 5000;

impl<'a> Search<'a> {
    fn rand(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }
    /// Uniform in [0, 1).
    fn unit(&mut self) -> f64 {
        (self.rand() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn refresh(&mut self, v: usize) -> bool {
        let mut cache = std::mem::take(&mut self.plan.caches[v]);
        let route = std::mem::take(&mut self.plan.routes[v]);
        let cost = self.ctx.record(v, &route, &mut self.sc, &mut cache);
        self.plan.routes[v] = route;
        self.plan.caches[v] = cache;
        match cost {
            Some(c) => {
                self.plan.costs[v] =
                    if self.plan.routes[v].is_empty() && self.ctx.vehs[v].locked.is_empty() {
                        0.
                    } else {
                        c
                    };
                let mut plain = true;
                for (i, s) in self.plan.routes[v].iter().enumerate().rev() {
                    self.plan.pos[s.job as usize] = i as u32;
                    plain &= self.ls_job[s.job as usize];
                }
                self.plan.plain_route[v] = plain;
                if self.plan.routes[v].is_empty() && !self.listed_empty[v] {
                    self.listed_empty[v] = true;
                    self.class_empties[self.twin[v] as usize].push(v as u32);
                }
                if let Some(near) = self.near_index.as_mut().filter(|near| near.routes) {
                    for &cell in &near.cells[v] {
                        near.stops[cell as usize].retain(|stop| stop.0 != v as u32);
                    }
                    near.cells[v].clear();
                    let cache = &self.plan.caches[v];
                    for k in 1..=self.plan.routes[v].len() {
                        let cell = near.space.cell(cache.loc[k]);
                        near.stops[cell].push((v as u32, cache.st[k] as f32));
                        if near.cells[v].last() != Some(&(cell as u32)) {
                            near.cells[v].push(cell as u32);
                        }
                    }
                }
                true
            }
            None => false,
        }
    }

    /// Build the job index and the per-job vehicle classes used by
    /// `nearby_indexed` and `related_pool`.
    fn index_neighbourhoods(&mut self) {
        let p = self.ctx.p;
        if p.jobs.len() < NEAR_INDEX_JOBS
            || std::env::var("ROUTEFORGE_NEAR_INDEX").is_ok_and(|x| x == "0")
        {
            return;
        }
        let mut jobs = Vec::new();
        let space = match &p.travel {
            TravelData::SyntheticEuclidean { coordinates_m, .. } => {
                let mut points = Vec::with_capacity(2 * p.jobs.len());
                jobs.reserve(p.jobs.len());
                for (j, job) in self.ctx.jobs.iter().enumerate() {
                    let (first, last) = Self::anchors(job);
                    let anchor = Anchor {
                        first: coordinates_m[job.acts[first].loc],
                        last: coordinates_m[job.acts[last].loc],
                        release: job.release,
                        class: self.ctx.eligible[j].as_ptr() as usize,
                    };
                    points.extend([anchor.first, anchor.last]);
                    jobs.push(anchor);
                }
                let Some(grid) = crate::spatial::Grid::new(&points, 2) else {
                    return;
                };
                Space::Planar {
                    grid,
                    coordinates: coordinates_m,
                }
            }
            TravelData::Matrix { .. } => {
                // Fleets that are screened route by route anyway keep the
                // exact ranking of every job as well: on the two road
                // requests of 15 Nov (150 and 300 vehicles) the index gained
                // nothing measurable over it.
                if self.twin.len() <= EXHAUSTIVE_VEHICLES {
                    return;
                }
                let mut points = vec![Vec::new(); p.locations.len()];
                for (j, job) in self.ctx.jobs.iter().enumerate() {
                    let (first, last) = Self::anchors(job);
                    points[job.acts[first].loc].push(2 * j as u32);
                    points[job.acts[last].loc].push(2 * j as u32 + 1);
                }
                Space::Table(Table {
                    near: vec![None; p.locations.len()],
                    points,
                })
            }
        };
        // Routes are listed only where `nearby` uses them. On planar travel a
        // short list of the closest routes replaces most exhaustive screens.
        // A travel matrix keeps the route counts of the full scan (see
        // `nearby`): the index finds them without reading the whole fleet.
        if matches!(space, Space::Planar { .. }) {
            self.exhaustive = INDEXED_EXHAUSTIVE_VEHICLES;
        }
        let routes = self.twin.len() > self.exhaustive;
        self.near_index = Some(Near {
            stops: vec![Vec::new(); if routes { space.cells() } else { 0 }],
            cells: vec![Vec::new(); if routes { self.twin.len() } else { 0 }],
            jobs,
            space,
            routes,
        });
        let mut shared: std::collections::HashMap<*const usize, (Arc<[u32]>, bool)> =
            std::collections::HashMap::new();
        let mut size = vec![0u32; self.twin.len()];
        for &t in &self.twin {
            size[t as usize] += 1;
        }
        let mut listed = vec![0u32; self.twin.len()];
        for list in self.ctx.eligible {
            let entry = shared.entry(list.as_ptr()).or_insert_with(|| {
                let mut classes: Vec<u32> = Vec::new();
                for &v in list.iter() {
                    let t = self.twin[v];
                    if listed[t as usize] == 0 {
                        classes.push(t);
                    }
                    listed[t as usize] += 1;
                }
                // A job restricted to named vehicles can split a class.
                let whole = classes
                    .iter()
                    .all(|&t| listed[t as usize] == size[t as usize]);
                for &t in &classes {
                    listed[t as usize] = 0;
                }
                (
                    classes.into(),
                    whole && list.windows(2).all(|w| w[0] < w[1]),
                )
            });
            self.job_classes.push(entry.0.clone());
            self.indexable.push(entry.1);
        }
    }

    /// First and last activity of a job's first insertion pattern.
    fn anchors(job: &JobC) -> (usize, usize) {
        let (a, b) = &job.patterns[0];
        (
            a[0] as usize,
            *b.last().unwrap_or(a.last().unwrap()) as usize,
        )
    }

    fn next_stamp(&mut self) -> u32 {
        self.seen_stamp = self.seen_stamp.wrapping_add(1);
        if self.seen_stamp == 0 {
            self.seen_job.fill(0);
            self.seen_veh.fill(0);
            self.seen_stamp = 1;
        }
        self.seen_stamp
    }

    /// One empty vehicle of class `t`, dropping stale entries on the way.
    fn empty_of_class(&mut self, t: u32) -> Option<usize> {
        let stack = &mut self.class_empties[t as usize];
        while let Some(&v) = stack.last() {
            let v = v as usize;
            if self.plan.routes[v].is_empty() && !self.plan.opaque[v] {
                return Some(v);
            }
            stack.pop();
            self.listed_empty[v] = false;
        }
        None
    }

    /// `nearby` on large eligible fleets with the index: the `limit` routes
    /// with a stop closest to the job's first activity in space and time,
    /// found by walking outwards from it, plus one empty vehicle of up to
    /// `EMPTY` interchangeable classes. `None` when this call cannot use the
    /// index.
    fn nearby_indexed(&mut self, j: usize, vehicles: &[usize], limit: usize) -> Option<Vec<usize>> {
        const EMPTY: usize = 8;
        let list = &self.ctx.eligible[j];
        if self.near_index.is_none()
            || !self.indexable[j]
            || !std::ptr::eq(vehicles.as_ptr(), list.as_ptr())
            || vehicles.len() != list.len()
        {
            return None;
        }
        let stamp = self.next_stamp();
        if !self.near_index.as_ref().is_some_and(|near| near.routes) {
            return None;
        }
        let job = &self.ctx.jobs[j];
        let first = &job.acts[Self::anchors(job).0];
        let ranked = match self.near_index.as_mut().map(|near| &mut near.space) {
            Some(Space::Table(table)) => Some(table.around(first.loc, &self.ctx)),
            _ => None,
        };
        let near = self.near_index.as_ref()?;
        let open = first.windows.first().map_or(0., |w| w.0);
        let close = first.windows.last().map_or(f64::INFINITY, |w| w.1);
        let mut scored: Vec<(f64, usize)> = Vec::with_capacity(limit + 16);
        // Cells read before settling for the routes found so far: a sparse
        // plan (early construction) has few routes anywhere near.
        let budget = 16 * limit;
        let (open, close) = (open as f32, close as f32);
        let stops = job.acts.len();
        // The stops of cells about `away` metres from the job.
        let mut score = |cells: &[Vec<(u32, f32)>], away: f64, scored: &mut Vec<(f64, usize)>| {
            for &(o, at) in cells.iter().flatten() {
                let o = o as usize;
                let score = away + 10. * (open - at).max(at - close).max(0.) as f64;
                if self.seen_veh[o] != stamp {
                    self.seen_veh[o] = stamp;
                    // A route at its stop limit takes no further job and
                    // would only crowd out one that can.
                    if self.plan.opaque[o]
                        || self.plan.routes[o].len() + stops > self.ctx.vehs[o].max_stops
                        || vehicles.binary_search(&o).is_err()
                    {
                        self.slot_veh[o] = NONE;
                    } else {
                        self.slot_veh[o] = scored.len() as u32;
                        scored.push((score, o));
                    }
                } else if self.slot_veh[o] != NONE {
                    let slot = &mut scored[self.slot_veh[o] as usize];
                    slot.0 = slot.0.min(score);
                }
            }
        };
        match &near.space {
            Space::Planar { grid, coordinates } => {
                let cell = grid.cell(coordinates[first.loc]);
                let side = grid.side();
                let (mut radius, mut scanned) = (0usize, 0usize);
                loop {
                    // Every stop of one ring is about as far from the job.
                    let away = radius as f64 * side;
                    let inside = grid.ring_cells(cell, radius, |cells| {
                        scanned += cells.len();
                        score(&near.stops[cells], away, &mut scored);
                    });
                    if !inside || scanned >= budget || scored.len() >= limit {
                        break;
                    }
                    radius += 1;
                }
            }
            Space::Table(_) => {
                for (scanned, &(location, away)) in ranked.iter().flat_map(|x| x.iter()).enumerate()
                {
                    if scanned >= budget || scored.len() >= limit {
                        break;
                    }
                    let cell = location as usize;
                    score(&near.stops[cell..cell + 1], away as f64, &mut scored);
                }
            }
        }
        if scored.len() > limit {
            scored.select_nth_unstable_by(limit - 1, |a, b| a.0.total_cmp(&b.0));
            scored.truncate(limit);
        }
        let mut out: Vec<usize> = scored.into_iter().map(|(_, v)| v).collect();
        // Empty vehicles: one of each class the job may ride. With many
        // classes, a spread of them; required work that found none this way
        // reads every class.
        let classes = self.job_classes[j].clone();
        let n = classes.len();
        if n <= 4 * EMPTY {
            let mut empties = Vec::with_capacity(n);
            for &t in classes.iter() {
                empties.extend(self.empty_of_class(t));
            }
            if empties.len() > EMPTY {
                let step = empties.len() / EMPTY;
                let offset = (self.rand() as usize) % step;
                out.extend(empties.iter().skip(offset).step_by(step).take(EMPTY));
            } else {
                out.extend(empties);
            }
        } else {
            let start = (self.rand() as usize) % n;
            let stride = n / EMPTY;
            let mut found = 0;
            for i in 0..n {
                if found >= EMPTY || (i >= 256 && (found > 0 || !self.required[j])) {
                    break;
                }
                // The first `EMPTY` probes are spread over the classes; the
                // rest walk on from the start so that none is read twice.
                let t = if i < EMPTY {
                    classes[(start + i * stride) % n]
                } else {
                    classes[(start + i) % n]
                };
                if let Some(v) = self.empty_of_class(t) {
                    if !out.contains(&v) {
                        out.push(v);
                        found += 1;
                    }
                }
            }
        }
        Some(out)
    }

    /// Best feasible insertion of job `j` among `vehicles`. Returns the
    /// vehicle, the new sequence (in `best_buf`) and the exact cost delta.
    /// Granular neighbourhood: on large eligible sets keep the routes whose
    /// nodes are closest to the job's first activity in space and time, plus a
    /// spread of empty vehicles. Small sets are searched exhaustively.
    fn nearby(&mut self, j: usize, vehicles: &[usize]) -> Vec<usize> {
        const EMPTY: usize = 8;
        self.epoch += 1;
        // Exhaustive below a few hundred eligible vehicles; on larger fleets the
        // closest sixth, capped at 192 routes, keeps construction near-linear in
        // the number of jobs (screening dominates at 7,500 vehicles). Either
        // way only the first empty vehicle of each interchangeable class is
        // screened: its twins would give identical candidates.
        if vehicles.len() <= self.exhaustive {
            return self.every_route(vehicles);
        }
        let limit = (vehicles.len() / 6).clamp(64, 192);
        let planar = self
            .near_index
            .as_ref()
            .is_some_and(|near| matches!(near.space, Space::Planar { .. }));
        let indexed = if planar { INDEXED_ROUTES } else { limit };
        if let Some(out) = self.nearby_indexed(j, vehicles, indexed) {
            return out;
        }
        if vehicles.len() <= EXHAUSTIVE_VEHICLES {
            return self.every_route(vehicles);
        }
        let job = &self.ctx.jobs[j];
        let first = &job.acts[job.patterns[0].0[0] as usize];
        let target_t = first.windows.first().map_or(0., |w| w.0);
        let mut scored: Vec<(f64, usize)> = Vec::with_capacity(vehicles.len());
        let mut empties: Vec<usize> = Vec::new();
        for &v in vehicles {
            if self.plan.opaque[v] {
                continue;
            }
            if self.plan.routes[v].is_empty() {
                // Inline `first_of_class`: `first` borrows the job context.
                let t = self.twin[v] as usize;
                if self.stamp[t] != self.epoch {
                    self.stamp[t] = self.epoch;
                    empties.push(v);
                }
                continue;
            }
            let c = &self.plan.caches[v];
            let k = c.st.partition_point(|&x| x < target_t);
            let lo = k.saturating_sub(2);
            let hi = (k + 2).min(c.st.len() - 1);
            let mut best = f64::INFINITY;
            for m in lo..=hi {
                let score = self.ctx.dist(c.loc[m], first.loc) + 10. * (c.st[m] - target_t).abs();
                best = best.min(score);
            }
            scored.push((best, v));
        }
        if scored.len() > limit {
            scored.select_nth_unstable_by(limit - 1, |a, b| a.0.total_cmp(&b.0));
            scored.truncate(limit);
        }
        let mut out: Vec<usize> = scored.into_iter().map(|(_, v)| v).collect();
        if empties.len() > EMPTY {
            let step = empties.len() / EMPTY;
            let offset = (self.rand() as usize) % step.max(1);
            out.extend(empties.iter().skip(offset).step_by(step.max(1)).take(EMPTY));
        } else {
            out.extend(empties);
        }
        out
    }

    /// Every used route of `vehicles` and the first empty vehicle of each
    /// interchangeable class.
    fn every_route(&mut self, vehicles: &[usize]) -> Vec<usize> {
        let mut out = Vec::with_capacity(vehicles.len());
        for &v in vehicles {
            if self.plan.routes[v].is_empty() && !self.first_of_class(v) {
                continue;
            }
            out.push(v);
        }
        out
    }

    /// Whether `v` is the first member of its class seen in this `nearby` call.
    fn first_of_class(&mut self, v: usize) -> bool {
        let t = self.twin[v] as usize;
        if self.stamp[t] == self.epoch {
            return false;
        }
        self.stamp[t] = self.epoch;
        true
    }

    /// The cheapest replayed insertion of `j`, chosen into `best_buf`. When
    /// cheapest places per activity leave protected work without one, places
    /// are chosen again jointly (`Ctx::place_combos`); optional work keeps
    /// the single fast screen.
    fn best_insertion(
        &mut self,
        j: usize,
        vehicles: &[usize],
        exact_tries: usize,
    ) -> Option<(usize, f64)> {
        let found = self.screened_insertion(j, vehicles, exact_tries);
        if found.is_some()
            || !self.required[j]
            || self.ctx.wide
            || self.ctx.jobs[j].acts.iter().all(|a| a.alts.is_empty())
        {
            return found;
        }
        self.ctx.wide = true;
        let found = self.screened_insertion(j, vehicles, exact_tries);
        self.ctx.wide = false;
        found
    }

    fn screened_insertion(
        &mut self,
        j: usize,
        vehicles: &[usize],
        exact_tries: usize,
    ) -> Option<(usize, f64)> {
        let mut vehicles = self.nearby(j, vehicles);
        // The previous vehicle stays a candidate however far its route moved.
        let home = self.ctx.home.get(j).copied().unwrap_or(NONE);
        if home != NONE && !vehicles.contains(&(home as usize)) {
            vehicles.push(home as usize);
        }
        if let Some(q) = self.partner[j] {
            let w = self.plan.owner[q];
            if w != NONE {
                vehicles.retain(|&v| v != w as usize);
            }
        }
        // On exact-screen routes every screened candidate is feasible and its
        // delta is exact (up to duration pushes across several windows): take
        // the cheapest that is not blinked without replay. `apply_best`
        // replays it when it refreshes the route.
        let job = &self.ctx.jobs[j];
        let shortcut = !self.shortcut_off[j]
            && job.ride.is_none()
            && job.exposure.is_none()
            && vehicles.iter().all(|&v| self.ctx.vehs[v].screen_exact);
        // Granular screen: a single-block job is first tried only next to its
        // nearest jobs, on the routes holding them and on empty vehicles.
        let granular = shortcut
            && self.granular > 0
            && job.group.is_none()
            && job.cargo.is_none()
            && job.patterns.iter().all(|(_, b)| b.is_empty());
        self.unchecked = false;
        if shortcut && !granular && self.simple[j] {
            // Every screened candidate is skipped with the blink rate, so the
            // position taken is the one after a run of skips.
            let mut keep = 1;
            while self.blink > 0 && self.rand() % 1000 < self.blink {
                keep += 1;
            }
            let mut top = Cheapest {
                keep,
                found: std::mem::take(&mut self.cands),
            };
            top.found.clear();
            for &v in vehicles.iter().filter(|&&v| !self.plan.opaque[v]) {
                let away = home != NONE && home != v as u32;
                self.ctx.cheapest(
                    v,
                    &self.plan.caches[v],
                    &self.plan.routes[v],
                    j,
                    if away { self.ctx.stay } else { 0. },
                    &mut self.delivery,
                    &mut top,
                );
            }
            let chosen = (top.found.len() == keep).then(|| top.found[keep - 1]);
            self.cands = top.found;
            return chosen.map(|c| self.take_screened(j, c));
        }
        self.cands.clear();
        let mut cands = std::mem::take(&mut self.cands);
        if granular {
            self.mark_near(j);
            let stamp = self.near_stamp;
            for &v in &vehicles {
                if self.plan.opaque[v]
                    || !(self.plan.routes[v].is_empty() || self.veh_mark[v] == stamp)
                {
                    continue;
                }
                let near = (self.granular == 1).then_some((&self.near_mark[..], stamp));
                self.ctx.candidates(
                    v,
                    &self.plan.caches[v],
                    &self.plan.routes[v],
                    j,
                    near,
                    &mut cands,
                );
            }
        }
        if cands.is_empty() {
            for &v in &vehicles {
                if self.plan.opaque[v] {
                    continue;
                }
                self.ctx.candidates(
                    v,
                    &self.plan.caches[v],
                    &self.plan.routes[v],
                    j,
                    None,
                    &mut cands,
                );
            }
        }
        if home != NONE {
            for c in cands.iter_mut().filter(|c| c.v != home) {
                c.delta += self.ctx.stay;
            }
        }
        // Order the most promising candidates first; the replay loop rarely
        // reaches past them, and sorts the rest only if it does.
        let order = |a: &Cand, b: &Cand| a.delta.total_cmp(&b.delta);
        let head = if shortcut { 8 } else { exact_tries.max(1) * 48 }.min(cands.len());
        if head < cands.len() {
            cands.select_nth_unstable_by(head - 1, order);
            cands[..head].sort_by(order);
        } else {
            cands.sort_by(order);
        }
        if shortcut {
            let mut chosen = None;
            for n in 0..cands.len() {
                if n == head {
                    cands[head..].sort_by(order);
                }
                if self.blink > 0 && self.rand() % 1000 < self.blink {
                    continue;
                }
                chosen = Some(cands[n]);
                break;
            }
            self.cands = cands;
            return chosen.map(|c| self.take_screened(j, c));
        }
        let mut best: Option<(usize, f64)> = None;
        let mut feasible = 0;
        let mut tried = 0;
        let mut slow = 0;
        // Bound exact replays per route so one route's near-ties cannot
        // exhaust the allowance before other routes are tried.
        let mut per_route: Vec<(u32, u8)> = Vec::new();
        let mut tried_empty = false;
        for n in 0..cands.len() {
            if tried >= exact_tries.max(1) * 12 || feasible >= exact_tries {
                break;
            }
            if n == head {
                cands[head..].sort_by(order);
            }
            let c = &cands[n];
            if self.blink > 0 && self.rand() % 1000 < self.blink {
                continue;
            }
            match per_route.iter_mut().find(|(v, _)| *v == c.v) {
                Some((_, n)) if *n >= 3 => continue,
                Some((_, n)) => *n += 1,
                None => per_route.push((c.v, 1)),
            }
            if self.ctx.vehs[c.v as usize].exact_only {
                if slow >= 2 {
                    continue;
                }
                slow += 1;
            }
            if let Some((_, d)) = best {
                if c.delta > d + 1e-9 && feasible > 0 {
                    // Screened deltas are estimates; keep a couple more tries.
                }
            }
            tried += 1;
            let v = c.v as usize;
            tried_empty |= self.plan.routes[v].is_empty();
            let route = std::mem::take(&mut self.plan.routes[v]);
            self.ctx.build(&route, j, c, &mut self.buf);
            self.plan.routes[v] = route;
            let buf = std::mem::take(&mut self.buf);
            let cost = self.ctx.eval(v, &buf, &mut self.sc);
            if let Some(cost) = cost {
                let delta = cost - self.plan.costs[v];
                if best.is_none_or(|(_, d)| delta < d) {
                    best = Some((v, delta));
                    self.best_buf.clear();
                    self.best_buf.extend_from_slice(&buf);
                }
                feasible += 1;
            }
            self.buf = buf;
        }
        // Cheap positions on occupied routes can all fail full replay, for
        // example on existing cargo exposure. Before giving up on required
        // work, also replay a few empty vehicles regardless of opening cost.
        // Optional work retains the dear-to-open heuristic, which improved
        // coverage in the earlier 100k experiment. Exact-only routes retain
        // the ordinary bounded candidate search.
        if best.is_none() && !tried_empty {
            let mut empty: Vec<usize> = (0..cands.len())
                .filter(|&n| {
                    let c = &cands[n];
                    let veh = &self.ctx.vehs[c.v as usize];
                    self.plan.routes[c.v as usize].is_empty()
                        && !veh.exact_only
                        && (self.required[j] || veh.dear_to_open)
                })
                .collect();
            empty.sort_by(|&a, &b| cands[a].delta.total_cmp(&cands[b].delta));
            let mut opened: Vec<u32> = Vec::new();
            for n in empty {
                let c = cands[n];
                if opened.contains(&c.v) {
                    continue;
                }
                if opened.len() >= EMPTY_TRIES {
                    break;
                }
                opened.push(c.v);
                let v = c.v as usize;
                let route = std::mem::take(&mut self.plan.routes[v]);
                self.ctx.build(&route, j, &c, &mut self.buf);
                self.plan.routes[v] = route;
                let buf = std::mem::take(&mut self.buf);
                if let Some(cost) = self.ctx.eval(v, &buf, &mut self.sc) {
                    let delta = cost - self.plan.costs[v];
                    if best.is_none_or(|(_, d)| delta < d) {
                        best = Some((v, delta));
                        self.best_buf.clear();
                        self.best_buf.extend_from_slice(&buf);
                    }
                }
                self.buf = buf;
            }
        }
        self.cands = cands;
        best
    }

    /// Choose candidate `c` of job `j` without replay.
    fn take_screened(&mut self, j: usize, c: Cand) -> (usize, f64) {
        let v = c.v as usize;
        self.ctx
            .build(&self.plan.routes[v], j, &c, &mut self.best_buf);
        self.unchecked = true;
        (v, c.delta)
    }

    fn apply_best(&mut self, j: usize, v: usize) {
        let seq = std::mem::take(&mut self.best_buf);
        self.plan.routes[v].clear();
        self.plan.routes[v].extend_from_slice(&seq);
        self.best_buf = seq;
        let ok = self.refresh(v);
        debug_assert!(ok || self.unchecked);
        if !ok {
            // Replay disagreement: undo by removing the job again; the job's
            // later insertions replay their candidates.
            if self.unchecked {
                self.screen_misses += 1;
                self.shortcut_off[j] = true;
            }
            self.plan.routes[v].retain(|s| s.job as usize != j);
            self.refresh(v);
            return;
        }
        self.plan.owner[j] = v as u32;
    }

    /// Vehicles whose routes may exchange tails: the same end, shift start and
    /// end and duration limit keep every latest start of a moved tail valid.
    fn tails_compatible(&self, a: usize, b: usize) -> bool {
        let (x, y) = (&self.ctx.p.vehicles[a], &self.ctx.p.vehicles[b]);
        x.end == y.end && x.shift == y.shift && self.ctx.vehs[a].max_dur == self.ctx.vehs[b].max_dur
    }

    /// The cheapest improving move of `u` with its granular neighbours on
    /// other routes, screened in O(1) on the route caches: relocate next to
    /// the neighbour, swap with it, or exchange tails so that it follows `u`.
    fn best_move(&mut self, u: usize) -> Option<(f64, Move)> {
        let a = self.plan.owner[u];
        if a == NONE || self.plan.opaque[a as usize] {
            return None;
        }
        let a = a as usize;
        if self.near[u].is_none() {
            self.near[u] = Some(self.proximity_list(u));
        }
        let near = self.near[u].take()?;
        let ctx = &self.ctx;
        let plan = &self.plan;
        let ca = &plan.caches[a];
        let na = plan.routes[a].len();
        let ka = plan.pos[u] as usize + 1;
        let ra = &ctx.vehs[a].rates;
        let locked_a = ctx.vehs[a].locked.len();
        let fixed_a = if na == 1 && locked_a == 0 {
            ra.per_vehicle
        } else {
            0.
        };
        let removal = ctx.removal(ca, ka);
        let eligible =
            |j: usize, v: usize| self.uniform || ctx.eligible[j].binary_search(&v).is_ok();
        let mut best: Option<(f64, Move)> = None;
        // Distances are compared before capacities and times are checked:
        // most moves are not cheaper than the best one so far.
        fn improves(best: &Option<(f64, Move)>, delta: f64) -> bool {
            delta < best.map_or(-1e-7, |(d, _)| d)
        }
        let mut order: Vec<u32> = Vec::new();
        for &w in near.iter() {
            let w = w as usize;
            let b = plan.owner[w];
            if b as usize == a
                && self.within > 0
                && plan.plain_route[a]
                && ka > locked_a
                && self.ls_job[w]
            {
                // Move u next to w on its own route: re-time the stretch
                // between the two positions exactly.
                let kw = plan.pos[w] as usize + 1;
                let route = &plan.routes[a];
                let here = ctx.jobs[u].acts[0].loc;
                let gone = ctx.dist(ca.loc[ka - 1], ca.loc[ka + 1])
                    - (ca.cum_d[ka + 1] - ca.cum_d[ka - 1]);
                for after in [false, true] {
                    let target = if after { kw } else { kw - 1 };
                    // Nodes target and ka - 1 bound the change when u moves
                    // earlier; nodes ka - 1 and target + 1 when it moves later.
                    if target + 1 == ka
                        || target == ka
                        || target < locked_a
                        || target.abs_diff(ka) > self.within
                    {
                        continue;
                    }
                    let longer =
                        gone + ctx.dist(ca.loc[target], here) + ctx.dist(here, ca.loc[target + 1])
                            - ca.edge_d[target];
                    let delta = longer * ra.per_distance_m;
                    if !improves(&best, delta) || ca.dist + longer > ctx.vehs[a].max_dist + EPS {
                        continue;
                    }
                    order.clear();
                    let (from, to) = if target < ka {
                        order.push(u as u32);
                        order.extend(route[target..ka - 1].iter().map(|s| s.job));
                        (target, ka + 1)
                    } else {
                        order.extend(route[ka..target].iter().map(|s| s.job));
                        order.push(u as u32);
                        (ka - 1, target + 1)
                    };
                    if ctx.stretch(ca, from, &order, to).is_some() {
                        best = Some((delta, Move::Within { u, w, after }));
                    }
                }
                continue;
            }
            if b == NONE || b as usize == a || !self.ls_job[w] || plan.opaque[b as usize] {
                continue;
            }
            let b = b as usize;
            let (cb, nb) = (&plan.caches[b], plan.routes[b].len());
            let kb = plan.pos[w] as usize + 1;
            let (vb, rb) = (&ctx.vehs[b], &ctx.vehs[b].rates);
            let locked_b = vb.locked.len();
            // Relocate u before or after w.
            if let Some(out) = removal {
                if eligible(u, b) && nb < vb.max_stops && ka > locked_a {
                    for (after, k) in [(false, kb - 1), (true, kb)] {
                        if k < locked_b {
                            continue;
                        }
                        let add = ctx.place_detour(cb, k, u, k + 1);
                        let delta = out * ra.per_distance_m + add * rb.per_distance_m - fixed_a;
                        if improves(&best, delta)
                            && ca.dist + out <= ctx.vehs[a].max_dist + EPS
                            && cb.dist + add <= vb.max_dist + EPS
                            && ctx.place_fits(b, cb, k, u, None)
                        {
                            best = Some((delta, Move::Relocate { u, w, after }));
                        }
                    }
                }
            }
            // Swap u and w.
            if ka > locked_a && kb > locked_b && eligible(u, b) && eligible(w, a) {
                let da = ctx.place_detour(ca, ka - 1, w, ka + 1);
                let db = ctx.place_detour(cb, kb - 1, u, kb + 1);
                let delta = da * ra.per_distance_m + db * rb.per_distance_m;
                if improves(&best, delta)
                    && ca.dist + da <= ctx.vehs[a].max_dist + EPS
                    && cb.dist + db <= vb.max_dist + EPS
                    && ctx.place_fits(a, ca, ka - 1, w, Some(u))
                    && ctx.place_fits(b, cb, kb - 1, u, Some(w))
                {
                    best = Some((delta, Move::Swap { u, w }));
                }
            }
            // 2-opt*: A keeps its stops through u, then B's from w; B keeps
            // its stops before w, then A's after u.
            if plan.plain_route[a]
                && plan.plain_route[b]
                && ka >= locked_a
                && kb > locked_b
                && self.tails_compatible(a, b)
            {
                let (la, lb) = (ka + (nb + 1 - kb), (kb - 1) + (na - ka));
                let dist_a =
                    ca.cum_d[ka] + ctx.dist(ca.loc[ka], cb.loc[kb]) + (cb.dist - cb.cum_d[kb]);
                let dist_b = cb.cum_d[kb - 1]
                    + ctx.dist(cb.loc[kb - 1], ca.loc[ka + 1])
                    + (ca.dist - ca.cum_d[ka + 1]);
                let empty_b = lb == 0 && locked_b == 0;
                let delta = (dist_a - ca.dist) * ra.per_distance_m
                    + (dist_b - cb.dist) * rb.per_distance_m
                    - if empty_b { rb.per_vehicle } else { 0. };
                let in_time = || {
                    let arr_w = ca.dep[ka] + ctx.tlb(ca.loc[ka], cb.loc[kb]);
                    let arr_x = cb.dep[kb - 1] + ctx.tlb(cb.loc[kb - 1], ca.loc[ka + 1]);
                    arr_w <= cb.latest[kb] + EPS && arr_x <= ca.latest[ka + 1] + EPS
                };
                let fits = || {
                    (0..ctx.dims).all(|d| {
                        (ca.load[0][d] - ca.load[ka][d]) + cb.load[kb - 1][d]
                            <= ctx.vehs[a].cap[d] + EPS
                            && (cb.load[0][d] - cb.load[kb - 1][d]) + ca.load[ka][d]
                                <= vb.cap[d] + EPS
                    })
                };
                let tails_ok = || {
                    self.uniform
                        || (plan.routes[b][kb - 1..]
                            .iter()
                            .all(|s| eligible(s.job as usize, a))
                            && plan.routes[a][ka..]
                                .iter()
                                .all(|s| eligible(s.job as usize, b)))
                };
                if improves(&best, delta)
                    && la <= ctx.vehs[a].max_stops
                    && lb <= vb.max_stops
                    && dist_a <= ctx.vehs[a].max_dist + EPS
                    && dist_b <= vb.max_dist + EPS
                    && in_time()
                    && fits()
                    && tails_ok()
                {
                    best = Some((delta, Move::Tails { u, w }));
                }
            }
        }
        if best.is_none() && self.swap_star > 0 && plan.plain_route[a] && ka > locked_a {
            let qu = &ctx.jobs[u].initial;
            // u's best places per route, then each neighbour's place on u's route.
            let mut top_u: Vec<(usize, [(f64, usize); 3])> = Vec::new();
            for &w in near.iter().take(self.swap_star) {
                let w = w as usize;
                let b = plan.owner[w];
                if b == NONE || b as usize == a || !self.ls_job[w] {
                    continue;
                }
                let b = b as usize;
                let (cb, nb, vb) = (&plan.caches[b], plan.routes[b].len(), &ctx.vehs[b]);
                let kb = plan.pos[w] as usize + 1;
                if plan.opaque[b]
                    || !plan.plain_route[b]
                    || kb <= vb.locked.len()
                    || !eligible(u, b)
                    || !eligible(w, a)
                {
                    continue;
                }
                let qw = &ctx.jobs[w].initial;
                if !(0..ctx.dims).all(|d| {
                    ca.load[0][d] - qu[d] + qw[d] <= ctx.vehs[a].cap[d] + EPS
                        && cb.load[0][d] - qw[d] + qu[d] <= vb.cap[d] + EPS
                }) {
                    continue;
                }
                let (Some(out_u), Some(out_w)) = (removal, ctx.removal(cb, kb)) else {
                    continue;
                };
                let tu = match top_u.iter().find(|(r, _)| *r == b) {
                    Some((_, t)) => *t,
                    None => {
                        let t = ctx.top3(cb, nb, vb.locked.len(), u);
                        top_u.push((b, t));
                        t
                    }
                };
                // Not next to the job leaving: that is a plain swap.
                let free = |t: [(f64, usize); 3], k: usize| {
                    t.into_iter()
                        .find(|(d, at)| d.is_finite() && *at + 1 != k && *at != k)
                };
                let Some((in_u, ku)) = free(tu, kb) else {
                    continue;
                };
                let Some((in_w, kw)) = free(ctx.top3(ca, na, locked_a, w), ka) else {
                    continue;
                };
                let (da, db) = (out_u + in_w, out_w + in_u);
                let delta = da * ra.per_distance_m + db * vb.rates.per_distance_m;
                if improves(&best, delta)
                    && ca.dist + da <= ctx.vehs[a].max_dist + EPS
                    && cb.dist + db <= vb.max_dist + EPS
                {
                    best = Some((delta, Move::SwapStar { u, w, ku, kw }));
                }
            }
        }
        self.near[u] = Some(near);
        best
    }

    /// Apply a screened move and keep it only if the replayed routes are
    /// feasible and cheaper. Records the routes in `touched` first.
    fn apply_move(&mut self, mv: Move, touched: &mut Vec<(usize, Vec<Stop>, f64)>) -> bool {
        let (u, w) = mv.jobs();
        let (a, b) = (self.plan.owner[u] as usize, self.plan.owner[w] as usize);
        if let Move::Within { after, .. } = mv {
            if !touched.iter().any(|t| t.0 == a) {
                touched.push((a, self.plan.routes[a].clone(), self.plan.costs[a]));
            }
            let before = self.plan.routes[a].clone();
            let old = self.plan.costs[a];
            let (pu, pw) = (self.plan.pos[u] as usize, self.plan.pos[w] as usize);
            let stop = self.plan.routes[a].remove(pu);
            let at = pw + usize::from(after) - usize::from(pw > pu);
            self.plan.routes[a].insert(at, stop);
            if !self.refresh(a) || self.plan.costs[a] > old - 1e-7 {
                self.ls_reverts += 1;
                self.plan.routes[a] = before;
                self.refresh(a);
                return false;
            }
            self.ls_moves += 1;
            return true;
        }
        if let Move::Chain { .. } = mv {
            return self.apply_chain(mv, touched);
        }
        for v in [a, b] {
            if !touched.iter().any(|t| t.0 == v) {
                touched.push((v, self.plan.routes[v].clone(), self.plan.costs[v]));
            }
        }
        let before = (self.plan.routes[a].clone(), self.plan.routes[b].clone());
        let old = self.plan.costs[a] + self.plan.costs[b];
        let (pu, pw) = (self.plan.pos[u] as usize, self.plan.pos[w] as usize);
        match mv {
            Move::Relocate { after, .. } => {
                let stop = self.plan.routes[a].remove(pu);
                self.plan.routes[b].insert(pw + usize::from(after), stop);
            }
            Move::Swap { .. } => {
                let (x, y) = (self.plan.routes[a][pu], self.plan.routes[b][pw]);
                self.plan.routes[a][pu] = y;
                self.plan.routes[b][pw] = x;
            }
            Move::Tails { .. } => {
                let tail_a = self.plan.routes[a].split_off(pu + 1);
                let tail_b = self.plan.routes[b].split_off(pw);
                self.plan.routes[a].extend(tail_b);
                self.plan.routes[b].extend(tail_a);
            }
            Move::SwapStar { ku, kw, .. } => {
                // Insertion nodes refer to the routes before the removals.
                let x = self.plan.routes[a].remove(pu);
                let y = self.plan.routes[b].remove(pw);
                self.plan.routes[a].insert(kw - usize::from(kw > pu), y);
                self.plan.routes[b].insert(ku - usize::from(ku > pw), x);
            }
            Move::Within { .. } | Move::Chain { .. } => unreachable!("applied above"),
        }
        let ok = self.refresh(a) && self.refresh(b);
        if !ok || self.plan.costs[a] + self.plan.costs[b] > old - 1e-7 {
            self.ls_reverts += 1;
            (self.plan.routes[a], self.plan.routes[b]) = before;
            self.refresh(a);
            self.refresh(b);
            return false;
        }
        for v in [a, b] {
            for s in &self.plan.routes[v] {
                self.plan.owner[s.job as usize] = v as u32;
            }
        }
        self.ls_moves += 1;
        true
    }

    /// `polish` from every local-search job, until no move improves or the
    /// deadline; outside the annealing, so nothing is rolled back.
    fn polish_all(&mut self, deadline: Instant) {
        if !self.ls {
            return;
        }
        for _ in 0..8 {
            let before = self.ls_moves;
            let seeds: Vec<usize> = (0..self.ctx.jobs.len())
                .filter(|&j| self.ls_job[j] && self.plan.owner[j] != NONE)
                .collect();
            for chunk in seeds.chunks(64) {
                if Instant::now() >= deadline {
                    return;
                }
                self.polish(chunk, &mut Vec::new());
            }
            if self.ls_moves == before {
                return;
            }
        }
    }

    /// Granular local search from `seeds`: apply the best improving move of
    /// each queued job; moved jobs are queued again. Bounded per call.
    fn polish(&mut self, seeds: &[usize], touched: &mut Vec<(usize, Vec<Stop>, f64)>) {
        let mut queue: Vec<usize> = seeds
            .iter()
            .copied()
            .filter(|&u| self.ls_job[u] && self.plan.owner[u] != NONE)
            .collect();
        let mut budget = 2 * queue.len() + 8;
        while let Some(u) = queue.pop() {
            if budget == 0 {
                break;
            }
            let mut found = self.best_move(u);
            if found.is_none() && self.chains {
                found = self.best_chain(u);
            }
            let Some((_, mv)) = found else {
                continue;
            };
            budget -= 1;
            if self.apply_move(mv, touched) {
                let (_, w) = mv.jobs();
                queue.push(w);
                queue.push(u);
            }
        }
    }

    /// Mark the granular neighbours of job `j` and the vehicles serving them.
    fn mark_near(&mut self, j: usize) {
        if self.near[j].is_none() {
            self.near[j] = Some(self.proximity_list(j));
        }
        self.near_stamp = self.near_stamp.wrapping_add(1);
        if self.near_stamp == 0 {
            self.near_mark.fill(0);
            self.veh_mark.fill(0);
            self.near_stamp = 1;
        }
        let list = self.near[j].as_deref().unwrap_or(&[]);
        for &w in list {
            self.near_mark[w as usize] = self.near_stamp;
            let o = self.plan.owner[w as usize];
            if o != NONE {
                self.veh_mark[o as usize] = self.near_stamp;
            }
        }
    }

    /// The `GRANULAR` jobs closest to `j` by the proximity of Vidal et al.
    /// (2013): travel distance plus 0.2 times the least waiting and 1.0 times
    /// the least time-window violation between the two first activities, in
    /// the better of the two orders, at their first places. Nearest first:
    /// SWAP* tries a prefix.
    fn proximity_list(&self, j: usize) -> Box<[u32]> {
        let first = |x: usize| {
            let job = &self.ctx.jobs[x];
            let a = &job.acts[job.patterns[0].0[0] as usize];
            let open = a.windows.first().map_or(0., |w| w.0);
            let close = a.windows.last().map_or(f64::INFINITY, |w| w.1);
            (a, open, close)
        };
        let one_way = |(from, fe, fl): (&Act, f64, f64), (to, te, tl): (&Act, f64, f64)| {
            let t = self.ctx.tlb(from.loc, to.loc);
            self.ctx.dist(from.loc, to.loc)
                + 0.2 * (te - from.service - t - fl).max(0.)
                + (fe + from.service + t - tl).max(0.)
        };
        let a = first(j);
        let mut all: Vec<(f64, u32)> = (0..self.ctx.jobs.len())
            .filter(|&x| x != j)
            .map(|x| {
                let b = first(x);
                (one_way(a, b).min(one_way(b, a)), x as u32)
            })
            .filter(|(score, _)| score.is_finite())
            .collect();
        let order = |x: &(f64, u32), y: &(f64, u32)| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1));
        if all.len() > GRANULAR {
            all.select_nth_unstable_by(GRANULAR - 1, order);
            all.truncate(GRANULAR);
        }
        all.sort_unstable_by(order);
        all.into_iter().map(|(_, x)| x).collect()
    }

    /// The movable jobs among those most related to `seed`, nearest first,
    /// scored by rank. The ranking over all jobs is computed once per seed.
    fn related_to(&mut self, seed: usize, out: &mut Vec<(f64, usize)>) {
        let indexed = self.near_index.is_some();
        if self.related[seed].is_none() {
            let mut all: Vec<(f64, u32)> = if indexed {
                let mut pool = Vec::with_capacity(6 * RELATED);
                self.related_pool(seed, 4 * RELATED, false, &mut pool);
                pool.into_iter()
                    .map(|x| (self.indexed_relatedness(seed, x as usize), x))
                    .collect()
            } else {
                (0..self.ctx.jobs.len())
                    .filter(|&x| x != seed)
                    .map(|x| (self.relatedness(seed, x), x as u32))
                    .collect()
            };
            if all.len() > RELATED {
                all.select_nth_unstable_by(RELATED - 1, |a, b| a.0.total_cmp(&b.0));
                all.truncate(RELATED);
            }
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            self.related[seed] = Some(all.into_iter().map(|(_, x)| x).collect());
        }
        out.clear();
        let list = self.related[seed].as_deref().unwrap_or(&[]);
        for (rank, &x) in list.iter().enumerate() {
            if self.movable(x as usize) {
                out.push((rank as f64, x as usize));
            }
        }
        // With at least `RUIN_NEAR` movable jobs among them, these are the
        // nearest movable jobs of all. Otherwise (much unassigned or frozen
        // work near the seed) rank every movable job.
        if out.len() < RUIN_NEAR && list.len() == RELATED {
            out.clear();
            if indexed {
                let mut pool = Vec::with_capacity(3 * RUIN_NEAR);
                self.related_pool(seed, 2 * RUIN_NEAR, true, &mut pool);
                out.extend(
                    pool.into_iter()
                        .map(|x| (self.indexed_relatedness(seed, x as usize), x as usize)),
                );
                return;
            }
            for x in 0..self.ctx.jobs.len() {
                if x != seed && self.movable(x) {
                    out.push((self.relatedness(seed, x), x));
                }
            }
        }
    }

    /// `relatedness` from the planar anchors (unrounded distances) when the
    /// index has them.
    fn indexed_relatedness(&self, a: usize, b: usize) -> f64 {
        let Some(near) = self
            .near_index
            .as_ref()
            .filter(|near| !near.jobs.is_empty())
        else {
            return self.relatedness(a, b);
        };
        let (x, y) = (&near.jobs[a], &near.jobs[b]);
        let apart = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
        (x.release - y.release).abs() * self.ctx.gap_m_per_s
            + apart(x.first, y.first)
            + apart(x.last, y.last)
            + if x.class == y.class {
                0.
            } else {
                OTHER_CLASS_M
            }
    }

    /// At least `want` jobs around `seed` (all of them when fewer exist
    /// within the scan bound), walking outwards from its first activity;
    /// only movable jobs with `movable`. Requires `near_index`.
    fn related_pool(&mut self, seed: usize, want: usize, movable: bool, out: &mut Vec<u32>) {
        let stamp = self.next_stamp();
        let job = &self.ctx.jobs[seed];
        let origin = job.acts[Self::anchors(job).0].loc;
        let ranked = match self.near_index.as_mut().map(|near| &mut near.space) {
            Some(Space::Table(table)) => Some(table.around(origin, &self.ctx)),
            _ => None,
        };
        let Some(near) = self.near_index.as_ref() else {
            return;
        };
        let budget = 64 * want;
        let mut scanned = 0usize;
        let mut take = |q: u32, out: &mut Vec<u32>| {
            let w = (q / 2) as usize;
            if w == seed || self.seen_job[w] == stamp {
                return;
            }
            self.seen_job[w] = stamp;
            if movable {
                let o = self.plan.owner[w];
                if o == NONE || self.ctx.frozen[w] || self.plan.opaque[o as usize] {
                    return;
                }
            }
            out.push(w as u32);
        };
        match &near.space {
            Space::Planar { grid, coordinates } => {
                let cell = grid.cell(coordinates[origin]);
                let (mut radius, mut last) = (0usize, None::<usize>);
                loop {
                    let inside = grid.ring(cell, radius, |q| {
                        scanned += 1;
                        take(q, out);
                    });
                    if !inside || scanned >= budget {
                        break;
                    }
                    // Past the first ring that fills the pool, a quarter as
                    // many rings again cover jobs closer than a corner of
                    // that ring.
                    match last {
                        None if out.len() >= want => last = Some(radius + 1 + radius / 4),
                        Some(end) if radius >= end => break,
                        _ => {}
                    }
                    radius += 1;
                }
            }
            Space::Table(table) => {
                // Locations come nearest first: the pool is full once it
                // holds `want` jobs.
                for &(location, _) in ranked.iter().flat_map(|x| x.iter()) {
                    if out.len() >= want || scanned >= budget {
                        break;
                    }
                    for &q in &table.points[location as usize] {
                        scanned += 1;
                        take(q, out);
                    }
                }
            }
        }
    }

    fn remove(&mut self, j: usize) {
        let v = self.plan.owner[j];
        if v == NONE {
            return;
        }
        let v = v as usize;
        self.plan.routes[v].retain(|s| s.job as usize != j);
        self.plan.owner[j] = NONE;
        self.refresh_shortened(v);
    }

    /// `remove` for several jobs; each route they leave is replayed once.
    fn remove_all(&mut self, jobs: &[usize]) {
        let stamp = self.next_stamp();
        let mut routes: Vec<usize> = Vec::new();
        for &j in jobs {
            let v = self.plan.owner[j];
            if v == NONE {
                continue;
            }
            self.seen_job[j] = stamp;
            self.plan.owner[j] = NONE;
            if !routes.contains(&(v as usize)) {
                routes.push(v as usize);
            }
        }
        for v in routes {
            let seen = &self.seen_job;
            self.plan.routes[v].retain(|s| seen[s.job as usize] != stamp);
            self.refresh_shortened(v);
        }
    }

    /// Replay route `v` after stops were taken out of it.
    fn refresh_shortened(&mut self, v: usize) {
        if !self.refresh(v) {
            // Triangle-inequality effects can make a shortened road route
            // infeasible. Eject further jobs until replay accepts it.
            let jobs: Vec<u32> = self.plan.routes[v].iter().map(|s| s.job).collect();
            for job in jobs.into_iter().rev() {
                if self.ctx.frozen[job as usize] || self.plan.owner[job as usize] == NONE {
                    continue;
                }
                self.plan.routes[v].retain(|s| s.job != job);
                self.plan.owner[job as usize] = NONE;
                if self.refresh(v) {
                    break;
                }
            }
        }
    }

    /// The solver's coverage order: missing protected jobs, unassigned
    /// priority, then unassigned count (lower is better).
    fn cover(&self, list: &[usize]) -> Cover {
        let required = list.iter().filter(|&&j| self.required[j]).count();
        let priority = list.iter().map(|&j| self.ctx.p.jobs[j].priority).sum();
        (required, priority, list.len())
    }

    /// The order of every saved incumbent and committed repair: coverage of
    /// the actual owners, then search cost (route costs plus any replan
    /// preference).
    fn key(&self) -> Key {
        (self.cover(&self.unassigned()), self.total_cost())
    }

    /// `key` for guided ejection repair: the priority of missing protected
    /// jobs does not count, so that repair, which also runs without search
    /// iterations, never trades one protected job for another on priority
    /// and keeps incumbent obligations. Protected coverage, the priority of
    /// other work, count and cost still rank as in `key`.
    fn repair_key(&self) -> Key {
        let missing = self.unassigned();
        let priority = missing
            .iter()
            .filter(|&&j| !self.required[j])
            .map(|&j| self.ctx.p.jobs[j].priority)
            .sum();
        let protected = missing.iter().filter(|&&j| self.required[j]).count();
        ((protected, priority, missing.len()), self.total_cost())
    }

    /// Install saved routes, rebuilding ownership and route caches.
    fn load_routes(&mut self, routes: Vec<Vec<Stop>>) {
        self.plan.routes = routes;
        self.plan.owner.iter_mut().for_each(|o| *o = NONE);
        for v in 0..self.plan.routes.len() {
            for i in 0..self.plan.routes[v].len() {
                let job = self.plan.routes[v][i].job as usize;
                self.plan.owner[job] = v as u32;
            }
            if !self.plan.opaque[v] {
                self.refresh(v);
            }
        }
    }

    fn unassigned(&self) -> Vec<usize> {
        (0..self.ctx.jobs.len())
            .filter(|&j| self.plan.owner[j] == NONE)
            .collect()
    }

    fn construct_single_route(&mut self, order: &mut [usize]) -> bool {
        if self.ctx.vehs.len() != 1
            || order.len() < 4096
            || !self.plan.routes[0].is_empty()
            || self.ctx.vehs[0].exact_only
            || self.ctx.frozen.iter().any(|x| *x)
            || self.partner.iter().any(Option::is_some)
            || self.ctx.eligible.iter().any(|v| v.first() != Some(&0))
        {
            return false;
        }
        // Whole-job blocks are a cold construction choice. Actual timing below
        // still enforces every load, clock, fuel, group and exposure constraint.
        order.sort_by(|&a, &b| {
            let ja = &self.ctx.jobs[a];
            let jb = &self.ctx.jobs[b];
            let la = ja.acts[ja.patterns[0].0[0] as usize].loc;
            let lb = jb.acts[jb.patterns[0].0[0] as usize].loc;
            self.required[b]
                .cmp(&self.required[a])
                .then(
                    self.ctx.p.jobs[b]
                        .priority
                        .cmp(&self.ctx.p.jobs[a].priority),
                )
                .then(ja.release.total_cmp(&jb.release))
                .then_with(|| match &self.ctx.p.travel {
                    TravelData::SyntheticEuclidean { coordinates_m, .. } => coordinates_m[la][0]
                        .total_cmp(&coordinates_m[lb][0])
                        .then(coordinates_m[la][1].total_cmp(&coordinates_m[lb][1])),
                    _ => la.cmp(&lb),
                })
                .then(a.cmp(&b))
        });
        let mut sequence = Vec::new();
        let mut ends = vec![0];
        for &j in order.iter() {
            let c = Cand {
                delta: 0.,
                v: 0,
                pattern: 0,
                i: 0,
                k: 0,
                places: self.ctx.default_places(0, j),
            };
            self.ctx.build(&[], j, &c, &mut self.buf);
            sequence.extend_from_slice(&self.buf);
            ends.push(sequence.len());
        }
        let mut count = order.len();
        if self.ctx.eval(0, &sequence, &mut self.sc).is_none() {
            if self.diag {
                let mut visits = Vec::new();
                let result = self
                    .ctx
                    .timed(0, &sequence, &mut self.sc, None, Some(&mut visits));
                eprintln!(
                    "{}",
                    serde_json::json!({"event":"single_route_block_failure",
                        "reason":format!("{:?}", result.err()),
                        "requested_stops":sequence.len(),"emitted_visits":visits.len(),
                        "last_visit":visits.last()})
                );
            }
            // Prefix feasibility need not be monotone for every routing model.
            // This is a bounded way to retain one timed prefix, never a proof
            // that remaining work is impossible or that the prefix is largest.
            let (mut lo, mut hi) = (0, order.len());
            while lo + 1 < hi {
                let mid = lo + (hi - lo) / 2;
                if self
                    .ctx
                    .eval(0, &sequence[..ends[mid]], &mut self.sc)
                    .is_some()
                {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            count = lo;
            sequence.truncate(ends[count]);
        }
        self.plan.routes[0] = sequence;
        if !self.refresh(0) {
            self.plan.routes[0].clear();
            self.refresh(0);
            return false;
        }
        for &j in &order[..count] {
            self.plan.owner[j] = 0;
        }
        self.single_block_construction = true;
        true
    }

    fn construct_dedicated_routes(&mut self, order: &[usize], deadline: Instant) -> bool {
        let Some(first) = self.ctx.jobs.first() else {
            return false;
        };
        let activities = first.acts.len();
        if self.ctx.jobs.iter().any(|j| j.acts.len() != activities)
            || self.ctx.vehs.iter().any(|v| v.max_stops >= activities * 2)
            || self.ctx.frozen.iter().any(|x| *x)
            || self.partner.iter().any(Option::is_some)
        {
            return false;
        }
        // Independent one-job routes need no scan of already full routes.
        // Cursors share the same static eligibility lists as ordinary search;
        // a failed temporal replay rotates rather than deleting a vehicle.
        let mut cursors = std::collections::HashMap::<usize, (usize, bool)>::new();
        for &j in order {
            if Instant::now() >= deadline {
                break;
            }
            let vehicles = self.ctx.eligible[j].clone();
            if vehicles.is_empty() {
                continue;
            }
            let (cursor, exhausted) = cursors.entry(vehicles.as_ptr() as usize).or_default();
            if *exhausted {
                continue;
            }
            let (mut scanned, mut tried) = (0, 0);
            let mut available = false;
            while scanned < vehicles.len() && tried < 64 {
                if scanned % 1024 == 0 && Instant::now() >= deadline {
                    break;
                }
                let v = vehicles[*cursor];
                *cursor = (*cursor + 1) % vehicles.len();
                scanned += 1;
                if !self.plan.routes[v].is_empty() || self.plan.opaque[v] {
                    continue;
                }
                available = true;
                tried += 1;
                let c = Cand {
                    delta: 0.,
                    v: v as u32,
                    pattern: 0,
                    i: 0,
                    k: 0,
                    places: self.ctx.default_places(v, j),
                };
                self.ctx.build(&[], j, &c, &mut self.buf);
                if self.ctx.eval(v, &self.buf, &mut self.sc).is_some() {
                    self.best_buf.clear();
                    self.best_buf.extend_from_slice(&self.buf);
                    self.apply_best(j, v);
                    break;
                }
            }
            if scanned == vehicles.len() && !available {
                *exhausted = true;
            }
        }
        true
    }

    fn construct(&mut self, deadline: Instant) {
        let mut order: Vec<usize> = self.unassigned();
        order.sort_by(|&a, &b| {
            let ja = &self.ctx.jobs[a];
            let jb = &self.ctx.jobs[b];
            self.ctx.frozen[b]
                .cmp(&self.ctx.frozen[a])
                .then(self.required[b].cmp(&self.required[a]))
                .then(
                    self.ctx.p.jobs[b]
                        .priority
                        .cmp(&self.ctx.p.jobs[a].priority),
                )
                .then(ja.release.total_cmp(&jb.release))
                .then(self.ctx.eligible[a].len().cmp(&self.ctx.eligible[b].len()))
                .then(a.cmp(&b))
        });
        if Instant::now() < deadline
            && (self.construct_single_route(&mut order)
                || self.construct_dedicated_routes(&order, deadline))
        {
            return;
        }
        for j in order {
            if Instant::now() >= deadline {
                break;
            }
            let vehicles = self.ctx.eligible[j].clone();
            if let Some((v, _)) = self.best_insertion(j, &vehicles, 3) {
                self.apply_best(j, v);
            }
        }
    }

    /// First block of a route: the stops until the vehicle is first empty.
    fn first_cut(&self, v: usize) -> usize {
        let c = &self.plan.caches[v];
        let n = self.plan.routes[v].len();
        for k in 1..=n {
            if c.load[k][..self.ctx.dims].iter().all(|x| x.abs() <= 1e-6) {
                return k;
            }
        }
        n
    }

    /// Cheapest exact interleaving of `jobs` placed before `cont`.
    fn best_block(&mut self, v: usize, jobs: &[usize], cont: &[Stop]) -> Option<(f64, Vec<Stop>)> {
        let mut best: Option<(f64, Vec<Stop>)> = None;
        let mut seq: Vec<Stop> = Vec::new();
        for block in self.interleavings(v, jobs) {
            seq.clear();
            seq.extend_from_slice(&block);
            seq.extend_from_slice(cont);
            if let Some(c) = self.ctx.eval(v, &seq, &mut self.sc) {
                if best.as_ref().is_none_or(|b| c < b.0) {
                    best = Some((c, seq.clone()));
                }
            }
        }
        best
    }

    /// Every precedence-feasible interleaving of the given jobs' activities.
    fn interleavings(&self, v: usize, jobs: &[usize]) -> Vec<Vec<Stop>> {
        let mut out = Vec::new();
        let mut cur: Vec<Stop> = Vec::new();
        let total: usize = jobs.iter().map(|&j| self.ctx.jobs[j].acts.len()).sum();
        fn rec(
            search: &Search<'_>,
            v: usize,
            jobs: &[usize],
            cur: &mut Vec<Stop>,
            total: usize,
            out: &mut Vec<Vec<Stop>>,
        ) {
            if out.len() >= 48 {
                return;
            }
            if cur.len() == total {
                out.push(cur.clone());
                return;
            }
            for &j in jobs {
                let job = &search.ctx.jobs[j];
                let places = search.ctx.default_places(v, j);
                let placed = |cur: &[Stop], a: usize| {
                    cur.iter().any(|s| s.job == j as u32 && s.act == a as u16)
                };
                for (a, &place) in places.iter().enumerate().take(job.acts.len()) {
                    if placed(cur, a) {
                        continue;
                    }
                    let ready = job
                        .edges
                        .iter()
                        .filter(|[_, b]| *b == a)
                        .all(|[x, _]| placed(cur, *x));
                    if ready {
                        cur.push(Stop {
                            job: j as u32,
                            act: a as u16,
                            place: place as u16,
                        });
                        rec(search, v, jobs, cur, total, out);
                        cur.pop();
                    }
                }
            }
        }
        rec(self, v, jobs, &mut cur, total, &mut out);
        out
    }

    /// Re-solve the first blocks of one vehicle class as a b-matching:
    /// vehicles keep their continuation after the first empty point; pooled
    /// first-block jobs plus unassigned jobs of the class are reassigned by
    /// augmenting paths over individually feasible (vehicle, job) pairs, then
    /// each vehicle's set is sequenced exactly. Applied only if coverage
    /// improves, or stays equal at lower cost.
    fn first_block_matching(&mut self, seed: usize, deadline: Instant) -> bool {
        let class: Vec<usize> = self.ctx.eligible[seed]
            .iter()
            .copied()
            .filter(|&v| {
                !self.plan.opaque[v]
                    && self.ctx.vehs[v].locked.is_empty()
                    && !self.ctx.vehs[v].exact_only
            })
            .collect();
        if class.is_empty() || class.len() > 400 {
            return false;
        }
        let before = self.key();
        // Pool and continuations.
        let mut pool: Vec<usize> = Vec::new();
        let mut cont: Vec<Vec<Stop>> = Vec::with_capacity(class.len());
        let mut cap: Vec<usize> = Vec::with_capacity(class.len());
        let mut current_block: Vec<Vec<usize>> = Vec::with_capacity(class.len());
        let snapshot: Vec<(usize, Vec<Stop>, f64)> = class
            .iter()
            .map(|&v| (v, self.plan.routes[v].clone(), self.plan.costs[v]))
            .collect();
        for &v in &class {
            let cut = self.first_cut(v);
            let route = &self.plan.routes[v];
            let mut block_jobs: Vec<usize> = Vec::new();
            for st in &route[..cut] {
                let j = st.job as usize;
                if !block_jobs.contains(&j) {
                    block_jobs.push(j);
                }
            }
            if block_jobs.iter().any(|&j| self.ctx.frozen[j]) {
                cont.push(Vec::new());
                cap.push(0);
                current_block.push(Vec::new());
                continue;
            }
            cap.push(block_jobs.len().max(2));
            let base = pool.len();
            current_block.push((base..base + block_jobs.len()).collect());
            pool.extend(block_jobs.iter().copied());
            cont.push(route[cut..].to_vec());
            continue;
        }
        let class_ptr = &self.ctx.eligible[seed];
        for u in self.unassigned() {
            if Arc::ptr_eq(&self.ctx.eligible[u], class_ptr) && !pool.contains(&u) {
                pool.push(u);
            }
        }
        if pool.len() > 600 {
            return false;
        }
        // Individually feasible edges.
        let mut edges: Vec<Vec<usize>> = vec![Vec::new(); class.len()];
        let mut seq: Vec<Stop> = Vec::new();
        for (ci, &v) in class.iter().enumerate() {
            if cap[ci] == 0 {
                continue;
            }
            if Instant::now() >= deadline {
                return false;
            }
            for (pi, &j) in pool.iter().enumerate() {
                if pi % 64 == 63 && Instant::now() >= deadline {
                    return false;
                }
                if !self.ctx.eligible[j].contains(&v) {
                    continue;
                }
                let mut ok = false;
                let places = self.ctx.default_places(v, j);
                for (a, b) in self.ctx.jobs[j].patterns.clone() {
                    seq.clear();
                    seq.extend(a.iter().map(|&x| Stop {
                        job: j as u32,
                        act: x,
                        place: places[x as usize] as u16,
                    }));
                    seq.extend(b.iter().map(|&x| Stop {
                        job: j as u32,
                        act: x,
                        place: places[x as usize] as u16,
                    }));
                    seq.extend_from_slice(&cont[ci]);
                    if self.ctx.eval(v, &seq, &mut self.sc).is_some() {
                        ok = true;
                        break;
                    }
                }
                if ok {
                    edges[ci].push(pi);
                }
            }
        }
        // Pair-aware assignment: a vehicle's first block takes one or two pool
        // jobs, and only sets sequenced exactly with the continuation count.
        let mut job_edges: Vec<Vec<usize>> = vec![Vec::new(); pool.len()];
        for (ci, list) in edges.iter().enumerate() {
            for &pi in list {
                job_edges[pi].push(ci);
            }
        }
        let mut options: Vec<Vec<(Vec<usize>, Vec<Stop>)>> = vec![Vec::new(); class.len()];
        for (ci, &v) in class.iter().enumerate() {
            if cap[ci] == 0 {
                continue;
            }
            if Instant::now() >= deadline {
                return false;
            }
            let mut singles: Vec<(f64, usize, Vec<Stop>)> = Vec::new();
            for &pi in &edges[ci] {
                if let Some((c, r)) = self.best_block(v, &[pool[pi]], &cont[ci]) {
                    singles.push((c, pi, r));
                }
            }
            singles.sort_by(|x, y| x.0.total_cmp(&y.0));
            singles.truncate(30);
            if !current_block[ci].is_empty() {
                options[ci].push((current_block[ci].clone(), self.plan.routes[v].clone()));
            }
            for (_, pi, r) in &singles {
                options[ci].push((vec![*pi], r.clone()));
            }
            if cap[ci] >= 2 {
                for x in 0..singles.len() {
                    if Instant::now() >= deadline {
                        return false;
                    }
                    for y in x + 1..singles.len() {
                        let (pa, pb) = (singles[x].1, singles[y].1);
                        if let Some((_, r)) = self.best_block(v, &[pool[pa], pool[pb]], &cont[ci]) {
                            options[ci].push((vec![pa, pb], r));
                        }
                    }
                }
            }
        }
        // Critical jobs cannot be inserted after the first block of any class
        // vehicle; they must be covered by the assignment itself.
        let mut critical = vec![true; pool.len()];
        let mut cont_cache = Cache::default();
        for (ci, &v) in class.iter().enumerate() {
            if cap[ci] == 0 || cont[ci].is_empty() {
                continue;
            }
            if Instant::now() >= deadline {
                return false;
            }
            if self
                .ctx
                .record(v, &cont[ci], &mut self.sc, &mut cont_cache)
                .is_none()
            {
                continue;
            }
            for (pi, &j) in pool.iter().enumerate() {
                if !critical[pi] || !self.ctx.eligible[j].contains(&v) {
                    continue;
                }
                self.cands.clear();
                let mut cands = std::mem::take(&mut self.cands);
                self.ctx
                    .candidates(v, &cont_cache, &cont[ci], j, None, &mut cands);
                cands.retain(|c| c.i >= 1);
                cands.sort_by(|x, y| x.delta.total_cmp(&y.delta));
                for c in cands.iter().take(3) {
                    self.ctx.build(&cont[ci], j, c, &mut self.buf);
                    let buf = std::mem::take(&mut self.buf);
                    if self.ctx.eval(v, &buf, &mut self.sc).is_some() {
                        critical[pi] = false;
                    }
                    self.buf = buf;
                    if !critical[pi] {
                        break;
                    }
                }
                self.cands = cands;
            }
        }
        // Local search over choices: maximize covered protected jobs, covered
        // priority, covered critical jobs, then covered jobs, in that order
        // (the plan order, with critical jobs ahead among equals). Moves give
        // an uncovered job a slot, displacing jobs of that vehicle's current
        // choice or stealing a partner from another.
        let mut choice: Vec<Option<usize>> = vec![None; class.len()];
        let mut owner: Vec<Option<usize>> = vec![None; pool.len()];
        let worth: Vec<Worth> = pool
            .iter()
            .zip(&critical)
            .map(|(&j, &crit)| {
                [
                    i64::from(self.required[j]),
                    self.ctx.p.jobs[j].priority.min(i64::MAX as u64 / 4096) as i64,
                    i64::from(crit),
                    1,
                ]
            })
            .collect();
        let weight = |pi: usize| worth[pi];
        // Start from the current first blocks; search only improves on them.
        for ci in 0..class.len() {
            if current_block[ci].is_empty() {
                continue;
            }
            if let Some(oi) = options[ci]
                .iter()
                .position(|(jobs, _)| *jobs == current_block[ci])
            {
                choice[ci] = Some(oi);
                for &pi in &options[ci][oi].0 {
                    owner[pi] = Some(ci);
                }
            }
        }
        let mut by_job: Vec<Vec<(usize, usize)>> = vec![Vec::new(); pool.len()];
        for (ci, opts) in options.iter().enumerate() {
            for (oi, (jobs, _)) in opts.iter().enumerate() {
                for &pi in jobs {
                    by_job[pi].push((ci, oi));
                }
            }
        }
        let value = |owner: &[Option<usize>]| -> Worth {
            let mut sum = [0; 4];
            for pi in (0..pool.len()).filter(|&pi| owner[pi].is_some()) {
                add_worth(&mut sum, weight(pi), 1);
            }
            sum
        };
        let mut best_value = value(&owner);
        let mut best_choice = choice.clone();
        let mut tabu: Vec<usize> = vec![0; pool.len()];
        for step in 1..40_000usize {
            if step % 1024 == 0 && Instant::now() >= deadline {
                break;
            }
            let uncovered: Vec<usize> = (0..pool.len())
                .filter(|&pi| owner[pi].is_none() && !by_job[pi].is_empty())
                .collect();
            if uncovered.is_empty() {
                break;
            }
            let crit: Vec<usize> = uncovered
                .iter()
                .copied()
                .filter(|&pi| critical[pi])
                .collect();
            if crit.is_empty() && (best_value[3] - best_value[2]) % 1000 == 0 && step > 2000 {
                break;
            }
            let pick_from = if !crit.is_empty() && self.rand() % 4 != 0 {
                &crit
            } else {
                &uncovered
            };
            let u = pick_from[(self.rand() as usize) % pick_from.len()];
            // Evaluate every option containing u.
            let mut moves: Vec<(Worth, usize, usize)> = Vec::new();
            for &(ci, oi) in &by_job[u] {
                let jobs = &options[ci][oi].0;
                // Other jobs of the option must be free, ours, or stealable.
                let mut delta: Worth = [0; 4];
                let mut feasible = true;
                for &pi in jobs {
                    match owner[pi] {
                        None => add_worth(&mut delta, weight(pi), 1),
                        Some(c) if c == ci => {}
                        Some(_) => {
                            if tabu[pi] > step {
                                feasible = false;
                            }
                            // Stolen from another vehicle: covered either way.
                        }
                    }
                }
                if !feasible {
                    continue;
                }
                if let Some(cur) = choice[ci] {
                    for &pi in &options[ci][cur].0 {
                        if !jobs.contains(&pi) {
                            add_worth(&mut delta, weight(pi), -1);
                        }
                    }
                }
                moves.push((delta, ci, oi));
            }
            if moves.is_empty() {
                continue;
            }
            let top = moves.iter().map(|m| m.0).max().unwrap();
            if top < [0; 4] && self.rand() % 8 != 0 {
                continue;
            }
            let candidates: Vec<&(Worth, usize, usize)> =
                moves.iter().filter(|m| m.0 == top).collect();
            let &(_, ci, oi) = candidates[(self.rand() as usize) % candidates.len()];
            // Apply: release ci's current jobs, steal partners from others.
            if let Some(cur) = choice[ci] {
                for &pi in &options[ci][cur].0 {
                    owner[pi] = None;
                }
            }
            for &pi in &options[ci][oi].0.clone() {
                if let Some(other) = owner[pi] {
                    if other != ci {
                        // The other vehicle falls back to its remaining job.
                        let rest: Vec<usize> = options[other][choice[other].unwrap()]
                            .0
                            .iter()
                            .copied()
                            .filter(|&x| x != pi)
                            .collect();
                        for &x in &options[other][choice[other].unwrap()].0 {
                            owner[x] = None;
                        }
                        choice[other] = None;
                        if let Some(fallback) =
                            options[other].iter().position(|(jobs, _)| *jobs == rest)
                        {
                            choice[other] = Some(fallback);
                            for &x in &rest {
                                owner[x] = Some(other);
                            }
                        }
                    }
                }
                owner[pi] = Some(ci);
                tabu[pi] = step + 7;
            }
            choice[ci] = Some(oi);
            let now_value = value(&owner);
            if now_value > best_value {
                best_value = now_value;
                best_choice = choice.clone();
            }
        }
        let choice = best_choice;
        let mut new_routes: Vec<Vec<Stop>> = Vec::with_capacity(class.len());
        let mut placed = vec![false; pool.len()];
        for (ci, &v) in class.iter().enumerate() {
            if cap[ci] == 0 {
                new_routes.push(self.plan.routes[v].clone());
                continue;
            }
            match choice[ci] {
                Some(oi) => {
                    for &pi in &options[ci][oi].0 {
                        placed[pi] = true;
                    }
                    new_routes.push(options[ci][oi].1.clone());
                }
                None => new_routes.push(cont[ci].clone()),
            }
        }
        // A job chosen twice through stale fallbacks keeps its first slot.
        let mut seen_jobs = std::collections::HashSet::new();
        for route in &mut new_routes {
            let dup: Vec<u32> = route
                .iter()
                .map(|st| st.job)
                .filter(|j| pool.contains(&(*j as usize)))
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .filter(|j| !seen_jobs.insert(*j))
                .collect();
            if !dup.is_empty() {
                route.retain(|st| !dup.contains(&st.job));
            }
        }
        let veh_jobs: Vec<Vec<usize>> = choice
            .iter()
            .enumerate()
            .map(|(ci, c)| c.map_or(Vec::new(), |oi| options[ci][oi].0.clone()))
            .collect();
        // Apply tentatively.
        for &j in &pool {
            self.plan.owner[j] = NONE;
        }
        let mut ok = true;
        for (ci, &v) in class.iter().enumerate() {
            self.plan.routes[v] = new_routes[ci].clone();
            for st in &self.plan.routes[v] {
                self.plan.owner[st.job as usize] = v as u32;
            }
            if !self.refresh(v) {
                ok = false;
            }
        }
        // Unplaced pool jobs try ordinary insertion anywhere.
        if ok {
            for (pi, &j) in pool.iter().enumerate() {
                if !placed[pi] && self.plan.owner[j] == NONE {
                    let vehicles = self.ctx.eligible[j].clone();
                    if let Some((v, _)) = self.best_insertion(j, &vehicles, 3) {
                        self.apply_best(j, v);
                    }
                }
            }
        }
        let after = self.key();
        let improved = ok && better(&after, &before);
        if self.diag {
            eprintln!(
                "{}",
                serde_json::json!({"event":"fleet_kernel_first_block_matching",
                "class_vehicles":class.len(),"pool":pool.len(),
                "matched":veh_jobs.iter().map(|x| x.len()).sum::<usize>(),
                "before_unassigned":before.0.2,"after_unassigned":after.0.2,
                "before_missing_protected":before.0.0,"after_missing_protected":after.0.0,
                "applied":improved})
            );
        }
        if !improved {
            // Revert every touched route and ownership.
            for (v, route, _) in &snapshot {
                for st in &self.plan.routes[*v] {
                    self.plan.owner[st.job as usize] = NONE;
                }
                self.plan.routes[*v] = route.clone();
            }
            // Routes outside the class may have received pool jobs.
            for v in 0..self.plan.routes.len() {
                if class.contains(&v) {
                    continue;
                }
                let before = self.plan.routes[v].len();
                self.plan.routes[v].retain(|st| !pool.contains(&(st.job as usize)));
                if self.plan.routes[v].len() != before {
                    self.refresh(v);
                }
            }
            for (v, route, cost) in &snapshot {
                for st in route {
                    self.plan.owner[st.job as usize] = *v as u32;
                }
                self.refresh(*v);
                self.plan.costs[*v] = *cost;
            }
            return false;
        }
        true
    }

    /// Empty points of a route: node indices k (stops before k) after which the
    /// vehicle carries nothing; tails starting there can change vehicle.
    fn empty_cuts(&self, v: usize) -> Vec<usize> {
        let c = &self.plan.caches[v];
        let n = self.plan.routes[v].len();
        let base = self.ctx.vehs[v].locked.len();
        (base..=n)
            .filter(|&k| c.load[k][..self.ctx.dims].iter().all(|x| x.abs() <= 1e-6))
            .collect()
    }

    /// Insert unassigned job `m` after exchanging the tails of two routes at
    /// empty points (2-opt* for pickup-delivery). Tails move whole, so every
    /// job stays on one vehicle; both new routes are replayed exactly and
    /// eligibility of every moved job is checked against its new vehicle.
    fn tail_swap_insert(&mut self, m: usize, deadline: Instant) -> bool {
        let job = &self.ctx.jobs[m];
        let lo = job.release - 3600.;
        let hi = job
            .acts
            .iter()
            .map(|a| a.latest_end)
            .fold(f64::NEG_INFINITY, f64::max)
            + 3600.;
        let class: Vec<usize> = self.ctx.eligible[m]
            .iter()
            .copied()
            .filter(|&v| !self.plan.opaque[v] && !self.ctx.vehs[v].exact_only)
            .collect();
        let mut cuts: Vec<(usize, Vec<usize>)> = Vec::new();
        for &v in &class {
            let c = &self.plan.caches[v];
            let list: Vec<usize> = self
                .empty_cuts(v)
                .into_iter()
                .filter(|&k| c.dep[k] >= lo && c.dep[k] <= hi)
                .collect();
            if !list.is_empty() {
                cuts.push((v, list));
            }
        }
        // (cost delta, vehicle A, new A, vehicle B, new B)
        type Exchange = (f64, usize, Vec<Stop>, usize, Vec<Stop>);
        let mut best: Option<Exchange> = None;
        let mut a_new: Vec<Stop> = Vec::new();
        let mut b_new: Vec<Stop> = Vec::new();
        let mut cache = Cache::default();
        for x in 0..cuts.len() {
            if Instant::now() >= deadline {
                break;
            }
            let (va, ref ca) = cuts[x];
            for (y, (vb, cb)) in cuts.iter().enumerate() {
                if x == y {
                    continue;
                }
                if Instant::now() >= deadline {
                    break;
                }
                let vb = *vb;
                let ra = self.plan.routes[va].clone();
                let rb = self.plan.routes[vb].clone();
                for &a in ca {
                    let ta = self.plan.caches[va].dep[a];
                    // Jobs of A's tail must be eligible for B and movable.
                    let tail_a_ok = ra[a..].iter().all(|st| {
                        let j = st.job as usize;
                        !self.ctx.frozen[j]
                            && self.ctx.eligible[j].contains(&vb)
                            && self.partner[j].is_none_or(|q| self.plan.owner[q] != vb as u32)
                    });
                    if !tail_a_ok {
                        continue;
                    }
                    for &b in cb {
                        let tb = self.plan.caches[vb].dep[b];
                        if (ta - tb).abs() > 1800. {
                            continue;
                        }
                        let tail_b_ok = rb[b..].iter().all(|st| {
                            let j = st.job as usize;
                            !self.ctx.frozen[j]
                                && self.ctx.eligible[j].contains(&va)
                                && self.partner[j].is_none_or(|q| self.plan.owner[q] != va as u32)
                        });
                        if !tail_b_ok || (a == ra.len() && b == rb.len()) {
                            continue;
                        }
                        // B' = B[..b] + A[a..] must replay as is.
                        b_new.clear();
                        b_new.extend_from_slice(&rb[..b]);
                        b_new.extend_from_slice(&ra[a..]);
                        let Some(cost_b) = self.ctx.eval(vb, &b_new, &mut self.sc) else {
                            continue;
                        };
                        // A' = A[..a] + B[b..] must replay and accept m.
                        a_new.clear();
                        a_new.extend_from_slice(&ra[..a]);
                        a_new.extend_from_slice(&rb[b..]);
                        let Some(_) = self.ctx.record(va, &a_new, &mut self.sc, &mut cache) else {
                            continue;
                        };
                        self.cands.clear();
                        let mut cands = std::mem::take(&mut self.cands);
                        self.ctx.candidates(va, &cache, &a_new, m, None, &mut cands);
                        cands.sort_by(|p, q| p.delta.total_cmp(&q.delta));
                        for c in cands.iter().take(4) {
                            self.ctx.build(&a_new, m, c, &mut self.buf);
                            let buf = std::mem::take(&mut self.buf);
                            if let Some(cost_a) = self.ctx.eval(va, &buf, &mut self.sc) {
                                let delta =
                                    cost_a + cost_b - self.plan.costs[va] - self.plan.costs[vb];
                                if best.as_ref().is_none_or(|bst| delta < bst.0) {
                                    best = Some((delta, va, buf.clone(), vb, b_new.clone()));
                                }
                            }
                            self.buf = buf;
                            if best.is_some() {
                                break;
                            }
                        }
                        self.cands = cands;
                    }
                }
            }
            if best.is_some() {
                break;
            }
        }
        let Some((_, va, ra, vb, rb)) = best else {
            return false;
        };
        let old_a = self.plan.routes[va].clone();
        let old_b = self.plan.routes[vb].clone();
        for st in old_a.iter().chain(&old_b) {
            self.plan.owner[st.job as usize] = NONE;
        }
        self.plan.routes[va] = ra;
        self.plan.routes[vb] = rb;
        for (v, r) in [
            (va, self.plan.routes[va].clone()),
            (vb, self.plan.routes[vb].clone()),
        ] {
            for st in &r {
                self.plan.owner[st.job as usize] = v as u32;
            }
        }
        let ok = self.refresh(va) && self.refresh(vb);
        if !ok {
            for st in self.plan.routes[va]
                .iter()
                .chain(&self.plan.routes[vb])
                .cloned()
                .collect::<Vec<_>>()
            {
                self.plan.owner[st.job as usize] = NONE;
            }
            self.plan.routes[va] = old_a.clone();
            self.plan.routes[vb] = old_b.clone();
            for (v, r) in [(va, old_a), (vb, old_b)] {
                for st in &r {
                    self.plan.owner[st.job as usize] = v as u32;
                }
                self.refresh(v);
            }
            return false;
        }
        if self.diag {
            eprintln!(
                "{}",
                serde_json::json!({"event":"fleet_kernel_tail_swap_insert","job":self.ctx.p.jobs[m].id})
            );
        }
        true
    }

    fn movable(&self, j: usize) -> bool {
        let o = self.plan.owner[j];
        o != NONE && !self.ctx.frozen[j] && !self.plan.opaque[o as usize]
    }

    fn total_cost(&self) -> f64 {
        self.plan.costs.iter().sum()
    }

    /// Shaw relatedness in metres, small when alike: the gap between release
    /// times, the distances between the first and between the last
    /// activities, and shared eligibility (same vehicle class).
    fn relatedness(&self, a: usize, b: usize) -> f64 {
        let ja = &self.ctx.jobs[a];
        let jb = &self.ctx.jobs[b];
        let pa = &ja.acts[ja.patterns[0].0[0] as usize];
        let pb = &jb.acts[jb.patterns[0].0[0] as usize];
        let last = |j: &JobC| {
            let (x, y) = &j.patterns[0];
            let idx = *y.last().unwrap_or(x.last().unwrap());
            j.acts[idx as usize].loc
        };
        let class = if Arc::ptr_eq(&self.ctx.eligible[a], &self.ctx.eligible[b]) {
            0.
        } else {
            OTHER_CLASS_M
        };
        (ja.release - jb.release).abs() * self.ctx.gap_m_per_s
            + self.ctx.between(pa.loc, pb.loc)
            + self.ctx.between(last(ja), last(jb))
            + class
    }

    fn shuffle(&mut self, items: &mut [usize]) {
        for i in (1..items.len()).rev() {
            let k = (self.rand() as usize) % (i + 1);
            items.swap(i, k);
        }
    }

    /// SISR ruin (Christiaens and Vanden Berghe, 2020): walking out from the
    /// seed through its most related jobs, cut one string of consecutive jobs
    /// from each of up to `k` distinct routes. Half of the cuts keep a
    /// preserved substring inside the removed span (split strings). Average
    /// removal is about `RUIN_JOBS` jobs. Strings are at most `RUIN_STRING`
    /// stops long, whatever the number of stops per job: counted in jobs, the
    /// ruin of pickup-and-delivery routes cut strings twice as long from half
    /// as many routes, and rarely emptied one. Where roads are missing a job
    /// rarely fits into a short gap, so fewer, longer strings are cut there:
    /// `RUIN_STRING` counts jobs and the average is `SPARSE_RUIN_JOBS`.
    fn string_ruin(
        &mut self,
        seed: usize,
        scores: &mut Vec<(f64, usize)>,
        removed: &mut Vec<usize>,
        (used, assigned, stops): (usize, usize, usize),
    ) {
        const SPLIT_DEPTH: f64 = 0.01;
        if used == 0 {
            return;
        }
        let ls_mean = assigned as f64 / used as f64;
        let missing = self.ctx.roads_missing;
        // The longest string in jobs: a pair takes two of its stops.
        let longest = |jobs: usize, stops: usize| {
            let share = if missing {
                1.
            } else {
                jobs as f64 / stops.max(1) as f64
            };
            (RUIN_STRING * share).min(ls_mean).max(1.)
        };
        let ls_max = longest(assigned, stops);
        let jobs = if missing { SPARSE_RUIN_JOBS } else { RUIN_JOBS };
        let ks_max = 4. * jobs / (1. + ls_max) - 1.;
        let ks = 1 + (self.unit() * ks_max.max(0.)) as usize;
        let near = RUIN_NEAR.min(scores.len());
        if near > 0 {
            scores.select_nth_unstable_by(near - 1, |a, b| a.0.total_cmp(&b.0));
            scores.truncate(near);
            scores.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        let mut ruined: Vec<usize> = Vec::with_capacity(ks);
        let mut seq: Vec<usize> = Vec::new();
        for n in 0..=scores.len() {
            if ruined.len() >= ks {
                break;
            }
            let c = if n == 0 { seed } else { scores[n - 1].1 };
            if !self.movable(c) || removed.contains(&c) {
                continue;
            }
            let v = self.plan.owner[c] as usize;
            if ruined.contains(&v) {
                continue;
            }
            ruined.push(v);
            // Jobs of the route in visiting order of their first stop.
            seq.clear();
            for s in &self.plan.routes[v] {
                if !seq.contains(&(s.job as usize)) {
                    seq.push(s.job as usize);
                }
            }
            let len = seq.len();
            let ls_max = longest(len, self.plan.routes[v].len());
            let Some(pos) = seq.iter().position(|&j| j == c) else {
                continue;
            };
            let lt = (1 + (self.unit() * (len as f64).min(ls_max)) as usize).min(len);
            // Preserved substring length; zero for a plain string.
            let mut m = 0;
            if lt < len && self.rand() % 2 == 0 {
                m = 1;
                while m < len - lt && self.unit() > SPLIT_DEPTH {
                    m += 1;
                }
            }
            let span = lt + m;
            let lo = (pos + 1).saturating_sub(span);
            let hi = pos.min(len - span);
            let start = lo + (self.rand() as usize) % (hi - lo + 1);
            let keep = start + (self.rand() as usize) % (lt + 1);
            for (i, &j) in seq.iter().enumerate().skip(start).take(span) {
                if m > 0 && (keep..keep + m).contains(&i) {
                    continue;
                }
                if self.movable(j) && !removed.contains(&j) {
                    removed.push(j);
                }
            }
        }
    }

    /// Ruin and recreate with string removals (SISR) and coverage-first
    /// simulated annealing.
    fn lns(&mut self, deadline: Instant) -> usize {
        let started = Instant::now();
        let total = deadline
            .saturating_duration_since(started)
            .as_secs_f64()
            .max(1e-3);
        let n_jobs = self.ctx.jobs.len();
        // Nothing to ruin or insert: locked, onboard or no work at all.
        if !(0..n_jobs).any(|j| self.movable(j) || self.plan.owner[j] == NONE) {
            return 0;
        }
        if self.ctx.roads_missing {
            let missing = self.unassigned();
            self.link(&missing, &mut Touched::new());
        }
        // Start from a local optimum of the constructed plan.
        self.polish_all(deadline);
        let assigned = self
            .plan
            .owner
            .iter()
            .filter(|o| **o != NONE)
            .count()
            .max(1);
        let avg = (self.total_cost() / assigned as f64).max(1.);
        // Start and final temperatures relative to the mean cost per job: 3 and
        // 0.03, about what SISR's 100 and 1 (Christiaens and Vanden Berghe)
        // are on its published sets. On own synthetic requests (12 Dec) a
        // start at 1 cost 0.5 to 1% more, from 4 to 150 iterations per job.
        // A complete plan that an earlier annealing already cooled restarts
        // at 0.2: on the partitioned mixed fleets of 13 Nov (10k to 50k
        // stops) later rounds cost about 1% less than from a full restart.
        // A plan with unassigned work keeps the full temperature to repair it.
        let complete = !self.plan.owner.contains(&NONE);
        let (t0, tf) = (
            if self.warm && complete { 0.2 } else { 3.0 } * avg,
            0.03 * avg,
        );
        // The loop keeps the unassigned list (ascending), its coverage key and
        // the plan cost up to date from the routes each iteration touched,
        // and copies only changed routes into the best plan: none of these
        // reads the whole fleet per iteration. Acceptance compares coverage
        // first and costs only at equal coverage, so no unassigned penalty
        // enters the cost comparison (any such term would cancel).
        let mut current_unassigned = self.unassigned();
        let mut current_cover = self.cover(&current_unassigned);
        let mut current_cost = self.total_cost();
        let mut best_key: Key = (current_cover, current_cost);
        let mut best_routes = self.plan.routes.clone();
        // Routes that differ from `best_routes`; `stale` when all may.
        let mut changed: Vec<usize> = Vec::new();
        let mut is_changed = vec![false; self.plan.routes.len()];
        let mut stale = false;
        let mut freed: Vec<usize> = Vec::new();
        // Used routes, assigned jobs and stops for the string lengths of the
        // ruin.
        let mut fleet = (0usize, 0usize, 0usize);
        let mut iterations = 0usize;
        let mut accepted = 0usize;
        let mut improvements = 0usize;
        let mut touched = Touched::new();
        let mut scores: Vec<(f64, usize)> = Vec::with_capacity(n_jobs);
        let max_iterations = self.ctx.p.config.max_iterations;
        // Recreate keys: demand relative to the largest capacity, and distance
        // from the first eligible vehicle's start.
        let mut cap_max = [0f64; MAXD];
        for veh in &self.ctx.vehs {
            for (d, c) in cap_max.iter_mut().enumerate().take(self.ctx.dims) {
                *c = c.max(veh.cap[d]);
            }
        }
        let size: Vec<f64> = self
            .ctx
            .jobs
            .iter()
            .map(|job| {
                (0..self.ctx.dims)
                    .map(|d| (job.initial[d].abs() + job.carry_qty[d].abs()) / cap_max[d].max(1e-9))
                    .sum()
            })
            .collect();
        let depot: Vec<f64> = (0..n_jobs)
            .map(|j| {
                let job = &self.ctx.jobs[j];
                let first = job.acts[job.patterns[0].0[0] as usize].loc;
                self.ctx.eligible[j]
                    .first()
                    .map_or(0., |&v| self.ctx.dist(self.ctx.p.vehicles[v].start, first))
            })
            .collect();
        loop {
            let now = Instant::now();
            if now >= deadline || iterations >= max_iterations {
                break;
            }
            iterations += 1;
            // Cool with whichever limit ends the search: stopped by its
            // iterations halfway through the time, it would end hot.
            let progress = (now.duration_since(started).as_secs_f64() / total)
                .max(iterations as f64 / max_iterations as f64);
            let insert_tails = iterations % 2000 == 0
                && !current_unassigned.is_empty()
                && current_unassigned.len() <= 50;
            if insert_tails {
                for u in self.unassigned() {
                    if Instant::now() >= deadline {
                        break;
                    }
                    self.tail_swap_insert(u, deadline);
                }
                current_unassigned = self.unassigned();
                current_cover = self.cover(&current_unassigned);
                current_cost = self.total_cost();
                let key = (current_cover, current_cost);
                stale = true;
                if better(&key, &best_key) {
                    best_key = key;
                    best_routes.clone_from(&self.plan.routes);
                    for v in changed.drain(..) {
                        is_changed[v] = false;
                    }
                    stale = false;
                    improvements += 1;
                }
            }
            if iterations % 256 == 1 {
                // Resynchronize the running sums.
                current_cost = self.total_cost();
                fleet = (
                    self.plan.routes.iter().filter(|r| !r.is_empty()).count(),
                    self.plan.owner.iter().filter(|o| **o != NONE).count(),
                    self.plan.routes.iter().map(Vec::len).sum(),
                );
            }
            let temperature = t0 * (tf / t0).powf(progress.min(1.));
            // Seed: an unassigned obligation most of the time.
            let seed = if !current_unassigned.is_empty() && self.rand() % 10 < 7 {
                current_unassigned[(self.rand() as usize) % current_unassigned.len()]
            } else {
                let mut pick = (self.rand() as usize) % n_jobs;
                let mut guard = 0;
                while !self.movable(pick) && guard < 64 {
                    pick = (self.rand() as usize) % n_jobs;
                    guard += 1;
                }
                pick
            };
            self.related_to(seed, &mut scores);
            // Without a job to remove, only linked jobs may still fit.
            if scores.is_empty() && !self.ctx.roads_missing {
                continue;
            }
            // Ruin: cut strings of consecutive jobs from the routes nearest the
            // seed (SISR). Scattered Shaw removal of related jobs measured worse
            // on the classic sets and on most fleet requests (24 Oct).
            let mut removed: Vec<usize> = Vec::with_capacity(32);
            self.string_ruin(seed, &mut scores, &mut removed, fleet);
            touched.clear();
            for &x in &removed {
                // An earlier removal can cascade and already release `x`.
                if self.plan.owner[x] == NONE {
                    continue;
                }
                let v = self.plan.owner[x] as usize;
                if !touched.iter().any(|t| t.0 == v) {
                    touched.push((v, self.plan.routes[v].clone(), self.plan.costs[v]));
                }
            }
            self.remove_all(&removed);
            // Bank: removed jobs plus unassigned work related to the seed.
            let mut bank = removed.clone();
            if self.near_index.is_some() {
                // The seed's related list is nearest first.
                let list = self.related[seed].as_deref().unwrap_or(&[]);
                let mut extra = 0;
                for &u in list {
                    let u = u as usize;
                    if extra < 12 && self.plan.owner[u] == NONE && !bank.contains(&u) {
                        bank.push(u);
                        extra += 1;
                    }
                }
            } else {
                let mut extra: Vec<(f64, usize)> = current_unassigned
                    .iter()
                    .filter(|&&u| !bank.contains(&u))
                    .map(|&u| (self.relatedness(seed, u), u))
                    .collect();
                extra.sort_by(|a, b| a.0.total_cmp(&b.0));
                bank.extend(extra.into_iter().take(12).map(|(_, u)| u));
            }
            // SISR recreate order: random, larger demand, far, close; insertion
            // blinks skip each screened candidate with a small probability.
            match self.rand() % 11 {
                0..=3 => self.shuffle(&mut bank),
                4..=7 => bank.sort_by(|&a, &b| size[b].total_cmp(&size[a])),
                8 | 9 => bank.sort_by(|&a, &b| depot[b].total_cmp(&depot[a])),
                _ => bank.sort_by(|&a, &b| depot[a].total_cmp(&depot[b])),
            }
            // While work is missing, linked jobs go first every other time:
            // jobs that fit alone may otherwise take their only way in.
            if self.ctx.roads_missing && !current_unassigned.is_empty() && iterations % 2 == 0 {
                self.link(&bank, &mut touched);
            }
            self.blink = 10;
            for &x in &bank {
                if self.plan.owner[x] != NONE {
                    continue;
                }
                let vehicles = self.ctx.eligible[x].clone();
                if let Some((v, _)) = self.best_insertion(x, &vehicles, 2) {
                    if !touched.iter().any(|t| t.0 == v) {
                        touched.push((v, self.plan.routes[v].clone(), self.plan.costs[v]));
                    }
                    self.apply_best(x, v);
                }
            }
            self.blink = 0;
            if self.ctx.roads_missing {
                self.link(&bank, &mut touched);
            }
            if self.ls {
                let seeds: Vec<usize> = bank
                    .iter()
                    .copied()
                    .filter(|&x| self.plan.owner[x] != NONE)
                    .collect();
                self.polish(&seeds, &mut touched);
            }
            // Only jobs of touched routes can have lost their vehicle.
            freed.clear();
            for (_, stops, _) in &touched {
                for s in stops {
                    if self.plan.owner[s.job as usize] == NONE {
                        freed.push(s.job as usize);
                    }
                }
            }
            freed.sort_unstable();
            freed.dedup();
            let mut new_unassigned = Vec::with_capacity(current_unassigned.len() + freed.len());
            let mut extra = freed.iter().copied().peekable();
            for &u in &current_unassigned {
                while let Some(x) = extra.next_if(|&x| x < u) {
                    new_unassigned.push(x);
                }
                if self.plan.owner[u] == NONE {
                    new_unassigned.push(u);
                }
            }
            new_unassigned.extend(extra);
            let new_cover = self.cover(&new_unassigned);
            let cost = touched.iter().fold(current_cost, |sum, (v, _, old)| {
                sum + self.plan.costs[*v] - old
            });
            let threshold =
                -temperature * (((self.rand() >> 11) as f64 + 1.) / (1u64 << 53) as f64).ln();
            let accept = new_cover < current_cover
                || (new_cover == current_cover && cost < current_cost + threshold);
            if accept {
                accepted += 1;
                current_unassigned = new_unassigned;
                current_cover = new_cover;
                current_cost = cost;
                for (v, _, _) in &touched {
                    if !is_changed[*v] {
                        is_changed[*v] = true;
                        changed.push(*v);
                    }
                }
                let key = (current_cover, cost);
                if better(&key, &best_key) {
                    if key.0 < best_key.0 && self.diag {
                        eprintln!(
                            "{}",
                            serde_json::json!({"event":"fleet_kernel_lns_improved",
                            "unassigned":key.0.2,"cost":key.1,"iteration":iterations,
                            "elapsed_ms":started.elapsed().as_millis()})
                        );
                    }
                    best_key = key;
                    if stale {
                        best_routes.clone_from(&self.plan.routes);
                        stale = false;
                    }
                    for v in changed.drain(..) {
                        best_routes[v].clone_from(&self.plan.routes[v]);
                        is_changed[v] = false;
                    }
                    improvements += 1;
                }
            } else {
                self.rollback(&touched);
            }
        }
        // Publish the best state found.
        let current_key = self.key();
        if best_key.0 < current_key.0 || (best_key.0 == current_key.0 && best_key.1 < current_key.1)
        {
            self.load_routes(best_routes);
        }
        // A last descent on the published plan, SWAP* and chains included. It
        // may run past the search deadline into at most a quarter of the time
        // kept back for publication.
        let now = Instant::now();
        let spare = self.publish_by.saturating_duration_since(deadline) / 4;
        let polish_end =
            (now + std::time::Duration::from_millis(50)).min(deadline.max(now) + spare);
        let swap_star = self.swap_star;
        (self.swap_star, self.chains) = (swap_star.max(10), true);
        self.polish_all(polish_end);
        (self.swap_star, self.chains) = (swap_star, false);
        if self.diag {
            eprintln!(
                "{}",
                serde_json::json!({"event":"fleet_kernel_lns","iterations":iterations,
                "accepted":accepted,"improvements":improvements,"unassigned":best_key.0.2,"cost":best_key.1,
                "fallbacks":self.ctx.fallbacks,"evaluations":self.ctx.evaluations,"fuel_misses":self.ctx.fuel_misses,
                "screen_misses":self.screen_misses,"ls_moves":self.ls_moves,"ls_reverts":self.ls_reverts})
            );
        }
        iterations
    }

    /// Diagnostic: compare the insertion search with exact replay at every
    /// position, in the kernel's insertion orders and at first places, for
    /// unassigned jobs. Other orders and places are not covered, so no
    /// feasible position here proves nothing. Changes no state.
    fn audit_screen(&mut self, limit: usize) {
        let jobs: Vec<usize> = self.unassigned().into_iter().take(limit).collect();
        let mut screened_feasible = 0;
        let mut brute_feasible = 0;
        let mut brute_routes = 0;
        let mut examples = Vec::new();
        for &j in &jobs {
            let vehicles = self.ctx.eligible[j].clone();
            let screened = self.best_insertion(j, &vehicles, 50).is_some();
            let mut any = false;
            let mut routes_ok = 0;
            for &v in vehicles.iter() {
                let route = self.plan.routes[v].clone();
                let n = route.len();
                let mut ok_here = false;
                for pi in 0..self.ctx.jobs[j].patterns.len() {
                    let base = self.ctx.vehs[v].locked.len();
                    for i in base..=n {
                        let kmax = if self.ctx.jobs[j].patterns[pi].1.is_empty() {
                            i
                        } else {
                            n
                        };
                        for k in i..=kmax {
                            let places = self.ctx.default_places(v, j);
                            let c = Cand {
                                delta: 0.,
                                v: v as u32,
                                pattern: pi as u16,
                                i: i as u32,
                                k: k as u32,
                                places,
                            };
                            self.ctx.build(&route, j, &c, &mut self.buf);
                            let buf = std::mem::take(&mut self.buf);
                            if self.ctx.eval(v, &buf, &mut self.sc).is_some() {
                                ok_here = true;
                            }
                            self.buf = buf;
                            if ok_here {
                                break;
                            }
                        }
                        if ok_here {
                            break;
                        }
                    }
                    if ok_here {
                        break;
                    }
                }
                if ok_here {
                    any = true;
                    routes_ok += 1;
                }
            }
            if screened {
                screened_feasible += 1;
            }
            if any {
                brute_feasible += 1;
                brute_routes += routes_ok;
                if !screened && examples.len() < 5 {
                    examples.push(self.ctx.p.jobs[j].id.clone());
                }
            }
        }
        eprintln!(
            "{}",
            serde_json::json!({"event":"fleet_kernel_audit","checked":jobs.len(),
                "screened_feasible":screened_feasible,"every_position_feasible":brute_feasible,
                "every_position_feasible_routes":brute_routes,"screen_miss_examples":examples})
        );
    }

    /// Guided ejection search over the unassigned jobs.
    fn ges(&mut self, deadline: Instant, max_steps: usize) -> usize {
        let mut pool: Vec<usize> = self.unassigned();
        if pool.is_empty() {
            return 0;
        }
        // The stack pops its end: highest required/priority work first.
        pool.sort_by_key(|&j| (self.required[j], self.ctx.p.jobs[j].priority));

        let mut penalty = vec![1u32; self.ctx.jobs.len()];
        // The saved plan follows the plan order over actual owners, except
        // that repair never trades one protected job for another on priority
        // (it preserves incumbent obligations; see `repair_key`). The pool may
        // lag behind the owners after a perturbation.
        let mut best = self.repair_key();
        let mut best_routes = self.plan.routes.clone();
        let mut steps = 0usize;
        let mut since_best = 0usize;
        let (mut direct, mut ejected1, mut ejected2, mut stuck) = (0usize, 0usize, 0usize, 0usize);
        while let Some(j) = pool.pop() {
            if Instant::now() >= deadline || steps >= max_steps {
                pool.push(j);
                break;
            }
            steps += 1;
            since_best += 1;
            let vehicles = self.ctx.eligible[j].clone();
            if let Some((v, _)) = self.best_insertion(j, &vehicles, 2) {
                self.apply_best(j, v);
                direct += 1;
            } else {
                penalty[j] += 1;
                let before = pool.len();
                let ok = self.eject_insert(j, &vehicles, &penalty, &mut pool);
                if ok {
                    if pool.len() - before >= 2 {
                        ejected2 += 1;
                    } else {
                        ejected1 += 1;
                    }
                } else {
                    stuck += 1;
                }
                if !ok {
                    // Keep it pending at the bottom of the stack.
                    pool.insert(0, j);
                    if since_best > 50 && since_best % 25 == 0 {
                        self.perturb(j);
                        let mut rest = self.unassigned();
                        rest.retain(|x| *x != j);
                        rest.push(j);
                        pool = rest;
                    }
                }
            }
            let key = self.repair_key();
            if better(&key, &best) {
                if key.0 < best.0 {
                    since_best = 0;
                }
                best = key;
                best_routes.clone_from(&self.plan.routes);
                if self.diag {
                    eprintln!(
                        "{}",
                        serde_json::json!({"event":"fleet_kernel_ges_improved","missing":key.0,"steps":steps})
                    );
                }
            }
        }
        if self.diag {
            eprintln!(
                "{}",
                serde_json::json!({"event":"fleet_kernel_ges_moves","direct":direct,
                "eject_one":ejected1,"eject_two":ejected2,"stuck":stuck,"final_pool":pool.len(),"best":best.0})
            );
        }
        if better(&best, &self.repair_key()) {
            self.load_routes(best_routes);
        }
        steps
    }

    /// Random relocation of jobs near `j` in time to diversify a stalled pool.
    fn perturb(&mut self, j: usize) {
        let release = self.ctx.jobs[j].release;
        let mut near: Vec<usize> = (0..self.ctx.jobs.len())
            .filter(|&x| {
                self.plan.owner[x] != NONE
                    && !self.ctx.frozen[x]
                    && !self.plan.opaque[self.plan.owner[x] as usize]
                    && (self.ctx.jobs[x].release - release).abs() < 3600.
            })
            .collect();
        let count = near.len().min(30);
        for _ in 0..count {
            let pick = (self.rand() as usize) % near.len();
            let x = near.swap_remove(pick);
            let old = self.plan.owner[x] as usize;
            self.remove(x);
            let vehicles = self.ctx.eligible[x].clone();
            match self.best_insertion(x, &vehicles, 2) {
                Some((v, _)) => self.apply_best(x, v),
                None => {
                    // Put it back on its previous vehicle at the best position.
                    if let Some((v, _)) = self.best_insertion(x, &[old], 4) {
                        self.apply_best(x, v);
                    }
                }
            }
            if near.is_empty() {
                break;
            }
        }
    }

    /// Insert `j` by ejecting at most two jobs from one route, minimizing the
    /// summed ejection penalty. Ejected jobs join the pool.
    fn eject_insert(
        &mut self,
        j: usize,
        vehicles: &[usize],
        penalty: &[u32],
        pool: &mut Vec<usize>,
    ) -> bool {
        let job = &self.ctx.jobs[j];
        let lo = job.release - 1800.;
        let hi = job
            .acts
            .iter()
            .map(|a| a.latest_end)
            .fold(f64::NEG_INFINITY, f64::max)
            + 1800.;
        // Rank vehicles by temporal-spatial proximity of their stops.
        let first = &job.acts[job.patterns[0].0[0] as usize];
        let mut ranked: Vec<(f64, usize)> = vehicles
            .iter()
            .filter(|&&v| !self.plan.opaque[v])
            .map(|&v| {
                let c = &self.plan.caches[v];
                let mut best = f64::INFINITY;
                for k in 0..c.loc.len() {
                    if c.st[k] >= lo && c.st[k] <= hi {
                        best = best.min(self.ctx.dist(c.loc[k], first.loc));
                    }
                }
                if self.plan.routes[v].is_empty() {
                    best = best.min(self.ctx.dist(c.loc[0], first.loc));
                }
                (best, v)
            })
            .collect();
        ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
        ranked.truncate(30);
        // (penalty sum, cost delta, vehicle, ejected jobs, new route)
        type Ejection = (u32, f64, usize, Vec<u32>, Vec<Stop>);
        let mut best: Option<Ejection> = None;
        let mut reduced: Vec<Stop> = Vec::new();
        let mut cache = Cache::default();
        for &(_, v) in &ranked {
            let route = self.plan.routes[v].clone();
            let mut members: Vec<u32> = Vec::new();
            for s in &route {
                if !members.contains(&s.job) && !self.ctx.frozen[s.job as usize] {
                    members.push(s.job);
                }
            }
            // Candidate ejections overlap the job's time span.
            let c = &self.plan.caches[v];
            let mut overlapping: Vec<(f64, u32)> = members
                .iter()
                .map(|&m| {
                    let mut first_t = f64::INFINITY;
                    let mut last_t = f64::NEG_INFINITY;
                    for (k, s) in route.iter().enumerate() {
                        if s.job == m {
                            first_t = first_t.min(c.st[k + 1]);
                            last_t = last_t.max(c.dep[k + 1]);
                        }
                    }
                    // Intersection, not positive length: zero-service stops
                    // have empty intervals but still compete for the vehicle.
                    let overlap = last_t.min(hi) - first_t.max(lo);
                    (overlap, m)
                })
                .filter(|(o, _)| *o >= 0.)
                .collect();
            overlapping.sort_by(|a, b| b.0.total_cmp(&a.0));
            overlapping.truncate(8);
            let cand_jobs: Vec<u32> = overlapping.into_iter().map(|(_, m)| m).collect();
            let mut subsets: Vec<Vec<u32>> = Vec::new();
            for (x, &a) in cand_jobs.iter().enumerate() {
                subsets.push(vec![a]);
                for (y, &b) in cand_jobs.iter().enumerate().skip(x + 1) {
                    subsets.push(vec![a, b]);
                    if cand_jobs.len() <= 5 {
                        for &c in &cand_jobs[y + 1..] {
                            subsets.push(vec![a, b, c]);
                        }
                    }
                }
            }
            // A job only this vehicle can reach in time may need the whole
            // overlapping block; the penalty sum ranks it after smaller sets.
            if cand_jobs.len() > 3 {
                subsets.push(cand_jobs.clone());
            }
            for subset in subsets {
                let psum: u32 = subset.iter().map(|&m| penalty[m as usize]).sum();
                if best.as_ref().is_some_and(|b| psum > b.0) {
                    continue;
                }
                reduced.clear();
                reduced.extend(route.iter().filter(|s| !subset.contains(&s.job)));
                let Some(base_cost) = self.ctx.record(v, &reduced, &mut self.sc, &mut cache) else {
                    continue;
                };
                self.cands.clear();
                let mut cands = std::mem::take(&mut self.cands);
                self.ctx
                    .candidates(v, &cache, &reduced, j, None, &mut cands);
                cands.sort_by(|a, b| a.delta.total_cmp(&b.delta));
                let mut found: Option<(f64, Vec<Stop>)> = None;
                for c in cands.iter().take(6) {
                    self.ctx.build(&reduced, j, c, &mut self.buf);
                    let buf = std::mem::take(&mut self.buf);
                    if let Some(cost) = self.ctx.eval(v, &buf, &mut self.sc) {
                        let delta = cost - base_cost;
                        if found.as_ref().is_none_or(|f| delta < f.0) {
                            found = Some((delta, buf.clone()));
                        }
                    }
                    self.buf = buf;
                    if found.is_some() {
                        break;
                    }
                }
                self.cands = cands;
                if let Some((delta, seq)) = found {
                    let better = match &best {
                        None => true,
                        Some(b) => psum < b.0 || (psum == b.0 && delta < b.1),
                    };
                    if better {
                        best = Some((psum, delta, v, subset.clone(), seq));
                    }
                }
            }
        }
        let Some((_, _, v, subset, seq)) = best else {
            return false;
        };
        for &m in &subset {
            self.plan.owner[m as usize] = NONE;
            pool.push(m as usize);
        }
        self.plan.routes[v] = seq;
        if !self.refresh(v) {
            // Disagreement between screened replay and recorded replay.
            self.plan.routes[v].retain(|s| s.job as usize != j);
            self.refresh(v);
            return false;
        }
        self.plan.owner[j] = v as u32;
        true
    }
}

/// Times fixed stop sequences with the kernel replay, as the kernel would
/// publish them: driver waits, rests and refuelling are the replay's choices.
/// The context is built once (a flat matrix copy on dense inputs) and reused.
pub struct RouteTimer<'a> {
    ctx: Ctx<'a>,
    sc: Scratch,
}

impl<'a> RouteTimer<'a> {
    /// `None` when the kernel does not support the problem (see `supported`).
    pub fn new(p: &'a Problem, eligible: &'a [Arc<[usize]>]) -> Option<Self> {
        supported(p).then(|| Self {
            ctx: Ctx::new(p, eligible, vec![false; p.jobs.len()]),
            sc: Scratch::new(p.jobs.len(), p.locations.len()),
        })
    }
    /// The timed route of `stops` on vehicle `v`, each activity at its first
    /// permitted place, or `None` when the replay cannot time it (a bounded
    /// replay result, not a proof).
    pub fn time(&mut self, v: usize, stops: &[StopRef]) -> Option<Route> {
        let seq: Vec<Stop> = stops
            .iter()
            .map(|s| Stop {
                job: s.job as u32,
                act: s.activity as u16,
                place: self.ctx.default_places(v, s.job)[s.activity] as u16,
            })
            .collect();
        self.ctx.emit(v, &seq, &mut self.sc)
    }

    /// `time` with a reload before each listed stop index (multi-trip plans
    /// that chose their own reload points).
    pub fn time_trips(
        &mut self,
        v: usize,
        stops: &[StopRef],
        reload_before: &[usize],
    ) -> Option<Route> {
        self.sc.forced = Some(reload_before.to_vec());
        let route = self.time(v, stops);
        self.sc.forced = None;
        route
    }

    /// Why the replay cannot time `stops` (at the plan's reload points when
    /// given): the first rule it breaks, `None` when it times them.
    pub fn failure(
        &mut self,
        v: usize,
        stops: &[StopRef],
        reload_before: &[usize],
    ) -> Option<&'static str> {
        let seq: Vec<Stop> = stops
            .iter()
            .map(|s| Stop {
                job: s.job as u32,
                act: s.activity as u16,
                place: self.ctx.default_places(v, s.job)[s.activity] as u16,
            })
            .collect();
        self.sc.forced = (!reload_before.is_empty()).then(|| reload_before.to_vec());
        let outcome = self.ctx.timed(v, &seq, &mut self.sc, None, None);
        self.sc.forced = None;
        match outcome {
            Ok(_) => None,
            Err(Fail::Ride(..)) => Some("ride_time"),
            Err(Fail::Exposure(..)) => Some("cargo_exposure"),
            Err(Fail::Fuel) => Some("fuel"),
            Err(Fail::Other(code)) => Some(code),
        }
    }
}

/// Interchangeable vehicles: identical attributes, no locked or visited
/// history, and no reference by id outside job eligibility (driver
/// assignments, alternative places, fuel stations, carried cargo). Returns the
/// first vehicle index of each vehicle's class; unique vehicles are their own.
fn twins(p: &Problem) -> Vec<u32> {
    let mut referenced: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for a in &p.driver_policy.assignments {
        referenced.insert(a.vehicle_id.as_str());
    }
    for station in &p.fuel_stations {
        referenced.extend(
            station
                .allowed_vehicle_ids
                .iter()
                .flatten()
                .map(String::as_str),
        );
    }
    for job in &p.jobs {
        if let Some(carry) = job.cargo_exposure.as_ref().and_then(|e| e.carry.as_ref()) {
            referenced.insert(carry.vehicle_id.as_str());
        }
        for place in job.activities.iter().flat_map(|a| &a.places) {
            referenced.extend(
                place
                    .allowed_vehicle_ids
                    .iter()
                    .flatten()
                    .map(String::as_str),
            );
        }
    }
    let mut classes: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    p.vehicles
        .iter()
        .enumerate()
        .map(|(v, vehicle)| {
            if !vehicle.locked_prefix.is_empty()
                || !vehicle.visited_locations.is_empty()
                || referenced.contains(vehicle.id.as_str())
            {
                return v as u32;
            }
            let mut anonymous = vehicle.clone();
            anonymous.id.clear();
            match serde_json::to_string(&anonymous) {
                Ok(key) => *classes.entry(key).or_insert(v as u32),
                Err(_) => v as u32,
            }
        })
        .collect()
}

/// The search state for `p` with the incumbent's routes loaded but not yet
/// replayed, and the neighbourhood index built when the request has one.
fn prepare<'a>(
    p: &'a Problem,
    eligible: &'a [Arc<[usize]>],
    incumbent: Option<&State>,
    seed: u64,
    diag: bool,
) -> Search<'a> {
    let mut frozen = vec![false; p.jobs.len()];
    for job in p.jobs.iter().enumerate().filter(|(_, j)| j.already_onboard) {
        frozen[job.0] = true;
    }
    let mut ctx = Ctx::new(p, eligible, frozen);
    for veh in &ctx.vehs {
        for s in &veh.locked {
            ctx.frozen[s.job as usize] = true;
        }
    }
    if let Some(stay) = Stay::current().filter(|s| s.price > 0. && s.home.len() == p.jobs.len()) {
        // A previous vehicle the job may no longer ride is no preference.
        let mut members: std::collections::HashMap<*const usize, Vec<bool>> =
            std::collections::HashMap::new();
        ctx.home = (0..p.jobs.len())
            .map(|j| {
                let home = stay.home[j];
                if home == NONE || home as usize >= p.vehicles.len() {
                    return NONE;
                }
                let list = &eligible[j];
                let member = members.entry(list.as_ptr()).or_insert_with(|| {
                    let mut member = vec![false; p.vehicles.len()];
                    for &v in list.iter() {
                        member[v] = true;
                    }
                    member
                });
                if member[home as usize] { home } else { NONE }
            })
            .collect();
        ctx.order = stay.order.clone();
        ctx.stay = stay.price;
        ctx.away = ctx
            .jobs
            .iter()
            .map(|job| stay.price / job.acts.len().max(1) as f64)
            .collect();
    }
    let nv = p.vehicles.len();
    let mut plan = Plan {
        routes: vec![Vec::new(); nv],
        caches: vec![Cache::default(); nv],
        costs: vec![0.; nv],
        owner: vec![NONE; p.jobs.len()],
        pos: vec![0; p.jobs.len()],
        plain_route: vec![false; nv],
        opaque: vec![false; nv],
        fixed: vec![None; nv],
    };
    if let Some(state) = incumbent {
        for (v, route) in state.routes.iter().enumerate() {
            let mut places = route
                .visits
                .iter()
                .filter(|x| x.kind == "activity")
                .map(|x| x.place_index.unwrap_or(0) as u16);
            plan.routes[v] = route
                .stops
                .iter()
                .map(|s| Stop {
                    job: s.job as u32,
                    act: s.activity as u16,
                    place: places.next().unwrap_or(0),
                })
                .collect();
            for s in &route.stops {
                plan.owner[s.job] = v as u32;
            }
        }
    }
    let mut partner = vec![None; p.jobs.len()];
    let index: std::collections::HashMap<&str, usize> = p
        .jobs
        .iter()
        .enumerate()
        .map(|(i, j)| (j.id.as_str(), i))
        .collect();
    crate::transfers::KERNEL_TRANSFERS.with(|pairs| {
        for (a, b) in pairs.borrow().iter() {
            if let (Some(&x), Some(&y)) = (index.get(a.as_str()), index.get(b.as_str())) {
                partner[x] = Some(y);
                partner[y] = Some(x);
            }
        }
    });
    let protected = super::protected_ids(p);
    let required: Vec<bool> = p
        .jobs
        .iter()
        .map(|j| protected.contains(j.id.as_str()))
        .collect();
    let simple = ctx
        .jobs
        .iter()
        .map(|job| {
            job.patterns.len() == 1
                && job.patterns[0].0.len() == 1
                && job.patterns[0].1.len() <= 1
                && job.acts.iter().all(|a| a.alts.is_empty())
        })
        .collect();
    let mut search = Search {
        required,
        partner,
        sc: Scratch::new(p.jobs.len(), p.locations.len()),
        ctx,
        plan,
        cands: Vec::new(),
        buf: Vec::new(),
        best_buf: Vec::new(),
        rng: rng_stream(seed),
        blink: 0,
        twin: twins(p),
        stamp: vec![0; nv],
        epoch: 0,
        unchecked: false,
        shortcut_off: vec![false; p.jobs.len()],
        screen_misses: 0,
        simple,
        delivery: Vec::new(),
        related: vec![None; p.jobs.len()],
        near: vec![None; p.jobs.len()],
        near_mark: vec![0; p.jobs.len()],
        veh_mark: vec![0; nv],
        near_stamp: 0,
        granular: if p.jobs.len() <= GRANULAR_JOBS {
            std::env::var("ROUTEFORGE_GRANULAR")
                .ok()
                .and_then(|x| x.parse().ok())
                .unwrap_or(0)
        } else {
            0
        },
        ls: false,
        ls_job: vec![false; p.jobs.len()],
        uniform: false,
        ls_moves: 0,
        ls_reverts: 0,
        // SWAP* in the annealing loop cost more iterations than it gained on the
        // 400-1,000-customer VRPTW sets; the final descent always uses it.
        swap_star: std::env::var("ROUTEFORGE_SWAPSTAR")
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(0),
        within: std::env::var("ROUTEFORGE_WITHIN")
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(8),
        diag,
        single_block_construction: false,
        near_index: None,
        job_classes: Vec::new(),
        indexable: Vec::new(),
        class_empties: vec![Vec::new(); nv],
        listed_empty: vec![false; nv],
        seen_job: vec![0; p.jobs.len()],
        seen_veh: vec![0; nv],
        slot_veh: vec![0; nv],
        seen_stamp: 0,
        warm: incumbent.is_some() && WARM_START.with(|w| w.get()),
        publish_by: Instant::now(),
        chains: false,
        exhaustive: EXHAUSTIVE_VEHICLES,
    };
    search.index_neighbourhoods();
    search.ls_job = (0..p.jobs.len())
        .map(|j| {
            let job = &search.ctx.jobs[j];
            let a = &job.acts[0];
            job.acts.len() == 1
                && a.alts.is_empty()
                && !search.ctx.frozen[j]
                && search.partner[j].is_none()
                && job.ride.is_none()
                && job.exposure.is_none()
                && job.cargo.is_none()
                && job.group.is_none()
                && match a.kind {
                    ActivityKind::Delivery => {
                        job.carry_from_start
                            && (0..search.ctx.dims)
                                .all(|d| (job.initial[d] + a.load[d]).abs() <= EPS)
                    }
                    ActivityKind::Visit => {
                        !job.has_initial && a.load.iter().all(|x| x.abs() <= EPS)
                    }
                    ActivityKind::Pickup => false,
                }
        })
        .collect();
    search.uniform = search.ctx.eligible.iter().all(|e| e.len() == nv);
    search.ls = search.ctx.plain_jobs
        && search.ctx.vehs.iter().all(|v| v.screen_exact)
        && search.ls_job.iter().any(|x| *x)
        && std::env::var("ROUTEFORGE_LS").map_or(true, |x| x != "0");
    search
}

/// Replay of a loaded plan at the start of `solve`, per assigned job, on the
/// host and build the publication reserve was measured with (13 Nov: 4.4 to
/// 7.1 us from 125,000 to 500,000 jobs).
const NOMINAL_REPLAY_S: f64 = 7e-6;

/// Search until `deadline`, then publish. `publish_by` is when the caller
/// wants the result; the time between the two is its estimate of what
/// publication and verification take.
pub(super) fn solve(
    p: &Problem,
    eligible: &[Arc<[usize]>],
    incumbent: Option<&State>,
    mut deadline: Instant,
    publish_by: Instant,
    seed: u64,
) -> KernelResult {
    let started = Instant::now();
    let diag = std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some();
    let nv = p.vehicles.len();
    let mut search = prepare(p, eligible, incumbent, seed, diag);
    search.publish_by = publish_by;
    let mut opaque_routes = 0usize;
    for v in 0..nv {
        if !search.refresh(v) {
            // Keep an incumbent route the screened replay cannot reproduce
            // exactly as scheduled; it is excluded from search moves.
            search.plan.opaque[v] = true;
            search.plan.fixed[v] = incumbent.map(|s| s.routes[v].clone());
            opaque_routes += 1;
            if diag {
                let route = search.plan.routes[v].clone();
                let reason = match search.ctx.sim(v, &route, &mut search.sc, &[], None, None) {
                    Ok(_) => "retry_floors_exhausted".to_string(),
                    Err(Fail::Ride(j, _)) => format!("ride:{}", p.jobs[j as usize].id),
                    Err(Fail::Exposure(j, _)) => format!("exposure:{}", p.jobs[j as usize].id),
                    Err(Fail::Fuel) => "fuel".to_string(),
                    Err(Fail::Other(r)) => r.to_string(),
                };
                eprintln!(
                    "{}",
                    serde_json::json!({"event":"fleet_kernel_opaque","vehicle":p.vehicles[v].id,"stops":route.len(),"reason":reason})
                );
            }
        }
    }
    let assigned = search.plan.owner.iter().filter(|o| **o != NONE).count();
    // Publication replays the plan again, twice. A busy or slower host shows
    // in this first replay: keep back as much more time as it took longer.
    if assigned >= 20_000 && 2 * assigned >= p.jobs.len() {
        let slower = started.elapsed().as_secs_f64() / assigned as f64 / NOMINAL_REPLAY_S;
        if slower > 1. {
            let reserve = publish_by
                .saturating_duration_since(deadline)
                .mul_f64(slower.min(4.));
            deadline = publish_by
                .checked_sub(reserve)
                .unwrap_or(deadline)
                .min(deadline);
        }
    }
    if diag {
        eprintln!(
            "{}",
            serde_json::json!({"event":"fleet_kernel_start","opaque_routes":opaque_routes,
            "assigned":assigned,"elapsed_ms":started.elapsed().as_millis()})
        );
    }
    search.construct(deadline);
    let constructed_missing = search.unassigned().len();
    if std::env::var_os("ROUTEFORGE_KERNEL_AUDIT").is_some() {
        search.audit_screen(60);
    }
    if diag {
        eprintln!(
            "{}",
            serde_json::json!({"event":"fleet_kernel_constructed","unassigned":constructed_missing,
                "elapsed_ms":started.elapsed().as_millis(),"evaluations":search.ctx.evaluations})
        );
    }
    // Every later repair phase starts from, and must not publish worse than,
    // the best plan saved so far.
    let mut saved = (search.key(), search.plan.routes.clone());
    let keep_best = |search: &mut Search<'_>, saved: &mut (Key, Vec<Vec<Stop>>)| {
        let now = search.key();
        if better(&saved.0, &now) {
            search.load_routes(saved.1.clone());
        } else if better(&now, &saved.0) {
            *saved = (now, search.plan.routes.clone());
        }
    };
    let may_search = p.config.max_iterations > 0 && !search.single_block_construction;
    if may_search
        && std::env::var_os("ROUTEFORGE_KERNEL_NO_MATCHING").is_none()
        && search.unassigned().len() <= 50
    {
        let mut tried: Vec<*const [usize]> = Vec::new();
        for u in search.unassigned() {
            if Instant::now() >= deadline {
                break;
            }
            let key = Arc::as_ptr(&search.ctx.eligible[u]);
            if tried.contains(&key) {
                continue;
            }
            tried.push(key);
            for _ in 0..3 {
                if !search.first_block_matching(u, deadline) || search.plan.owner[u] != NONE {
                    break;
                }
            }
        }
        keep_best(&mut search, &mut saved);
    }
    if may_search && search.unassigned().len() <= 50 {
        for u in search.unassigned() {
            if Instant::now() >= deadline {
                break;
            }
            search.tail_swap_insert(u, deadline);
        }
        keep_best(&mut search, &mut saved);
    }
    let steps = if search.single_block_construction {
        0
    } else if !may_search {
        // Construction-time repair, like the scheduler path's ejection repair:
        // bounded ejection insertion for unplaced work, not search iterations.
        search.ges(deadline, 200);
        0
    } else if std::env::var("ROUTEFORGE_KERNEL_SEARCH").is_ok_and(|v| v == "ges") {
        search.ges(deadline, p.config.max_iterations)
    } else {
        search.lns(deadline)
    };
    keep_best(&mut search, &mut saved);
    drop(saved);
    if diag {
        eprintln!(
            "{}",
            serde_json::json!({"event":"fleet_kernel_ges","unassigned":search.unassigned().len(),
                "steps":steps,"elapsed_ms":started.elapsed().as_millis(),"evaluations":search.ctx.evaluations})
        );
    }
    // A synchronized pair rides distinct vehicles and is published whole or
    // released whole.
    for j in 0..p.jobs.len() {
        let Some(q) = search.partner[j] else { continue };
        if j > q {
            continue;
        }
        let (oj, oq) = (search.plan.owner[j], search.plan.owner[q]);
        if oj != NONE && oj == oq {
            let mover = if search.ctx.frozen[q] { j } else { q };
            if !search.ctx.frozen[mover] {
                search.remove(mover);
                let vehicles = search.ctx.eligible[mover].clone();
                if let Some((v, _)) = search.best_insertion(mover, &vehicles, 4) {
                    search.apply_best(mover, v);
                }
            }
        }
        for (a, b) in [(j, q), (q, j)] {
            if search.plan.owner[a] != NONE && search.plan.owner[b] == NONE && !search.ctx.frozen[a]
            {
                search.remove(a);
            }
        }
    }
    // Publish routes timed by the kernel; the independent verifier checks the
    // whole plan before it is returned. Any disagreement republishes through
    // the exact scheduler, which may only shorten routes, never add work.
    let net = Network::new(p);
    let mut routes: Vec<Route> = p.vehicles.iter().map(|v| empty_route(&v.id)).collect();
    let mut disagreements = 0usize;
    let mut kernel_timed = 0usize;
    for v in 0..nv {
        let seq = search.plan.routes[v].clone();
        if seq.is_empty() && p.vehicles[v].locked_prefix.is_empty() {
            continue;
        }
        if let Some(route) = search.plan.fixed[v].clone() {
            routes[v] = route;
            continue;
        }
        if let Some(route) = search.ctx.emit(v, &seq, &mut search.sc) {
            if !search.ctx.vehs[v].exact_only {
                kernel_timed += 1;
            }
            routes[v] = route;
        } else {
            disagreements += exact_publish(p, &net, v, &search, &mut routes);
        }
    }
    let mut verified = verify_routes(p, &routes);
    if let Err(errors) = &verified {
        if diag {
            eprintln!(
                "{}",
                serde_json::json!({"event":"fleet_kernel_verify_failed",
                "errors":errors.iter().take(8).collect::<Vec<_>>()})
            );
        }
        for v in 0..nv {
            if search.plan.fixed[v].is_some() || search.plan.routes[v].is_empty() {
                continue;
            }
            disagreements += exact_publish(p, &net, v, &search, &mut routes);
        }
        // Jobs dropped by exact republication become explicit unassigned work.
        let mut served = vec![false; p.jobs.len()];
        for r in &routes {
            for st in &r.stops {
                served[st.job] = true;
            }
        }
        for (j, &kept) in served.iter().enumerate().take(p.jobs.len()) {
            if !kept {
                search.plan.owner[j] = NONE;
            }
        }
        verified = verify_routes(p, &routes);
    }
    if diag {
        eprintln!(
            "{}",
            serde_json::json!({"event":"fleet_kernel_publication","kernel_timed_routes":kernel_timed,
            "verified":verified.is_ok()})
        );
    }
    let unassigned = search.unassigned();
    if diag {
        eprintln!(
            "{}",
            serde_json::json!({"event":"fleet_kernel_published","unassigned":unassigned.len(),
                "schedule_disagreements":disagreements,"elapsed_ms":started.elapsed().as_millis()})
        );
    }
    KernelResult {
        state: State { routes, unassigned },
        iterations: steps,
        evaluations: search.ctx.evaluations,
    }
}

/// Publish one route through the exact scheduler, dropping trailing movable
/// jobs only if it rejects the sequence. Returns the number of rejections.
fn exact_publish(
    p: &Problem,
    net: &Network<'_>,
    v: usize,
    search: &Search<'_>,
    routes: &mut [Route],
) -> usize {
    let mut stops: Vec<StopRef> = search.plan.routes[v]
        .iter()
        .map(|s| StopRef {
            job: s.job as usize,
            activity: s.act as usize,
        })
        .collect();
    let mut rejections = 0;
    loop {
        if stops.is_empty() && p.vehicles[v].locked_prefix.is_empty() {
            routes[v] = empty_route(&p.vehicles[v].id);
            return rejections;
        }
        match schedule(p, net, v, &stops, None) {
            Ok(route) => {
                routes[v] = route;
                return rejections;
            }
            Err(_) => {
                rejections += 1;
                let Some(victim) = stops
                    .iter()
                    .rev()
                    .map(|s| s.job)
                    .find(|&j| !search.ctx.frozen[j])
                else {
                    return rejections;
                };
                stops.retain(|s| s.job != victim);
            }
        }
    }
}

/// Independent verification of a candidate publication.
fn verify_routes(p: &Problem, routes: &[Route]) -> Result<(), Vec<String>> {
    let served: Vec<Route> = routes
        .iter()
        .filter(|r| !r.stops.is_empty())
        .cloned()
        .collect();
    let mut owner = std::collections::HashSet::new();
    for r in &served {
        for st in &r.stops {
            owner.insert(st.job);
        }
    }
    let unassigned: Vec<usize> = (0..p.jobs.len()).filter(|j| !owner.contains(j)).collect();
    let full = unassigned.is_empty();
    let served_ids: std::collections::HashSet<&str> =
        owner.iter().map(|&j| p.jobs[j].id.as_str()).collect();
    let required_served = p
        .required_job_ids
        .iter()
        .all(|id| served_ids.contains(id.as_str()));
    let solution = Solution {
        schema_version: 1,
        status: if full {
            "complete_feasible"
        } else {
            "partial_feasible"
        }
        .into(),
        dispatchable: (full || p.config.allow_partial) && required_served,
        termination: "search_time_limit".into(),
        total_distance_m: served.iter().map(|r| r.distance_m).sum(),
        total_duration_s: served.iter().map(|r| r.duration_s).sum(),
        total_fuel_used_l: served.iter().map(|r| r.fuel_used_l).sum(),
        objective_cost: served.iter().map(|r| r.objective_cost).sum(),
        unassigned: unassigned
            .iter()
            .map(|&j| Unassigned {
                job_id: p.jobs[j].id.clone(),
                code: "check".into(),
                detail: String::new(),
            })
            .collect(),
        unassigned_priority: unassigned.iter().map(|&j| p.jobs[j].priority).sum(),
        routes: served,
        statistics: Statistics::default(),
        data: p.provenance.clone(),
        warnings: Vec::new(),
    };
    crate::verify::verify(p, &solution)
}

/// Time a fixed stop sequence with the kernel's exact minimal-delay replay.
/// Used when a caller must re-time a route the bounded scheduler rejects.
pub(super) fn retime(p: &Problem, v: usize, stops: &[StopRef], places: &[usize]) -> Option<Route> {
    if !supported(p) || stops.is_empty() {
        return None;
    }
    let eligible: Vec<Arc<[usize]>> = vec![Arc::from(Vec::<usize>::new()); p.jobs.len()];
    let mut ctx = Ctx::new(p, &eligible, vec![false; p.jobs.len()]);
    let mut sc = Scratch::new(p.jobs.len(), p.locations.len());
    let seq: Vec<Stop> = stops
        .iter()
        .zip(places)
        .map(|(s, &place)| Stop {
            job: s.job as u32,
            act: s.activity as u16,
            place: place as u16,
        })
        .collect();
    if seq.len() != stops.len() {
        return None;
    }
    ctx.emit(v, &seq, &mut sc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn unreachable_low_detour_stations_do_not_hide_a_reachable_refuel() {
        let points: Vec<_> = [[0., 0.], [10000., 0.]]
            .into_iter()
            .chain((1..=6).map(|i| [1000. * i as f64, 0.]))
            .chain([[0., 400.]])
            .collect();
        let p: Problem = serde_json::from_value(json!({
            "locations":(0..points.len()).map(|i|format!("p{i}")).collect::<Vec<_>>(),
            "resources":["kg"],"travel":{"kind":"synthetic_euclidean","coordinates_m":points,"speed_mps":10.},
            "vehicles":[{"id":"v","start":0,"end":0,"capacity":[1.],"shift":{"start_s":0.,"end_s":10000.},
                "fuel":{"tank_l":30.,"initial_l":1.5,"reserve_l":1.,"litres_per_km":1.}}],
            "jobs":[{"id":"required","activities":[{"id":"visit","kind":"visit","load_change":[0.],
                "places":[{"location":1,"service_s":30.,"windows":[{"start_s":0.,"end_s":10000.}]}]}]}],
            "required_job_ids":["required"],
            "fuel_stations":(2..9).map(|i|json!({"id":format!("s{i}"),"location":i,"litres_per_second":1.,
                "windows":[{"start_s":0.,"end_s":10000.}]})).collect::<Vec<_>>(),
            "config":{"fuel_station_candidates":6}
        })).unwrap();
        p.validate().unwrap();
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut ctx = Ctx::new(&p, &eligible, vec![false]);
        let mut scratch = Scratch::new(1, p.locations.len());
        let route = ctx
            .emit(
                0,
                &[Stop {
                    job: 0,
                    act: 0,
                    place: 0,
                }],
                &mut scratch,
            )
            .unwrap();
        assert_eq!(route.stops.len(), 1);
        assert_eq!(
            route
                .visits
                .iter()
                .find(|v| v.kind == "refuel")
                .unwrap()
                .station_id
                .as_deref(),
            Some("s8")
        );
        assert!(
            route
                .visits
                .iter()
                .all(|v| v.fuel_after_l.is_some_and(|f| f >= 1. - EPS))
        );
        verify_routes(&p, &[route]).unwrap();
    }

    #[test]
    fn insertion_after_65535_stops_preserves_its_position_and_service_windows() {
        let count = 70000;
        let p: Problem = serde_json::from_value(json!({"locations":["depot"],"resources":["units"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.]],"speed_mps":1.},
            "vehicles":[{"id":"one","start":0,"end":0,"capacity":[1.],"shift":{"start_s":0.,"end_s":100000.}}],
            "jobs":(0..=count).map(|i|json!({"id":format!("j{i}"),"activities":[{"id":"visit","kind":"visit","load_change":[0.],
                "places":[{"location":0,"service_s":1.,"windows":[{"start_s":if i==count {70000.} else {0.},
                    "end_s":if i==count {100000.} else {69999.}}]}]}]})).collect::<Vec<_>>()
        })).unwrap();
        p.validate().unwrap();
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut ctx = Ctx::new(&p, &eligible, vec![false; p.jobs.len()]);
        let before: Vec<_> = (0..count)
            .map(|j| Stop {
                job: j as u32,
                act: 0,
                place: 0,
            })
            .collect();
        let c = Cand {
            delta: 0.,
            v: 0,
            pattern: 0,
            i: count as u32,
            k: count as u32,
            places: [0; 8],
        };
        let mut after = Vec::new();
        ctx.build(&before, count, &c, &mut after);
        assert_eq!(after.len(), 70001);
        assert_eq!(after.last().unwrap().job, 70000);
        let mut scratch = Scratch::new(p.jobs.len(), p.locations.len());
        let route = ctx.emit(0, &after, &mut scratch).unwrap();
        assert_eq!(route.duration_s, 70001.);
        verify_routes(&p, &[route]).unwrap();
    }

    #[test]
    fn required_service_opens_an_empty_vehicle_after_cheap_positions_fail_exposure() {
        let mut vehicles = Vec::new();
        let mut jobs = Vec::new();
        for i in 0..40 {
            vehicles.push(
                json!({"id":format!("v{i}"),"start":0,"end":0,"capacity":[1.],
                "shift":{"start_s":0.,"end_s":2000.},
                "locked_prefix":[{"job_id":format!("j{i}"),"activity_id":"pick","place_index":0}]}),
            );
            jobs.push(json!({"id":format!("j{i}"),"allowed_vehicle_ids":[format!("v{i}")],
                "cargo_exposure":{"resource":"kg","max_duration_s":10.},
                "activities":[
                    {"id":"pick","kind":"pickup","load_change":[1.],"places":[{"location":0,"windows":[{"start_s":0.,"end_s":0.}]}]},
                    {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":0,"windows":[{"start_s":1.,"end_s":1000.}]}]}
                ]}));
        }
        vehicles.push(json!({"id":"empty","start":0,"end":0,"capacity":[1.],
            "shift":{"start_s":0.,"end_s":2000.}}));
        jobs.push(json!({"id":"required-visit","activities":[{"id":"work","kind":"visit","load_change":[0.],
            "places":[{"location":0,"service_s":200.,"windows":[{"start_s":0.,"end_s":0.}]}]}]}));
        let p: Problem = serde_json::from_value(json!({"locations":["depot"],"resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.]],"speed_mps":1.},
            "vehicles":vehicles,"required_job_ids":jobs.iter().map(|j| j["id"].as_str().unwrap()).collect::<Vec<_>>(),"jobs":jobs,
            "conditions":[{"kind":"traffic","start_s":0.,"end_s":2000.,"duration_multiplier":1.}],
            "objective":{"per_vehicle":100.,"per_distance_m":1.},
            "config":{"time_limit_ms":1000,"max_iterations":0}}))
        .unwrap();
        p.validate().unwrap();
        let net = Network::new(&p);
        let mut routes: Vec<_> = (0..40)
            .map(|j| {
                schedule(
                    &p,
                    &net,
                    j,
                    &[
                        StopRef {
                            job: j,
                            activity: 0,
                        },
                        StopRef {
                            job: j,
                            activity: 1,
                        },
                    ],
                    None,
                )
                .unwrap()
            })
            .collect();
        routes.push(empty_route("empty"));
        let state = State {
            routes,
            unassigned: vec![40],
        };
        let eligibility = crate::solver::vehicle_eligibility(&p);
        let deadline = Instant::now() + std::time::Duration::from_secs(1);
        let result = solve(&p, &eligibility, Some(&state), deadline, deadline, 1);
        assert!(
            result.state.unassigned.is_empty(),
            "{:?}",
            result.state.unassigned
        );
        assert_eq!(
            result.state.routes[40].stops,
            vec![StopRef {
                job: 40,
                activity: 0
            }]
        );
        verify_routes(&p, &result.state.routes).unwrap();
    }

    /// Paired passenger and cargo work on planar travel: every fourth job
    /// carries one passenger (alternating groups, a ride limit) and needs a
    /// minibus, the others carry cargo and need a truck. With `own_depots`
    /// every vehicle starts at its own location, so no two are interchangeable.
    pub(super) fn planar_fleet(
        jobs: usize,
        vehicles: usize,
        own_depots: bool,
        iterations: usize,
    ) -> Problem {
        let mut rng = 20261113u64;
        let mut next = move || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            (rng >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut points = vec![[0., 0.]];
        let mut fleet = Vec::new();
        for v in 0..vehicles {
            let start = if own_depots {
                points.push([20000. * next(), 20000. * next()]);
                points.len() - 1
            } else {
                0
            };
            fleet.push(json!({"id":format!("v{v}"),"start":start,"end":start,
                "capacity":if v % 4 == 0 {[0., 8.]} else {[400., 0.]},
                "shift":{"start_s":0.,"end_s":43200.},"max_stops":40,"no_mixed_passengers":true}));
        }
        let mut work = Vec::new();
        for j in 0..jobs {
            let (x, y) = (20000. * next(), 20000. * next());
            points.push([x, y]);
            points.push([x + 100. + 900. * next(), y + 100. + 900. * next()]);
            let load = if j % 4 == 0 {
                [0., 1.]
            } else {
                [10. + (j % 7) as f64, 0.]
            };
            let place = |location: usize| {
                json!([{"location":location,"service_s":30.,
                "windows":[{"start_s":0.,"end_s":43000.}]}])
            };
            let mut job = json!({"id":format!("j{j}"),"activities":[
                {"id":"pickup","kind":"pickup","load_change":load,"places":place(points.len() - 2)},
                {"id":"drop","kind":"delivery","load_change":[-load[0], -load[1]],"places":place(points.len() - 1)}]});
            if j % 4 == 0 {
                job["passenger_group"] = json!(if j % 8 == 0 { "male" } else { "female" });
                job["max_ride_time_s"] = json!(3600.);
            }
            work.push(job);
        }
        let p: Problem = serde_json::from_value(json!({
            "locations":(0..points.len()).map(|i| format!("p{i}")).collect::<Vec<_>>(),
            "resources":["kg","seats"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":points,"speed_mps":12.},
            "required_job_ids":work.iter().map(|j| j["id"].as_str().unwrap()).collect::<Vec<_>>(),
            "jobs":work,"vehicles":fleet,
            "objective":{"per_vehicle":50.,"per_distance_m":0.001,"per_duration_s":0.005},
            "config":{"time_limit_ms":60000,"max_iterations":iterations,"seed":7}}))
        .unwrap();
        p.validate().unwrap();
        p
    }

    fn constructed<'a>(p: &'a Problem, eligible: &'a [Arc<[usize]>], indexed: bool) -> Search<'a> {
        let mut search = prepare(p, eligible, None, 7, false);
        assert!(search.near_index.is_some());
        if !indexed {
            search.near_index = None;
            search.exhaustive = EXHAUSTIVE_VEHICLES;
        }
        for v in 0..p.vehicles.len() {
            assert!(search.refresh(v));
        }
        search.construct(Instant::now() + std::time::Duration::from_secs(120));
        search
    }

    /// Every job is on exactly one route, routes replay, and the plan passes
    /// the independent verifier.
    pub(super) fn assert_consistent(search: &mut Search<'_>) {
        let p = search.ctx.p;
        let mut owner = vec![NONE; p.jobs.len()];
        for (v, route) in search.plan.routes.iter().enumerate() {
            for s in route {
                assert!(owner[s.job as usize] == NONE || owner[s.job as usize] == v as u32);
                owner[s.job as usize] = v as u32;
            }
        }
        assert_eq!(owner, search.plan.owner);
        let mut routes = Vec::new();
        for v in 0..p.vehicles.len() {
            let seq = search.plan.routes[v].clone();
            if !seq.is_empty() {
                routes.push(search.ctx.emit(v, &seq, &mut search.sc).unwrap());
            }
        }
        verify_routes(p, &routes).unwrap();
    }

    #[test]
    fn indexed_construction_serves_what_a_full_scan_serves() {
        let p = planar_fleet(2400, 400, false, 0);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut scan = constructed(&p, &eligible, false);
        let mut indexed = constructed(&p, &eligible, true);
        assert!(scan.unassigned().is_empty());
        assert!(indexed.unassigned().is_empty());
        assert_consistent(&mut scan);
        assert_consistent(&mut indexed);
        // The short list of close routes may open a few more vehicles; it
        // must not open many more or cost much more than the full scan.
        let used = |s: &Search<'_>| s.plan.routes.iter().filter(|r| !r.is_empty()).count();
        assert!(
            used(&indexed) <= used(&scan) * 12 / 10,
            "{} {}",
            used(&indexed),
            used(&scan)
        );
        assert!(indexed.total_cost() <= scan.total_cost() * 1.2);
    }

    #[test]
    fn every_seed_starts_its_own_nonzero_random_stream() {
        let draws = |seed: u64| {
            let mut x = rng_stream(seed);
            assert_ne!(x, 0, "seed {seed}");
            // Xorshift, as `Search::rand` steps it.
            (0..4)
                .map(|_| {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    x
                })
                .collect::<Vec<_>>()
        };
        for pair in [(2, 3), (42, 43), (0, 1), (u64::MAX - 1, u64::MAX)] {
            assert_ne!(draws(pair.0), draws(pair.1), "{pair:?}");
        }
        let mut first: Vec<u64> = (0..1000).map(|s| draws(s)[0]).collect();
        first.sort_unstable();
        first.dedup();
        assert_eq!(first.len(), 1000);
    }

    #[test]
    fn local_search_neighbours_are_the_nearest_jobs_in_order() {
        // Equal windows: proximity is the distance between first pickups.
        let p = planar_fleet(120, 4, false, 0);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let search = prepare(&p, &eligible, None, 7, false);
        let site = |x: usize| search.ctx.jobs[x].acts[0].loc;
        for j in [0, 17, 63, 119] {
            let apart = |x: u32| {
                let (a, b) = (site(j), site(x as usize));
                search.ctx.dist(a, b).min(search.ctx.dist(b, a))
            };
            let mut all: Vec<f64> = (0..120u32).filter(|&x| x != j as u32).map(apart).collect();
            all.sort_by(f64::total_cmp);
            let list = search.proximity_list(j);
            let got: Vec<f64> = list.iter().map(|&x| apart(x)).collect();
            assert_eq!(got, all[..GRANULAR], "job {j}");
        }
    }
    #[test]
    fn indexed_neighbourhoods_hold_the_nearest_jobs_and_a_close_eligible_route() {
        let p = planar_fleet(2400, 400, false, 0);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut search = constructed(&p, &eligible, true);
        let near = search.near_index.as_ref().unwrap();
        let Space::Planar { grid, .. } = &near.space else {
            panic!("planar travel indexes a grid");
        };
        let (side, anchors) = (grid.side(), near.jobs.clone());
        let apart = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        for seed in (0..p.jobs.len()).step_by(97) {
            // Related pool: at least as many jobs as asked, with the nearest.
            let mut pool = Vec::new();
            search.related_pool(seed, 64, false, &mut pool);
            assert!(pool.len() >= 64 && !pool.contains(&(seed as u32)));
            let mut all: Vec<usize> = (0..p.jobs.len()).filter(|&x| x != seed).collect();
            all.sort_by(|&a, &b| {
                apart(anchors[a].first, anchors[seed].first)
                    .total_cmp(&apart(anchors[b].first, anchors[seed].first))
            });
            assert!(all[..16].iter().all(|x| pool.contains(&(*x as u32))));
            // Nearby routes: eligible, distinct, none at its stop limit, and
            // one of them passes about as close to the job as any eligible
            // route with room does.
            search.remove(seed);
            let vehicles = search.ctx.eligible[seed].clone();
            let out = search.nearby(seed, &vehicles);
            let mut distinct = out.clone();
            distinct.sort_unstable();
            distinct.dedup();
            assert_eq!(distinct.len(), out.len());
            assert!(out.iter().all(|v| vehicles.contains(v)));
            let closest = |routes: &mut dyn Iterator<Item = usize>| {
                routes
                    .flat_map(|v| search.plan.routes[v].iter())
                    .map(|s| {
                        let job = &search.ctx.jobs[s.job as usize];
                        let at = job.acts[s.act as usize].loc;
                        apart(near_point(&p, at), anchors[seed].first)
                    })
                    .fold(f64::INFINITY, f64::min)
            };
            let room =
                |v: &usize| search.plan.routes[*v].len() + 2 <= search.ctx.vehs[*v].max_stops;
            assert!(out.iter().all(room));
            let best = closest(&mut vehicles.iter().copied().filter(room));
            assert!(closest(&mut out.iter().copied()) <= best + 3. * side);
            // An empty eligible vehicle stays on offer while one exists.
            if vehicles.iter().any(|&v| search.plan.routes[v].is_empty()) {
                assert!(out.iter().any(|&v| search.plan.routes[v].is_empty()));
            }
            let (v, _) = search.best_insertion(seed, &vehicles, 3).unwrap();
            search.apply_best(seed, v);
            assert_ne!(search.plan.owner[seed], NONE);
        }
        assert_consistent(&mut search);
    }

    fn near_point(p: &Problem, location: usize) -> [f64; 2] {
        match &p.travel {
            TravelData::SyntheticEuclidean { coordinates_m, .. } => coordinates_m[location],
            _ => unreachable!("planar fixture"),
        }
    }

    #[test]
    fn indexed_insertion_reaches_scarce_and_one_of_a_kind_vehicles() {
        // Three minibuses among 303 vehicles carry all 36 passenger jobs.
        let mut p = planar_fleet(2400, 400, false, 0);
        let buses: Vec<Vehicle> = p
            .vehicles
            .iter()
            .filter(|v| v.capacity[1] > 0.)
            .cloned()
            .collect();
        p.vehicles.retain(|v| v.capacity[1] == 0.);
        p.vehicles.extend(buses.into_iter().take(3));
        let seats: Vec<usize> = (0..p.jobs.len())
            .filter(|&j| p.jobs[j].passenger_group.is_some())
            .collect();
        for &j in &seats[36..] {
            p.jobs[j].passenger_group = None;
            p.jobs[j].max_ride_time_s = None;
            for a in &mut p.jobs[j].activities {
                a.load_change = vec![a.load_change[1] * 10., 0.];
            }
        }
        p.validate().unwrap();
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut search = constructed(&p, &eligible, true);
        assert!(search.unassigned().is_empty(), "{:?}", search.unassigned());
        assert_consistent(&mut search);
        // No two vehicles are interchangeable: 300 classes, read by stride.
        let p = planar_fleet(2400, 300, true, 0);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut search = constructed(&p, &eligible, true);
        assert!(search.job_classes.iter().any(|classes| classes.len() > 32));
        assert!(search.unassigned().is_empty(), "{:?}", search.unassigned());
        assert_consistent(&mut search);
    }

    #[test]
    fn named_vehicles_that_split_a_class_are_found_by_the_full_scan() {
        // Cargo may ride only the first hundred of 300 interchangeable trucks.
        let mut p = planar_fleet(2400, 400, false, 0);
        let named: Vec<String> = p
            .vehicles
            .iter()
            .filter(|v| v.capacity[0] > 0.)
            .take(100)
            .map(|v| v.id.clone())
            .collect();
        for job in p.jobs.iter_mut().filter(|j| j.passenger_group.is_none()) {
            job.allowed_vehicle_ids = Some(named.clone());
        }
        p.validate().unwrap();
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut search = constructed(&p, &eligible, true);
        assert!(search.indexable.iter().any(|x| !*x));
        assert!(search.unassigned().is_empty(), "{:?}", search.unassigned());
        assert_consistent(&mut search);
    }

    #[test]
    fn indexed_search_keeps_its_running_cost_and_best_plan_consistent() {
        let p = planar_fleet(2400, 400, false, 600);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut search = constructed(&p, &eligible, true);
        let before = search.total_cost();
        let iterations = search.lns(Instant::now() + std::time::Duration::from_secs(120));
        assert_eq!(iterations, 600);
        assert!(search.unassigned().is_empty());
        assert!(
            search.total_cost() < before,
            "{} {before}",
            search.total_cost()
        );
        // Costs kept per route equal a fresh replay of the published plan.
        for (v, kept) in search.plan.costs.clone().into_iter().enumerate() {
            assert!(search.refresh(v));
            assert!((search.plan.costs[v] - kept).abs() <= 1e-6 * (1. + kept.abs()));
        }
        assert_consistent(&mut search);
    }

    /// `planar_fleet` on a directed travel matrix over `sites` shared
    /// locations: road distance is 1.2 to 1.5 times the straight line and
    /// differs by direction.
    fn road_fleet(jobs: usize, vehicles: usize, sites: usize, iterations: usize) -> Problem {
        let mut rng = 20261115u64;
        let mut next = move || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            (rng >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut points = vec![[0., 0.]];
        for _ in 0..sites {
            points.push([20000. * next(), 20000. * next()]);
        }
        let n = points.len();
        let mut distances = vec![vec![0.; n]; n];
        let mut durations = vec![vec![0.; n]; n];
        for a in 0..n {
            for b in 0..n {
                if a != b {
                    let line = (points[a][0] - points[b][0]).hypot(points[a][1] - points[b][1]);
                    let detour = 1.2 + 0.3 * (((a * 31 + b * 17) % 97) as f64 / 96.);
                    distances[a][b] = (line * detour).round();
                    durations[a][b] = (line * detour / 12.).round();
                }
            }
        }
        let fleet: Vec<_> = (0..vehicles)
            .map(|v| {
                json!({"id":format!("v{v}"),"start":0,"end":0,
                "capacity":if v % 4 == 0 {[0., 8.]} else {[400., 0.]},
                "shift":{"start_s":0.,"end_s":43200.},"max_stops":40,"no_mixed_passengers":true})
            })
            .collect();
        let mut work = Vec::new();
        for j in 0..jobs {
            let from = 1 + (next() * sites as f64) as usize % sites;
            let mut to = 1 + (next() * sites as f64) as usize % sites;
            if to == from {
                to = 1 + from % sites;
            }
            let load = if j % 4 == 0 {
                [0., 1.]
            } else {
                [10. + (j % 7) as f64, 0.]
            };
            let place = |location: usize| {
                json!([{"location":location,"service_s":30.,
                "windows":[{"start_s":0.,"end_s":43000.}]}])
            };
            let mut job = json!({"id":format!("j{j}"),"activities":[
                {"id":"pickup","kind":"pickup","load_change":load,"places":place(from)},
                {"id":"drop","kind":"delivery","load_change":[-load[0], -load[1]],"places":place(to)}]});
            if j % 4 == 0 {
                job["passenger_group"] = json!(if j % 8 == 0 { "male" } else { "female" });
            }
            work.push(job);
        }
        let p: Problem = serde_json::from_value(json!({
            "locations":(0..n).map(|i| format!("p{i}")).collect::<Vec<_>>(),
            "resources":["kg","seats"],
            "travel":{"kind":"matrix","distances_m":distances,"durations_s":durations},
            "required_job_ids":work.iter().map(|j| j["id"].as_str().unwrap()).collect::<Vec<_>>(),
            "jobs":work,"vehicles":fleet,
            "objective":{"per_vehicle":50.,"per_distance_m":0.001,"per_duration_s":0.005},
            "config":{"time_limit_ms":60000,"max_iterations":iterations,"seed":7}}))
        .unwrap();
        p.validate().unwrap();
        p
    }

    #[test]
    fn matrix_requests_index_their_locations() {
        let p = road_fleet(2400, 1600, 500, 300);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut scan = constructed(&p, &eligible, false);
        let mut search = constructed(&p, &eligible, true);
        assert!(matches!(
            search.near_index.as_ref().map(|near| &near.space),
            Some(Space::Table(_))
        ));
        assert!(scan.unassigned().is_empty() && search.unassigned().is_empty());
        assert_consistent(&mut scan);
        let used = |s: &Search<'_>| s.plan.routes.iter().filter(|r| !r.is_empty()).count();
        assert!(
            used(&search) <= used(&scan) * 12 / 10,
            "{} {}",
            used(&search),
            used(&scan)
        );
        assert!(search.total_cost() <= scan.total_cost() * 1.2);
        let net = Network::new(&p);
        let apart = |a: usize, b: usize| {
            if a == b {
                0.
            } else {
                net.distance(a, b).min(net.distance(b, a))
            }
        };
        let firsts: Vec<usize> = search.ctx.jobs.iter().map(|job| job.acts[0].loc).collect();
        let first = |j: usize| firsts[j];
        for seed in (0..p.jobs.len()).step_by(97) {
            // Related pool: the jobs that start where the seed starts and
            // every job that starts nearer than the farthest one in the pool.
            let mut pool = Vec::new();
            search.related_pool(seed, 64, false, &mut pool);
            assert!(pool.len() >= 64 && !pool.contains(&(seed as u32)));
            let reach = pool
                .iter()
                .map(|&x| apart(first(seed), first(x as usize)))
                .fold(0., f64::max);
            let nearest = (0..p.jobs.len())
                .filter(|&x| x != seed)
                .map(|x| apart(first(seed), first(x)))
                .fold(f64::INFINITY, f64::min);
            for x in (0..p.jobs.len()).filter(|&x| x != seed) {
                let away = apart(first(seed), first(x));
                if away <= nearest {
                    assert!(pool.contains(&(x as u32)), "{seed} {x} {away} {reach}");
                }
            }
            // Nearby routes: eligible, distinct, none at its stop limit, one
            // of them through the closest location that any such route visits.
            search.remove(seed);
            let vehicles = search.ctx.eligible[seed].clone();
            let out = search.nearby(seed, &vehicles);
            let mut distinct = out.clone();
            distinct.sort_unstable();
            distinct.dedup();
            assert_eq!(distinct.len(), out.len());
            assert!(out.iter().all(|v| vehicles.contains(v)));
            let room =
                |v: &usize| search.plan.routes[*v].len() + 2 <= search.ctx.vehs[*v].max_stops;
            assert!(out.iter().all(room));
            let closest = |routes: &mut dyn Iterator<Item = usize>| {
                routes
                    .flat_map(|v| search.plan.routes[v].iter())
                    .map(|s| {
                        apart(
                            first(seed),
                            search.ctx.jobs[s.job as usize].acts[s.act as usize].loc,
                        )
                    })
                    .fold(f64::INFINITY, f64::min)
            };
            let best = closest(&mut vehicles.iter().copied().filter(room));
            assert!(closest(&mut out.iter().copied()) <= best + 1e-6);
            let (v, _) = search.best_insertion(seed, &vehicles, 3).unwrap();
            search.apply_best(seed, v);
            assert_ne!(search.plan.owner[seed], NONE);
        }
        let before = search.total_cost();
        assert_eq!(
            search.lns(Instant::now() + std::time::Duration::from_secs(120)),
            300
        );
        assert!(search.unassigned().is_empty() && search.total_cost() < before);
        assert_consistent(&mut search);
    }

    #[test]
    fn a_reassignment_price_keeps_jobs_on_their_previous_vehicles() {
        let p = planar_fleet(2400, 400, false, 400);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let previous = constructed(&p, &eligible, true);
        let home: Arc<[u32]> = previous.plan.owner.clone().into();
        let routes = previous.plan.routes.clone();
        let mean = previous.total_cost() / p.jobs.len() as f64;
        drop(previous);
        // Continue the search from the previous plan; returns the jobs on
        // another vehicle than before and the plan's cost without the price.
        let run = |price: f64| {
            let stay = (price > 0.).then(|| Stay {
                order: None,
                price,
                home: home.clone(),
            });
            Stay::scoped(stay, || {
                let mut search = prepare(&p, &eligible, None, 7, false);
                search.warm = true;
                for (v, route) in routes.iter().enumerate() {
                    search.plan.routes[v] = route.clone();
                    for s in route {
                        search.plan.owner[s.job as usize] = v as u32;
                    }
                    assert!(search.refresh(v));
                }
                search.lns(Instant::now() + std::time::Duration::from_secs(120));
                assert!(search.unassigned().is_empty());
                assert_consistent(&mut search);
                let moved = (0..p.jobs.len())
                    .filter(|&j| search.plan.owner[j] != home[j])
                    .count();
                let mut cost = 0.;
                for v in 0..p.vehicles.len() {
                    let seq = search.plan.routes[v].clone();
                    if !seq.is_empty() {
                        cost += search
                            .ctx
                            .emit(v, &seq, &mut search.sc)
                            .unwrap()
                            .objective_cost;
                    }
                }
                // The search's own cost is the published cost plus the price
                // of every moved job.
                let kept = search.total_cost();
                assert!(
                    (kept - cost - price * moved as f64).abs() <= 1e-6 * (1. + kept),
                    "{kept} {cost} {moved}"
                );
                (moved, cost)
            })
        };
        let (free, free_cost) = run(0.);
        let (held, held_cost) = run(mean);
        assert!(free >= 40, "{free}");
        assert!(held * 4 <= free, "{held} {free}");
        // Both improve on the previous plan; holding gives up some of it.
        let start: f64 = mean * p.jobs.len() as f64;
        assert!(
            free_cost < start && held_cost <= start + 1e-6,
            "{free_cost} {held_cost} {start}"
        );
    }

    /// Ten deliveries (some with two windows) and two pickup-and-delivery
    /// pairs on asymmetric travel, with capacity, distance and duration limits.
    fn problem() -> Problem {
        directed(11, false)
    }

    /// `problem` from another seed; `sparse` leaves out a third of the roads,
    /// each direction on its own.
    fn directed(seed: u64, sparse: bool) -> Problem {
        let mut rng = seed;
        let mut next = move || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            (rng >> 11) as f64 / (1u64 << 53) as f64
        };
        let n = 15;
        let pts: Vec<[f64; 2]> = (0..n).map(|_| [1000. * next(), 1000. * next()]).collect();
        let mut d = vec![vec![0.; n]; n];
        let mut t = vec![vec![0.; n]; n];
        for i in 0..n {
            for j in 0..n {
                if i != j {
                    let e = (pts[i][0] - pts[j][0]).hypot(pts[i][1] - pts[j][1]);
                    d[i][j] = (e * (1. + 0.2 * next())).floor();
                    t[i][j] = (d[i][j] / 10.).floor().max(1.);
                }
            }
        }
        let (mut d, mut t) = (json!(d), json!(t));
        for i in (0..n).filter(|_| sparse) {
            for j in (0..n).filter(|&j| j != i) {
                if next() < 1. / 3. {
                    (d[i][j], t[i][j]) = (json!(null), json!(null));
                }
            }
        }
        let mut jobs = Vec::new();
        for k in 1..=10 {
            let open = 400. * next();
            let mut windows = vec![json!({"start_s":open,"end_s":open + 150. + 300. * next()})];
            if k % 3 == 0 {
                windows.push(json!({"start_s":open + 600.,"end_s":open + 900.}));
            }
            jobs.push(
                json!({"id":format!("d{k}"),"initial_load":[1. + (k % 2) as f64],"activities":[
                {"id":"drop","kind":"delivery","load_change":[-1. - (k % 2) as f64],
                 "places":[{"location":k,"service_s":10.,"windows":windows}]}]}),
            );
        }
        for (k, (a, b)) in [(11, 12), (13, 14)].into_iter().enumerate() {
            jobs.push(json!({"id":format!("p{k}"),"activities":[
                {"id":"pick","kind":"pickup","load_change":[2.],
                 "places":[{"location":a,"service_s":5.,"windows":[{"start_s":0.,"end_s":1500.}]}]},
                {"id":"drop","kind":"delivery","load_change":[-2.],
                 "places":[{"location":b,"service_s":5.,"windows":[{"start_s":0.,"end_s":1800.}]}]}]}));
        }
        serde_json::from_value(json!({
            "locations":(0..n).map(|i| format!("l{i}")).collect::<Vec<_>>(),
            "resources":["load"],
            "travel":{"kind":"matrix","distances_m":d,"durations_s":t},
            "vehicles":[{"id":"v","start":0,"end":0,"shift":{"start_s":0.,"end_s":2000.},"capacity":[9.],
                "max_distance_m":9000.,"max_route_duration_s":1700.,"costs":{"per_duration_s":0.5}}],
            "jobs":jobs,
            "config":{"time_limit_ms":1000,"seed":1}
        }))
        .unwrap()
    }

    #[test]
    fn plain_replay_matches_the_general_replay() {
        let p = problem();
        p.validate().unwrap();
        let eligible = crate::solver::vehicle_eligibility(&p);
        let ctx = Ctx::new(&p, &eligible, vec![false; p.jobs.len()]);
        assert!(ctx.plain_jobs && ctx.vehs[0].screen_exact);
        let mut sc = Scratch::new(p.jobs.len(), p.locations.len());
        let mut rng = 5u64;
        let mut rand = move |m: usize| {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            (rng % m as u64) as usize
        };
        let (mut feasible, mut infeasible) = (0, 0);
        for trial in 0..20_000 {
            // A random subset of jobs, every activity, in random order.
            let mut seq: Vec<Stop> = Vec::new();
            for (j, job) in ctx.jobs.iter().enumerate() {
                if rand(3) == 0 {
                    for a in 0..job.acts.len() {
                        seq.push(Stop {
                            job: j as u32,
                            act: a as u16,
                            place: 0,
                        });
                    }
                }
            }
            for i in (1..seq.len()).rev() {
                seq.swap(i, rand(i + 1));
            }
            seq.truncate(1 + rand(seq.len().max(1)));
            let (mut a, mut b) = (Cache::default(), Cache::default());
            let general = ctx.sim(0, &seq, &mut sc, &[], Some(&mut a), None);
            let plain = ctx.sim_plain(0, &seq, &mut sc, Some(&mut b));
            match (general, plain) {
                (Ok(x), Ok(y)) => {
                    feasible += 1;
                    assert_eq!(x.cost.to_bits(), y.cost.to_bits(), "trial {trial}");
                    let same = |x: &[f64], y: &[f64]| {
                        x.len() == y.len()
                            && x.iter().zip(y).all(|(a, b)| a.to_bits() == b.to_bits())
                    };
                    assert_eq!(a.loc, b.loc);
                    for (x, y) in [
                        (&a.arr, &b.arr),
                        (&a.st, &b.st),
                        (&a.dep, &b.dep),
                        (&a.latest, &b.latest),
                        (&a.wait_after, &b.wait_after),
                        (&a.edge_d, &b.edge_d),
                        (&a.edge_t, &b.edge_t),
                    ] {
                        assert!(same(x, y), "trial {trial}");
                    }
                    assert_eq!(a.load, b.load);
                    assert_eq!((a.gmask, a.cmask), (b.gmask, b.cmask));
                    assert_eq!(a.dist.to_bits(), b.dist.to_bits());
                }
                (Err(_), Err(_)) => infeasible += 1,
                (x, y) => panic!("trial {trial}: {x:?} vs {y:?} on {seq:?}"),
            }
        }
        // Both outcomes occur often enough for the comparison to mean something.
        assert!(
            feasible > 500 && infeasible > 500,
            "{feasible} {infeasible}"
        );
    }

    /// The positions `cheapest` keeps are those an exhaustive replay of every
    /// position finds cheapest: directed and missing roads, capacity,
    /// distance and duration limits, split windows, a fixed first stop. A
    /// third of the requests price time, which `screen` only estimates: there
    /// the positions are those of the full screen, all feasible in replay.
    #[test]
    fn the_cheapest_positions_are_those_of_an_exhaustive_replay() {
        let mut rng = 77u64;
        let mut rand = move |m: usize| {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            (rng % m as u64) as usize
        };
        let (mut single, mut paired, mut none) = (0, 0, 0);
        for seed in 1..60 {
            let mut p = directed(seed, seed % 2 == 0);
            let estimated = seed % 3 == 0;
            if !estimated {
                p.vehicles[0].costs = None;
                p.objective.per_duration_s = 0.;
                p.objective.per_distance_m = 1.;
            }
            p.validate().unwrap();
            let eligible = crate::solver::vehicle_eligibility(&p);
            let mut ctx = Ctx::new(&p, &eligible, vec![false; p.jobs.len()]);
            let mut sc = Scratch::new(p.jobs.len(), p.locations.len());
            let mut delivery = Vec::new();
            let mut route: Vec<Stop> = Vec::new();
            for trial in 0..400 {
                let mut cache = Cache::default();
                if trial % 20 == 0 {
                    route.clear();
                }
                ctx.vehs[0].locked.clear();
                let base = ctx
                    .sim(0, &route, &mut sc, &[], Some(&mut cache), None)
                    .unwrap();
                let used = |j: usize| route.iter().any(|s| s.job as usize == j);
                let free: Vec<usize> = (0..p.jobs.len()).filter(|&j| !used(j)).collect();
                if free.is_empty() {
                    route.clear();
                    continue;
                }
                let j = free[rand(free.len())];
                let locked = usize::from(!route.is_empty() && rand(4) == 0);
                ctx.vehs[0].locked = route[..locked].to_vec();
                let stop = |act: u16| Stop {
                    job: j as u32,
                    act,
                    place: 0,
                };
                let mut all: Vec<(f64, Vec<Stop>)> = Vec::new();
                for i in locked..=route.len() {
                    let mut one = route.clone();
                    one.insert(i, stop(0));
                    let seqs = if ctx.jobs[j].acts.len() == 1 {
                        vec![one]
                    } else {
                        (i + 1..=one.len())
                            .map(|k| {
                                let mut two = one.clone();
                                two.insert(k, stop(1));
                                two
                            })
                            .collect()
                    };
                    for seq in seqs {
                        if let Ok(x) = ctx.sim(0, &seq, &mut sc, &[], None, None) {
                            all.push((x.cost - base.cost, seq));
                        }
                    }
                }
                all.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut screened = Vec::new();
                ctx.screen(0, &cache, &route, j, None, &[0; 8], &mut screened);
                screened.sort_by(|a, b| a.delta.total_cmp(&b.delta));
                for keep in [1, 3] {
                    let mut top = Cheapest {
                        keep,
                        found: Vec::new(),
                    };
                    ctx.cheapest(0, &cache, &route, j, 0., &mut delivery, &mut top);
                    assert_eq!(top.found.len(), keep.min(all.len()), "{seed} {trial}");
                    for ((c, (cost, _)), full) in top.found.iter().zip(&all).zip(&screened) {
                        assert!((c.delta - full.delta).abs() < 1e-6, "{seed} {trial} {c:?}");
                        let mut built = Vec::new();
                        ctx.build(&route, j, c, &mut built);
                        let replay = ctx.sim(0, &built, &mut sc, &[], None, None).unwrap();
                        let delta = replay.cost - base.cost;
                        assert!(
                            estimated
                                || (c.delta - cost).abs() < 1e-6 && (delta - cost).abs() < 1e-6,
                            "{seed} {trial} {c:?} {cost} {delta}"
                        );
                    }
                }
                match (all.is_empty(), ctx.jobs[j].acts.len()) {
                    (true, _) => none += 1,
                    (false, 1) => single += 1,
                    _ => paired += 1,
                }
                if !all.is_empty() {
                    route = all.swap_remove(rand(all.len())).1;
                }
            }
        }
        assert!(
            single > 1000 && paired > 500 && none > 500,
            "{single} {paired} {none}"
        );
    }

    /// A road in one direction only still makes two places neighbours, in the
    /// location lists and in the ranking of related jobs; two places without
    /// any road between them are not.
    #[test]
    fn one_way_roads_make_neighbours() {
        let mut p = road_fleet(300, 310, 60, 0);
        let TravelData::Matrix {
            distances_m,
            durations_s,
        } = &mut p.travel
        else {
            unreachable!()
        };
        let mut cut = |a: usize, b: usize| {
            distances_m[a][b] = None;
            durations_s[a][b] = None;
        };
        cut(1, 2);
        cut(4, 3);
        cut(5, 6);
        cut(6, 5);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let ctx = Ctx::new(&p, &eligible, vec![false; p.jobs.len()]);
        let mut table = Table {
            near: vec![None; p.locations.len()],
            points: Vec::new(),
        };
        let mut away = |a: usize, b: usize| {
            let near = table.around(a, &ctx);
            near.iter()
                .find(|x| x.0 as usize == b)
                .map(|x| f64::from(x.1))
        };
        let net = Network::new(&p);
        for (from, to) in [(2, 1), (3, 4)] {
            let road = net.distance(from, to);
            assert!(road.is_finite() && net.distance(to, from).is_infinite());
            assert!((away(from, to).unwrap() - road).abs() < 1e-2);
            assert!((away(to, from).unwrap() - road).abs() < 1e-2);
            assert_eq!(ctx.between(from, to), road);
        }
        assert!(away(5, 6).is_none() && away(6, 5).is_none());
    }

    /// Visits on a ring of one-way streets with some shortcuts, where many
    /// can only be served together with another: the search finds the optimum
    /// of an exhaustive enumeration over directed roads. Inserting one job at
    /// a time missed work on about half of such requests.
    #[test]
    fn small_one_way_networks_are_solved_to_the_enumerated_optimum() {
        for seed in 1..9u64 {
            let mut rng = rng_stream(seed);
            let mut rand = move |m: u64| {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                rng % m
            };
            const N: usize = 8;
            let mut roads = vec![vec![None::<f64>; N]; N];
            for (a, row) in roads.iter_mut().enumerate() {
                for (b, d) in row.iter_mut().enumerate() {
                    if a == b {
                        *d = Some(0.);
                    } else if (a + 1) % N == b || rand(5) < 2 {
                        *d = Some(100. + rand(900) as f64);
                    }
                }
            }
            let jobs: Vec<_> = (1..N)
                .map(|k| {
                    json!({"id":format!("j{k}"),"activities":[{"id":"v","kind":"visit",
                    "load_change":[0.],"places":[{"location":k,"service_s":0.,
                    "windows":[{"start_s":0.,"end_s":1400. + rand(1800) as f64}]}]}]})
                })
                .collect();
            let p: Problem = serde_json::from_value(json!({
                "locations":(0..N).map(|i| format!("l{i}")).collect::<Vec<_>>(),
                "resources":["load"],
                "travel":{"kind":"matrix","distances_m":roads,"durations_s":roads},
                "vehicles":[{"id":"v","start":0,"end":0,"capacity":[1.],
                    "shift":{"start_s":0.,"end_s":9000.}}],
                "jobs":jobs,"objective":{"per_distance_m":1.},
                "config":{"time_limit_ms":20000,"max_iterations":600,"seed":seed}}))
            .unwrap();
            p.validate().unwrap();
            let close = |k: usize| p.jobs[k - 1].activities[0].places[0].windows[0].end_s;
            // Best length per number of jobs served, over every sequence.
            fn walk(
                roads: &[Vec<Option<f64>>],
                close: &dyn Fn(usize) -> f64,
                path: &mut Vec<usize>,
                at: f64,
                best: &mut [f64; N],
            ) {
                let here = path.last().copied().unwrap_or(0);
                if let Some(home) = roads[here][0] {
                    best[path.len()] = best[path.len()].min(at + home);
                }
                for k in 1..N {
                    if let Some(d) = roads[here][k] {
                        if !path.contains(&k) && at + d <= close(k) {
                            path.push(k);
                            walk(roads, close, path, at + d, best);
                            path.pop();
                        }
                    }
                }
            }
            let mut best = [f64::INFINITY; N];
            walk(&roads, &close, &mut Vec::new(), 0., &mut best);
            let served = (0..N).rev().find(|&n| best[n].is_finite()).unwrap();
            let eligible = crate::solver::vehicle_eligibility(&p);
            let mut search = prepare(&p, &eligible, None, seed, false);
            assert!(search.refresh(0));
            let end = Instant::now() + std::time::Duration::from_secs(20);
            search.construct(end);
            assert_eq!(search.lns(end), 600);
            assert_consistent(&mut search);
            assert_eq!(search.plan.routes[0].len(), served, "seed {seed}");
            assert!(
                (search.total_cost() - best[served]).abs() < 1e-6,
                "seed {seed}: {} {}",
                search.total_cost(),
                best[served]
            );
        }
    }

    /// Which jobs are related depends neither on the unit of time nor on the
    /// speed of the fleet.
    #[test]
    fn related_jobs_do_not_depend_on_the_unit_of_time() {
        let mut p = planar_fleet(200, 20, false, 0);
        for (j, job) in p.jobs.iter_mut().enumerate() {
            job.activities[0].places[0].windows[0].start_s = ((j * 37) % 100) as f64 * 100.;
        }
        let mut q = p.clone();
        let TravelData::SyntheticEuclidean { speed_mps, .. } = &mut q.travel else {
            unreachable!()
        };
        *speed_mps /= 60.;
        for job in &mut q.jobs {
            job.activities[0].places[0].windows[0].start_s *= 60.;
            job.activities[0].places[0].windows[0].end_s *= 60.;
        }
        let eligible = crate::solver::vehicle_eligibility(&p);
        let (a, b) = (
            prepare(&p, &eligible, None, 7, false),
            prepare(&q, &eligible, None, 7, false),
        );
        for x in 1..200 {
            let (r, s) = (a.relatedness(0, x), b.relatedness(0, x));
            assert!((r - s).abs() <= 1e-9 * r, "{x}: {r} {s}");
        }
    }

    /// The longest string a ruin cuts counts stops, so a pickup-and-delivery
    /// route loses at most half as many jobs at once as a delivery route.
    #[test]
    fn ruin_strings_are_limited_in_stops() {
        let p = planar_fleet(120, 4, false, 0);
        let eligible = crate::solver::vehicle_eligibility(&p);
        let mut search = prepare(&p, &eligible, None, 7, false);
        for v in 0..p.vehicles.len() {
            assert!(search.refresh(v));
        }
        search.construct(Instant::now() + std::time::Duration::from_secs(120));
        let assigned = search.plan.owner.iter().filter(|o| **o != NONE).count();
        let used = search.plan.routes.iter().filter(|r| !r.is_empty()).count();
        assert!(assigned > 15 * used, "{assigned} {used}");
        let mut longest = 0;
        let (mut scores, mut removed) = (Vec::new(), Vec::new());
        for round in 0..400 {
            let seed = round % p.jobs.len();
            search.related_to(seed, &mut scores);
            removed.clear();
            search.string_ruin(
                seed,
                &mut scores,
                &mut removed,
                (used, assigned, 2 * assigned),
            );
            for v in 0..p.vehicles.len() {
                let cut = removed
                    .iter()
                    .filter(|&&j| search.plan.owner[j] == v as u32)
                    .count();
                longest = longest.max(cut);
            }
        }
        assert_eq!(longest, (RUIN_STRING / 2.) as usize);
    }
}
