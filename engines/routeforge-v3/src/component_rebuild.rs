//! Whole-job native reconstruction of a small, closed owner component.
//! Partial labels are internal search states, never publishable solutions.
use super::{Search, State};
use crate::{model::*, schedule::place_compatible};
use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Instant;

const MAX_OWNERS: usize = 4;
const MAX_FREE_JOBS: usize = 60;
const MAX_ROOTS: usize = 4;
const MAX_COMPONENTS: usize = 16;
const MAX_LABELS: usize = 4;
const MAX_DISCREPANCIES: usize = 2;
const MAX_INSERTIONS: usize = 384;
const MAX_NATIVE_PROBES: usize = 8192;
const MAX_RECEIVER_PREFLIGHTS: usize = 16;
const MAX_LOAD_SPANS: usize = 1024;
const MAX_DIAGNOSTIC_ROWS: usize = 32;
const RESTORATION_LOOKAHEAD: usize = 4;

type JobMap = HashMap<usize, (usize, Vec<StopRef>)>;

struct Inventory {
    old: JobMap,
    fixed: HashSet<usize>,
    free: Vec<Vec<usize>>,
}

#[derive(Default)]
struct Stats {
    components: usize,
    owners: usize,
    jobs: usize,
    base_probes: usize,
    insertions: usize,
    native_probes: usize,
    root_inserted: usize,
    labels_queued: usize,
    labels_started: usize,
    completed: usize,
    improvements: usize,
    transfer_rejections: usize,
    closure_rejected_owner_options: usize,
    max_rejected_closure: usize,
    expansions: usize,
    live_old_failures: usize,
    receiver_preflights: usize,
    receiver_candidates: usize,
    receiver_no_retained: usize,
    receiver_unknown: usize,
    receiver_seeds: usize,
    restoration_cache_hits: usize,
    restoration_reorders: usize,
    shape_rejections: usize,
    cap_stops: usize,
    attempted_roots: Vec<usize>,
    component_sizes: Vec<(usize, usize)>,
    diagnostic_rows: usize,
    truncated: bool,
    clock_expired: bool,
    candidate_ready: bool,
    augment_quanta: usize,
    augment_transitions: usize,
    augment_peak_labels: usize,
    augment_epoch_discards: usize,
    work_expired: bool,
    phase_deadline: Option<Instant>,
    rebuild_retries: usize,
    augment_resumes: usize,
    #[cfg(test)]
    after_completed_root: Option<fn(&mut Search<'_>, &mut Stats)>,
    #[cfg(test)]
    after_completed_seed: Option<fn(&mut Search<'_>, &mut Stats)>,
    #[cfg(test)]
    completed_boundary: Option<(usize, Instant)>,
}

fn charge_receiver_preflight(stats: &mut Stats) -> bool {
    if stats.receiver_preflights >= MAX_RECEIVER_PREFLIGHTS {
        return false;
    }
    stats.receiver_preflights += 1;
    true
}

#[derive(Clone)]
struct Component {
    root: usize,
    owners: Vec<usize>,
    free: Vec<usize>,
    old: JobMap,
    fixed: HashSet<usize>,
    root_order: Vec<StopRef>,
    overlap: HashMap<usize, usize>,
}

#[derive(Clone)]
struct Label {
    routes: Vec<Route>,
    remaining: u64,
    // A queued discrepancy chooses a different next job and/or receiver.
    forced: Option<(usize, Option<usize>)>,
    discrepancies: usize,
}

struct Failure {
    job: usize,
    label: Label,
}

#[derive(Default)]
struct AttemptLedger {
    roots: VecDeque<usize>,
    next_primary: HashMap<usize, usize>,
    // Charged primary tickets contain no routes, debt or native cursor. A new
    // incumbent rebuilds their exact owner context without another nomination.
    resume: VecDeque<(usize, usize)>,
    rebuild: VecDeque<(usize, usize)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProbeStatus {
    Candidate,
    NoCandidate,
    ShapeRejected,
    Cap,
    Clock,
}

#[derive(Clone)]
struct Probe {
    route: Option<Route>,
    status: ProbeStatus,
}

type RestorationCache = Vec<HashMap<usize, Probe>>;

struct Restoration {
    job: usize,
    rows: Vec<(usize, Route)>,
    native_complete: bool,
    all_live_no_candidate: bool,
}

impl Restoration {
    fn regret(&self, routes: &[Route]) -> f64 {
        let delta =
            |(row, route): &(usize, Route)| route.objective_cost - routes[*row].objective_cost;
        match self.rows.as_slice() {
            [best, second, ..] => delta(second) - delta(best),
            _ => f64::INFINITY,
        }
    }
}

fn clock(until: Instant) -> bool {
    Instant::now() < until
}

fn trace(
    search: &Search<'_>,
    n: &Component,
    status: &str,
    failed: Option<usize>,
    stats: &mut Stats,
) {
    if stats.diagnostic_rows >= MAX_DIAGNOSTIC_ROWS
        || std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_none()
    {
        return;
    }
    stats.diagnostic_rows += 1;
    let line=serde_json::json!({"event":"component_rebuild_attempt","root":search.p.jobs[n.root].id,
        "owners":n.owners.iter().map(|owner|search.p.vehicles[*owner].id.as_str()).collect::<Vec<_>>(),
        "free_jobs":n.free.len(),"failed_old_job":failed.map(|job|search.p.jobs[job].id.as_str()),
        "status":status,"insertions":stats.insertions,"native_probes":stats.native_probes}).to_string();
    eprintln!("{line}");
}

fn activity_map(search: &Search<'_>, state: &State) -> Option<JobMap> {
    if search.expired() || state.routes.len() != search.p.vehicles.len() {
        return None;
    }
    let mut map = JobMap::new();
    let mut seen = HashSet::new();
    for (owner, route) in state.routes.iter().enumerate() {
        if route.vehicle_id != search.p.vehicles[owner].id {
            return None;
        }
        for &stop in &route.stops {
            if search.expired()
                || stop.job >= search.p.jobs.len()
                || stop.activity >= search.p.jobs[stop.job].activities.len()
                || !seen.insert(stop)
            {
                return None;
            }
            let entry = map.entry(stop.job).or_insert_with(|| (owner, Vec::new()));
            if entry.0 != owner {
                return None;
            }
            entry.1.push(stop);
        }
        let prefix = &search.p.vehicles[owner].locked_prefix;
        if prefix.len() > route.stops.len()
            || prefix.iter().zip(&route.stops).any(|(lock, stop)| {
                let job = &search.p.jobs[stop.job];
                lock.job_id != job.id || lock.activity_id != job.activities[stop.activity].id
            })
        {
            return None;
        }
    }
    for (&job, (_, stops)) in &map {
        if search.expired() || stops.len() != search.p.jobs[job].activities.len() {
            return None;
        }
    }
    let pending: HashSet<_> = state.unassigned.iter().copied().collect();
    if pending.len() != state.unassigned.len()
        || pending
            .iter()
            .any(|job| *job >= search.p.jobs.len() || map.contains_key(job))
        || map.len() + pending.len() != search.p.jobs.len()
        || search.expired()
    {
        return None;
    }
    Some(map)
}

fn fixed_jobs(search: &Search<'_>, state: &State) -> Option<HashSet<usize>> {
    let mut fixed = HashSet::new();
    if search.frozen.len() != search.p.jobs.len() {
        return None;
    }
    for (job, model) in search.p.jobs.iter().enumerate() {
        if search.expired() {
            return None;
        }
        if search.frozen[job]
            || model.already_onboard
            || model
                .cargo_exposure
                .as_ref()
                .and_then(|e| e.carry.as_ref())
                .is_some()
        {
            fixed.insert(job);
        }
    }
    for (owner, route) in state.routes.iter().enumerate() {
        let prefix = search.p.vehicles[owner].locked_prefix.len();
        if prefix > route.stops.len() {
            return None;
        }
        for stop in &route.stops[..prefix] {
            if search.expired() {
                return None;
            }
            fixed.insert(stop.job);
        }
    }
    Some(fixed)
}

/// All activity endpoints and window choices contribute. Infinite hints are
/// retained as weak rankings; they never remove a genuinely eligible owner.
fn affinity(
    search: &Search<'_>,
    state: &State,
    owner: usize,
    job: usize,
    until: Instant,
) -> Option<f64> {
    let v = &search.p.vehicles[owner];
    let route = &state.routes[owner];
    let mut total = 0.;
    for activity in &search.p.jobs[job].activities {
        if !clock(until) {
            return None;
        }
        let mut best = f64::INFINITY;
        for place in &activity.places {
            if !clock(until) {
                return None;
            }
            if !place_compatible(v, place) {
                continue;
            }
            for window in &place.windows {
                if !clock(until) {
                    return None;
                }
                let gap =
                    |time: f64| (window.start_s - time).max(0.) + (time - window.end_s).max(0.);
                best =
                    best.min(search.net.distance(v.start, place.location) + gap(v.shift.start_s));
                best = best.min(search.net.distance(place.location, v.end) + gap(v.shift.end_s));
                for visit in &route.visits {
                    if !clock(until) {
                        return None;
                    }
                    best = best.min(
                        search.net.distance(visit.location, place.location)
                            + gap(visit.service_start_s),
                    );
                }
            }
        }
        total += best;
    }
    clock(until).then_some(total)
}

#[derive(Clone, Copy)]
struct Span {
    dimension: usize,
    start: f64,
    end: f64,
}

struct Episode {
    quantity: Vec<f64>,
    loaded: Vec<Option<f64>>,
}

/// Observed incumbent positive-load intervals are nomination evidence only.
/// Unsupported large episode inventories leave geometry/scarcity available.
fn actual_spans(
    search: &Search<'_>,
    route: &Route,
    until: Instant,
) -> Option<HashMap<usize, Vec<Span>>> {
    if route.stops.len() > MAX_LOAD_SPANS || !clock(until) {
        return None;
    }
    let mut visits = route.visits.iter().filter(|visit| visit.kind == "activity");
    let start = route.visits.first().map_or(0., |visit| visit.departure_s);
    let end = route.visits.last().map_or(start, |visit| visit.departure_s);
    let mut episodes = HashMap::<usize, Episode>::new();
    let mut result = HashMap::<usize, Vec<Span>>::new();
    let mut count = 0;
    for stop in &route.stops {
        if !clock(until) {
            return None;
        }
        let visit = visits.next()?;
        let model = &search.p.jobs[stop.job];
        let episode = episodes.entry(stop.job).or_insert_with(|| {
            let load: Vec<_> = (0..search.p.resources.len())
                .map(|d| model.initial(d))
                .collect();
            Episode {
                loaded: load.iter().map(|q| (*q > EPS).then_some(start)).collect(),
                quantity: load,
            }
        });
        for (dimension, q) in episode.quantity.iter_mut().enumerate() {
            if !clock(until) {
                return None;
            }
            let after = *q + model.activities[stop.activity].load_change[dimension];
            if after < -EPS {
                return None;
            }
            if *q <= EPS && after > EPS {
                episode.loaded[dimension] = Some(visit.service_start_s);
            }
            if *q > EPS
                && after <= EPS
                && let Some(begin) = episode.loaded[dimension].take()
            {
                result.entry(stop.job).or_default().push(Span {
                    dimension,
                    start: begin,
                    end: visit.departure_s,
                });
                count += 1;
                if count > MAX_LOAD_SPANS {
                    return None;
                }
            }
            *q = after;
        }
    }
    if visits.next().is_some() {
        return None;
    }
    for (job, episode) in episodes {
        for (dimension, begin) in episode.loaded.into_iter().enumerate() {
            if !clock(until) {
                return None;
            }
            if let Some(begin) = begin {
                result.entry(job).or_default().push(Span {
                    dimension,
                    start: begin,
                    end,
                });
                count += 1;
                if count > MAX_LOAD_SPANS {
                    return None;
                }
            }
        }
    }
    clock(until).then_some(result)
}

/// A deliberately loose hull over each positive-load root window. The native
/// scheduler, not this ranking, selects places/windows and tracks cargo loads.
fn root_overlap(search: &Search<'_>, root: usize, spans: &[Span], until: Instant) -> Option<usize> {
    let mut count = 0;
    for activity in &search.p.jobs[root].activities {
        for place in &activity.places {
            for window in &place.windows {
                if !clock(until) {
                    return None;
                }
                for span in spans {
                    if !clock(until) {
                        return None;
                    }
                    if activity.load_change[span.dimension] > EPS
                        && span.start <= window.end_s + EPS
                        && window.start_s <= span.end + EPS
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    clock(until).then_some(count)
}

fn earliest_end(search: &Search<'_>, job: usize, until: Instant) -> Option<f64> {
    let mut end = f64::INFINITY;
    for activity in &search.p.jobs[job].activities {
        for place in &activity.places {
            for window in &place.windows {
                if !clock(until) {
                    return None;
                }
                end = end.min(window.end_s);
            }
        }
    }
    clock(until).then_some(end)
}

fn free_inventory(
    search: &Search<'_>,
    old: &JobMap,
    fixed: &HashSet<usize>,
) -> Option<Vec<Vec<usize>>> {
    let mut inventory = vec![Vec::new(); search.p.vehicles.len()];
    for (&job, (owner, _)) in old {
        if search.expired() {
            return None;
        }
        if !fixed.contains(&job) {
            inventory[*owner].push(job);
        }
    }
    for jobs in &mut inventory {
        if search.expired() {
            return None;
        }
        jobs.sort_unstable();
    }
    (!search.expired()).then_some(inventory)
}

fn inventory(search: &Search<'_>, state: &State) -> Option<Inventory> {
    let old = activity_map(search, state)?;
    let fixed = fixed_jobs(search, state)?;
    let free = free_inventory(search, &old, &fixed)?;
    Some(Inventory { old, fixed, free })
}

fn nominate(
    search: &Search<'_>,
    state: &State,
    inventory: &Inventory,
    root: usize,
    primary_rank: usize,
    until: Instant,
    stats: &mut Stats,
) -> Option<Component> {
    let old = &inventory.old;
    let fixed = &inventory.fixed;
    if !clock(until) || fixed.contains(&root) || old.contains_key(&root) {
        return None;
    }
    let mut candidates = Vec::new();
    for &owner in search.eligible[root].iter() {
        if !clock(until) {
            return None;
        }
        let free = &inventory.free[owner];
        if free.len() > MAX_FREE_JOBS {
            stats.closure_rejected_owner_options += 1;
            stats.max_rejected_closure = stats.max_rejected_closure.max(free.len());
            continue;
        }
        candidates.push((
            owner,
            affinity(search, state, owner, root, until)?,
            free.len(),
        ));
    }
    candidates.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.2.cmp(&b.2)).then(a.0.cmp(&b.0)));
    let primary = candidates.get(primary_rank)?.0;
    component_for_owner(search, state, inventory, root, primary, until)
}

fn component_for_owner(
    search: &Search<'_>,
    state: &State,
    inventory: &Inventory,
    root: usize,
    primary: usize,
    until: Instant,
) -> Option<Component> {
    if !clock(until)
        || inventory.fixed.contains(&root)
        || inventory.old.contains_key(&root)
        || !state.unassigned.contains(&root)
        || search.eligible[root].binary_search(&primary).is_err()
        || inventory.free[primary].len() > MAX_FREE_JOBS
    {
        return None;
    }
    let root_order = search.job_block(root);
    if root_order.len() != search.p.jobs[root].activities.len() || root_order.is_empty() {
        return None;
    }
    let mut n = Component {
        root,
        owners: vec![primary],
        free: inventory.free[primary].clone(),
        old: inventory.old.clone(),
        fixed: inventory.fixed.clone(),
        root_order,
        overlap: HashMap::new(),
    };
    record_overlap(search, state, &mut n, primary, until)?;
    clock(until).then_some(n)
}

fn record_overlap(
    search: &Search<'_>,
    state: &State,
    n: &mut Component,
    owner: usize,
    until: Instant,
) -> Option<()> {
    let spans = actual_spans(search, &state.routes[owner], until);
    if !clock(until) {
        return None;
    }
    if let Some(spans) = spans {
        for (&job, intervals) in &spans {
            if !clock(until) {
                return None;
            }
            n.overlap
                .insert(job, root_overlap(search, n.root, intervals, until)?);
        }
    }
    clock(until).then_some(())
}

/// Actual native visit loads over a loose incoming window hull are only a
/// receiver rank. Removing its free jobs changes those loads before admission.
fn headroom(
    search: &Search<'_>,
    state: &State,
    owner: usize,
    job: usize,
    until: Instant,
) -> Option<f64> {
    let model = &search.p.jobs[job];
    let mut demand: Vec<_> = (0..search.p.resources.len())
        .map(|d| model.initial(d).max(0.))
        .collect();
    let mut start = f64::INFINITY;
    let mut end = f64::NEG_INFINITY;
    for activity in &model.activities {
        for (d, &change) in activity.load_change.iter().enumerate() {
            if !clock(until) {
                return None;
            }
            demand[d] = demand[d].max(change);
        }
        for place in &activity.places {
            for window in &place.windows {
                if !clock(until) {
                    return None;
                }
                start = start.min(window.start_s);
                end = end.max(window.end_s + place.service_s);
            }
        }
    }
    let mut peak = vec![0_f64; demand.len()];
    for visit in &state.routes[owner].visits {
        if !clock(until) {
            return None;
        }
        if visit.departure_s < start - EPS || visit.service_start_s > end + EPS {
            continue;
        }
        for (high, &load) in peak.iter_mut().zip(&visit.load_after) {
            *high = high.max(load);
        }
    }
    let ratio = demand
        .iter()
        .enumerate()
        .filter(|(_, q)| **q > EPS)
        .map(|(d, q)| (search.p.vehicles[owner].capacity[d] - peak[d]) / q)
        .fold(f64::INFINITY, f64::min);
    clock(until).then_some(ratio)
}

struct Receiver {
    owner: usize,
    // Direct failures and indirect blockers retain their own exact vector.
    job: usize,
    added: usize,
    direct: bool,
    overlap: usize,
    headroom: f64,
    affinity: f64,
}

fn receiver_cmp(a: &Receiver, b: &Receiver) -> std::cmp::Ordering {
    a.added
        .cmp(&b.added)
        .then(b.direct.cmp(&a.direct))
        .then(b.overlap.cmp(&a.overlap))
        .then(b.headroom.total_cmp(&a.headroom))
        .then(a.affinity.total_cmp(&b.affinity))
        .then(a.owner.cmp(&b.owner))
        .then(a.job.cmp(&b.job))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReceiverStatus {
    Candidate,
    Unknown,
    NoRetainedCandidate,
}

struct ReceiverFitness {
    status: ReceiverStatus,
    base: Option<Route>,
    route: Option<Route>,
}

impl ReceiverFitness {
    fn unknown() -> Self {
        Self {
            status: ReceiverStatus::Unknown,
            base: None,
            route: None,
        }
    }
}

enum Expansion {
    Unchanged,
    Added {
        base: Option<Route>,
        seed: Option<Label>,
    },
}

fn enlarged_component(n: &Component, inventory: &Inventory, owner: usize) -> Component {
    let mut enlarged = n.clone();
    enlarged.owners.push(owner);
    enlarged.free.extend_from_slice(&inventory.free[owner]);
    enlarged.free.sort_unstable();
    enlarged.free.dedup();
    enlarged
}

/// Native scheduling of two exact old-vector placements is a soft rank only.
/// A completed miss means no retained candidate in these placements, never
/// physical infeasibility. Base/shape/cap/interrupted outcomes remain unknown.
fn receiver_fitness(
    search: &mut Search<'_>,
    initial: &State,
    n: &Component,
    inventory: &Inventory,
    receiver: &Receiver,
    until: Instant,
    stats: &mut Stats,
) -> ReceiverFitness {
    let original_deadline = search.deadline;
    search.deadline = original_deadline.min(until);
    let result = receiver_fitness_inner(search, initial, n, inventory, receiver, stats);
    // Every inner return, including a shorter nomination-clock interruption,
    // restores the caller's one absolute phase/worker deadline.
    search.deadline = original_deadline;
    result
}

fn receiver_fitness_inner(
    search: &mut Search<'_>,
    initial: &State,
    n: &Component,
    inventory: &Inventory,
    receiver: &Receiver,
    stats: &mut Stats,
) -> ReceiverFitness {
    if search.expired()
        || n.owners.contains(&receiver.owner)
        || n.owners.len() >= MAX_OWNERS
        || n.free.len() + receiver.added > MAX_FREE_JOBS
        || n.fixed.contains(&receiver.job)
        || search
            .eligible
            .get(receiver.job)
            .is_none_or(|owners| owners.binary_search(&receiver.owner).is_err())
    {
        return ReceiverFitness::unknown();
    }
    let order = if receiver.job == n.root {
        &n.root_order
    } else if let Some((_, order)) = n.old.get(&receiver.job) {
        order
    } else {
        return ReceiverFitness::unknown();
    };
    if order.is_empty()
        || order.len() != search.p.jobs[receiver.job].activities.len()
        || (receiver.job != n.root && !n.free.contains(&receiver.job))
    {
        return ReceiverFitness::unknown();
    }
    let enlarged = enlarged_component(n, inventory, receiver.owner);
    let row = n.owners.len();
    let Some(base) = native_base(search, initial, &enlarged, row, stats) else {
        return ReceiverFitness::unknown();
    };
    if search.expired() {
        return ReceiverFitness::unknown();
    }
    let prefix = search.p.vehicles[receiver.owner].locked_prefix.len();
    let mut gaps = vec![base.stops.len(), prefix];
    gaps.dedup();
    let mut shape_rejected = false;
    for gap in gaps {
        if search.expired() {
            return ReceiverFitness::unknown();
        }
        // coverage_candidate schedules at most one sequence. It is not an
        // on_route call; reserve this actual native probe from the shared cap.
        if stats.native_probes >= MAX_NATIVE_PROBES {
            stats.truncated = true;
            stats.cap_stops += 1;
            return ReceiverFitness::unknown();
        }
        let mut sequence = base.stops.clone();
        sequence.splice(gap..gap, order.iter().copied());
        let before = search.evaluations;
        let candidate = search.coverage_candidate(receiver.owner, &base, &sequence);
        stats.native_probes += search.evaluations.saturating_sub(before);
        if search.expired() {
            return ReceiverFitness::unknown();
        }
        if let Some(candidate) = candidate {
            if candidate.route.stops == sequence
                && valid_route(search, initial, &enlarged, row, &candidate.route)
            {
                return ReceiverFitness {
                    status: ReceiverStatus::Candidate,
                    base: Some(base),
                    route: Some(candidate.route),
                };
            }
            shape_rejected = true;
            stats.shape_rejections += 1;
        }
    }
    if search.expired() || shape_rejected {
        return ReceiverFitness::unknown();
    }
    ReceiverFitness {
        status: ReceiverStatus::NoRetainedCandidate,
        base: Some(base),
        route: None,
    }
}

/// Preserve the failed label's already scheduled native routes and rebuild the
/// mask by job identity after sorted closure growth. The singleton route does
/// not discharge any of the new owner's original obligations.
fn direct_seed(
    search: &Search<'_>,
    initial: &State,
    old: &Component,
    enlarged: &Component,
    failure: &Failure,
    route: &Route,
) -> Option<Label> {
    if search.expired()
        || failure.label.discrepancies >= MAX_DISCREPANCIES
        || failure.label.routes.len() != old.owners.len()
        || !old.free.contains(&failure.job)
        || failure.label.remaining >> old.free.len() != 0
    {
        return None;
    }
    let mut remaining = HashSet::new();
    for (index, &job) in old.free.iter().enumerate() {
        if failure.label.remaining & (1_u64 << index) != 0 {
            remaining.insert(job);
        }
    }
    if !remaining.contains(&failure.job) {
        return None;
    }
    let mut routes = failure.label.routes.clone();
    let mut placed = HashSet::new();
    for (row, native) in routes.iter().enumerate() {
        if !valid_route(search, initial, enlarged, row, native) {
            return None;
        }
        for job in route_jobs(search, native)?.keys() {
            if !placed.insert(*job) {
                return None;
            }
        }
    }
    if !placed.contains(&old.root)
        || placed.contains(&failure.job)
        || old
            .free
            .iter()
            .any(|job| remaining.contains(job) == placed.contains(job))
    {
        return None;
    }
    let row = old.owners.len();
    if !valid_route(search, initial, enlarged, row, route) {
        return None;
    }
    let new_jobs = route_jobs(search, route)?;
    if !new_jobs.contains_key(&failure.job) {
        return None;
    }
    for job in new_jobs.keys() {
        if !placed.insert(*job) {
            return None;
        }
    }
    for &job in &enlarged.free {
        if !old.free.contains(&job) {
            remaining.insert(job);
        }
    }
    remaining.remove(&failure.job);
    let mut mask = 0;
    for (index, &job) in enlarged.free.iter().enumerate() {
        if search.expired() || remaining.contains(&job) == placed.contains(&job) {
            return None;
        }
        if remaining.contains(&job) {
            mask |= 1_u64 << index;
        }
    }
    routes.push(route.clone());
    (!search.expired()).then_some(Label {
        routes,
        remaining: mask,
        forced: None,
        discrepancies: failure.label.discrepancies + 1,
    })
}

/// Expand only after a completed live old-obligation insertion failure. This
/// observation nominates another search space; it is not infeasibility proof.
fn expand(
    search: &mut Search<'_>,
    initial: &State,
    n: &mut Component,
    inventory: &Inventory,
    failure: &Failure,
    until: Instant,
    stats: &mut Stats,
) -> Option<Expansion> {
    if !clock(until) {
        return None;
    }
    if n.owners.len() >= MAX_OWNERS {
        return Some(Expansion::Unchanged);
    }
    let mut sources = vec![(failure.job, true, 0)];
    let mut seen = HashSet::from([failure.job]);
    for (row, &owner) in n.owners.iter().enumerate() {
        if !clock(until) {
            return None;
        }
        if search.eligible[failure.job].binary_search(&owner).is_err() {
            continue;
        }
        let spans = actual_spans(search, &failure.label.routes[row], until);
        if !clock(until) {
            return None;
        }
        for stop in &failure.label.routes[row].stops {
            if !clock(until) {
                return None;
            }
            let job = stop.job;
            if !seen.insert(job)
                || n.fixed.contains(&job)
                || (job != n.root && !n.free.contains(&job))
            {
                continue;
            }
            let overlap = spans
                .as_ref()
                .and_then(|s| s.get(&job))
                .map_or(Some(0), |s| root_overlap(search, failure.job, s, until))?;
            sources.push((job, false, overlap));
        }
    }
    let mut receivers = HashMap::<usize, Receiver>::new();
    for (job, direct, overlap) in sources {
        for &owner in search.eligible[job].iter() {
            if !clock(until) {
                return None;
            }
            if n.owners.contains(&owner) {
                continue;
            }
            let added = inventory.free[owner].len();
            if n.free.len() + added > MAX_FREE_JOBS {
                stats.closure_rejected_owner_options += 1;
                stats.max_rejected_closure = stats.max_rejected_closure.max(n.free.len() + added);
                continue;
            }
            let candidate = Receiver {
                owner,
                job,
                added,
                direct,
                overlap,
                headroom: headroom(search, initial, owner, job, until)?,
                affinity: affinity(search, initial, owner, job, until)?,
            };
            if receivers
                .get(&owner)
                .is_none_or(|old| receiver_cmp(&candidate, old).is_lt())
            {
                receivers.insert(owner, candidate);
            }
        }
    }
    let mut receivers: Vec<_> = receivers.into_values().collect();
    receivers.sort_by(receiver_cmp);
    let mut ranked = Vec::new();
    for receiver in receivers {
        if search.expired() || !clock(until) {
            return None;
        }
        let fitness = if charge_receiver_preflight(stats) {
            let fitness = receiver_fitness(search, initial, n, inventory, &receiver, until, stats);
            match fitness.status {
                ReceiverStatus::Candidate => stats.receiver_candidates += 1,
                ReceiverStatus::Unknown => stats.receiver_unknown += 1,
                ReceiverStatus::NoRetainedCandidate => stats.receiver_no_retained += 1,
            }
            fitness
        } else {
            ReceiverFitness::unknown()
        };
        if search.expired() || !clock(until) {
            return None;
        }
        ranked.push((receiver, fitness));
    }
    let fitness_rank = |receiver: &Receiver, fitness: &ReceiverFitness| match fitness.status {
        ReceiverStatus::Candidate if receiver.direct => 0,
        ReceiverStatus::Candidate => 1,
        ReceiverStatus::Unknown => 2,
        ReceiverStatus::NoRetainedCandidate => 3,
    };
    ranked.sort_by(|(a, af), (b, bf)| {
        fitness_rank(a, af)
            .cmp(&fitness_rank(b, bf))
            .then_with(|| receiver_cmp(a, b))
    });
    let Some((best, fitness)) = ranked.into_iter().next() else {
        return Some(Expansion::Unchanged);
    };
    let owner = best.owner;
    if !clock(until) {
        return None;
    }
    // Work on an unpublished component copy so a nomination timeout cannot
    // expose a partial new owner/free-job closure.
    let mut enlarged = enlarged_component(n, inventory, owner);
    record_overlap(search, initial, &mut enlarged, owner, until)?;
    if !clock(until) {
        return None;
    }
    let seed = if best.direct && best.job == failure.job {
        fitness
            .route
            .as_ref()
            .and_then(|route| direct_seed(search, initial, n, &enlarged, failure, route))
    } else {
        None
    };
    if !clock(until) || search.expired() {
        return None;
    }
    if seed.is_some() {
        stats.receiver_seeds += 1;
    }
    *n = enlarged;
    stats.expansions += 1;
    stats.owners = stats.owners.max(n.owners.len());
    stats.jobs = stats.jobs.max(n.free.len());
    stats.component_sizes.push((n.owners.len(), n.free.len()));
    Some(Expansion::Added {
        base: fitness.base,
        seed,
    })
}

fn route_jobs(search: &Search<'_>, route: &Route) -> Option<HashMap<usize, Vec<StopRef>>> {
    let mut jobs = HashMap::<usize, Vec<StopRef>>::new();
    let mut seen = HashSet::new();
    for &stop in &route.stops {
        if search.expired()
            || stop.job >= search.p.jobs.len()
            || stop.activity >= search.p.jobs[stop.job].activities.len()
            || !seen.insert(stop)
        {
            return None;
        }
        jobs.entry(stop.job).or_default().push(stop);
    }
    for (&job, order) in &jobs {
        if search.expired() || order.len() != search.p.jobs[job].activities.len() {
            return None;
        }
    }
    Some(jobs)
}

fn valid_route(
    search: &Search<'_>,
    initial: &State,
    n: &Component,
    row: usize,
    route: &Route,
) -> bool {
    let owner = n.owners[row];
    let Some(jobs) = route_jobs(search, route) else {
        return false;
    };
    let prefix = search.p.vehicles[owner].locked_prefix.len();
    if route.vehicle_id != search.p.vehicles[owner].id
        || !route
            .stops
            .starts_with(&initial.routes[owner].stops[..prefix])
    {
        return false;
    }
    for (&job, order) in &jobs {
        if search.expired() || search.eligible[job].binary_search(&owner).is_err() {
            return false;
        }
        if job == n.root {
            if *order != n.root_order {
                return false;
            }
        } else {
            let Some((original_owner, original_order)) = n.old.get(&job) else {
                return false;
            };
            if order != original_order
                || (!n.free.contains(&job) && *original_owner != owner)
                || (!n.free.contains(&job) && !n.fixed.contains(&job))
            {
                return false;
            }
        }
    }
    for (&job, (original_owner, order)) in &n.old {
        if search.expired() {
            return false;
        }
        if *original_owner == owner && n.fixed.contains(&job) && jobs.get(&job) != Some(order) {
            return false;
        }
    }
    let fixed_order: Vec<_> = initial.routes[owner]
        .stops
        .iter()
        .copied()
        .filter(|stop| n.fixed.contains(&stop.job))
        .collect();
    let actual_fixed: Vec<_> = route
        .stops
        .iter()
        .copied()
        .filter(|stop| n.fixed.contains(&stop.job))
        .collect();
    if fixed_order != actual_fixed {
        return false;
    }
    !search.expired()
}

fn native_base(
    search: &mut Search<'_>,
    initial: &State,
    n: &Component,
    row: usize,
    stats: &mut Stats,
) -> Option<Route> {
    if search.expired() || stats.native_probes >= MAX_NATIVE_PROBES {
        stats.truncated = true;
        return None;
    }
    let owner = n.owners[row];
    let retained: Vec<_> = initial.routes[owner]
        .stops
        .iter()
        .copied()
        .filter(|stop| n.fixed.contains(&stop.job))
        .collect();
    let before = search.evaluations;
    let candidate = search.coverage_candidate(owner, &initial.routes[owner], &retained);
    stats.native_probes += search.evaluations.saturating_sub(before);
    stats.base_probes += 1;
    if search.expired() {
        return None;
    }
    let route = candidate?.route;
    valid_route(search, initial, n, row, &route).then_some(route)
}

fn insertion_reserve(search: &Search<'_>, stops: usize) -> usize {
    search
        .p
        .config
        .insertion_beam
        .saturating_add(stops.saturating_add(1).saturating_mul(2))
}

/// With one placement already available, reserve a usable native insertion
/// allowance for each other obligation. Largest jobs first on the longest
/// current route upper-bound the stop count before every tail insertion.
/// Failed owner trials can still consume this bounded search's allowance.
fn restoration_tail_reserve(search: &Search<'_>, n: &Component, label: &Label) -> usize {
    let mut lengths: Vec<_> = n
        .free
        .iter()
        .enumerate()
        .filter_map(|(index, &job)| {
            (label.remaining & (1_u64 << index) != 0).then_some(search.p.jobs[job].activities.len())
        })
        .collect();
    lengths.sort_unstable();
    let mut stops = label
        .routes
        .iter()
        .map(|route| route.stops.len())
        .max()
        .unwrap_or(0);
    let mut reserve = 0usize;
    for (position, length) in lengths.into_iter().rev().enumerate() {
        if position > 0 {
            reserve = reserve.saturating_add(insertion_reserve(search, stops));
        }
        stops = stops.saturating_add(length);
    }
    reserve
}

fn insert(
    search: &mut Search<'_>,
    initial: &State,
    n: &Component,
    row: usize,
    old: &Route,
    job: usize,
    stats: &mut Stats,
) -> Probe {
    if search.expired() {
        return Probe {
            route: None,
            status: ProbeStatus::Clock,
        };
    }
    if search.eligible[job].binary_search(&n.owners[row]).is_err() {
        return Probe {
            route: None,
            status: ProbeStatus::ShapeRejected,
        };
    }
    let reserve = insertion_reserve(search, old.stops.len());
    if stats.insertions >= MAX_INSERTIONS
        || reserve > MAX_NATIVE_PROBES.saturating_sub(stats.native_probes)
    {
        stats.truncated = true;
        stats.cap_stops += 1;
        return Probe {
            route: None,
            status: ProbeStatus::Cap,
        };
    }
    stats.insertions += 1;
    let before = search.evaluations;
    let candidate = search.on_route(n.owners[row], old, job);
    stats.native_probes += search.evaluations.saturating_sub(before);
    if search.expired() {
        return Probe {
            route: None,
            status: ProbeStatus::Clock,
        };
    }
    let Some(candidate) = candidate else {
        return Probe {
            route: None,
            status: ProbeStatus::NoCandidate,
        };
    };
    if !valid_route(search, initial, n, row, &candidate.route) {
        if search.expired() {
            return Probe {
                route: None,
                status: ProbeStatus::Clock,
            };
        }
        stats.shape_rejections += 1;
        return Probe {
            route: None,
            status: ProbeStatus::ShapeRejected,
        };
    }
    Probe {
        route: Some(candidate.route),
        status: ProbeStatus::Candidate,
    }
}

fn queue_label(queue: &mut VecDeque<Label>, label: Label, reserved: usize, stats: &mut Stats) {
    // Keep one early label and the latest labels within the shared occupancy
    // allowance, including the active rollout. This is a search heuristic.
    if label.discrepancies > MAX_DISCREPANCIES {
        return;
    }
    let capacity = MAX_LABELS.saturating_sub(reserved);
    if capacity == 0 {
        return;
    }
    while queue.len() >= capacity {
        queue.remove(usize::from(queue.len() > 1));
    }
    queue.push_back(label);
    stats.labels_queued += 1;
}

fn job_order(search: &Search<'_>, n: &Component, remaining: u64) -> Option<Vec<usize>> {
    let mut jobs = Vec::new();
    for (index, &job) in n.free.iter().enumerate() {
        if search.expired() {
            return None;
        }
        if remaining & (1_u64 << index) == 0 {
            continue;
        }
        let owners = n
            .owners
            .iter()
            .filter(|owner| search.eligible[job].binary_search(owner).is_ok())
            .count();
        jobs.push((
            job,
            owners,
            n.overlap.get(&job).copied().unwrap_or(0),
            earliest_end(search, job, search.deadline)?,
        ));
    }
    jobs.sort_by(|a, b| {
        a.1.cmp(&b.1)
            .then(b.2.cmp(&a.2))
            .then(a.3.total_cmp(&b.3))
            .then(a.0.cmp(&b.0))
    });
    (!search.expired()).then_some(jobs.into_iter().map(|x| x.0).collect())
}

fn owner_order(
    search: &Search<'_>,
    initial: &State,
    n: &Component,
    label: &Label,
    job: usize,
) -> Option<Vec<usize>> {
    let mut rows = Vec::new();
    for (row, &owner) in n.owners.iter().enumerate() {
        if search.expired() {
            return None;
        }
        if search.eligible[job].binary_search(&owner).is_err() {
            continue;
        }
        let original = n.old.get(&job).is_some_and(|(at, _)| *at == owner);
        rows.push((
            row,
            original,
            affinity(search, initial, owner, job, search.deadline)?,
            label.routes[row].stops.len(),
        ));
    }
    rows.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then(a.3.cmp(&b.3))
            .then(a.2.total_cmp(&b.2))
            .then(a.0.cmp(&b.0))
    });
    (!search.expired()).then_some(rows.into_iter().map(|x| x.0).collect())
}

/// Native candidate counts describe only this bounded insertion search. A
/// missing candidate is neither an infeasibility proof nor a deleted obligation.
fn restoration(
    search: &mut Search<'_>,
    initial: &State,
    n: &Component,
    label: &Label,
    job: usize,
    cache: &mut RestorationCache,
    stats: &mut Stats,
) -> Option<Restoration> {
    let rows = if let Some((forced_job, Some(row))) = label.forced {
        if forced_job != job || row >= n.owners.len() {
            return None;
        }
        vec![row]
    } else {
        owner_order(search, initial, n, label, job)?
    };
    let mut result = Restoration {
        job,
        rows: Vec::new(),
        native_complete: !rows.is_empty(),
        all_live_no_candidate: !rows.is_empty(),
    };
    let tail_probes = restoration_tail_reserve(search, n, label);
    for row in rows {
        if search.expired() {
            return None;
        }
        let probe = if let Some(probe) = cache[row].get(&job) {
            stats.restoration_cache_hits += 1;
            probe.clone()
        } else {
            // Once a placement is known, extra owner ranking must leave
            // usable insertion allowances for the old-obligation tail.
            let left = label.remaining.count_ones() as usize;
            if !result.rows.is_empty()
                && (MAX_INSERTIONS.saturating_sub(stats.insertions) <= left
                    || MAX_NATIVE_PROBES.saturating_sub(stats.native_probes)
                        < insertion_reserve(search, label.routes[row].stops.len())
                            .saturating_add(tail_probes))
            {
                result.native_complete = false;
                break;
            }
            let probe = insert(search, initial, n, row, &label.routes[row], job, stats);
            if matches!(probe.status, ProbeStatus::Cap | ProbeStatus::Clock) {
                return None;
            }
            cache[row].insert(job, probe.clone());
            probe
        };
        result.native_complete &= matches!(
            probe.status,
            ProbeStatus::Candidate | ProbeStatus::NoCandidate
        );
        result.all_live_no_candidate &= probe.status == ProbeStatus::NoCandidate;
        if let Some(route) = probe.route {
            result.rows.push((row, route));
        }
    }
    // Keep the incumbent-owner preference only for equal native cost deltas.
    result.rows.sort_by(|(a, ar), (b, br)| {
        (ar.objective_cost - label.routes[*a].objective_cost)
            .total_cmp(&(br.objective_cost - label.routes[*b].objective_cost))
    });
    (!search.expired()).then_some(result)
}

fn solution(p: &Problem, state: &State) -> Solution {
    let routes: Vec<_> = state
        .routes
        .iter()
        .filter(|r| !r.stops.is_empty())
        .cloned()
        .collect();
    let complete = state.unassigned.is_empty();
    let served: HashSet<_> = routes
        .iter()
        .flat_map(|r| r.stops.iter().map(|s| p.jobs[s.job].id.as_str()))
        .collect();
    let protected = p
        .required_job_ids
        .iter()
        .all(|id| served.contains(id.as_str()));
    Solution {
        schema_version: 1,
        status: if complete {
            "complete_feasible"
        } else {
            "partial_feasible"
        }
        .into(),
        dispatchable: (complete || p.config.allow_partial) && protected,
        termination: "component_rebuild".into(),
        total_distance_m: routes.iter().map(|r| r.distance_m).sum(),
        total_duration_s: routes.iter().map(|r| r.duration_s).sum(),
        total_fuel_used_l: routes.iter().map(|r| r.fuel_used_l).sum(),
        objective_cost: routes.iter().map(|r| r.objective_cost).sum(),
        routes,
        unassigned: state
            .unassigned
            .iter()
            .map(|&job| Unassigned {
                job_id: p.jobs[job].id.clone(),
                code: "component_rebuild_pending".into(),
                detail: "not scheduled".into(),
            })
            .collect(),
        unassigned_priority: state
            .unassigned
            .iter()
            .map(|&job| p.jobs[job].priority)
            .sum(),
        statistics: Statistics::default(),
        data: p.provenance.clone(),
        warnings: vec![],
    }
}

fn admit(
    search: &Search<'_>,
    initial: &State,
    n: &Component,
    label: &Label,
    stats: &mut Stats,
) -> Option<State> {
    if search.expired() || label.remaining != 0 || label.routes.len() != n.owners.len() {
        return None;
    }
    let mut trial = initial.clone();
    for (row, &owner) in n.owners.iter().enumerate() {
        if !valid_route(search, initial, n, row, &label.routes[row]) {
            return None;
        }
        trial.routes[owner] = label.routes[row].clone();
    }
    trial.unassigned.retain(|job| *job != n.root);
    let actual = activity_map(search, &trial)?;
    if actual.len() != n.old.len() + 1 {
        return None;
    }
    for (&job, (owner, order)) in &n.old {
        if search.expired() {
            return None;
        }
        let (new_owner, new_order) = actual.get(&job)?;
        if order != new_order
            || search.eligible[job].binary_search(new_owner).is_err()
            || (owner != new_owner
                && (!n.free.contains(&job)
                    || n.fixed.contains(&job)
                    || !n.owners.contains(owner)
                    || !n.owners.contains(new_owner)))
        {
            return None;
        }
    }
    let (owner, order) = actual.get(&n.root)?;
    if !n.owners.contains(owner)
        || *order != n.root_order
        || search.eligible[n.root].binary_search(owner).is_err()
    {
        return None;
    }
    let expected_missing: HashSet<_> = initial
        .unassigned
        .iter()
        .copied()
        .filter(|job| *job != n.root)
        .collect();
    let actual_missing: HashSet<_> = trial.unassigned.iter().copied().collect();
    if actual_missing != expected_missing
        || trial.unassigned.len() + 1 != initial.unassigned.len()
        || !trial.compare(initial, search.p).is_lt()
    {
        return None;
    }
    for (owner, old) in initial.routes.iter().enumerate() {
        if search.expired() {
            return None;
        }
        let prefix = search.p.vehicles[owner].locked_prefix.len();
        if !trial.routes[owner].stops.starts_with(&old.stops[..prefix])
            || (!n.owners.contains(&owner) && trial.routes[owner].stops != old.stops)
        {
            return None;
        }
    }
    if !search.p.transfers.is_empty() {
        let candidate = solution(search.p, &trial);
        if search.expired() {
            return None;
        }
        let mut errors = Vec::new();
        crate::transfers::verify(search.p, &candidate, &mut errors);
        if search.expired() {
            return None;
        }
        if !errors.is_empty() {
            stats.transfer_rejections += 1;
            return None;
        }
    }
    (!search.expired()).then_some(trial)
}

fn rollout(
    search: &mut Search<'_>,
    initial: &State,
    n: &Component,
    mut label: Label,
    queue: &mut VecDeque<Label>,
    stats: &mut Stats,
    failure: &mut Option<Failure>,
) -> Option<State> {
    stats.labels_started += 1;
    // A cache belongs to one rollout and one closed component. Each native
    // insertion changes only its owner's context; queued labels start fresh.
    let mut cache: RestorationCache = vec![HashMap::new(); n.owners.len()];
    while label.remaining != 0 {
        if search.expired() {
            return None;
        }
        let left = label.remaining.count_ones() as usize;
        if MAX_INSERTIONS.saturating_sub(stats.insertions) < left {
            stats.truncated = true;
            stats.cap_stops += 1;
            return None;
        }
        let jobs = job_order(search, n, label.remaining)?;
        let forced = label.forced;
        let first = forced.map_or(jobs[0], |(job, _)| job);
        let first_index = n.free.iter().position(|&job| job == first)?;
        if label.remaining & (1_u64 << first_index) == 0 {
            return None;
        }
        let mut choice = restoration(search, initial, n, &label, first, &mut cache, stats)?;
        if forced.is_none() && n.owners.len() > 1 && choice.native_complete {
            let tail_probes = restoration_tail_reserve(search, n, &label);
            for &job in jobs.iter().skip(1).take(RESTORATION_LOOKAHEAD - 1) {
                if search.expired() {
                    return None;
                }
                if choice.all_live_no_candidate {
                    break;
                }
                let mut calls = 0usize;
                let mut probes = 0usize;
                for (row, &owner) in n.owners.iter().enumerate() {
                    if search.eligible[job].binary_search(&owner).is_ok()
                        && !cache[row].contains_key(&job)
                    {
                        calls += 1;
                        probes = probes.saturating_add(insertion_reserve(
                            search,
                            label.routes[row].stops.len(),
                        ));
                    }
                }
                // Optional lookahead cannot spend the usable tail insertion
                // allowances for the old obligations. Incomplete domains are
                // never ranked as though their unchecked owners had failed.
                if calls.saturating_add(left) > MAX_INSERTIONS.saturating_sub(stats.insertions)
                    || probes.saturating_add(tail_probes)
                        > MAX_NATIVE_PROBES.saturating_sub(stats.native_probes)
                {
                    break;
                }
                let candidate = restoration(search, initial, n, &label, job, &mut cache, stats)?;
                if candidate.native_complete
                    && (candidate.rows.len() < choice.rows.len()
                        || (candidate.rows.len() == choice.rows.len()
                            && candidate.regret(&label.routes) > choice.regret(&label.routes)))
                {
                    choice = candidate;
                }
            }
        }
        label.forced = None;
        let job = choice.job;
        stats.restoration_reorders += usize::from(job != first);
        let index = n.free.iter().position(|&old| old == job)?;
        if forced.is_none()
            && jobs.len() > 1
            && label.discrepancies < MAX_DISCREPANCIES
            && MAX_INSERTIONS.saturating_sub(stats.insertions) > left + 1
        {
            let mut alternative = label.clone();
            alternative.forced = Some((*jobs.iter().find(|&&other| other != job)?, None));
            alternative.discrepancies += 1;
            queue_label(queue, alternative, 1, stats);
        }
        if forced.is_none() && label.discrepancies < MAX_DISCREPANCIES {
            for &(other, _) in choice.rows.iter().skip(1) {
                let mut alternative = label.clone();
                alternative.forced = Some((job, Some(other)));
                alternative.discrepancies += 1;
                queue_label(queue, alternative, 1, stats);
            }
        }
        let Some((row, route)) = choice.rows.into_iter().next() else {
            if choice.all_live_no_candidate
                && !matches!(forced, Some((_, Some(_))))
                && !search.expired()
            {
                stats.live_old_failures += 1;
                *failure = Some(Failure { job, label });
            }
            return None;
        };
        label.routes[row] = route;
        cache[row].clear();
        label.remaining &= !(1_u64 << index);
    }
    admit_completed(search, initial, n, &label, stats)
}

fn reconstruct(
    search: &mut Search<'_>,
    initial: &State,
    n: &mut Component,
    inventory: &Inventory,
    stats: &mut Stats,
) -> Option<State> {
    let mut bases = Vec::new();
    let mut root_contexts: Vec<Option<Route>> = Vec::new();
    let mut pending_seed = None;
    loop {
        // These bases/root insertions depend only on the unchanged factual
        // context and immutable problem, so expansion reuses completed probes.
        while bases.len() < n.owners.len() {
            let row = bases.len();
            let Some(base) = native_base(search, initial, n, row, stats) else {
                let status = if search.expired() {
                    "clock"
                } else if stats.native_probes >= MAX_NATIVE_PROBES {
                    "cap"
                } else {
                    "fixed_base_no_candidate"
                };
                trace(search, n, status, None, stats);
                return None;
            };
            bases.push(base);
        }
        let mut labels = VecDeque::new();
        if let Some(seed) = pending_seed.take() {
            queue_label(&mut labels, seed, 0, stats);
        }
        let mut seed_first = !labels.is_empty();
        let mut ordinary_ready = false;
        let mut queued_root_contexts = 0;
        let mut failed_expansions = HashSet::new();
        let mut grew = false;
        loop {
            let label = if seed_first {
                seed_first = false;
                labels.pop_front()
            } else {
                // A complete direct seed gets its normal rollout/admit chance
                // before optional new root placements can consume a shared cap.
                if !ordinary_ready {
                    while root_contexts.len() < n.owners.len() {
                        if search.expired() {
                            return None;
                        }
                        let row = root_contexts.len();
                        if search.eligible[n.root]
                            .binary_search(&n.owners[row])
                            .is_err()
                        {
                            root_contexts.push(None);
                            continue;
                        }
                        let probe = insert(search, initial, n, row, &bases[row], n.root, stats);
                        if matches!(probe.status, ProbeStatus::Cap | ProbeStatus::Clock) {
                            trace(
                                search,
                                n,
                                if probe.status == ProbeStatus::Cap {
                                    "cap"
                                } else {
                                    "clock"
                                },
                                None,
                                stats,
                            );
                            return None;
                        }
                        if probe.route.is_some() {
                            stats.root_inserted += 1;
                        }
                        let complete_root = n.free.is_empty() && probe.route.is_some();
                        root_contexts.push(probe.route);
                        #[cfg(test)]
                        if complete_root && let Some(boundary) = stats.after_completed_root.take() {
                            boundary(search, stats);
                        }
                        // A complete native root must reach reserved admission
                        // before another owner probe or a work-deadline guard.
                        if complete_root {
                            break;
                        }
                    }
                    let remaining = (1_u64 << n.free.len()) - 1;
                    for (row, context) in
                        root_contexts.iter().enumerate().skip(queued_root_contexts)
                    {
                        if remaining != 0 && search.expired() {
                            return None;
                        }
                        if let Some(route) = context {
                            let mut routes = bases.clone();
                            routes[row] = route.clone();
                            queue_label(
                                &mut labels,
                                Label {
                                    routes,
                                    remaining,
                                    forced: None,
                                    discrepancies: 0,
                                },
                                0,
                                stats,
                            );
                        }
                    }
                    if root_contexts.iter().all(Option::is_none) {
                        trace(search, n, "root_failure", None, stats);
                    }
                    queued_root_contexts = root_contexts.len();
                    ordinary_ready = root_contexts.len() == n.owners.len();
                }
                labels.pop_front()
            };
            let Some(label) = label else {
                break;
            };
            if label.remaining == 0 {
                stats.labels_started += 1;
                if let Some(result) = admit_completed(search, initial, n, &label, stats) {
                    trace(search, n, "candidate_complete", None, stats);
                    return clock(stats.phase_deadline.unwrap_or(search.deadline))
                        .then_some(result);
                }
                if search.expired() {
                    return None;
                }
                continue;
            }
            if search.expired() {
                return None;
            }
            let mut failure = None;
            let cap_stops_before = stats.cap_stops;
            if let Some(result) =
                rollout(search, initial, n, label, &mut labels, stats, &mut failure)
            {
                trace(search, n, "candidate_complete", None, stats);
                return clock(stats.phase_deadline.unwrap_or(search.deadline)).then_some(result);
            }
            let status = if search.expired() {
                "clock"
            } else if stats.cap_stops > cap_stops_before {
                "cap"
            } else if failure.is_some() {
                "native_old_failure"
            } else {
                "no_complete_label"
            };
            trace(
                search,
                n,
                status,
                failure.as_ref().map(|failure| failure.job),
                stats,
            );
            if search.expired() {
                return None;
            }
            if let Some(failure) = failure
                && failed_expansions.insert(failure.job)
            {
                let now = Instant::now();
                let until = now + search.deadline.saturating_duration_since(now) / 8;
                match expand(search, initial, n, inventory, &failure, until, stats) {
                    Some(Expansion::Added { base, seed }) => {
                        if let Some(base) = base {
                            bases.push(base);
                        }
                        pending_seed = seed;
                        #[cfg(test)]
                        if pending_seed
                            .as_ref()
                            .is_some_and(|label| label.remaining == 0)
                            && let Some(boundary) = stats.after_completed_seed.take()
                        {
                            boundary(search, stats);
                        }
                        trace(search, n, "expanded", Some(failure.job), stats);
                        grew = true;
                        break;
                    }
                    Some(Expansion::Unchanged) => {}
                    None => {
                        stats.truncated |= !clock(until);
                    }
                }
            }
        }
        if !grew {
            return None;
        }
    }
}

fn next_attempt(
    search: &Search<'_>,
    initial: &State,
    ledger: &mut AttemptLedger,
) -> Option<(usize, usize)> {
    let mut roots = Vec::new();
    let pending: HashSet<_> = initial.unassigned.iter().copied().collect();
    ledger.roots.retain(|job| pending.contains(job));
    for &job in &initial.unassigned {
        if search.expired() {
            return None;
        }
        if search.frozen[job]
            || search.p.jobs[job].already_onboard
            || search.p.jobs[job]
                .cargo_exposure
                .as_ref()
                .and_then(|e| e.carry.as_ref())
                .is_some()
            || search.eligible[job].is_empty()
        {
            continue;
        }
        roots.push((
            job,
            search.eligible[job].len(),
            earliest_end(search, job, search.deadline)?,
        ));
        roots.sort_by(|a, b| {
            search.protected[b.0]
                .cmp(&search.protected[a.0])
                .then(a.1.cmp(&b.1))
                .then(
                    search.p.jobs[b.0]
                        .priority
                        .cmp(&search.p.jobs[a.0].priority),
                )
                .then(a.2.total_cmp(&b.2))
                .then(a.0.cmp(&b.0))
        });
        roots.truncate(MAX_ROOTS);
    }
    for (root, _, _) in roots {
        if ledger.roots.len() == MAX_ROOTS {
            break;
        }
        if !ledger.roots.contains(&root) {
            ledger.roots.push_back(root);
        }
    }
    let root = ledger.roots.pop_front()?;
    ledger.roots.push_back(root);
    let rank = ledger.next_primary.entry(root).or_insert(0);
    let result = (root, *rank);
    *rank += 1;
    (!search.expired()).then_some(result)
}

// A frame retains real native routes. `n.free` is inventory, not unpaid debt.
// Only this epoch's sparse overlay may replace incumbent routes at admission.
struct AugmentFrame {
    n: Component,
    routes: Vec<Route>,
    debt: VecDeque<usize>,
    epoch: usize,
    revision: usize,
    discrepancies: usize,
    cursor: Option<AugmentCursor>,
}

impl AugmentFrame {
    fn new(n: Component, initial: &State, epoch: usize) -> Self {
        let routes = n
            .owners
            .iter()
            .map(|&owner| initial.routes[owner].clone())
            .collect();
        let debt = VecDeque::from([n.root]);
        Self {
            n,
            routes,
            debt,
            epoch,
            revision: 0,
            discrepancies: 0,
            cursor: None,
        }
    }
}

struct AugmentCursor {
    epoch: usize,
    revision: usize,
    job: usize,
    owners: Vec<usize>,
    releases: Vec<Vec<Vec<usize>>>,
    phase: usize,
    owner_index: usize,
    release_index: usize,
    // Authorized receiver contexts survive sequence/release yields. A new debt
    // must acquire another slot from the same cumulative Stats ledger.
    preflighted: HashSet<usize>,
    operation: Option<AugmentOperation>,
}

struct AugmentOperation {
    owner: usize,
    removed: Vec<usize>,
    sequences: Vec<Vec<StopRef>>,
    sequence_index: usize,
}

enum AugmentStep {
    Pending,
    Exhausted,
    Interrupted,
    Complete(State),
}

/// Outside routes are never stored in the overlay. Inside it, every original
/// whole job (and the root) occurs once on a route XOR in the exact debt ledger.
fn debt_conserved(
    search: &Search<'_>,
    initial: &State,
    n: &Component,
    routes: &[Route],
    debt: &VecDeque<usize>,
) -> bool {
    if search.expired()
        || n.owners.len() > MAX_OWNERS
        || n.free.len() > MAX_FREE_JOBS
        || routes.len() != n.owners.len()
        || n.owners.iter().copied().collect::<HashSet<_>>().len() != n.owners.len()
        || n.free.iter().copied().collect::<HashSet<_>>().len() != n.free.len()
    {
        return false;
    }
    let pending: HashSet<_> = debt.iter().copied().collect();
    if pending.len() != debt.len()
        || pending
            .iter()
            .any(|job| (*job != n.root && !n.free.contains(job)) || n.fixed.contains(job))
    {
        return false;
    }
    let mut placed = HashSet::new();
    for (row, route) in routes.iter().enumerate() {
        if !valid_route(search, initial, n, row, route) {
            return false;
        }
        let Some(jobs) = route_jobs(search, route) else {
            return false;
        };
        for job in jobs.keys() {
            if !placed.insert(*job) || pending.contains(job) {
                return false;
            }
        }
    }
    for (&job, (owner, _)) in &n.old {
        if search.expired() {
            return false;
        }
        let selected = n.owners.contains(owner);
        // Membership is the entire original movable inventory of selected owners.
        if n.free.contains(&job) != (selected && !n.fixed.contains(&job)) {
            return false;
        }
        if selected && !(placed.contains(&job) ^ pending.contains(&job)) {
            return false;
        }
    }
    n.free.iter().all(|job| n.old.contains_key(job))
        && (placed.contains(&n.root) ^ pending.contains(&n.root))
        && !search.expired()
}

/// Called only for a complete native label, after native interruption has been
/// classified under the work deadline. The reserve admits no new native work.
fn admit_completed(
    search: &mut Search<'_>,
    initial: &State,
    n: &Component,
    label: &Label,
    stats: &mut Stats,
) -> Option<State> {
    let work_deadline = search.deadline;
    search.deadline = stats.phase_deadline.unwrap_or(work_deadline);
    let result = if label.remaining == 0
        && debt_conserved(search, initial, n, &label.routes, &VecDeque::new())
    {
        stats.completed += 1;
        admit(search, initial, n, label, stats)
    } else {
        None
    };
    search.deadline = work_deadline;
    result
}

struct LoadCut {
    demand: f64,
    releasable: Vec<(usize, f64)>,
}

/// Current timetable cuts are hints, never incompatibility certificates. Every
/// movable singleton remains available, including exposure/passenger blockers.
fn release_plans(
    search: &Search<'_>,
    n: &Component,
    owner: usize,
    route: &Route,
    incoming: usize,
) -> Option<Vec<Vec<usize>>> {
    let jobs = route_jobs(search, route)?;
    let spans = actual_spans(search, route, search.deadline).unwrap_or_default();
    let mut movable: Vec<_> = jobs
        .keys()
        .copied()
        .filter(|job| *job != n.root && !n.fixed.contains(job))
        .collect();
    let mut ranks = HashMap::new();
    for &job in &movable {
        ranks.insert(
            job,
            root_overlap(
                search,
                incoming,
                spans.get(&job).map_or(&[], Vec::as_slice),
                search.deadline,
            )?,
        );
    }
    movable.sort_by(|a, b| {
        ranks[b]
            .cmp(&ranks[a])
            .then(search.eligible[*b].len().cmp(&search.eligible[*a].len()))
            .then(a.cmp(b))
    });
    let mut plans: Vec<Vec<usize>> = movable.iter().map(|&job| vec![job]).collect();
    let model = &search.p.jobs[incoming];
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for activity in &model.activities {
        for place in &activity.places {
            for window in &place.windows {
                if search.expired() {
                    return None;
                }
                low = low.min(window.start_s);
                high = high.max(window.end_s + place.service_s);
            }
        }
    }
    let mut cuts = Vec::new();
    for d in 0..search.p.resources.len() {
        let mut incoming_load = model.initial(d);
        let mut incoming_peak = incoming_load;
        for activity in &model.activities {
            incoming_load += activity.load_change[d];
            incoming_peak = incoming_peak.max(incoming_load);
        }
        if incoming_peak <= EPS {
            continue;
        }
        let mut points = Vec::new();
        for intervals in spans.values() {
            for span in intervals.iter().filter(|span| span.dimension == d) {
                if span.start <= high && low <= span.end {
                    points.push(span.start.max(low));
                }
            }
        }
        points.sort_by(f64::total_cmp);
        points.dedup();
        for time in points {
            if search.expired() || cuts.len() >= MAX_LOAD_SPANS {
                break;
            }
            let mut active = Vec::new();
            let mut load = 0.;
            for (&job, intervals) in &spans {
                if intervals
                    .iter()
                    .any(|span| span.dimension == d && span.start <= time && time < span.end)
                {
                    let old = &search.p.jobs[job];
                    let mut q = old.initial(d);
                    let mut peak = q;
                    for activity in &old.activities {
                        q += activity.load_change[d];
                        peak = peak.max(q);
                    }
                    load += peak;
                    if movable.contains(&job) {
                        active.push((job, peak));
                    }
                }
            }
            let demand = load + incoming_peak - search.p.vehicles[owner].capacity[d];
            if demand > EPS {
                cuts.push(LoadCut {
                    demand,
                    releasable: active,
                });
            }
        }
    }
    let covers = |set: &[usize], cut: &LoadCut| {
        cut.releasable
            .iter()
            .filter(|(job, _)| set.contains(job))
            .map(|(_, q)| q)
            .sum::<f64>()
            + EPS
            >= cut.demand
    };
    // Four bounded tie orders. Each emitted larger plan covers every nominated
    // cut and is inclusion-minimal for those hints; fixed jobs are never dropped
    // from a premise to manufacture an incomplete release set.
    for variant in 0..MAX_LABELS {
        if search.expired() {
            return None;
        }
        let mut set = Vec::new();
        let mut complete = true;
        for cut in &cuts {
            if search.expired() {
                return None;
            }
            if covers(&set, cut) {
                continue;
            }
            let mut choices = cut.releasable.clone();
            choices.sort_by(|a, b| {
                b.1.total_cmp(&a.1).then_with(|| {
                    let rank = |job| {
                        (movable.iter().position(|j| *j == job).unwrap_or(0) + variant)
                            % movable.len().max(1)
                    };
                    rank(a.0).cmp(&rank(b.0))
                })
            });
            for (job, _) in choices {
                if search.expired() {
                    return None;
                }
                if !set.contains(&job) {
                    set.push(job);
                }
                if covers(&set, cut) {
                    break;
                }
            }
            if !covers(&set, cut) {
                complete = false;
                break;
            }
        }
        if complete && set.len() > 1 {
            for job in set.clone() {
                if search.expired() {
                    return None;
                }
                let reduced: Vec<_> = set.iter().copied().filter(|j| *j != job).collect();
                if cuts.iter().all(|cut| covers(&reduced, cut)) {
                    set = reduced;
                }
            }
            set.sort_unstable();
            if set.len() > 1 && !plans.contains(&set) {
                plans.push(set);
            }
        }
    }
    (!search.expired()).then_some(plans)
}

fn augment_cursor(
    search: &Search<'_>,
    initial: &State,
    inventory: &Inventory,
    frame: &AugmentFrame,
) -> Option<AugmentCursor> {
    let job = *frame.debt.front()?;
    let mut ranked = Vec::new();
    for &owner in search.eligible[job].iter() {
        if search.expired() {
            return None;
        }
        // The primary root attempt has one charged nomination. Debt may recruit
        // receivers, but it cannot conceal a fifth touched owner or excess inventory.
        if (job == frame.n.root && owner != frame.n.owners[0])
            || (!frame.n.owners.contains(&owner)
                && (frame.n.owners.len() == MAX_OWNERS
                    || frame.n.free.len() + inventory.free[owner].len() > MAX_FREE_JOBS))
        {
            continue;
        }
        ranked.push((
            owner,
            !frame.n.owners.contains(&owner),
            affinity(search, initial, owner, job, search.deadline)?,
        ));
    }
    ranked.sort_by(|a, b| a.1.cmp(&b.1).then(a.2.total_cmp(&b.2)).then(a.0.cmp(&b.0)));
    let mut owners = Vec::new();
    let mut releases = Vec::new();
    let mut receivers = 0;
    for (owner, new_owner, _) in ranked {
        if new_owner {
            if receivers == MAX_RECEIVER_PREFLIGHTS {
                continue;
            }
            receivers += 1;
        }
        let route = frame
            .n
            .owners
            .iter()
            .position(|o| *o == owner)
            .map_or(&initial.routes[owner], |row| &frame.routes[row]);
        owners.push(owner);
        releases.push(release_plans(search, &frame.n, owner, route, job)?);
    }
    Some(AugmentCursor {
        epoch: frame.epoch,
        revision: frame.revision,
        job,
        owners,
        releases,
        phase: 0,
        owner_index: 0,
        release_index: 0,
        preflighted: HashSet::new(),
        operation: None,
    })
}

/// Canonical generation against retained StopRefs, plus canonical temporal gap
/// hints from the real full Route. No filtered Route with stale visits exists.
fn augment_sequences(
    search: &Search<'_>,
    initial: &State,
    n: &Component,
    owner: usize,
    route: &Route,
    job: usize,
    removed: &[usize],
) -> Vec<Vec<StopRef>> {
    let retained: Vec<_> = route
        .stops
        .iter()
        .copied()
        .filter(|s| !removed.contains(&s.job))
        .collect();
    let required = if job == n.root {
        &n.root_order
    } else {
        let Some((_, order)) = n.old.get(&job) else {
            return Vec::new();
        };
        order
    };
    let mut sequences = search.sequences(owner, &retained, job);
    sequences.extend(
        search
            .block_sequences(owner, route, job)
            .into_iter()
            .map(|sequence| {
                sequence
                    .into_iter()
                    .filter(|s| !removed.contains(&s.job))
                    .collect()
            }),
    );
    let prefix = search.p.vehicles[owner].locked_prefix.len();
    let mut seen = HashSet::new();
    sequences.retain_mut(|sequence| {
        // Retain canonical slot choices while imposing the original job vector.
        let mut order = required.iter();
        for stop in sequence.iter_mut().filter(|stop| stop.job == job) {
            let Some(&next) = order.next() else {
                return false;
            };
            *stop = next;
        }
        if order.next().is_some()
            || sequence.len() != retained.len() + required.len()
            || !sequence.starts_with(&initial.routes[owner].stops[..prefix])
            || sequence
                .iter()
                .copied()
                .filter(|s| s.job != job)
                .collect::<Vec<_>>()
                != retained
            || sequence
                .iter()
                .copied()
                .filter(|s| s.job == job)
                .collect::<Vec<_>>()
                != *required
        {
            return false;
        }
        seen.insert(sequence.clone())
    });
    sequences
}

fn augment_step(
    search: &mut Search<'_>,
    initial: &State,
    inventory: &Inventory,
    frame: &mut AugmentFrame,
    epoch: usize,
    stats: &mut Stats,
) -> AugmentStep {
    if search.expired() {
        return AugmentStep::Interrupted;
    }
    if frame.epoch != epoch || frame.discrepancies > MAX_DISCREPANCIES {
        return AugmentStep::Exhausted;
    }
    if frame.debt.is_empty() {
        let label = Label {
            routes: frame.routes.clone(),
            remaining: 0,
            forced: None,
            discrepancies: frame.discrepancies,
        };
        return admit_completed(search, initial, &frame.n, &label, stats)
            .map_or(AugmentStep::Exhausted, AugmentStep::Complete);
    }
    if !debt_conserved(search, initial, &frame.n, &frame.routes, &frame.debt) {
        return if search.expired() {
            AugmentStep::Interrupted
        } else {
            AugmentStep::Exhausted
        };
    }
    let mut cursor = match frame
        .cursor
        .take()
        .or_else(|| augment_cursor(search, initial, inventory, frame))
    {
        Some(cursor) => cursor,
        None => {
            return if search.expired() {
                AugmentStep::Interrupted
            } else {
                AugmentStep::Exhausted
            };
        }
    };
    if cursor.epoch != epoch
        || cursor.revision != frame.revision
        || frame.debt.front() != Some(&cursor.job)
    {
        return AugmentStep::Exhausted;
    }
    if cursor.operation.is_none() {
        loop {
            if search.expired() {
                frame.cursor = Some(cursor);
                return AugmentStep::Interrupted;
            }
            if cursor.phase == 3 {
                return AugmentStep::Exhausted;
            }
            if cursor.owner_index == cursor.owners.len() {
                cursor.phase += 1;
                cursor.owner_index = 0;
                cursor.release_index = 0;
                continue;
            }
            let owner = cursor.owners[cursor.owner_index];
            let removed = if cursor.phase == 0 && cursor.release_index == 0 {
                Some(Vec::new())
            } else if cursor.phase > 0 && frame.discrepancies < MAX_DISCREPANCIES {
                cursor.releases[cursor.owner_index]
                    .iter()
                    .filter(|set| {
                        (cursor.phase == 1 && set.len() == 1)
                            || (cursor.phase == 2 && set.len() > 1)
                    })
                    .nth(cursor.release_index)
                    .cloned()
            } else {
                None
            };
            let Some(removed) = removed else {
                cursor.owner_index += 1;
                cursor.release_index = 0;
                continue;
            };
            if stats.insertions >= MAX_INSERTIONS || stats.native_probes >= MAX_NATIVE_PROBES {
                frame.cursor = Some(cursor);
                stats.cap_stops += 1;
                return AugmentStep::Interrupted;
            }
            if !frame.n.owners.contains(&owner) && !cursor.preflighted.contains(&owner) {
                if cursor.phase != 0 {
                    cursor.owner_index += 1;
                    cursor.release_index = 0;
                    continue;
                }
                if !charge_receiver_preflight(stats) {
                    // All later new owners are unprobed, not infeasible. Omit
                    // their release variants as well; no free preflight path.
                    cursor.owners.truncate(cursor.owner_index);
                    cursor.releases.truncate(cursor.owner_index);
                    continue;
                }
                cursor.preflighted.insert(owner);
            }
            // A logical native insertion operation includes all its suspended
            // exact-sequence evaluations. Every evaluation is also charged.
            stats.insertions += 1;
            let route = frame
                .n
                .owners
                .iter()
                .position(|o| *o == owner)
                .map_or(&initial.routes[owner], |row| &frame.routes[row]);
            let sequences = augment_sequences(
                search, initial, &frame.n, owner, route, cursor.job, &removed,
            );
            cursor.operation = Some(AugmentOperation {
                owner,
                removed,
                sequences,
                sequence_index: 0,
            });
            break;
        }
    }
    if search.expired() {
        frame.cursor = Some(cursor);
        return AugmentStep::Interrupted;
    }
    let operation = cursor.operation.as_mut().unwrap();
    if operation.sequence_index == operation.sequences.len() {
        cursor.operation = None;
        cursor.release_index += 1;
        frame.cursor = Some(cursor);
        return AugmentStep::Pending;
    }
    if stats.native_probes >= MAX_NATIVE_PROBES {
        frame.cursor = Some(cursor);
        stats.cap_stops += 1;
        return AugmentStep::Interrupted;
    }
    let owner = operation.owner;
    let row = frame.n.owners.iter().position(|o| *o == owner);
    let previous = row.map_or(&initial.routes[owner], |row| &frame.routes[row]);
    let before = search.evaluations;
    let candidate = search.coverage_candidate(
        owner,
        previous,
        &operation.sequences[operation.sequence_index],
    );
    stats.native_probes += search.evaluations.saturating_sub(before);
    // coverage_candidate erases error detail. Classify while the work deadline
    // is still installed; interrupted results never become completed misses.
    if search.expired() {
        frame.cursor = Some(cursor);
        return AugmentStep::Interrupted;
    }
    if let Some(candidate) = candidate {
        let mut n = frame.n.clone();
        let mut routes = frame.routes.clone();
        let row = if let Some(row) = row {
            row
        } else {
            n = enlarged_component(&n, inventory, owner);
            routes.push(initial.routes[owner].clone());
            routes.len() - 1
        };
        routes[row] = candidate.route;
        let mut debt = frame.debt.clone();
        debt.pop_front();
        debt.extend(operation.removed.iter().copied());
        let complete = if debt.is_empty() {
            let label = Label {
                routes: routes.clone(),
                remaining: 0,
                forced: None,
                discrepancies: frame.discrepancies + usize::from(!operation.removed.is_empty()),
            };
            let result = admit_completed(search, initial, &n, &label, stats);
            let Some(result) = result else {
                return if clock(stats.phase_deadline.unwrap_or(search.deadline)) {
                    AugmentStep::Exhausted
                } else {
                    AugmentStep::Interrupted
                };
            };
            Some(result)
        } else {
            None
        };
        let conserved = complete.is_some() || debt_conserved(search, initial, &n, &routes, &debt);
        if complete.is_none() && search.expired() {
            frame.cursor = Some(cursor);
            return AugmentStep::Interrupted;
        }
        if conserved {
            frame.discrepancies += usize::from(!operation.removed.is_empty());
            frame.n = n;
            frame.routes = routes;
            frame.debt = debt;
            frame.revision += 1;
            stats.augment_transitions += 1;
            stats.owners = stats.owners.max(frame.n.owners.len());
            stats.jobs = stats.jobs.max(frame.n.free.len());
            if cursor.job == frame.n.root {
                stats.root_inserted += 1;
            }
            // Cursor successes are route replacements: invalidate the entire
            // exact context on mutation, including misses and sibling positions.
            frame.cursor = None;
            if let Some(result) = complete {
                return AugmentStep::Complete(result);
            }
            return AugmentStep::Pending;
        }
        stats.shape_rejections += 1;
    }
    operation.sequence_index += 1;
    frame.cursor = Some(cursor);
    AugmentStep::Pending
}

fn augment_dispatch(
    search: &mut Search<'_>,
    initial: &State,
    inventory: &Inventory,
    frames: &mut VecDeque<AugmentFrame>,
    epoch: usize,
    stats: &mut Stats,
    resume: &mut VecDeque<(usize, usize)>,
) -> Option<State> {
    if frames.len() > MAX_LABELS {
        frames.clear();
        return None;
    }
    stats.augment_peak_labels = stats.augment_peak_labels.max(frames.len());
    while let Some(mut frame) = frames.pop_front() {
        if frame.epoch != epoch {
            stats.augment_epoch_discards += 1;
            continue;
        }
        stats.augment_quanta += 1;
        match augment_step(search, initial, inventory, &mut frame, epoch, stats) {
            AugmentStep::Pending => frames.push_back(frame),
            AugmentStep::Exhausted => {}
            AugmentStep::Interrupted => {
                if search.expired() || stats.native_probes >= MAX_NATIVE_PROBES {
                    frames.push_front(frame);
                    return None;
                }
                // An API-capped frame cannot start another operation. Other
                // frames may still finish already charged sequence cursors.
                // Dropping this unknown frontier is not a completed miss.
                resume.push_back((frame.n.root, frame.n.owners[0]));
            }
            AugmentStep::Complete(state) => {
                stats.augment_epoch_discards += frames.len();
                // Preserve only charged primary identity. Everything derived
                // from the old incumbent is discarded, including native misses.
                resume.extend(frames.iter().map(|frame| (frame.n.root, frame.n.owners[0])));
                frames.clear();
                return Some(state);
            }
        }
    }
    None
}

fn run_augments(
    search: &mut Search<'_>,
    initial: &State,
    inventory: &Inventory,
    stats: &mut Stats,
    ledger: &mut AttemptLedger,
) -> Option<State> {
    let mut frames = VecDeque::new();
    while let Some((root, owner)) = ledger.resume.pop_front() {
        if search.expired() {
            return None;
        }
        if frames.len() == MAX_LABELS {
            return None;
        }
        let now = Instant::now();
        let until = now + search.deadline.saturating_duration_since(now) / 8;
        if let Some(n) = component_for_owner(search, initial, inventory, root, owner, until) {
            stats.augment_resumes += 1;
            ledger.rebuild.push_back((root, owner));
            frames.push_back(AugmentFrame::new(n, initial, stats.improvements));
        }
    }
    // One bounded primary cohort first; the retained rebuild path may use the
    // remaining component slots only after these sparse frontiers are drained.
    for _ in 0..MAX_ROOTS {
        if search.expired() || stats.components >= MAX_COMPONENTS || frames.len() == MAX_LABELS {
            break;
        }
        let Some((root, rank)) = next_attempt(search, initial, ledger) else {
            break;
        };
        if frames
            .iter()
            .any(|frame: &AugmentFrame| frame.n.root == root)
        {
            *ledger.next_primary.get_mut(&root).unwrap() -= 1;
            continue;
        }
        stats.components += 1;
        stats.attempted_roots.push(root);
        let now = Instant::now();
        let until = now + search.deadline.saturating_duration_since(now) / 8;
        if let Some(n) = nominate(search, initial, inventory, root, rank, until, stats) {
            ledger.rebuild.push_back((root, n.owners[0]));
            stats.component_sizes.push((n.owners.len(), n.free.len()));
            frames.push_back(AugmentFrame::new(n, initial, stats.improvements));
        }
    }
    augment_dispatch(
        search,
        initial,
        inventory,
        &mut frames,
        stats.improvements,
        stats,
        &mut ledger.resume,
    )
}

fn carry_primary_tickets(ledger: &mut AttemptLedger, admitted: &State) {
    ledger
        .resume
        .retain(|(root, _)| admitted.unassigned.contains(root));
    while let Some(ticket) = ledger.rebuild.pop_front() {
        if admitted.unassigned.contains(&ticket.0) && !ledger.resume.contains(&ticket) {
            ledger.resume.push_back(ticket);
        }
    }
    debug_assert!(ledger.resume.len() <= MAX_LABELS);
}

fn run(
    search: &mut Search<'_>,
    initial: &State,
    stats: &mut Stats,
    ledger: &mut AttemptLedger,
) -> Option<State> {
    let inventory = inventory(search, initial)?;
    if let Some(improved) = run_augments(search, initial, &inventory, stats, ledger) {
        carry_primary_tickets(ledger, &improved);
        return Some(improved);
    }
    // No suspended augment labels coexist with the legacy four-label queue.
    run_rebuild(search, initial, stats, ledger)
}

fn run_rebuild(
    search: &mut Search<'_>,
    initial: &State,
    stats: &mut Stats,
    ledger: &mut AttemptLedger,
) -> Option<State> {
    let inventory = inventory(search, initial)?;
    while stats.components < MAX_COMPONENTS {
        if search.expired() || stats.insertions >= MAX_INSERTIONS {
            return None;
        }
        let retry = ledger.rebuild.pop_front();
        let (root, choice) = retry.or_else(|| next_attempt(search, initial, ledger))?;
        stats.components += 1;
        if retry.is_some() {
            stats.rebuild_retries += 1;
        } else {
            stats.attempted_roots.push(root);
        }
        let now = Instant::now();
        let nomination_until = now + search.deadline.saturating_duration_since(now) / 8;
        let nomination = if retry.is_some() {
            component_for_owner(search, initial, &inventory, root, choice, nomination_until)
        } else {
            nominate(
                search,
                initial,
                &inventory,
                root,
                choice,
                nomination_until,
                stats,
            )
        };
        let Some(mut n) = nomination else {
            stats.truncated |= !clock(nomination_until);
            continue;
        };
        stats.owners = stats.owners.max(n.owners.len());
        stats.jobs = stats.jobs.max(n.free.len());
        stats.component_sizes.push((n.owners.len(), n.free.len()));
        if let Some(result) = reconstruct(search, initial, &mut n, &inventory, stats) {
            carry_primary_tickets(ledger, &result);
            return Some(result);
        }
    }
    None
}

/// Existing caller phase only. A failed/expired reconstruction leaves the
/// incumbent assignment intact; immutable-model travel memoization may fill.
pub(super) fn repair_until(search: &mut Search<'_>, initial: &State, until: Instant) -> State {
    if initial.unassigned.is_empty() || search.expired() || !clock(until) {
        return initial.clone();
    }
    let original_deadline = search.deadline;
    let phase_deadline = original_deadline.min(until);
    let now = Instant::now();
    let work_deadline = now + phase_deadline.saturating_duration_since(now) * 7 / 8;
    search.deadline = work_deadline;
    let before = search.evaluations;
    let mut stats = Stats {
        phase_deadline: Some(phase_deadline),
        ..Stats::default()
    };
    let mut ledger = AttemptLedger::default();
    let mut current = initial.clone();
    while !current.unassigned.is_empty()
        && !search.expired()
        && (stats.components < MAX_COMPONENTS || !ledger.resume.is_empty())
        && stats.insertions < MAX_INSERTIONS
    {
        let Some(improved) = run(search, &current, &mut stats, &mut ledger) else {
            break;
        };
        current = improved;
        stats.improvements += 1;
    }
    let result = (current.unassigned.len() < initial.unassigned.len()).then_some(current);
    // Native work can end at its earlier deadline. Preserve time for returning
    // already admitted improvements and the caller's original-world checks.
    stats.work_expired = search.expired();
    search.deadline = phase_deadline;
    stats.clock_expired = search.expired();
    stats.native_probes = search.evaluations.saturating_sub(before);
    stats.candidate_ready = result.is_some() && !stats.clock_expired;
    search.deadline = original_deadline;
    if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
        let line = serde_json::json!({"event":"component_rebuild", "components":stats.components,
            "owners":stats.owners,"jobs":stats.jobs,"base_probes":stats.base_probes,
            "insertions":stats.insertions,"native_probes":stats.native_probes,
            "root_inserted":stats.root_inserted,"labels_queued":stats.labels_queued,
            "labels_started":stats.labels_started,"completed":stats.completed,
            "improvements":stats.improvements,
            "transfer_rejections":stats.transfer_rejections,"truncated":stats.truncated,
            "closure_rejected_owner_options":stats.closure_rejected_owner_options,
            "max_rejected_closure":stats.max_rejected_closure,
            "expansions":stats.expansions,"live_old_failures":stats.live_old_failures,
            "receiver_preflights":stats.receiver_preflights,"receiver_candidates":stats.receiver_candidates,
            "receiver_no_retained_candidate":stats.receiver_no_retained,"receiver_unknown":stats.receiver_unknown,
            "receiver_seeds":stats.receiver_seeds,
            "restoration_cache_hits":stats.restoration_cache_hits,"restoration_reorders":stats.restoration_reorders,
            "shape_rejections":stats.shape_rejections,"cap_stops":stats.cap_stops,
            "augment_quanta":stats.augment_quanta,"augment_transitions":stats.augment_transitions,
            "augment_peak_labels":stats.augment_peak_labels,"augment_epoch_discards":stats.augment_epoch_discards,
            "work_expired":stats.work_expired,
            "rebuild_retries":stats.rebuild_retries,
            "augment_resumes":stats.augment_resumes,
            "attempted_roots":stats.attempted_roots.iter().map(|job|search.p.jobs[*job].id.as_str()).collect::<Vec<_>>(),
            "component_sizes":stats.component_sizes,"diagnostic_rows":stats.diagnostic_rows,
            "clock_expired":stats.clock_expired,"candidate_ready":stats.candidate_ready,
            "before":initial.unassigned.len(),"after":result.as_ref().map_or(initial.unassigned.len(),|s|s.unassigned.len())}).to_string();
        eprintln!("{line}");
    }
    if stats.candidate_ready && clock(phase_deadline) && !search.expired() {
        result.unwrap_or_else(|| initial.clone())
    } else {
        initial.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{Rng, eligibility};
    use super::*;
    use crate::{schedule::schedule, travel::Network};
    use serde_json::{Value, json};
    use std::{sync::Arc, time::Duration};

    fn pair(id: &str, owners: &[&str], pickup: f64, drop: f64) -> Value {
        json!({"id":id,"allowed_vehicle_ids":owners,
        "cargo":{"class_id":"cold","resource":"kg","required_equipment":["fridge"]},
        "cargo_exposure":{"resource":"kg","max_duration_s":12.,"max_distance_m":100.},
        "max_ride_time_s":12.,"activities":[
            {"id":"pickup","kind":"pickup","load_change":[1.,1.],"places":[
                {"location":0,"windows":[{"start_s":pickup,"end_s":pickup}]}]},
            {"id":"drop","kind":"delivery","load_change":[-1.,-1.],"places":[
                {"location":0,"windows":[{"start_s":drop,"end_s":drop}]}]}
        ]})
    }

    fn cycle_fixture() -> Problem {
        serde_json::from_value(json!({
            "locations":["hub"],"resources":["kg","seats"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.]],"speed_mps":1.},
            "vehicles":[
                {"id":"north","start":0,"end":0,"capacity":[1.,1.],"fixed_start":true,
                    "shift":{"start_s":0.,"end_s":20.},"cargo":{"equipment":["fridge"]},
                    "locked_prefix":[{"job_id":"accepted","activity_id":"mark","place_index":0}]},
                {"id":"west","start":0,"end":0,"capacity":[1.,1.],"fixed_start":true,
                    "shift":{"start_s":0.,"end_s":20.},"cargo":{"equipment":["fridge"]}},
                {"id":"south","start":0,"end":0,"capacity":[1.,1.],"fixed_start":true,
                    "shift":{"start_s":0.,"end_s":20.},"cargo":{"equipment":["fridge"]}},
                {"id":"east","start":0,"end":0,"capacity":[1.,1.],"fixed_start":true,
                    "shift":{"start_s":0.,"end_s":20.},"cargo":{"equipment":["fridge"]}}
            ],"cargo_policy":{"classes":["cold","chemical"]},
            "jobs":[pair("a",&["north","west"],0.,10.),pair("b",&["west","south"],0.,10.),
                pair("c",&["south","east"],0.,10.),pair("d",&["east","north"],0.,4.),
                pair("pending",&["north"],5.,6.),
                {"id":"accepted","activities":[{"id":"mark","kind":"visit","load_change":[0.,0.],
                    "places":[{"location":0,"windows":[{"start_s":0.,"end_s":0.}]}]}]}],
            "required_job_ids":["a","b","c","d","pending","accepted"],
            "config":{"time_limit_ms":8000,"max_iterations":0,"parallelism":1,
                "candidate_vehicles":4,"regret_batch":4,"insertion_beam":32,"schedule_beam":32}
        }))
        .unwrap()
    }

    fn new_search<'p>(p: &'p Problem, eligible: &'p [Arc<[usize]>]) -> Search<'p> {
        Search {
            p,
            net: Network::new(p),
            deadline: Instant::now() + Duration::from_secs(8),
            evaluations: 0,
            granular_evaluations: 0,
            rich_scheduled: 0,
            rich_accepted: 0,
            suffix_evaluations: 0,
            suffix_improvements: 0,
            eligible,
            protected: vec![true; p.jobs.len()],
            frozen: vec![false; p.jobs.len()],
            order_variant: 0,
            fast_mode: false,
            rng: Rng(p.config.seed),
        }
    }

    fn cycle_state(search: &Search<'_>) -> State {
        State {
            routes: (0..4)
                .map(|owner| {
                    let mut stops = vec![
                        StopRef {
                            job: owner,
                            activity: 0,
                        },
                        StopRef {
                            job: owner,
                            activity: 1,
                        },
                    ];
                    if owner == 0 {
                        stops.insert(
                            0,
                            StopRef {
                                job: 5,
                                activity: 0,
                            },
                        );
                    }
                    schedule(search.p, &search.net, owner, &stops, None).unwrap()
                })
                .collect(),
            unassigned: vec![4],
        }
    }

    fn component(search: &Search<'_>, initial: &State, root: usize) -> Component {
        let old = activity_map(search, initial).unwrap();
        let fixed = fixed_jobs(search, initial).unwrap();
        let free = free_inventory(search, &old, &fixed).unwrap();
        let inventory = Inventory { old, fixed, free };
        nominate(
            search,
            initial,
            &inventory,
            root,
            0,
            search.deadline,
            &mut Stats::default(),
        )
        .unwrap()
    }

    fn verified(p: &Problem, state: &State) -> Solution {
        let value = solution(p, state);
        crate::verify(p, &value).unwrap();
        value
    }

    #[test]
    fn root_first_native_rebuild_closes_a_four_owner_cycle() {
        let p = cycle_fixture();
        p.validate().unwrap();
        let immutable = serde_json::to_value(&p).unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = cycle_state(&search);
        verified(&p, &initial);
        assert!(search.on_route(0, &initial.routes[0], 4).is_none());
        let mut n = component(&search, &initial, 4);
        assert_eq!(n.owners, vec![0]);
        let inventory = inventory(&search, &initial).unwrap();
        let before = search.evaluations;
        let mut stats = Stats::default();
        let result = reconstruct(&mut search, &initial, &mut n, &inventory, &mut stats).unwrap();
        assert_eq!(n.owners, vec![0, 1, 2, 3]);
        assert!(
            n.owners[1..]
                .iter()
                .all(|owner| search.eligible[4].binary_search(owner).is_err())
        );
        assert_eq!(stats.expansions, 3);
        assert!(result.unassigned.is_empty());
        assert!(verified(&p, &result).dispatchable);
        let old = activity_map(&search, &initial).unwrap();
        let actual = activity_map(&search, &result).unwrap();
        for (&job, (_, order)) in &old {
            assert_eq!(&actual[&job].1, order);
        }
        assert_eq!(
            (actual[&0].0, actual[&1].0, actual[&2].0, actual[&3].0),
            (1, 2, 3, 0)
        );
        assert_eq!(
            result.routes[0].stops[0],
            StopRef {
                job: 5,
                activity: 0
            }
        );
        assert_eq!(stats.native_probes, search.evaluations - before);
        assert!(stats.insertions <= MAX_INSERTIONS && stats.native_probes <= MAX_NATIVE_PROBES);
        assert_eq!(serde_json::to_value(&p).unwrap(), immutable);
    }

    fn ordering_fixture() -> Problem {
        serde_json::from_value(json!({
            "locations":["hub","west","east"],"resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[-10.,0.],[10.,0.]],"speed_mps":1.},
            "vehicles":[{"id":"van","start":0,"end":0,"capacity":[2.],"fixed_start":true,
                "shift":{"start_s":0.,"end_s":50.},"locked_prefix":[{"job_id":"accepted","activity_id":"mark","place_index":0}]}],
            "jobs":[
                {"id":"old-west","activities":[{"id":"visit","kind":"visit","load_change":[0.],
                    "places":[{"location":1,"windows":[{"start_s":0.,"end_s":50.}]}]}]},
                {"id":"old-east","activities":[{"id":"visit","kind":"visit","load_change":[0.],
                    "places":[{"location":2,"windows":[{"start_s":0.,"end_s":50.}]}]}]},
                {"id":"urgent-east","activities":[{"id":"visit","kind":"visit","load_change":[0.],
                    "places":[{"location":2,"windows":[{"start_s":10.,"end_s":10.}]}]}]},
                {"id":"accepted","activities":[{"id":"mark","kind":"visit","load_change":[0.],
                    "places":[{"location":0,"windows":[{"start_s":0.,"end_s":0.}]}]}]}],
            "required_job_ids":["old-west","old-east","urgent-east","accepted"],
            "config":{"time_limit_ms":8000,"max_iterations":0,"parallelism":1,
                "candidate_vehicles":1,"insertion_positions":8,"insertion_beam":32,"schedule_beam":32}
        })).unwrap()
    }

    fn ordering_state(search: &Search<'_>) -> State {
        let stops = [
            StopRef {
                job: 3,
                activity: 0,
            },
            StopRef {
                job: 0,
                activity: 0,
            },
            StopRef {
                job: 1,
                activity: 0,
            },
        ];
        State {
            routes: vec![schedule(search.p, &search.net, 0, &stops, None).unwrap()],
            unassigned: vec![2],
        }
    }

    #[test]
    fn rebuilding_old_jobs_breaks_an_incumbent_global_order_trap() {
        let p = ordering_fixture();
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = ordering_state(&search);
        verified(&p, &initial);
        // Every gap of the fixed west-before-east incumbent either misses
        // the urgent east arrival or exceeds the physical shift return.
        assert!(search.on_route(0, &initial.routes[0], 2).is_none());
        let until = search.deadline;
        let result = repair_until(&mut search, &initial, until);
        assert!(result.unassigned.is_empty());
        assert!(verified(&p, &result).dispatchable);
        let old_order: Vec<_> = result.routes[0]
            .stops
            .iter()
            .filter(|s| s.job < 2)
            .map(|s| s.job)
            .collect();
        assert_eq!(old_order, vec![1, 0]);
        assert_eq!(
            result.routes[0].stops[0],
            StopRef {
                job: 3,
                activity: 0
            }
        );
        assert!(result.routes[0].duration_s <= 50. + EPS);
    }

    fn restoration_fixture() -> Problem {
        let pair = |id: &str, quantity: f64, pickup: f64, drop: f64, location: usize| {
            json!({"id":id,"activities":[
                {"id":"pickup","kind":"pickup","load_change":[quantity],"places":[
                    {"location":0,"windows":[{"start_s":pickup,"end_s":pickup}]}]},
                {"id":"drop","kind":"delivery","load_change":[-quantity],"places":[
                    {"location":location,"windows":[{"start_s":drop,"end_s":drop}]}]}
            ]})
        };
        let mut jobs = Vec::new();
        for stage in 0..3 {
            let pickup = 10. + 20. * stage as f64;
            jobs.push(pair(
                &format!("flexible-{stage}"),
                1.,
                pickup,
                pickup + 10.,
                1,
            ));
            jobs.push(pair(
                &format!("scarce-{stage}"),
                2.,
                pickup,
                pickup + 10.,
                1,
            ));
        }
        let mut root = pair("pending", 1., 0., 80., 0);
        root["allowed_vehicle_ids"] = json!(["Y"]);
        jobs.push(root);
        let required: Vec<_> = jobs.iter().map(|job| job["id"].clone()).collect();
        serde_json::from_value(json!({
            "locations":["hub","customer"],"resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.]],"speed_mps":1.},
            "vehicles":[
                {"id":"X","start":0,"end":0,"capacity":[2.],"fixed_start":true,
                    "shift":{"start_s":0.,"end_s":90.}},
                {"id":"Y","start":0,"end":0,"capacity":[2.],"fixed_start":true,
                    "shift":{"start_s":0.,"end_s":90.}}
            ],"jobs":jobs,"required_job_ids":required,
            "config":{"time_limit_ms":8000,"max_iterations":0,"parallelism":1,
                "candidate_vehicles":2,"insertion_positions":8,"insertion_beam":32,"schedule_beam":32}
        })).unwrap()
    }

    fn restoration_state(search: &Search<'_>) -> State {
        State {
            routes: (0..2)
                .map(|owner| {
                    let stops: Vec<_> = (owner..6)
                        .step_by(2)
                        .flat_map(|job| {
                            [StopRef { job, activity: 0 }, StopRef { job, activity: 1 }]
                        })
                        .collect();
                    schedule(search.p, &search.net, owner, &stops, None).unwrap()
                })
                .collect(),
            unassigned: vec![6],
        }
    }

    fn restoration_label(search: &Search<'_>, n: &Component) -> Label {
        Label {
            routes: n
                .owners
                .iter()
                .map(|&owner| {
                    let stops = if owner == 1 {
                        n.root_order.as_slice()
                    } else {
                        &[]
                    };
                    schedule(search.p, &search.net, owner, stops, None).unwrap()
                })
                .collect(),
            remaining: (1_u64 << n.free.len()) - 1,
            forced: None,
            discrepancies: MAX_DISCREPANCIES,
        }
    }

    #[test]
    fn native_fail_first_restores_three_physical_capacity_traps_with_the_existing_discrepancy_cap()
    {
        let p = restoration_fixture();
        p.validate().unwrap();
        let immutable = serde_json::to_value(&p).unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = restoration_state(&search);
        verified(&p, &initial);
        assert!(search.on_route(1, &initial.routes[1], 6).is_none());
        let inventory = inventory(&search, &initial).unwrap();
        let mut n = component(&search, &initial, 6);
        assert_eq!(n.owners, vec![1]);
        let enlarged = enlarged_component(&n, &inventory, 0);
        let label = restoration_label(&search, &enlarged);
        assert_eq!(
            job_order(&search, &enlarged, label.remaining).unwrap(),
            (0..6).collect::<Vec<_>>()
        );
        // The old static rollout puts each flexible job on its original X.
        // That blocks the corresponding 2kg job on X, while root cargo blocks
        // it on Y. Three independent stages need three discrepancies; the
        // actual cap is two, including any direct receiver seed discrepancy.
        for stage in 0..3 {
            let flexible = 2 * stage;
            let scarce = flexible + 1;
            let rows = owner_order(&search, &initial, &enlarged, &label, flexible).unwrap();
            assert_eq!(enlarged.owners[rows[0]], 0);
            let occupied = search
                .on_route(0, &label.routes[rows[0]], flexible)
                .unwrap()
                .route;
            assert!(search.on_route(0, &occupied, scarce).is_none());
            assert!(search.on_route(1, &label.routes[0], scarce).is_none());
            assert!(search.on_route(0, &label.routes[1], scarce).is_some());
        }
        let before = search.evaluations;
        let mut stats = Stats::default();
        let result = reconstruct(&mut search, &initial, &mut n, &inventory, &mut stats).unwrap();
        assert_eq!(n.owners, vec![1, 0]);
        assert_eq!(stats.receiver_seeds, 1);
        assert!(stats.restoration_reorders >= 2 && stats.restoration_cache_hits > 0);
        assert!(result.unassigned.is_empty() && verified(&p, &result).dispatchable);
        let actual = activity_map(&search, &result).unwrap();
        for job in 0..6 {
            assert_eq!(actual[&job].0, usize::from(job % 2 == 0));
            assert_eq!(actual[&job].1, inventory.old[&job].1);
        }
        assert_eq!(actual[&6].0, 1);
        assert!((result.routes[0].duration_s - 61.).abs() < EPS);
        assert!((result.routes[1].duration_s - 80.).abs() < EPS);
        assert!(
            result
                .routes
                .iter()
                .all(|route| (route.distance_m - 6.).abs() < EPS)
        );
        assert_eq!(stats.native_probes, search.evaluations - before);
        assert!(stats.insertions <= MAX_INSERTIONS && stats.native_probes <= MAX_NATIVE_PROBES);
        assert_eq!(serde_json::to_value(&p).unwrap(), immutable);
    }

    #[test]
    fn owner_cache_invalidation_preserves_every_insertion_without_spending_a_discrepancy() {
        let p = restoration_fixture();
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = restoration_state(&search);
        let inventory = inventory(&search, &initial).unwrap();
        let primary = component(&search, &initial, 6);
        let n = enlarged_component(&primary, &inventory, 0);
        let label = restoration_label(&search, &n);
        let before = search.evaluations;
        let mut stats = Stats::default();
        let mut queue = VecDeque::new();
        let mut failure = None;
        let result = rollout(
            &mut search,
            &initial,
            &n,
            label,
            &mut queue,
            &mut stats,
            &mut failure,
        )
        .unwrap();
        // Stale successes replace an entire route and would erase a prior job
        // or keep a flexible job apparently feasible on a now-full owner.
        assert!(verified(&p, &result).dispatchable && result.unassigned.is_empty());
        assert_eq!(activity_map(&search, &result).unwrap().len(), 7);
        assert!(queue.is_empty() && failure.is_none());
        assert_eq!(stats.restoration_reorders, 3);
        assert!(stats.restoration_cache_hits > 0);
        assert_eq!(stats.native_probes, search.evaluations - before);
        assert!(stats.insertions <= MAX_INSERTIONS && stats.native_probes <= MAX_NATIVE_PROBES);
    }

    #[test]
    fn restoration_cache_hits_do_not_debit_probes_or_outlive_the_deadline() {
        let p = restoration_fixture();
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = restoration_state(&search);
        let inventory = inventory(&search, &initial).unwrap();
        let primary = component(&search, &initial, 6);
        let n = enlarged_component(&primary, &inventory, 0);
        let label = restoration_label(&search, &n);
        let mut cache: RestorationCache = vec![HashMap::new(); n.owners.len()];
        let mut stats = Stats::default();
        let first =
            restoration(&mut search, &initial, &n, &label, 0, &mut cache, &mut stats).unwrap();
        assert!(first.native_complete && first.rows.len() == 2);
        let before = (stats.insertions, stats.native_probes, search.evaluations);
        let again =
            restoration(&mut search, &initial, &n, &label, 0, &mut cache, &mut stats).unwrap();
        assert_eq!(again.rows.len(), 2);
        assert_eq!(stats.restoration_cache_hits, 2);
        assert_eq!(
            (stats.insertions, stats.native_probes, search.evaluations),
            before
        );
        search.deadline = Instant::now();
        assert!(
            restoration(&mut search, &initial, &n, &label, 0, &mut cache, &mut stats).is_none()
        );
        assert_eq!(
            (stats.insertions, stats.native_probes, search.evaluations),
            before
        );
    }

    #[test]
    fn optional_ranking_preserves_call_and_native_allowances_for_complete_restoration() {
        for native_boundary in [false, true] {
            let mut p = restoration_fixture();
            let old_count = if native_boundary { 2 } else { 1 };
            p.jobs = (0..old_count)
                .map(|index| p.jobs[2 * index].clone())
                .chain(std::iter::once(p.jobs[6].clone()))
                .collect();
            p.required_job_ids = p.jobs.iter().map(|job| job.id.clone()).collect();
            p.validate().unwrap();
            let eligible = eligibility(&p);
            let mut search = new_search(&p, &eligible);
            let stops: Vec<_> = (0..old_count)
                .flat_map(|job| [StopRef { job, activity: 0 }, StopRef { job, activity: 1 }])
                .collect();
            let initial = State {
                routes: vec![
                    schedule(&p, &search.net, 0, &stops, None).unwrap(),
                    schedule(&p, &search.net, 1, &[], None).unwrap(),
                ],
                unassigned: vec![old_count],
            };
            verified(&p, &initial);
            let inventory = inventory(&search, &initial).unwrap();
            let primary = component(&search, &initial, old_count);
            let n = enlarged_component(&primary, &inventory, 0);
            let label = restoration_label(&search, &n);
            let mut stats = if native_boundary {
                // A minimum one-probe tail reserve lets optional owner ranking
                // leave only 34 probes, below the next insertion's 38-probe
                // admission allowance. Preserve a usable growing-route tail.
                Stats {
                    native_probes: MAX_NATIVE_PROBES - 41,
                    ..Stats::default()
                }
            } else {
                Stats {
                    insertions: MAX_INSERTIONS - 1,
                    ..Stats::default()
                }
            };
            let native_before = stats.native_probes;
            let evaluations_before = search.evaluations;
            let mut queue = VecDeque::new();
            let mut failure = None;
            let result = rollout(
                &mut search,
                &initial,
                &n,
                label,
                &mut queue,
                &mut stats,
                &mut failure,
            )
            .unwrap();
            assert!(verified(&p, &result).dispatchable && result.unassigned.is_empty());
            if !native_boundary {
                assert_eq!(stats.insertions, MAX_INSERTIONS);
            }
            assert_eq!(
                stats.native_probes - native_before,
                search.evaluations - evaluations_before
            );
            assert!(stats.native_probes <= MAX_NATIVE_PROBES);
            assert_eq!(stats.cap_stops, 0);
            assert!(queue.is_empty() && failure.is_none());
        }
    }

    #[test]
    fn custody_and_prefix_fixed_jobs_cannot_be_stripped_to_make_room() {
        let mut p = cycle_fixture();
        p.vehicles[0].locked_prefix.push(LockedActivity {
            job_id: "a".into(),
            activity_id: "pickup".into(),
            place_index: 0,
        });
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = cycle_state(&search);
        verified(&p, &initial);
        assert!(search.frozen.iter().all(|frozen| !*frozen));
        let fixed = fixed_jobs(&search, &initial).unwrap();
        assert!(fixed.contains(&0) && fixed.contains(&5));
        let n = component(&search, &initial, 4);
        assert!(!n.free.contains(&0));
        let until = search.deadline;
        let result = repair_until(&mut search, &initial, until);
        assert_eq!(result.unassigned, initial.unassigned);
        assert_eq!(
            serde_json::to_value(&result.routes).unwrap(),
            serde_json::to_value(&initial.routes).unwrap()
        );
    }

    #[test]
    fn native_capacity_and_cargo_policy_reject_incompatible_rebuilds() {
        for mixing in [false, true] {
            let mut p = cycle_fixture();
            p.vehicles.truncate(1);
            if mixing {
                p.vehicles[0].capacity = vec![2., 2.];
            }
            let mut pending = pair("pending", &["north"], 5., 6.);
            if mixing {
                pending["cargo"]["class_id"] = json!("chemical");
            }
            p.jobs = serde_json::from_value(json!([pair("old",&["north"],0.,10.),pending,
                {"id":"accepted","activities":[{"id":"mark","kind":"visit","load_change":[0.,0.],
                    "places":[{"location":0,"windows":[{"start_s":0.,"end_s":0.}]}]}]}]))
            .unwrap();
            p.required_job_ids = vec!["old".into(), "pending".into(), "accepted".into()];
            if mixing {
                p.cargo_policy=serde_json::from_value(json!({"classes":["cold","chemical"],"incompatible_pairs":[["cold","chemical"]]})).unwrap();
            }
            p.validate().unwrap();
            let eligible = eligibility(&p);
            let mut search = new_search(&p, &eligible);
            let sequence = [
                StopRef {
                    job: 2,
                    activity: 0,
                },
                StopRef {
                    job: 0,
                    activity: 0,
                },
                StopRef {
                    job: 0,
                    activity: 1,
                },
            ];
            let initial = State {
                routes: vec![schedule(&p, &search.net, 0, &sequence, None).unwrap()],
                unassigned: vec![1],
            };
            verified(&p, &initial);
            let mut n = component(&search, &initial, 1);
            let inventory = inventory(&search, &initial).unwrap();
            let mut stats = Stats::default();
            assert!(reconstruct(&mut search, &initial, &mut n, &inventory, &mut stats).is_none());
            assert!(stats.root_inserted > 0 && stats.completed == 0);
            assert!(stats.native_probes <= MAX_NATIVE_PROBES && stats.insertions <= MAX_INSERTIONS);
            assert_eq!(initial.unassigned, vec![1]);
        }
    }

    #[test]
    fn a_complete_native_label_still_obeys_the_declared_transfer_veto() {
        let mut p = cycle_fixture();
        p.vehicles.truncate(2);
        for v in &mut p.vehicles {
            v.capacity = vec![2., 2.];
            v.locked_prefix.clear();
        }
        p.jobs = serde_json::from_value(json!([
            pair("sender", &["north", "west"], 0., 4.),
            pair("receiver", &["north", "west"], 4., 10.),
            pair("pending", &["north"], 5., 6.)
        ]))
        .unwrap();
        p.required_job_ids = vec!["sender".into(), "receiver".into(), "pending".into()];
        p.transfers = serde_json::from_value(json!([{"id":"handoff","cargo_id":"consignment",
            "from_job_id":"sender","from_activity_id":"drop","to_job_id":"receiver",
            "to_activity_id":"pickup","location":0,"handling_s":0.}]))
        .unwrap();
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let search = new_search(&p, &eligible);
        let initial = State {
            routes: (0..2)
                .map(|job| {
                    schedule(
                        &p,
                        &search.net,
                        job,
                        &[StopRef { job, activity: 0 }, StopRef { job, activity: 1 }],
                        None,
                    )
                    .unwrap()
                })
                .collect(),
            unassigned: vec![2],
        };
        verified(&p, &initial);
        let mut n = component(&search, &initial, 2);
        // Manual transfer witness: explicitly close both original owners.
        n.owners = vec![0, 1];
        n.free = vec![0, 1];
        let sequence = [
            StopRef {
                job: 0,
                activity: 0,
            },
            StopRef {
                job: 0,
                activity: 1,
            },
            StopRef {
                job: 1,
                activity: 0,
            },
            StopRef {
                job: 2,
                activity: 0,
            },
            StopRef {
                job: 2,
                activity: 1,
            },
            StopRef {
                job: 1,
                activity: 1,
            },
        ];
        let routes = vec![
            schedule(&p, &search.net, 0, &sequence, None).unwrap(),
            schedule(&p, &search.net, 1, &[], None).unwrap(),
        ];
        let label = Label {
            routes,
            remaining: 0,
            forced: None,
            discrepancies: 0,
        };
        let mut stats = Stats::default();
        assert!(admit(&search, &initial, &n, &label, &mut stats).is_none());
        assert_eq!(stats.transfer_rejections, 1);
        let mut uncoupled = p.clone();
        uncoupled.transfers.clear();
        uncoupled.validate().unwrap();
        let eligible = eligibility(&uncoupled);
        let free = new_search(&uncoupled, &eligible);
        let mut free_n = component(&free, &initial, 2);
        free_n.owners = vec![0, 1];
        free_n.free = vec![0, 1];
        let result = admit(&free, &initial, &free_n, &label, &mut stats).unwrap();
        assert!(verified(&uncoupled, &result).dispatchable);
    }

    #[test]
    fn interrupted_or_incomplete_labels_and_call_exhaustion_preserve_the_incumbent() {
        let p = cycle_fixture();
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = cycle_state(&search);
        let mut n = component(&search, &initial, 4);
        let inventory = inventory(&search, &initial).unwrap();
        let label = Label {
            routes: n
                .owners
                .iter()
                .map(|owner| initial.routes[*owner].clone())
                .collect(),
            remaining: 1,
            forced: None,
            discrepancies: 0,
        };
        let mut stats = Stats::default();
        assert!(admit(&search, &initial, &n, &label, &mut stats).is_none());
        let mut stats = Stats {
            insertions: MAX_INSERTIONS,
            ..Stats::default()
        };
        let before = search.evaluations;
        assert!(reconstruct(&mut search, &initial, &mut n, &inventory, &mut stats).is_none());
        assert!(stats.insertions <= MAX_INSERTIONS && stats.native_probes <= MAX_NATIVE_PROBES);
        assert!(search.evaluations - before <= MAX_OWNERS);
        let original = search.deadline;
        let until = Instant::now();
        let result = repair_until(&mut search, &initial, until);
        assert_eq!(search.deadline, original);
        assert_eq!(
            serde_json::to_value(&result.routes).unwrap(),
            serde_json::to_value(&initial.routes).unwrap()
        );
        assert_eq!(result.unassigned, initial.unassigned);
        assert!(activity_map(&search, &initial).is_some());
    }

    #[test]
    fn falsely_completed_labels_cannot_omit_or_duplicate_an_old_obligation() {
        let p = cycle_fixture();
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = cycle_state(&search);
        let mut n = component(&search, &initial, 4);
        let inventory = inventory(&search, &initial).unwrap();
        let mut stats = Stats::default();
        let result = reconstruct(&mut search, &initial, &mut n, &inventory, &mut stats).unwrap();
        let mut routes: Vec<_> = n
            .owners
            .iter()
            .map(|owner| result.routes[*owner].clone())
            .collect();
        let missing_owner = routes
            .iter()
            .position(|route| route.stops.iter().any(|stop| stop.job == 0))
            .unwrap();
        let retained: Vec<_> = routes[missing_owner]
            .stops
            .iter()
            .copied()
            .filter(|stop| stop.job != 0)
            .collect();
        routes[missing_owner] =
            schedule(&p, &search.net, n.owners[missing_owner], &retained, None).unwrap();
        let omitted = Label {
            routes,
            remaining: 0,
            forced: None,
            discrepancies: 0,
        };
        assert!(admit(&search, &initial, &n, &omitted, &mut stats).is_none());
        let mut duplicate = Label {
            routes: n
                .owners
                .iter()
                .map(|owner| result.routes[*owner].clone())
                .collect(),
            remaining: 0,
            forced: None,
            discrepancies: 0,
        };
        let first = duplicate.routes[0].stops[0];
        duplicate.routes[0].stops.push(first);
        assert!(admit(&search, &initial, &n, &duplicate, &mut stats).is_none());
    }

    #[test]
    fn successive_pending_roots_share_one_absolute_phase_and_cumulative_caps() {
        let mut p = ordering_fixture();
        p.jobs.push(
            serde_json::from_value(json!({"id":"urgent-west","activities":[
            {"id":"visit","kind":"visit","load_change":[0.],"places":[
                {"location":1,"windows":[{"start_s":30.,"end_s":30.}]}]}]}))
            .unwrap(),
        );
        p.required_job_ids.push("urgent-west".into());
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let mut initial = ordering_state(&search);
        initial.unassigned.push(4);
        verified(&p, &initial);
        let before = search.evaluations;
        let mut stats = Stats::default();
        let mut ledger = AttemptLedger::default();
        let first = run(&mut search, &initial, &mut stats, &mut ledger).unwrap();
        let first_calls = stats.insertions;
        let first_native = stats.native_probes;
        assert_eq!(first.unassigned, vec![4]);
        let second = run(&mut search, &first, &mut stats, &mut ledger).unwrap();
        assert!(second.unassigned.is_empty() && verified(&p, &second).dispatchable);
        assert!(stats.insertions > first_calls && stats.native_probes > first_native);
        assert_eq!(stats.native_probes, search.evaluations - before);
        assert!(stats.insertions <= MAX_INSERTIONS && stats.native_probes <= MAX_NATIVE_PROBES);
        let mut search = new_search(&p, &eligible);
        let until = search.deadline;
        let repaired = repair_until(&mut search, &initial, until);
        assert!(repaired.unassigned.is_empty() && verified(&p, &repaired).dispatchable);
        assert_eq!(search.deadline, until);
    }

    #[test]
    fn persistent_root_rotation_avoids_restarting_a_failed_root_after_each_success() {
        let jobs:Vec<_>=(0..4).map(|job|json!({"id":format!("root-{job}"),"activities":[
            {"id":"visit","kind":"visit","load_change":[0.],"places":[
                {"location":if job==0 {1} else {0},"windows":[{"start_s":job as f64,"end_s":job as f64}]}]}]})).collect();
        let p:Problem=serde_json::from_value(json!({"locations":["hub","remote"],"resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.]],"speed_mps":1.},
            "vehicles":[{"id":"van","start":0,"end":0,"capacity":[1.],"fixed_start":true,
                "shift":{"start_s":0.,"end_s":20.}}],"jobs":jobs,
            "required_job_ids":["root-0","root-1","root-2","root-3"],
            "config":{"time_limit_ms":8000,"parallelism":1,"candidate_vehicles":1,
                "insertion_positions":8,"insertion_beam":32,"schedule_beam":32}})).unwrap();
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = State {
            routes: vec![schedule(&p, &search.net, 0, &[], None).unwrap()],
            unassigned: vec![0, 1, 2, 3],
        };
        verified(&p, &initial);
        // Root0 is genuinely eligible but cannot reach a remote time0 stop.
        // Restarting after each success spends [0,1,0,2], starving root3.
        assert_eq!(search.eligible[0].as_ref(), &[0]);
        assert!(search.on_route(0, &initial.routes[0], 0).is_none());
        let before = search.evaluations;
        let mut stats = Stats::default();
        let mut ledger = AttemptLedger::default();
        let mut current = initial.clone();
        while let Some(result) = run(&mut search, &current, &mut stats, &mut ledger) {
            current = result;
        }
        assert!(stats.attempted_roots.starts_with(&[0, 1, 2, 3]));
        assert!(stats.attempted_roots[4..].iter().all(|&root| root == 0));
        assert!(stats.attempted_roots.len() <= MAX_COMPONENTS);
        assert_eq!(current.unassigned, vec![0]);
        verified(&p, &current);
        let failed_root_attempts = stats
            .attempted_roots
            .iter()
            .filter(|&&root| root == 0)
            .count();
        assert_eq!(ledger.next_primary.get(&0), Some(&failed_root_attempts));
        assert_eq!(stats.native_probes, search.evaluations - before);
        assert!(stats.insertions <= MAX_INSERTIONS && stats.native_probes <= MAX_NATIVE_PROBES);
        let mut search = new_search(&p, &eligible);
        let until = search.deadline;
        let result = repair_until(&mut search, &initial, until);
        assert_eq!(result.unassigned, vec![0]);
        verified(&p, &result);
    }

    #[test]
    fn a_small_complete_owner_rebuild_does_not_eagerly_pay_for_unnecessary_occupied_receivers() {
        for extra in [30, 31] {
            let mut p = ordering_fixture();
            let mut receiver = p.vehicles[0].clone();
            receiver.id = "receiver".into();
            receiver.locked_prefix.clear();
            p.vehicles.push(receiver);
            p.jobs[2].allowed_vehicle_ids = Some(vec!["van".into()]);
            for index in 0..extra {
                let id = format!("receiver-{index}");
                p.jobs.push(
                    serde_json::from_value(json!({"id":id,"allowed_vehicle_ids":["receiver"],
                    "activities":[{"id":"visit","kind":"visit","load_change":[0.],
                        "places":[{"location":0,"windows":[{"start_s":0.,"end_s":50.}]}]}]}))
                    .unwrap(),
                );
                p.required_job_ids.push(id);
            }
            p.validate().unwrap();
            let eligible = eligibility(&p);
            let mut search = new_search(&p, &eligible);
            let mut initial = ordering_state(&search);
            let sequence: Vec<_> = (4..p.jobs.len())
                .map(|job| StopRef { job, activity: 0 })
                .collect();
            initial
                .routes
                .push(schedule(&p, &search.net, 1, &sequence, None).unwrap());
            verified(&p, &initial);
            assert_eq!(search.eligible[0].as_ref(), &[0, 1]);
            let inventory = inventory(&search, &initial).unwrap();
            assert_eq!(inventory.free[0].len(), 2);
            assert_eq!(inventory.free[1].len(), extra);
            let mut n = component(&search, &initial, 2);
            assert_eq!(n.owners, vec![0]);
            // Eager closure would add32 or33 old obligations; the latter is
            // over the cap. Neither is needed for this in-place recovery.
            assert_eq!(n.free.len() + inventory.free[1].len(), extra + 2);
            let mut stats = Stats::default();
            let result =
                reconstruct(&mut search, &initial, &mut n, &inventory, &mut stats).unwrap();
            assert_eq!(n.owners, vec![0]);
            assert_eq!(n.free.len(), 2);
            assert_eq!(stats.expansions, 0);
            assert_eq!(stats.insertions, 3);
            assert!(result.unassigned.is_empty() && verified(&p, &result).dispatchable);
            assert_eq!(
                serde_json::to_value(&result.routes[1]).unwrap(),
                serde_json::to_value(&initial.routes[1]).unwrap()
            );
            let old = activity_map(&search, &initial).unwrap();
            let actual = activity_map(&search, &result).unwrap();
            for (&job, (owner, order)) in &old {
                assert_eq!(&actual[&job].1, order);
                if *owner == 1 {
                    assert_eq!(actual[&job].0, 1);
                }
            }
        }
    }

    #[test]
    fn root_nomination_respects_protection_priority_and_skips_zero_eligible_without_dropping_work()
    {
        let mut p = ordering_fixture();
        for (id, priority, skills) in [
            ("impossible", 10000, vec!["absent-skill"]),
            ("optional", 1000, vec![]),
            ("important", 100, vec![]),
        ] {
            p.jobs.push(
                serde_json::from_value(
                    json!({"id":id,"priority":priority,"required_skills":skills,
                "activities":[{"id":"visit","kind":"visit","load_change":[0.],"places":[
                    {"location":0,"windows":[{"start_s":0.,"end_s":50.}]}]}]}),
                )
                .unwrap(),
            );
            if id != "optional" {
                p.required_job_ids.push(id.into());
            }
        }
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        search.protected[5] = false;
        let mut initial = ordering_state(&search);
        initial.unassigned.extend([4, 5, 6]);
        verified(&p, &initial);
        assert!(search.eligible[4].is_empty());
        let mut ledger = AttemptLedger::default();
        assert_eq!(next_attempt(&search, &initial, &mut ledger), Some((6, 0)));
        assert_eq!(next_attempt(&search, &initial, &mut ledger), Some((2, 0)));
        assert_eq!(next_attempt(&search, &initial, &mut ledger), Some((5, 0)));
        assert!(!ledger.next_primary.contains_key(&4));
        assert_eq!(initial.unassigned, vec![2, 4, 5, 6]);
    }

    fn receiver_fixture(short_window: bool) -> Problem {
        let visit = |id: &str, owner: &str| {
            json!({"id":id,"allowed_vehicle_ids":[owner],
            "activities":[{"id":"visit","kind":"visit","load_change":[0.],
                "places":[{"location":0,"windows":[{"start_s":0.,"end_s":0.}]}]}]})
        };
        let pair = |id: &str, owners: &[&str], location: usize, start: f64, end: f64| {
            json!({
            "id":id,"allowed_vehicle_ids":owners,"activities":[
                {"id":"pickup","kind":"pickup","load_change":[1.],
                    "places":[{"location":location,"windows":[{"start_s":start,"end_s":start}]}]},
                {"id":"drop","kind":"delivery","load_change":[-1.],
                    "places":[{"location":location,"windows":[{"start_s":end,"end_s":end}]}]}]})
        };
        let mut short = json!({"id":"short","start":0,"end":0,"capacity":[1.],"fixed_start":true,
            "shift":{"start_s":0.,"end_s":50.}});
        if short_window {
            short["shift"]["end_s"] = json!(25.);
        } else {
            short["max_distance_m"] = json!(15.);
        }
        serde_json::from_value(json!({"locations":["hub","remote"],"resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.]],"speed_mps":1.},
            "vehicles":[{"id":"primary","start":0,"end":0,"capacity":[1.],"fixed_start":true,
                "shift":{"start_s":0.,"end_s":50.}},short,
                {"id":"fit","start":0,"end":0,"capacity":[1.],"fixed_start":true,
                    "shift":{"start_s":0.,"end_s":50.}}],
            // Adding fit-old (index0) changes the failed label's free-mask
            // indices: primary free [1,3] becomes enlarged free [0,1,3].
            "jobs":[visit("fit-old","fit"),visit("primary-early","primary"),
                pair("pending",&["primary"],0,15.,16.),
                pair("displaced",&["primary","short","fit"],1,10.,20.),
                visit("short-old","short")],
            "required_job_ids":["fit-old","primary-early","pending","displaced","short-old"],
            "config":{"time_limit_ms":8000,"max_iterations":0,"parallelism":1,
                "candidate_vehicles":3,"insertion_positions":8,"insertion_beam":32,"schedule_beam":32}})).unwrap()
    }

    fn receiver_state(search: &Search<'_>) -> State {
        let stops = [
            vec![
                StopRef {
                    job: 1,
                    activity: 0,
                },
                StopRef {
                    job: 3,
                    activity: 0,
                },
                StopRef {
                    job: 3,
                    activity: 1,
                },
            ],
            vec![StopRef {
                job: 4,
                activity: 0,
            }],
            vec![StopRef {
                job: 0,
                activity: 0,
            }],
        ];
        State {
            routes: stops
                .iter()
                .enumerate()
                .map(|(owner, sequence)| {
                    schedule(search.p, &search.net, owner, sequence, None).unwrap()
                })
                .collect(),
            unassigned: vec![2],
        }
    }

    fn receiver_option(owner: usize, job: usize, added: usize, direct: bool) -> Receiver {
        Receiver {
            owner,
            job,
            added,
            direct,
            overlap: 0,
            headroom: 1.,
            affinity: 0.,
        }
    }

    fn receiver_failure(search: &Search<'_>, initial: &State, n: &Component) -> Failure {
        let sequence = [
            StopRef {
                job: 1,
                activity: 0,
            },
            StopRef {
                job: 2,
                activity: 0,
            },
            StopRef {
                job: 2,
                activity: 1,
            },
        ];
        assert_eq!(n.free, vec![1, 3]);
        assert_eq!(initial.unassigned, vec![2]);
        Failure {
            job: 3,
            label: Label {
                routes: vec![schedule(search.p, &search.net, 0, &sequence, None).unwrap()],
                remaining: 1_u64 << 1,
                forced: None,
                discrepancies: 0,
            },
        }
    }

    #[test]
    fn exact_native_receiver_rank_prefers_a_fit_over_identical_cheap_geometry_with_range_or_window_failure()
     {
        for short_window in [false, true] {
            let p = receiver_fixture(short_window);
            p.validate().unwrap();
            let eligible = eligibility(&p);
            let mut search = new_search(&p, &eligible);
            let initial = receiver_state(&search);
            verified(&p, &initial);
            let mut n = component(&search, &initial, 2);
            let inventory = inventory(&search, &initial).unwrap();
            assert_eq!(n.owners, vec![0]);
            assert_eq!(search.eligible[3].as_ref(), &[0, 1, 2]);
            let until = search.deadline;
            assert_eq!(p.vehicles[1].start, p.vehicles[2].start);
            assert_eq!(p.vehicles[1].end, p.vehicles[2].end);
            assert!(
                affinity(&search, &initial, 1, 3, until).unwrap()
                    <= affinity(&search, &initial, 2, 3, until).unwrap()
            );
            assert_eq!(
                headroom(&search, &initial, 1, 3, until),
                headroom(&search, &initial, 2, 3, until)
            );
            assert_eq!(inventory.free[1].len(), inventory.free[2].len());
            let before = search.evaluations;
            let mut stats = Stats::default();
            let result =
                reconstruct(&mut search, &initial, &mut n, &inventory, &mut stats).unwrap();
            assert_eq!(n.owners, vec![0, 2]);
            assert!(
                stats.receiver_no_retained > 0
                    && stats.receiver_candidates > 0
                    && stats.receiver_seeds > 0
            );
            assert!(result.unassigned.is_empty() && verified(&p, &result).dispatchable);
            assert_eq!(stats.native_probes, search.evaluations - before);
            assert!(stats.insertions <= MAX_INSERTIONS && stats.native_probes <= MAX_NATIVE_PROBES);
            let old = activity_map(&search, &initial).unwrap();
            let actual = activity_map(&search, &result).unwrap();
            for (&job, (_, order)) in &old {
                assert_eq!(&actual[&job].1, order);
            }
            assert_eq!(actual[&3].0, 2);
            assert_eq!(
                serde_json::to_value(&result.routes[1]).unwrap(),
                serde_json::to_value(&initial.routes[1]).unwrap()
            );
        }
    }

    #[test]
    fn a_direct_seed_remaps_remaining_ids_and_restores_every_new_old_obligation() {
        let p = receiver_fixture(false);
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = receiver_state(&search);
        verified(&p, &initial);
        let mut n = component(&search, &initial, 2);
        let inventory = inventory(&search, &initial).unwrap();
        let failure = receiver_failure(&search, &initial, &n);
        let preserved = serde_json::to_value(&failure.label.routes[0]).unwrap();
        let until = search.deadline;
        let before = search.evaluations;
        let mut stats = Stats::default();
        let Some(Expansion::Added {
            base: Some(_),
            seed: Some(mut seed),
        }) = expand(
            &mut search,
            &initial,
            &mut n,
            &inventory,
            &failure,
            until,
            &mut stats,
        )
        else {
            panic!("direct fit seed missing");
        };
        assert_eq!(n.owners, vec![0, 2]);
        assert_eq!(n.free, vec![0, 1, 3]);
        assert_eq!(seed.remaining, 1); // fit-old at new bit0, never copied old bit1.
        assert_eq!(seed.discrepancies, 1);
        assert_eq!(serde_json::to_value(&seed.routes[0]).unwrap(), preserved);
        assert_eq!(
            route_jobs(&search, &seed.routes[1]).unwrap()[&3],
            n.old[&3].1
        );
        assert!(
            !seed
                .routes
                .iter()
                .any(|route| route.stops.iter().any(|stop| stop.job == 0))
        );
        assert!(admit(&search, &initial, &n, &seed, &mut stats).is_none());
        let mut forged = seed.clone();
        forged.remaining = 0;
        assert!(admit(&search, &initial, &n, &forged, &mut stats).is_none());
        // A forged cross-row duplicate cannot become an alternative seed.
        let mut duplicated = failure.label.clone();
        duplicated.routes[0].stops.push(StopRef {
            job: 3,
            activity: 0,
        });
        let bad = Failure {
            job: 3,
            label: duplicated,
        };
        let old = component(&search, &initial, 2);
        assert!(direct_seed(&search, &initial, &old, &n, &bad, &seed.routes[1]).is_none());
        let mut alternatives = VecDeque::new();
        let mut failed = None;
        let result = rollout(
            &mut search,
            &initial,
            &n,
            seed.clone(),
            &mut alternatives,
            &mut stats,
            &mut failed,
        )
        .unwrap();
        assert!(verified(&p, &result).dispatchable);
        let actual = activity_map(&search, &result).unwrap();
        assert_eq!(actual[&0].0, 2);
        assert_eq!(actual[&3].0, 2);
        assert_eq!(actual[&2].0, 0);
        assert_eq!(stats.native_probes, search.evaluations - before);
        // Expiry never turns a seed into publishable success.
        search.deadline = Instant::now();
        seed.remaining = 0;
        assert!(admit(&search, &initial, &n, &seed, &mut stats).is_none());
    }

    #[test]
    fn an_indirect_receiver_is_tested_for_its_blocker_even_when_ineligible_for_the_failed_job() {
        let mut p = cycle_fixture();
        p.jobs[0].allowed_vehicle_ids = Some(vec!["north".into(), "west".into(), "east".into()]);
        p.jobs[1].allowed_vehicle_ids = Some(vec!["west".into()]);
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = cycle_state(&search);
        verified(&p, &initial);
        let mut n = component(&search, &initial, 4);
        n.owners = vec![0, 1];
        n.free = vec![0, 1];
        let north = schedule(
            &p,
            &search.net,
            0,
            &[
                StopRef {
                    job: 5,
                    activity: 0,
                },
                StopRef {
                    job: 4,
                    activity: 0,
                },
                StopRef {
                    job: 4,
                    activity: 1,
                },
            ],
            None,
        )
        .unwrap();
        let west = schedule(
            &p,
            &search.net,
            1,
            &[
                StopRef {
                    job: 0,
                    activity: 0,
                },
                StopRef {
                    job: 0,
                    activity: 1,
                },
            ],
            None,
        )
        .unwrap();
        let failure = Failure {
            job: 1,
            label: Label {
                routes: vec![north, west],
                remaining: 1_u64 << 1,
                forced: None,
                discrepancies: 0,
            },
        };
        let inventory = inventory(&search, &initial).unwrap();
        let mut stats = Stats::default();
        let until = search.deadline;
        assert!(search.eligible[1].binary_search(&3).is_err());
        assert!(search.eligible[0].binary_search(&3).is_ok());
        let Some(Expansion::Added { seed, .. }) = expand(
            &mut search,
            &initial,
            &mut n,
            &inventory,
            &failure,
            until,
            &mut stats,
        ) else {
            panic!("indirect blocker receiver missing");
        };
        assert_eq!(n.owners, vec![0, 1, 3]);
        assert!(seed.is_none());
        assert_eq!(stats.receiver_candidates, 1);
        assert_eq!(stats.receiver_no_retained, 0);
        assert!(n.free.contains(&3)); // east's full old inventory remains owed.
        let result = reconstruct(&mut search, &initial, &mut n, &inventory, &mut stats).unwrap();
        assert!(verified(&p, &result).dispatchable);
    }

    #[test]
    fn a_complete_direct_seed_is_admitted_before_an_optional_new_root_probe_at_the_call_cap() {
        let mut p = receiver_fixture(false);
        p.jobs[2].allowed_vehicle_ids = Some(vec!["primary".into(), "fit".into()]);
        p.vehicles[2].locked_prefix.push(LockedActivity {
            job_id: "fit-old".into(),
            activity_id: "visit".into(),
            place_index: 0,
        });
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = receiver_state(&search);
        verified(&p, &initial);
        let mut n = component(&search, &initial, 2);
        assert_eq!(n.owners, vec![0]);
        let inventory = inventory(&search, &initial).unwrap();
        assert!(inventory.free[2].is_empty());
        // Exactly root, primary-early and failed displaced on_route calls
        // remain. Native singleton fitness needs no additional API call.
        let mut stats = Stats {
            insertions: MAX_INSERTIONS - 3,
            ..Stats::default()
        };
        let before = search.evaluations;
        let result = reconstruct(&mut search, &initial, &mut n, &inventory, &mut stats).unwrap();
        assert_eq!(n.owners, vec![0, 2]);
        assert_eq!(stats.insertions, MAX_INSERTIONS);
        assert_eq!(stats.receiver_seeds, 1);
        assert_eq!(stats.root_inserted, 1);
        assert_eq!(stats.native_probes, search.evaluations - before);
        assert!(result.unassigned.is_empty() && verified(&p, &result).dispatchable);
        assert_eq!(
            result.routes[2].stops[0],
            StopRef {
                job: 0,
                activity: 0
            }
        );
    }

    #[test]
    fn receiver_cap_clock_and_unsupported_shape_stay_unknown_and_restore_the_absolute_deadline() {
        let p = receiver_fixture(false);
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = receiver_state(&search);
        let n = component(&search, &initial, 2);
        let inventory = inventory(&search, &initial).unwrap();
        let receiver = receiver_option(2, 3, 1, true);
        let absolute = search.deadline;
        let before = search.evaluations;
        let mut stats = Stats {
            native_probes: MAX_NATIVE_PROBES,
            ..Stats::default()
        };
        assert!(
            receiver_fitness(
                &mut search,
                &initial,
                &n,
                &inventory,
                &receiver,
                absolute,
                &mut stats
            )
            .status
                == ReceiverStatus::Unknown
        );
        assert_eq!(search.evaluations, before);
        assert_eq!(search.deadline, absolute);
        // Base consumes the last permitted native probe; the untried exact
        // job placements must not become a completed negative observation.
        let mut stats = Stats {
            native_probes: MAX_NATIVE_PROBES - 1,
            ..Stats::default()
        };
        assert!(
            receiver_fitness(
                &mut search,
                &initial,
                &n,
                &inventory,
                &receiver,
                absolute,
                &mut stats
            )
            .status
                == ReceiverStatus::Unknown
        );
        assert_eq!(stats.native_probes, MAX_NATIVE_PROBES);
        assert_eq!(search.deadline, absolute);
        let before = search.evaluations;
        let until = Instant::now();
        let mut stats = Stats::default();
        assert!(
            receiver_fitness(
                &mut search,
                &initial,
                &n,
                &inventory,
                &receiver,
                until,
                &mut stats
            )
            .status
                == ReceiverStatus::Unknown
        );
        assert_eq!(search.deadline, absolute);
        assert_eq!(search.evaluations, before);
        let mut missing_vector = n.clone();
        missing_vector.old.remove(&3);
        assert!(
            receiver_fitness(
                &mut search,
                &initial,
                &missing_vector,
                &inventory,
                &receiver,
                absolute,
                &mut stats
            )
            .status
                == ReceiverStatus::Unknown
        );
        assert_eq!(search.evaluations, before);
        assert_eq!(search.deadline, absolute);
        assert_eq!(initial.unassigned, vec![2]);
        verified(&p, &initial);
    }

    #[test]
    fn a_successful_singleton_receiver_probe_does_not_authorize_losing_its_old_work() {
        let mut p = receiver_fixture(false);
        let mut old = p.jobs[3].clone();
        old.id = "fit-old".into();
        old.allowed_vehicle_ids = Some(vec!["fit".into()]);
        p.jobs[0] = old;
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let primary = [
            StopRef {
                job: 1,
                activity: 0,
            },
            StopRef {
                job: 3,
                activity: 0,
            },
            StopRef {
                job: 3,
                activity: 1,
            },
        ];
        let short = [StopRef {
            job: 4,
            activity: 0,
        }];
        let fit = [
            StopRef {
                job: 0,
                activity: 0,
            },
            StopRef {
                job: 0,
                activity: 1,
            },
        ];
        let initial = State {
            routes: vec![
                schedule(&p, &search.net, 0, &primary, None).unwrap(),
                schedule(&p, &search.net, 1, &short, None).unwrap(),
                schedule(&p, &search.net, 2, &fit, None).unwrap(),
            ],
            unassigned: vec![2],
        };
        verified(&p, &initial);
        let snapshot = serde_json::to_value(&initial.routes).unwrap();
        let mut n = component(&search, &initial, 2);
        let inventory = inventory(&search, &initial).unwrap();
        let mut stats = Stats::default();
        assert!(reconstruct(&mut search, &initial, &mut n, &inventory, &mut stats).is_none());
        assert!(stats.receiver_candidates > 0 && stats.receiver_seeds > 0);
        assert_eq!(stats.completed, 0);
        assert!(stats.insertions <= MAX_INSERTIONS && stats.native_probes <= MAX_NATIVE_PROBES);
        assert_eq!(serde_json::to_value(&initial.routes).unwrap(), snapshot);
        assert_eq!(initial.unassigned, vec![2]);
        verified(&p, &initial);
    }
    // BEGIN AUGMENTING R4 REGRESSIONS
    // Source-only fragment: append inside the existing `mod tests`.
    // Reuses its unchanged new_search, component and verified helpers.
    // These tiny fictional fixtures carry no saved request, hint or witness.

    fn r4_refs(indices: &[(usize, usize)]) -> Vec<StopRef> {
        indices
            .iter()
            .map(|&(job, activity)| StopRef { job, activity })
            .collect()
    }

    fn r4_passengers(id: &str, owners: &[&str], priority: u64) -> Value {
        json!({"id":id,"allowed_vehicle_ids":owners,"priority":priority,
        "passenger_group":"male","max_ride_time_s":900.,"activities":[
            {"id":"pickup","kind":"pickup","load_change":[2.],"places":[
                {"location":0,"service_s":10.,"windows":[{"start_s":0.,"end_s":60.}]}]},
            {"id":"drop","kind":"delivery","load_change":[-2.],"places":[
                {"location":1,"service_s":10.,"windows":[{"start_s":600.,"end_s":660.}]}]}
        ]})
    }

    fn r4_seat_fixture(receiver_capacity: f64, later_root: bool) -> Problem {
        let mut vehicles = vec![
            json!({"id":"P","start":0,"end":0,"capacity":[4.],"fixed_start":true,
                "shift":{"start_s":0.,"end_s":900.},
                "allowed_passenger_groups":["male"],"no_mixed_passengers":true}),
            json!({"id":"R","start":0,"end":0,"capacity":[receiver_capacity],"fixed_start":true,
                "shift":{"start_s":0.,"end_s":900.},
                "allowed_passenger_groups":["male"],"no_mixed_passengers":true}),
        ];
        let mut jobs = vec![
            r4_passengers("A", &["P", "R"], 1),
            r4_passengers("B", &["P"], 1),
            r4_passengers("U", &["R"], 1),
            r4_passengers("root", &["P"], 100),
        ];
        if later_root {
            vehicles.push(
                json!({"id":"S","start":0,"end":0,"capacity":[4.],"fixed_start":true,
                "shift":{"start_s":0.,"end_s":900.},
                "allowed_passenger_groups":["male"],"no_mixed_passengers":true}),
            );
            jobs.push(r4_passengers("good-root", &["S"], 1));
        }
        let required: Vec<_> = jobs.iter().map(|job| job["id"].clone()).collect();
        serde_json::from_value(json!({
            "locations":["H","D"],"resources":["seats"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1000.,0.]],"speed_mps":10.},
            "vehicles":vehicles,"jobs":jobs,"required_job_ids":required,
            "config":{"time_limit_ms":8000,"max_iterations":0,"parallelism":1,
                "candidate_vehicles":4,"insertion_positions":8,"insertion_beam":32,"schedule_beam":32}
        })).unwrap()
    }

    fn r4_seat_state(search: &Search<'_>) -> State {
        let mut routes = vec![
            schedule(
                search.p,
                &search.net,
                0,
                &r4_refs(&[(0, 0), (1, 0), (0, 1), (1, 1)]),
                None,
            )
            .unwrap(),
            schedule(search.p, &search.net, 1, &r4_refs(&[(2, 0), (2, 1)]), None).unwrap(),
        ];
        let mut unassigned = vec![3];
        if search.p.vehicles.len() == 3 {
            routes.push(schedule(search.p, &search.net, 2, &[], None).unwrap());
            unassigned.push(4);
        }
        State { routes, unassigned }
    }

    fn r4_assert_frame(
        search: &Search<'_>,
        initial: &State,
        inventory: &Inventory,
        frame: &AugmentFrame,
    ) {
        assert!(debt_conserved(
            search,
            initial,
            &frame.n,
            &frame.routes,
            &frame.debt
        ));
        assert_eq!(frame.routes.len(), frame.n.owners.len());
        let mut expected_free: Vec<_> = frame
            .n
            .owners
            .iter()
            .flat_map(|&owner| inventory.free[owner].iter().copied())
            .collect();
        let mut actual_free = frame.n.free.clone();
        expected_free.sort_unstable();
        actual_free.sort_unstable();
        assert_eq!(
            actual_free, expected_free,
            "inventory includes retained jobs, not just debts"
        );
        assert!(!frame.n.free.contains(&frame.n.root));

        let mut placed = JobMap::new();
        for (&owner, route) in frame.n.owners.iter().zip(&frame.routes) {
            assert_eq!(route.vehicle_id, search.p.vehicles[owner].id);
            for (job, order) in route_jobs(search, route).unwrap() {
                assert!(search.eligible[job].binary_search(&owner).is_ok());
                let expected = if job == frame.n.root {
                    &frame.n.root_order
                } else {
                    &inventory.old[&job].1
                };
                assert_eq!(
                    &order, expected,
                    "whole activity vector changed for job {job}"
                );
                assert!(
                    placed.insert(job, (owner, order)).is_none(),
                    "job occurs on two routes"
                );
            }
        }
        let mut expected: Vec<_> = inventory
            .old
            .iter()
            .filter(|(_, (owner, _))| frame.n.owners.contains(owner))
            .map(|(&job, _)| job)
            .collect();
        expected.push(frame.n.root);
        let mut accounted: Vec<_> = placed
            .keys()
            .copied()
            .chain(frame.debt.iter().copied())
            .collect();
        expected.sort_unstable();
        accounted.sort_unstable();
        assert_eq!(
            accounted, expected,
            "every selected old job and root occurs exactly once"
        );
    }

    fn r4_drive(
        search: &mut Search<'_>,
        initial: &State,
        inventory: &Inventory,
        frame: &mut AugmentFrame,
        stats: &mut Stats,
        debts: &mut Vec<Vec<usize>>,
    ) -> Option<State> {
        r4_assert_frame(search, initial, inventory, frame);
        debts.push(frame.debt.iter().copied().collect());
        let epoch = frame.epoch;
        for _ in 0..(MAX_NATIVE_PROBES + MAX_INSERTIONS + 1) {
            let owners = frame.n.owners.clone();
            let evaluations = search.evaluations;
            let native = stats.native_probes;
            let insertions = stats.insertions;
            let step = augment_step(search, initial, inventory, frame, epoch, stats);
            let used = search.evaluations - evaluations;
            assert!(
                used <= 1,
                "a resumed frame consumed more than one native evaluation"
            );
            assert_eq!(stats.native_probes - native, used);
            assert!(stats.insertions >= insertions && stats.insertions <= MAX_INSERTIONS);
            assert!(stats.native_probes <= MAX_NATIVE_PROBES);
            assert!(owners.iter().all(|owner| frame.n.owners.contains(owner)));
            r4_assert_frame(search, initial, inventory, frame);
            debts.push(frame.debt.iter().copied().collect());
            match step {
                AugmentStep::Pending => {}
                AugmentStep::Exhausted => return None,
                AugmentStep::Interrupted => {
                    panic!("tiny physical regression unexpectedly interrupted")
                }
                AugmentStep::Complete(state) => {
                    assert!(frame.debt.is_empty());
                    return Some(state);
                }
            }
        }
        panic!("augment_step did not reach completion or exhaustion");
    }

    #[test]
    fn augmenting_six_seats_displaces_one_whole_job_and_retains_receiver_passengers() {
        let p = r4_seat_fixture(4., false);
        p.validate().unwrap();
        let immutable = serde_json::to_vec(&p).unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = r4_seat_state(&search);
        let snapshot = serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap();
        assert!(!verified(&p, &initial).dispatchable);
        // All pickups finish by 70; no delivery starts before 600. Six seats
        // cannot fit P's four seats in any activity-preserving insertion order.
        assert!(search.on_route(0, &initial.routes[0], 3).is_none());
        let inventory = inventory(&search, &initial).unwrap();
        let mut frame = AugmentFrame::new(component(&search, &initial, 3), &initial, 0);
        assert_eq!(frame.n.owners, vec![0]);
        assert_eq!(frame.n.free, vec![0, 1]);
        assert_eq!(frame.debt, VecDeque::from([3]));
        assert_eq!(
            serde_json::to_vec(&frame.routes[0]).unwrap(),
            serde_json::to_vec(&initial.routes[0]).unwrap()
        );
        let before = search.evaluations;
        let mut stats = Stats::default();
        let mut debts = Vec::new();
        let result = r4_drive(
            &mut search,
            &initial,
            &inventory,
            &mut frame,
            &mut stats,
            &mut debts,
        )
        .unwrap();
        assert!(debts.iter().any(|debt| debt == &[0]));
        assert!(debts.iter().flatten().all(|job| *job == 0 || *job == 3));
        assert_eq!(frame.n.owners, vec![0, 1]);
        let mut free = frame.n.free.clone();
        free.sort_unstable();
        assert_eq!(free, vec![0, 1, 2]);
        let actual = activity_map(&search, &result).unwrap();
        assert_eq!(actual.len(), 4);
        for (&job, (_, order)) in &inventory.old {
            assert_eq!(&actual[&job].1, order);
        }
        assert_eq!(
            (actual[&0].0, actual[&1].0, actual[&2].0, actual[&3].0),
            (1, 0, 1, 0)
        );
        assert_eq!(actual[&3].1, frame.n.root_order);
        assert!(result.unassigned.is_empty() && verified(&p, &result).dispatchable);
        assert_eq!(stats.native_probes, search.evaluations - before);
        assert_eq!(serde_json::to_vec(&p).unwrap(), immutable);
        assert_eq!(
            serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap(),
            snapshot
        );
    }

    fn r4_food(id: &str, owners: &[&str], destination: usize) -> Value {
        json!({"id":id,"allowed_vehicle_ids":owners,
        "cargo":{"class_id":"food","resource":"pallets"},
        "cargo_exposure":{"resource":"pallets","max_duration_s":1800.,"max_distance_m":6000.},
        "activities":[
            {"id":"pickup","kind":"pickup","load_change":[100.,1.],"places":[
                {"location":0,"service_s":60.,"windows":[{"start_s":0.,"end_s":180.}]}]},
            {"id":"drop","kind":"delivery","load_change":[-100.,-1.],"places":[
                {"location":destination,"service_s":60.,"windows":[{"start_s":600.,"end_s":2400.}]}]}
        ]})
    }

    #[test]
    fn augmenting_food_displacement_obeys_distance_exposure_despite_spare_load_capacity() {
        // Both pickups finish by 240, before either delivery can start. The
        // second food load travels at least 3000 + 6000 = 9000 m onboard.
        let p: Problem = serde_json::from_value(json!({
            "locations":["H","east","west"],"resources":["kg","pallets"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[3000.,0.],[-3000.,0.]],"speed_mps":10.},
            "vehicles":[
                {"id":"P","start":0,"end":0,"capacity":[250.,3.],"fixed_start":true,"shift":{"start_s":0.,"end_s":3600.}},
                {"id":"R","start":0,"end":0,"capacity":[250.,3.],"fixed_start":true,"shift":{"start_s":0.,"end_s":3600.}}
            ],
            "cargo_policy":{"classes":["food"]},
            "jobs":[r4_food("old-west", &["P", "R"], 2),
                {"id":"E","allowed_vehicle_ids":["R"],"activities":[
                    {"id":"visit","kind":"visit","load_change":[0.,0.],"places":[
                        {"location":0,"service_s":60.,"windows":[{"start_s":0.,"end_s":60.}]}]}]},
                r4_food("root-east", &["P"], 1)],
            "required_job_ids":["old-west","E","root-east"],
            "config":{"time_limit_ms":8000,"max_iterations":0,"parallelism":1,
                "candidate_vehicles":2,"insertion_positions":8,"insertion_beam":32,"schedule_beam":32}
        })).unwrap();
        p.validate().unwrap();
        let immutable = serde_json::to_vec(&p).unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = State {
            routes: vec![
                schedule(&p, &search.net, 0, &r4_refs(&[(0, 0), (0, 1)]), None).unwrap(),
                schedule(&p, &search.net, 1, &r4_refs(&[(1, 0)]), None).unwrap(),
            ],
            unassigned: vec![2],
        };
        let snapshot = serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap();
        assert!(!verified(&p, &initial).dispatchable);
        schedule(&p, &search.net, 0, &r4_refs(&[(2, 0), (2, 1)]), None).unwrap();
        schedule(
            &p,
            &search.net,
            1,
            &r4_refs(&[(1, 0), (0, 0), (0, 1)]),
            None,
        )
        .unwrap();
        let mut without_distance = p.clone();
        for job in [0, 2] {
            without_distance.jobs[job]
                .cargo_exposure
                .as_mut()
                .unwrap()
                .max_distance_m = None;
        }
        without_distance.validate().unwrap();
        let relaxed_net = Network::new(&without_distance);
        for sequence in [
            r4_refs(&[(0, 0), (2, 0), (0, 1), (2, 1)]),
            r4_refs(&[(0, 0), (2, 0), (2, 1), (0, 1)]),
            r4_refs(&[(2, 0), (0, 0), (0, 1), (2, 1)]),
            r4_refs(&[(2, 0), (0, 0), (2, 1), (0, 1)]),
        ] {
            // Holding the time/age/load model fixed isolates distance exposure.
            schedule(&without_distance, &relaxed_net, 0, &sequence, None).unwrap();
            assert_eq!(
                schedule(&p, &search.net, 0, &sequence, None)
                    .unwrap_err()
                    .code,
                "cargo_exposure"
            );
        }
        assert!(search.on_route(0, &initial.routes[0], 2).is_none());
        let inventory = inventory(&search, &initial).unwrap();
        let mut frame = AugmentFrame::new(component(&search, &initial, 2), &initial, 0);
        assert_eq!(frame.n.free, vec![0]);
        assert_eq!(frame.debt, VecDeque::from([2]));
        let before = search.evaluations;
        let mut stats = Stats::default();
        let mut debts = Vec::new();
        let result = r4_drive(
            &mut search,
            &initial,
            &inventory,
            &mut frame,
            &mut stats,
            &mut debts,
        )
        .unwrap();
        assert!(debts.iter().any(|debt| debt == &[0]));
        assert!(debts.iter().flatten().all(|job| *job == 0 || *job == 2));
        let actual = activity_map(&search, &result).unwrap();
        assert_eq!(actual.len(), 3);
        assert_eq!((actual[&0].0, actual[&1].0, actual[&2].0), (1, 1, 0));
        for (&job, (_, order)) in &inventory.old {
            assert_eq!(&actual[&job].1, order);
        }
        assert_eq!(actual[&2].1, frame.n.root_order);
        assert!(result.unassigned.is_empty() && verified(&p, &result).dispatchable);
        assert_eq!(stats.native_probes, search.evaluations - before);
        assert_eq!(serde_json::to_vec(&p).unwrap(), immutable);
        assert_eq!(
            serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap(),
            snapshot
        );
    }

    fn r4_bad_seed(
        search: &Search<'_>,
        initial: &State,
        inventory: &Inventory,
        epoch: usize,
    ) -> AugmentFrame {
        let mut n = component(search, initial, 3);
        n.owners = vec![0, 1];
        n.free = inventory.free[0]
            .iter()
            .chain(&inventory.free[1])
            .copied()
            .collect();
        let mut frame = AugmentFrame::new(n, initial, epoch);
        frame.routes[0] = schedule(
            search.p,
            &search.net,
            0,
            &r4_refs(&[(1, 0), (3, 0), (1, 1), (3, 1)]),
            None,
        )
        .unwrap();
        frame.debt = VecDeque::from([0]);
        frame.discrepancies = 1;
        frame.revision = 1;
        r4_assert_frame(search, initial, inventory, &frame);
        frame
    }

    #[test]
    fn augmenting_unclosable_passenger_debt_and_forged_empty_debt_never_publish() {
        let p = r4_seat_fixture(2., false);
        p.validate().unwrap();
        let immutable = serde_json::to_vec(&p).unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = r4_seat_state(&search);
        let snapshot = serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap();
        assert!(!verified(&p, &initial).dispatchable);
        let inventory = inventory(&search, &initial).unwrap();
        let mut frame = AugmentFrame::new(component(&search, &initial, 3), &initial, 0);
        let before = search.evaluations;
        let mut stats = Stats::default();
        let mut debts = Vec::new();
        assert!(
            r4_drive(
                &mut search,
                &initial,
                &inventory,
                &mut frame,
                &mut stats,
                &mut debts
            )
            .is_none()
        );
        assert!(debts.iter().any(|debt| debt == &[0]));
        assert_eq!(stats.completed, 0);
        assert_eq!(stats.native_probes, search.evaluations - before);

        // This is a real, physically scheduled partial overlay. Its omitted A
        // remains an obligation even if somebody clears the debt deque.
        let mut forged = r4_bad_seed(&search, &initial, &inventory, 0);
        assert_eq!(forged.n.free, vec![0, 1, 2]);
        forged.debt.clear();
        assert!(!debt_conserved(
            &search,
            &initial,
            &forged.n,
            &forged.routes,
            &forged.debt
        ));
        let before_forgery = search.evaluations;
        let mut rejected = Stats::default();
        assert!(matches!(
            augment_step(
                &mut search,
                &initial,
                &inventory,
                &mut forged,
                0,
                &mut rejected
            ),
            AugmentStep::Exhausted
        ));
        assert_eq!(rejected.completed, 0);
        assert_eq!(search.evaluations, before_forgery);
        assert_eq!(initial.unassigned, vec![3]);
        assert!(!verified(&p, &initial).dispatchable);
        let mut entry_search = new_search(&p, &eligible);
        let until = entry_search.deadline;
        let result = repair_until(&mut entry_search, &initial, until);
        assert_eq!(result.unassigned, vec![3]);
        assert_eq!(
            serde_json::to_vec(&(&result.routes, &result.unassigned)).unwrap(),
            snapshot
        );
        assert!(!verified(&p, &result).dispatchable);
        assert_eq!(serde_json::to_vec(&p).unwrap(), immutable);
        assert_eq!(
            serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap(),
            snapshot
        );
    }

    #[test]
    fn augmenting_dispatch_assigns_a_later_root_with_two_units_and_discards_bad_partial_work() {
        let p = r4_seat_fixture(2., true);
        p.validate().unwrap();
        let immutable = serde_json::to_vec(&p).unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = r4_seat_state(&search);
        let snapshot = serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap();
        assert!(!verified(&p, &initial).dispatchable);
        let inventory = inventory(&search, &initial).unwrap();
        let epoch = 7;
        let bad = r4_bad_seed(&search, &initial, &inventory, epoch);
        assert_eq!(bad.n.owners, vec![0, 1]);
        assert_eq!(bad.n.free, vec![0, 1, 2]);
        assert_eq!(bad.debt, VecDeque::from([0]));
        let good = AugmentFrame::new(component(&search, &initial, 4), &initial, epoch);
        assert_eq!(good.n.owners, vec![2]);
        assert!(good.n.free.is_empty() && good.routes[0].stops.is_empty());
        assert_eq!(good.debt, VecDeque::from([4]));
        r4_assert_frame(&search, &initial, &inventory, &good);
        let mut frames = VecDeque::from([bad, good]);
        let mut stats = Stats {
            components: 2,
            insertions: MAX_INSERTIONS - 2,
            native_probes: MAX_NATIVE_PROBES - 2,
            ..Stats::default()
        };
        let native = stats.native_probes;
        let insertions = stats.insertions;
        let evaluations = search.evaluations;
        let mut resume = VecDeque::new();
        // P's current B+root cannot take A. One failed exact sequence must
        // yield to good-root on empty S before the bad frame's next sequence.
        let result = augment_dispatch(
            &mut search,
            &initial,
            &inventory,
            &mut frames,
            epoch,
            &mut stats,
            &mut resume,
        )
        .unwrap();
        assert_eq!(search.evaluations - evaluations, 2);
        assert_eq!(
            stats.native_probes - native,
            search.evaluations - evaluations
        );
        assert_eq!(stats.insertions - insertions, 2);
        assert_eq!(stats.native_probes, MAX_NATIVE_PROBES);
        assert_eq!(stats.insertions, MAX_INSERTIONS);
        assert_eq!(
            stats.components, 2,
            "resuming frames must not create new attempts"
        );
        assert_eq!(stats.completed, 1);
        assert!(
            frames.is_empty(),
            "committing an improvement must drop suspended frontiers"
        );
        assert_eq!(
            resume,
            VecDeque::from([(3, 0)]),
            "a charged sibling keeps its owner ticket, not its stale overlay"
        );
        assert_eq!(result.unassigned, vec![3]);
        let actual = activity_map(&search, &result).unwrap();
        assert_eq!(actual.len(), 4);
        for (&job, (owner, order)) in &inventory.old {
            assert_eq!(&actual[&job], &(*owner, order.clone()));
        }
        assert!(!actual.contains_key(&3));
        assert_eq!(actual[&4].0, 2);
        assert_eq!(actual[&4].1, r4_refs(&[(4, 0), (4, 1)]));
        for owner in [0, 1] {
            assert_eq!(
                serde_json::to_vec(&result.routes[owner]).unwrap(),
                serde_json::to_vec(&initial.routes[owner]).unwrap()
            );
        }
        assert!(
            !verified(&p, &result).dispatchable,
            "the earlier required root is still missing"
        );
        assert_eq!(serde_json::to_vec(&p).unwrap(), immutable);
        assert_eq!(
            serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap(),
            snapshot
        );
    }

    #[test]
    fn augmenting_stale_epoch_cannot_probe_or_restore_an_old_overlay() {
        let p = cycle_fixture();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = cycle_state(&search);
        let inventory = inventory(&search, &initial).unwrap();
        let frame = AugmentFrame::new(component(&search, &initial, 4), &initial, 0);
        let mut frames = VecDeque::from([frame]);
        let mut stats = Stats {
            components: 1,
            insertions: 37,
            native_probes: 81,
            ..Stats::default()
        };
        let evaluations = search.evaluations;
        let mut resume = VecDeque::new();
        assert!(
            augment_dispatch(
                &mut search,
                &initial,
                &inventory,
                &mut frames,
                1,
                &mut stats,
                &mut resume
            )
            .is_none()
        );
        assert!(frames.is_empty());
        assert!(resume.is_empty());
        assert_eq!(search.evaluations, evaluations);
        assert_eq!(
            (stats.components, stats.insertions, stats.native_probes),
            (1, 37, 81)
        );
        assert_eq!(stats.augment_quanta, 0);
        assert_eq!(stats.augment_epoch_discards, 1);
    }

    #[test]
    fn augmenting_sequence_quanta_share_one_component_and_insertion_operation() {
        let p = cycle_fixture();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = cycle_state(&search);
        let inventory = inventory(&search, &initial).unwrap();
        let mut frame = AugmentFrame::new(component(&search, &initial, 4), &initial, 0);
        let mut stats = Stats {
            components: 1,
            insertions: 37,
            native_probes: 81,
            ..Stats::default()
        };
        let before = search.evaluations;
        // Every retained a+pending sequence violates capacity during [5,6].
        // Prefix-valid alternatives remain inside one suspended operation.
        for _ in 0..3 {
            let evaluations = search.evaluations;
            assert!(matches!(
                augment_step(&mut search, &initial, &inventory, &mut frame, 0, &mut stats),
                AugmentStep::Pending
            ));
            assert_eq!(search.evaluations - evaluations, 1);
            assert_eq!(stats.components, 1);
            assert_eq!(stats.insertions, 38);
            assert!(debt_conserved(
                &search,
                &initial,
                &frame.n,
                &frame.routes,
                &frame.debt
            ));
        }
        assert_eq!(search.evaluations - before, 3);
        assert_eq!(stats.native_probes, 84);
        assert_eq!(
            frame
                .cursor
                .as_ref()
                .unwrap()
                .operation
                .as_ref()
                .unwrap()
                .sequence_index,
            3
        );
        assert_eq!(frame.debt, VecDeque::from([4]));
        assert_eq!(frame.revision, 0);
    }

    #[test]
    fn augmenting_api_cap_yields_to_an_already_charged_later_operation() {
        let p = r4_seat_fixture(2., true);
        p.validate().unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = r4_seat_state(&search);
        let inventory = inventory(&search, &initial).unwrap();
        let bad = AugmentFrame::new(component(&search, &initial, 3), &initial, 0);
        let mut good = AugmentFrame::new(component(&search, &initial, 4), &initial, 0);
        // Suspend after the good root's logical operation has been charged,
        // immediately before its first native sequence. No native work is free.
        let mut cursor = augment_cursor(&search, &initial, &inventory, &good).unwrap();
        let sequences = augment_sequences(&search, &initial, &good.n, 2, &good.routes[0], 4, &[]);
        assert_eq!(sequences.len(), 1);
        cursor.operation = Some(AugmentOperation {
            owner: 2,
            removed: Vec::new(),
            sequences,
            sequence_index: 0,
        });
        good.cursor = Some(cursor);
        let mut frames = VecDeque::from([bad, good]);
        let mut stats = Stats {
            components: 2,
            insertions: MAX_INSERTIONS,
            native_probes: MAX_NATIVE_PROBES - 1,
            ..Stats::default()
        };
        let evaluations = search.evaluations;
        let mut resume = VecDeque::new();
        let result = augment_dispatch(
            &mut search,
            &initial,
            &inventory,
            &mut frames,
            0,
            &mut stats,
            &mut resume,
        )
        .unwrap();
        assert_eq!(search.evaluations - evaluations, 1);
        assert_eq!(stats.insertions, MAX_INSERTIONS);
        assert_eq!(stats.native_probes, MAX_NATIVE_PROBES);
        assert_eq!(stats.components, 2);
        assert_eq!(stats.cap_stops, 1);
        assert_eq!(result.unassigned, vec![3]);
        assert!(frames.is_empty());
        assert_eq!(resume, VecDeque::from([(3, 0)]));
        assert!(!verified(&p, &result).dispatchable);
        assert_eq!(activity_map(&search, &result).unwrap()[&4].0, 2);
        for owner in [0, 1] {
            assert_eq!(
                serde_json::to_vec(&result.routes[owner]).unwrap(),
                serde_json::to_vec(&initial.routes[owner]).unwrap()
            );
        }
    }

    #[test]
    fn completed_native_label_uses_admission_reserve_without_more_native_work() {
        let p = r4_seat_fixture(4., false);
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = r4_seat_state(&search);
        let inventory = inventory(&search, &initial).unwrap();
        let mut frame = r4_bad_seed(&search, &initial, &inventory, 0);
        frame.routes[1] = schedule(
            &p,
            &search.net,
            1,
            &r4_refs(&[(2, 0), (0, 0), (2, 1), (0, 1)]),
            None,
        )
        .unwrap();
        frame.debt.clear();
        assert!(debt_conserved(
            &search,
            &initial,
            &frame.n,
            &frame.routes,
            &frame.debt
        ));
        let phase_deadline = search.deadline;
        let label = Label {
            routes: frame.routes,
            remaining: 0,
            forced: None,
            discrepancies: 1,
        };
        let work_deadline = Instant::now();
        search.deadline = work_deadline;
        let mut stats = Stats {
            phase_deadline: Some(phase_deadline),
            insertions: MAX_INSERTIONS,
            native_probes: MAX_NATIVE_PROBES,
            ..Stats::default()
        };
        let evaluations = search.evaluations;
        let result = admit_completed(&mut search, &initial, &frame.n, &label, &mut stats).unwrap();
        assert_eq!(search.deadline, work_deadline);
        assert_eq!(search.evaluations, evaluations);
        assert_eq!(
            (stats.insertions, stats.native_probes),
            (MAX_INSERTIONS, MAX_NATIVE_PROBES)
        );
        assert_eq!(stats.completed, 1);
        assert!(clock(phase_deadline));
        assert!(result.unassigned.is_empty() && verified(&p, &result).dispatchable);
        // The same exact route label remains forbidden after caller expiry.
        stats.phase_deadline = Some(Instant::now());
        assert!(admit_completed(&mut search, &initial, &frame.n, &label, &mut stats).is_none());
        assert_eq!(search.deadline, work_deadline);
        assert_eq!(search.evaluations, evaluations);
    }

    #[test]
    fn legacy_root_and_discrepancy_labels_share_four_slots_including_active_work() {
        let p = cycle_fixture();
        let eligible = eligibility(&p);
        let search = new_search(&p, &eligible);
        let initial = cycle_state(&search);
        let label = Label {
            routes: vec![initial.routes[0].clone()],
            remaining: 1,
            forced: None,
            discrepancies: 1,
        };
        let mut queue = VecDeque::new();
        let mut stats = Stats::default();
        for _ in 0..MAX_LABELS {
            queue_label(&mut queue, label.clone(), 0, &mut stats);
        }
        assert_eq!(queue.len(), MAX_LABELS);
        let _active = queue.pop_front().unwrap();
        for _ in 0..MAX_LABELS {
            queue_label(&mut queue, label.clone(), 1, &mut stats);
            let live_states = queue.len() + 1;
            assert!(live_states <= MAX_LABELS);
        }
        assert_eq!(queue.len(), MAX_LABELS - 1);
        assert_eq!(stats.labels_queued, MAX_LABELS * 2);
        assert_eq!(stats.native_probes, 0);
        assert_eq!(stats.insertions, 0);
    }

    #[test]
    fn legacy_fallback_retries_the_charged_single_primary_instead_of_skipping_it() {
        let p = r4_seat_fixture(2., false);
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = r4_seat_state(&search);
        let mut ledger = AttemptLedger::default();
        ledger.next_primary.insert(3, 1);
        ledger.rebuild.push_back((3, 0));
        let mut stats = Stats {
            components: MAX_COMPONENTS - 1,
            ..Stats::default()
        };
        let evaluations = search.evaluations;
        assert!(run_rebuild(&mut search, &initial, &mut stats, &mut ledger).is_none());
        assert!(
            search.evaluations > evaluations,
            "rank zero must reach actual reconstruction"
        );
        assert!(stats.insertions > 0);
        assert!(stats.attempted_roots.is_empty());
        assert_eq!(stats.rebuild_retries, 1);
        assert_eq!(stats.components, MAX_COMPONENTS);
        assert!(ledger.rebuild.is_empty());
        assert_eq!(ledger.next_primary[&3], 1);
        assert!(stats.insertions <= MAX_INSERTIONS && stats.native_probes <= MAX_NATIVE_PROBES);
    }

    #[test]
    fn charged_sibling_rebuilds_fresh_at_the_component_cap_without_spending_a_new_slot() {
        let p = r4_seat_fixture(2., true);
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = r4_seat_state(&search);
        let mut ledger = AttemptLedger::default();
        ledger.next_primary.insert(4, 1);
        ledger.resume.push_back((4, 2));
        let mut stats = Stats {
            components: MAX_COMPONENTS,
            insertions: MAX_INSERTIONS - 1,
            native_probes: MAX_NATIVE_PROBES - 1,
            ..Stats::default()
        };
        let evaluations = search.evaluations;
        let result = run(&mut search, &initial, &mut stats, &mut ledger).unwrap();
        assert_eq!(result.unassigned, vec![3]);
        assert_eq!(stats.components, MAX_COMPONENTS);
        assert_eq!(
            (stats.insertions, stats.native_probes),
            (MAX_INSERTIONS, MAX_NATIVE_PROBES)
        );
        assert_eq!(search.evaluations - evaluations, 1);
        assert_eq!(stats.augment_resumes, 1);
        assert!(stats.attempted_roots.is_empty());
        assert_eq!(ledger.next_primary[&4], 1);
        assert!(ledger.resume.is_empty() && ledger.rebuild.is_empty());
        assert!(!verified(&p, &result).dispatchable);
        for owner in [0, 1] {
            assert_eq!(
                serde_json::to_vec(&result.routes[owner]).unwrap(),
                serde_json::to_vec(&initial.routes[owner]).unwrap()
            );
        }
    }

    #[test]
    fn fallback_admission_preserves_an_untried_sibling_owner_for_the_next_epoch() {
        let p = r4_seat_fixture(4., true);
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = r4_seat_state(&search);
        let mut ledger = AttemptLedger {
            rebuild: VecDeque::from([(4, 2), (3, 0)]),
            ..AttemptLedger::default()
        };
        ledger.next_primary.insert(3, 1);
        ledger.next_primary.insert(4, 1);
        // Two already nominated, independent primaries await reconstruction.
        // The empty S root completes first; P still needs a passenger release.
        let mut stats = Stats {
            components: 2,
            ..Stats::default()
        };
        let first = run_rebuild(&mut search, &initial, &mut stats, &mut ledger).unwrap();
        assert_eq!(first.unassigned, vec![3]);
        assert_eq!(ledger.resume, VecDeque::from([(3, 0)]));
        assert!(ledger.rebuild.is_empty());
        assert_eq!(stats.components, 3);
        assert_eq!(stats.rebuild_retries, 1);
        let components = stats.components;
        let insertions = stats.insertions;
        let native = stats.native_probes;
        let second = run(&mut search, &first, &mut stats, &mut ledger).unwrap();
        assert!(second.unassigned.is_empty() && verified(&p, &second).dispatchable);
        assert_eq!(stats.components, components);
        assert_eq!(stats.augment_resumes, 1);
        assert!(stats.insertions > insertions && stats.native_probes > native);
        assert_eq!(ledger.next_primary[&3], 1);
        assert!(ledger.resume.is_empty() && ledger.rebuild.is_empty());
        assert_eq!(
            serde_json::to_vec(&second.routes[2]).unwrap(),
            serde_json::to_vec(&first.routes[2]).unwrap()
        );
        assert!(stats.insertions <= MAX_INSERTIONS && stats.native_probes <= MAX_NATIVE_PROBES);
    }
    // END AUGMENTING R4 REGRESSIONS
    // BEGIN AUGMENTING R6 REGRESSIONS

    fn r6_expire_work_after_complete_native(search: &mut Search<'_>, stats: &mut Stats) {
        // Capture the actual native-work boundary, independently of primed caps.
        let deadline = Instant::now();
        stats.completed_boundary = Some((search.evaluations, deadline));
        stats.insertions = MAX_INSERTIONS;
        stats.native_probes = MAX_NATIVE_PROBES;
        search.deadline = deadline;
    }

    fn r6_expire_work_after_complete_root(search: &mut Search<'_>, stats: &mut Stats) {
        // Both real owner bases and one native root insertion have completed.
        assert_eq!(search.evaluations, 3);
        assert_eq!(
            (stats.root_inserted, stats.insertions, stats.native_probes),
            (1, 1, 3)
        );
        r6_expire_work_after_complete_native(search, stats);
    }

    fn r6_expire_phase_after_complete_root(search: &mut Search<'_>, stats: &mut Stats) {
        r6_expire_work_after_complete_root(search, stats);
        stats.phase_deadline = Some(search.deadline);
    }

    #[test]
    fn fallback_complete_root_crosses_work_deadline_before_queueing_and_uses_only_admission_reserve()
     {
        let p: Problem = serde_json::from_value(json!({
            "locations":["hub"],"resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.]],"speed_mps":1.},
            "vehicles":[
                {"id":"van","start":0,"end":0,"capacity":[1.],"fixed_start":true,"shift":{"start_s":0.,"end_s":20.}},
                {"id":"other","start":0,"end":0,"capacity":[1.],"fixed_start":true,"shift":{"start_s":0.,"end_s":20.}}
            ],
            "jobs":[{"id":"pending","allowed_vehicle_ids":["van","other"],"activities":[
                {"id":"visit","kind":"visit","load_change":[0.],"places":[
                    {"location":0,"windows":[{"start_s":1.,"end_s":1.}]}]}]}],
            "required_job_ids":["pending"],
            "config":{"time_limit_ms":8000,"parallelism":1,"max_iterations":0,
                "insertion_positions":8,"insertion_beam":32,"schedule_beam":32}
        })).unwrap();
        p.validate().unwrap();
        let immutable = serde_json::to_vec(&p).unwrap();
        let eligible = eligibility(&p);
        for expired_phase in [false, true] {
            let mut search = new_search(&p, &eligible);
            let initial = State {
                routes: vec![
                    schedule(&p, &search.net, 0, &[], None).unwrap(),
                    schedule(&p, &search.net, 1, &[], None).unwrap(),
                ],
                unassigned: vec![0],
            };
            let snapshot = serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap();
            let inventory = inventory(&search, &initial).unwrap();
            let mut n = component(&search, &initial, 0);
            n.owners.push(1);
            assert!(n.free.is_empty());
            let phase_deadline = search.deadline;
            let mut stats = Stats {
                phase_deadline: Some(phase_deadline),
                after_completed_root: Some(if expired_phase {
                    r6_expire_phase_after_complete_root
                } else {
                    r6_expire_work_after_complete_root
                }),
                ..Stats::default()
            };
            // Exercise production reconstruct, root insertion, label creation,
            // queue dispatch and admission; do not call admit_completed directly.
            let result = reconstruct(&mut search, &initial, &mut n, &inventory, &mut stats);
            assert!(
                stats.after_completed_root.is_none(),
                "the production boundary must be reached"
            );
            let (evaluations, work_deadline) = stats.completed_boundary.unwrap();
            assert_eq!(evaluations, 3);
            assert_eq!(
                search.evaluations, evaluations,
                "no optional owner probe may follow completion"
            );
            assert_eq!(search.deadline, work_deadline);
            assert_eq!(
                (stats.insertions, stats.native_probes),
                (MAX_INSERTIONS, MAX_NATIVE_PROBES)
            );
            assert!(
                search.expired(),
                "admission must restore the expired work deadline"
            );
            if expired_phase {
                assert!(result.is_none(), "caller expiry still forbids publication");
                assert_eq!(stats.completed, 0);
            } else {
                let result = result.unwrap();
                assert!(clock(phase_deadline));
                assert!(result.unassigned.is_empty() && verified(&p, &result).dispatchable);
                assert_eq!(stats.completed, 1);
            }
            assert_eq!(serde_json::to_vec(&p).unwrap(), immutable);
            assert_eq!(
                serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap(),
                snapshot
            );
        }
    }

    #[test]
    fn fallback_complete_expansion_seed_crosses_work_deadline_without_more_native_work() {
        let mut p = receiver_fixture(false);
        p.jobs[2].allowed_vehicle_ids = Some(vec!["primary".into(), "fit".into()]);
        p.vehicles[0].locked_prefix.push(LockedActivity {
            job_id: "primary-early".into(),
            activity_id: "visit".into(),
            place_index: 0,
        });
        p.vehicles[2].locked_prefix.push(LockedActivity {
            job_id: "fit-old".into(),
            activity_id: "visit".into(),
            place_index: 0,
        });
        p.validate().unwrap();
        let immutable = serde_json::to_vec(&p).unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = receiver_state(&search);
        let snapshot = serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap();
        let inventory = inventory(&search, &initial).unwrap();
        let mut n = component(&search, &initial, 2);
        assert_eq!(n.free, vec![3], "only displaced remains movable");
        let phase_deadline = search.deadline;
        let mut stats = Stats {
            insertions: MAX_INSERTIONS - 2,
            phase_deadline: Some(phase_deadline),
            after_completed_seed: Some(r6_expire_work_after_complete_native),
            ..Stats::default()
        };
        // Exercise the real failed restoration -> expand -> direct seed ->
        // queue dispatch -> admission path. Work expires after expand succeeds.
        let result = reconstruct(&mut search, &initial, &mut n, &inventory, &mut stats).unwrap();
        assert!(stats.after_completed_seed.is_none());
        let (evaluations, work_deadline) = stats.completed_boundary.unwrap();
        assert_eq!(search.evaluations, evaluations);
        assert_eq!(search.deadline, work_deadline);
        assert!(search.expired() && clock(phase_deadline));
        assert_eq!(
            (stats.insertions, stats.native_probes),
            (MAX_INSERTIONS, MAX_NATIVE_PROBES)
        );
        assert_eq!((stats.receiver_seeds, stats.completed), (1, 1));
        assert!(result.unassigned.is_empty() && verified(&p, &result).dispatchable);
        assert_eq!(serde_json::to_vec(&p).unwrap(), immutable);
        assert_eq!(
            serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap(),
            snapshot
        );
    }

    fn r6_receiver_budget_fixture() -> Problem {
        let pair = |id: &str, owners: &[&str], quantity: f64, pickup: f64, drop: f64| {
            json!({"id":id,"allowed_vehicle_ids":owners,"activities":[
                {"id":"pickup","kind":"pickup","load_change":[quantity],"places":[
                    {"location":0,"windows":[{"start_s":pickup,"end_s":pickup}]}]},
                {"id":"drop","kind":"delivery","load_change":[-quantity],"places":[
                    {"location":0,"windows":[{"start_s":drop,"end_s":drop}]}]}
            ]})
        };
        serde_json::from_value(json!({
            "locations":["hub"],"resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.]],"speed_mps":1.},
            "vehicles":[
                {"id":"P","start":0,"end":0,"capacity":[4.],"fixed_start":true,"shift":{"start_s":0.,"end_s":100.}},
                {"id":"R1","start":0,"end":0,"capacity":[4.],"fixed_start":true,"shift":{"start_s":0.,"end_s":100.}},
                {"id":"R2","start":0,"end":0,"capacity":[4.],"fixed_start":true,"shift":{"start_s":0.,"end_s":100.}}
            ],
            "jobs":[pair("A", &["P","R1"], 2., 10., 70.),
                pair("B", &["P","R2"], 2., 10., 70.),
                pair("U", &["R1"], 2., 10., 70.),
                pair("V", &["R2"], 2., 10., 70.),
                pair("root", &["P"], 4., 0., 80.)],
            "required_job_ids":["A","B","U","V","root"],
            "config":{"time_limit_ms":8000,"parallelism":1,"max_iterations":0,
                "insertion_positions":8,"insertion_beam":32,"schedule_beam":32}
        })).unwrap()
    }

    #[test]
    fn receiver_preflights_share_one_cumulative_ceiling_across_debts_resumes_and_fallback() {
        let p = r6_receiver_budget_fixture();
        p.validate().unwrap();
        let immutable = serde_json::to_vec(&p).unwrap();
        let eligible = eligibility(&p);
        let mut search = new_search(&p, &eligible);
        let initial = State {
            routes: vec![
                schedule(
                    &p,
                    &search.net,
                    0,
                    &r4_refs(&[(0, 0), (1, 0), (0, 1), (1, 1)]),
                    None,
                )
                .unwrap(),
                schedule(&p, &search.net, 1, &r4_refs(&[(2, 0), (2, 1)]), None).unwrap(),
                schedule(&p, &search.net, 2, &r4_refs(&[(3, 0), (3, 1)]), None).unwrap(),
            ],
            unassigned: vec![4],
        };
        assert!(!verified(&p, &initial).dispatchable);
        let snapshot = serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap();
        let inventory = inventory(&search, &initial).unwrap();
        let mut frame = AugmentFrame::new(component(&search, &initial, 4), &initial, 0);
        // This is the physically scheduled whole-release seed: P holds root,
        // A and B are exact outstanding debts, and U/V remain on real receivers.
        frame.routes[0] = schedule(&p, &search.net, 0, &r4_refs(&[(4, 0), (4, 1)]), None).unwrap();
        frame.debt = VecDeque::from([0, 1]);
        frame.discrepancies = 1;
        frame.revision = 1;
        r4_assert_frame(&search, &initial, &inventory, &frame);
        let deadline = search.deadline;
        let mut stats = Stats {
            receiver_preflights: MAX_RECEIVER_PREFLIGHTS - 1,
            ..Stats::default()
        };
        let mut resumed_preflight = false;
        let mut reached_second_debt_boundary = false;
        for _ in 0..128 {
            let used_preflights = stats.receiver_preflights;
            let evaluations = search.evaluations;
            let resuming = frame.cursor.as_ref().is_some_and(|cursor| {
                cursor.operation.is_some() && cursor.preflighted.contains(&1)
            });
            assert!(matches!(
                augment_step(&mut search, &initial, &inventory, &mut frame, 0, &mut stats),
                AugmentStep::Pending
            ));
            assert!(search.evaluations - evaluations <= 1);
            assert!(stats.receiver_preflights <= MAX_RECEIVER_PREFLIGHTS);
            if resuming {
                resumed_preflight = true;
                assert_eq!(
                    stats.receiver_preflights, used_preflights,
                    "a sequence resume is not another preflight"
                );
            }
            r4_assert_frame(&search, &initial, &inventory, &frame);
            if frame.debt == [1]
                && frame.cursor.as_ref().is_some_and(|cursor| {
                    cursor.phase == 0
                        && cursor.owner_index == 0
                        && cursor.release_index == 1
                        && cursor.operation.is_none()
                })
            {
                reached_second_debt_boundary = true;
                break;
            }
        }
        assert!(
            resumed_preflight,
            "R1 must resume its charged native sequence cursor"
        );
        assert!(reached_second_debt_boundary);
        assert_eq!(stats.receiver_preflights, MAX_RECEIVER_PREFLIGHTS);
        assert_eq!(frame.n.owners, vec![0, 1]);
        assert_eq!(frame.debt, VecDeque::from([1]));
        let evaluations = search.evaluations;
        let work = (stats.insertions, stats.native_probes);
        // B needs outside receiver R2, but A consumed the last shared slot.
        assert!(matches!(
            augment_step(&mut search, &initial, &inventory, &mut frame, 0, &mut stats),
            AugmentStep::Exhausted
        ));
        assert_eq!(stats.receiver_preflights, MAX_RECEIVER_PREFLIGHTS);
        assert_eq!(search.evaluations, evaluations);
        assert_eq!((stats.insertions, stats.native_probes), work);
        assert_eq!(search.deadline, deadline);
        assert_eq!(stats.completed, 0);

        let index = frame.n.free.iter().position(|job| *job == 1).unwrap();
        let failure = Failure {
            job: 1,
            label: Label {
                routes: frame.routes.clone(),
                remaining: 1_u64 << index,
                forced: None,
                discrepancies: frame.discrepancies,
            },
        };
        let mut fallback_component = frame.n.clone();
        // Actual fallback expansion uses the very same exhausted Stats ledger.
        let expansion = expand(
            &mut search,
            &initial,
            &mut fallback_component,
            &inventory,
            &failure,
            deadline,
            &mut stats,
        )
        .unwrap();
        assert!(matches!(
            expansion,
            Expansion::Added {
                base: None,
                seed: None
            }
        ));
        assert_eq!(fallback_component.owners, vec![0, 1, 2]);
        assert!(
            fallback_component.free.contains(&3),
            "unknown R2 nomination must retain V's whole inventory"
        );
        assert_eq!(stats.receiver_preflights, MAX_RECEIVER_PREFLIGHTS);
        assert_eq!(search.evaluations, evaluations);
        assert_eq!((stats.insertions, stats.native_probes), work);
        assert_eq!(search.deadline, deadline);
        assert_eq!(stats.completed, 0);

        // Epoch changes discard contexts, never the cumulative phase ledger.
        // Rebuild a new frame from the actual incumbent and drive owned-P
        // probes normally before reaching its first outside receiver.
        let mut fresh = AugmentFrame::new(component(&search, &initial, 4), &initial, 1);
        fresh.routes[0] = schedule(&p, &search.net, 0, &r4_refs(&[(4, 0), (4, 1)]), None).unwrap();
        fresh.debt = VecDeque::from([0, 1]);
        fresh.discrepancies = 1;
        fresh.revision = 1;
        let mut reached_fresh_boundary = false;
        for _ in 0..128 {
            assert!(matches!(
                augment_step(&mut search, &initial, &inventory, &mut fresh, 1, &mut stats),
                AugmentStep::Pending
            ));
            assert_eq!(stats.receiver_preflights, MAX_RECEIVER_PREFLIGHTS);
            r4_assert_frame(&search, &initial, &inventory, &fresh);
            if fresh.cursor.as_ref().is_some_and(|cursor| {
                cursor.phase == 0
                    && cursor.owner_index == 0
                    && cursor.release_index == 1
                    && cursor.operation.is_none()
            }) {
                reached_fresh_boundary = true;
                break;
            }
        }
        assert!(reached_fresh_boundary);
        let evaluations = search.evaluations;
        let work = (stats.insertions, stats.native_probes);
        assert!(matches!(
            augment_step(&mut search, &initial, &inventory, &mut fresh, 1, &mut stats),
            AugmentStep::Exhausted
        ));
        assert_eq!(stats.receiver_preflights, MAX_RECEIVER_PREFLIGHTS);
        assert_eq!(search.evaluations, evaluations);
        assert_eq!((stats.insertions, stats.native_probes), work);
        assert_eq!(search.deadline, deadline);
        assert_eq!(stats.completed, 0);
        assert_eq!(serde_json::to_vec(&p).unwrap(), immutable);
        assert_eq!(
            serde_json::to_vec(&(&initial.routes, &initial.unassigned)).unwrap(),
            snapshot
        );
    }
    // END AUGMENTING R6 REGRESSIONS
}
