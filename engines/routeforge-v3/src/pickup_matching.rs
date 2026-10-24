//! Sparse matching proposes joint pickup blocks; rich scheduling remains the
//! admission authority. Unmatched and unsupported vertices keep their fallback.
use super::{Block, Search, block, first_start, intersection, pairable, passenger_group};
use crate::model::{EPS, StopRef};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::time::Instant;

const MAX_SCANNED_MATES: usize = 1024;
const MAX_NOMINATED_MATES: usize = 32;

/// Matching nomination retains the greedy fallback's cargo, passenger, owner
/// and multidimensional-load checks. The fallback itself remains unchanged.
pub(super) fn join(search: &Search<'_>, blocks: &[Block], a: usize, b: usize) -> Option<Block> {
    let (x, y) = (&blocks[a], &blocks[b]);
    if !pairable(search, x, y) {
        return None;
    }
    let mut owners = intersection(&x.owners, &y.owners);
    let (x_job, y_job) = (&search.p.jobs[x.jobs[0]], &search.p.jobs[y.jobs[0]]);
    let mixed_cargo = x_job
        .cargo
        .as_ref()
        .zip(y_job.cargo.as_ref())
        .is_some_and(|(a, b)| a.class_id != b.class_id);
    let mixed_passengers = passenger_group(search.p, x_job)
        .zip(passenger_group(search.p, y_job))
        .is_some_and(|(a, b)| a != b);
    owners.retain(|&owner| {
        let vehicle = &search.p.vehicles[owner];
        !(mixed_cargo
            && vehicle
                .cargo
                .as_ref()
                .is_some_and(|cargo| cargo.no_mixed_classes)
            || mixed_passengers && vehicle.no_mixed_passengers)
    });
    if owners.is_empty() {
        return None;
    }
    let time =
        |stop: &StopRef| first_start(&search.p.jobs[stop.job].activities[stop.activity].places[0]);
    let mut pickups = [x.stops[0], y.stops[0]];
    let mut drops = [x.stops[1], y.stops[1]];
    pickups.sort_by(|a, b| time(a).total_cmp(&time(b)));
    drops.sort_by(|a, b| time(a).total_cmp(&time(b)));
    let mut joined = block(
        search,
        pickups.into_iter().chain(drops).collect(),
        vec![x.jobs[0], y.jobs[0]],
        owners,
    )?;
    joined.children = vec![a, b];
    Some(joined)
}

#[derive(Clone, Copy)]
struct Edge {
    other: usize,
    lost_continuations: usize,
    owner_flexibility_lost: usize,
    terminal_continuation: bool,
    distance: f64,
}

impl Edge {
    fn compare(&self, other: &Self) -> std::cmp::Ordering {
        self.lost_continuations
            .cmp(&other.lost_continuations)
            .then(
                self.owner_flexibility_lost
                    .cmp(&other.owner_flexibility_lost),
            )
            .then(other.terminal_continuation.cmp(&self.terminal_continuation))
            .then(self.distance.total_cmp(&other.distance))
            .then(self.other.cmp(&other.other))
    }
}

/// Base travel and the union of all place windows screen nominations only.
/// Base travel is not a universal lower bound when a condition can speed up
/// travel. Screened-out pairs keep the ordinary fallback; no job is declared
/// infeasible, and neither this screen nor a passing pair certifies a route.
fn windows_reachable(search: &Search<'_>, joined: &Block) -> bool {
    let mut clock = f64::NEG_INFINITY;
    let mut previous = None;
    for stop in &joined.stops {
        let place = &search.p.jobs[stop.job].activities[stop.activity].places[0];
        if let Some(from) = previous {
            let Some((_, duration)) = search.net.base(from, place.location) else {
                return false;
            };
            clock += duration;
        }
        let next = place
            .windows
            .iter()
            .filter_map(|window| {
                let start = clock.max(window.start_s);
                (start <= window.end_s + EPS).then_some(start)
            })
            .min_by(f64::total_cmp);
        let Some(start) = next else { return false };
        clock = start + place.service_s;
        previous = Some(place.location);
    }
    true
}

/// Atomic breadth-first augmentation avoids a recursion depth proportional to
/// a large component. Deadline expiry before discovery changes no matching.
fn augment(
    start: usize,
    edges: &[Vec<Edge>],
    mate: &mut [Option<usize>],
    deadline: Instant,
) -> bool {
    let mut previous_right = vec![None; edges.len()];
    let mut seen_left = vec![false; edges.len()];
    let mut queue = VecDeque::from([start]);
    seen_left[start] = true;
    while let Some(left) = queue.pop_front() {
        if Instant::now() >= deadline {
            return false;
        }
        for edge in &edges[left] {
            if Instant::now() >= deadline {
                return false;
            }
            let right = edge.other;
            if previous_right[right].is_some() {
                continue;
            }
            previous_right[right] = Some(left);
            if let Some(next) = mate[right] {
                if !seen_left[next] {
                    seen_left[next] = true;
                    queue.push_back(next);
                }
            } else {
                // Commit a complete alternating path without stopping halfway.
                let mut cursor = right;
                loop {
                    let predecessor = previous_right[cursor].expect("discovered augmenting path");
                    let displaced = mate[predecessor];
                    mate[predecessor] = Some(cursor);
                    mate[cursor] = Some(predecessor);
                    let Some(previous) = displaced else { break };
                    cursor = previous;
                }
                return true;
            }
        }
    }
    false
}

fn nominated_pairs(edges: &[Vec<Edge>], deadline: Instant) -> Vec<(usize, usize)> {
    // Cost improvement has a shared sub-budget. Its expiry retains the already
    // completed ordinary matching and time for the remaining components.
    let now = Instant::now();
    let cost_deadline = now + deadline.saturating_duration_since(now) / 8;
    let mut color = vec![None; edges.len()];
    let mut mate = vec![None; edges.len()];
    for root in 0..edges.len() {
        if Instant::now() >= deadline {
            break;
        }
        if color[root].is_some() || edges[root].is_empty() {
            continue;
        }
        let mut component = Vec::new();
        let mut queue = VecDeque::from([root]);
        let mut bipartite = true;
        color[root] = Some(false);
        while let Some(node) = queue.pop_front() {
            if Instant::now() >= deadline {
                // This unfinished component has no committed pairs. Prior
                // completed components remain valid; untouched jobs fall back.
                return mate
                    .iter()
                    .enumerate()
                    .filter_map(|(a, b)| b.filter(|&b| a < b).map(|b| (a, b)))
                    .collect();
            }
            component.push(node);
            let side = color[node].expect("queued vertex is colored");
            for edge in &edges[node] {
                match color[edge.other] {
                    Some(other) if other == side => bipartite = false,
                    Some(_) => {}
                    None => {
                        color[edge.other] = Some(!side);
                        queue.push_back(edge.other);
                    }
                }
            }
        }
        if !bipartite {
            // No general-graph/blossom claim: the whole odd component is left
            // for the ordinary greedy constructor, with all jobs accounted.
            continue;
        }
        let mut left: Vec<_> = component
            .iter()
            .copied()
            .filter(|&node| color[node] == Some(false))
            .collect();
        left.sort_by_key(|&node| (edges[node].len(), node));
        for node in left {
            if Instant::now() >= deadline {
                break;
            }
            if mate[node].is_none() {
                augment(node, edges, &mut mate, deadline);
            }
        }
        if Instant::now() < cost_deadline {
            let target = component
                .iter()
                .filter(|&&node| mate[node].is_some_and(|other| node < other))
                .count();
            if let Some(pairs) =
                min_cost_component(&component, &color, edges, target, cost_deadline)
            {
                // Cost trials never mutate the completed baseline matching.
                // Publish only a full replacement with identical cardinality.
                if Instant::now() < cost_deadline {
                    for &node in &component {
                        mate[node] = None
                    }
                    for (a, b) in pairs {
                        mate[a] = Some(b);
                        mate[b] = Some(a);
                    }
                }
            }
        }
    }
    mate.iter()
        .enumerate()
        .filter_map(|(a, b)| b.filter(|&b| a < b).map(|b| (a, b)))
        .collect()
}

#[derive(Clone, Copy)]
struct CostArc {
    to: usize,
    reverse: usize,
    available: bool,
    cost: i128,
}

fn add_cost_arc(graph: &mut [Vec<CostArc>], from: usize, to: usize, cost: i128) -> usize {
    let forward = graph[from].len();
    let reverse = graph[to].len();
    graph[from].push(CostArc {
        to,
        reverse,
        available: true,
        cost,
    });
    graph[to].push(CostArc {
        to: from,
        reverse: forward,
        available: false,
        cost: -cost,
    });
    forward
}

#[derive(Eq, PartialEq)]
struct CostQueue {
    cost: i128,
    node: usize,
}

impl Ord for CostQueue {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost).then(other.node.cmp(&self.node))
    }
}

impl PartialOrd for CostQueue {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn distance_mm(distance: f64) -> Option<i128> {
    let scaled = (distance * 1000.).round();
    (distance >= 0. && scaled.is_finite() && scaled < i128::MAX as f64).then_some(scaled as i128)
}

/// Successive shortest augmentations with integer potentials. target must be
/// the cardinality of the already completed ordinary component matching.
/// Some returns that exact cardinality at minimum composite cost; None leaves
/// the caller's original matching untouched. It is not a route-feasibility test.
fn min_cost_component(
    component: &[usize],
    color: &[Option<bool>],
    edges: &[Vec<Edge>],
    target: usize,
    deadline: Instant,
) -> Option<Vec<(usize, usize)>> {
    if Instant::now() >= deadline || color.len() != edges.len() {
        return None;
    }
    if target == 0 {
        return Some(Vec::new());
    }
    let mut local = vec![None; edges.len()];
    for (rank, &node) in component.iter().enumerate() {
        if Instant::now() >= deadline {
            return None;
        }
        if node >= local.len() || local[node].is_some() || color[node].is_none() {
            return None;
        }
        local[node] = Some(rank);
    }
    let mut max_distance = 0;
    let mut max_flexibility = 0i128;
    for &node in component {
        if color[node] != Some(false) {
            continue;
        }
        for edge in &edges[node] {
            if Instant::now() >= deadline {
                return None;
            }
            max_distance = max_distance.max(distance_mm(edge.distance)?);
            max_flexibility =
                max_flexibility.max(i128::try_from(edge.owner_flexibility_lost).ok()?);
        }
    }
    // For fixed target cardinality, these checked weights implement the exact
    // lexicographic priorities: total lost continuations, lost owner flexibility,
    // missing terminal continuations, then millimetre-quantized distance.
    let target_cost = i128::try_from(target).ok()?;
    let terminal_weight = max_distance.checked_mul(target_cost)?.checked_add(1)?;
    let flexibility_weight = terminal_weight.checked_mul(target_cost.checked_add(1)?)?;
    let lost_weight = flexibility_weight
        .checked_mul(max_flexibility.checked_mul(target_cost)?.checked_add(1)?)?;
    let source = component.len();
    let sink = source + 1;
    let mut graph = vec![Vec::new(); sink + 1];
    let mut originals = Vec::new();
    for &node in component {
        if Instant::now() >= deadline {
            return None;
        }
        let from = local[node]?;
        if color[node] == Some(false) {
            add_cost_arc(&mut graph, source, from, 0);
            for edge in &edges[node] {
                if Instant::now() >= deadline {
                    return None;
                }
                if edge.other >= local.len() || color[edge.other] != Some(true) {
                    return None;
                }
                let to = local[edge.other]?;
                let lost = i128::try_from(edge.lost_continuations).ok()?;
                let terminal = if edge.terminal_continuation {
                    0
                } else {
                    terminal_weight
                };
                let cost = lost
                    .checked_mul(lost_weight)?
                    .checked_add(
                        i128::try_from(edge.owner_flexibility_lost)
                            .ok()?
                            .checked_mul(flexibility_weight)?,
                    )?
                    .checked_add(terminal)?
                    .checked_add(distance_mm(edge.distance)?)?;
                let arc = add_cost_arc(&mut graph, from, to, cost);
                originals.push((from, arc, node, edge.other));
            }
        } else {
            add_cost_arc(&mut graph, from, sink, 0);
        }
    }
    let mut potential = vec![0i128; graph.len()];
    for _ in 0..target {
        if Instant::now() >= deadline {
            return None;
        }
        let mut distance = vec![None; graph.len()];
        let mut previous = vec![None; graph.len()];
        let mut queue = BinaryHeap::new();
        distance[source] = Some(0i128);
        queue.push(CostQueue {
            cost: 0,
            node: source,
        });
        while let Some(CostQueue { cost, node }) = queue.pop() {
            if Instant::now() >= deadline {
                return None;
            }
            if distance[node] != Some(cost) {
                continue;
            }
            for (index, arc) in graph[node].iter().enumerate() {
                if Instant::now() >= deadline {
                    return None;
                }
                if !arc.available {
                    continue;
                }
                let reduced = arc
                    .cost
                    .checked_add(potential[node])?
                    .checked_sub(potential[arc.to])?;
                if reduced < 0 {
                    return None;
                }
                let candidate = cost.checked_add(reduced)?;
                if distance[arc.to].is_none_or(|old| candidate < old) {
                    distance[arc.to] = Some(candidate);
                    previous[arc.to] = Some((node, index));
                    queue.push(CostQueue {
                        cost: candidate,
                        node: arc.to,
                    });
                }
            }
        }
        distance[sink]?;
        for (node, value) in distance.iter().enumerate() {
            if let Some(value) = value {
                potential[node] = potential[node].checked_add(*value)?
            }
        }
        // A complete augmentation is internal to this trial. The caller never
        // sees a partially improved matching if a later search is interrupted.
        let mut to = sink;
        while to != source {
            let (from, arc) = previous[to]?;
            let reverse = graph[from][arc].reverse;
            graph[from][arc].available = false;
            graph[to][reverse].available = true;
            to = from;
        }
    }
    if Instant::now() >= deadline {
        return None;
    }
    let mut pairs: Vec<_> = originals
        .into_iter()
        .filter_map(|(from, arc, a, b)| {
            (!graph[from][arc].available).then_some((a.min(b), a.max(b)))
        })
        .collect();
    pairs.sort_unstable();
    if pairs.len() != target || Instant::now() >= deadline {
        return None;
    }
    Some(pairs)
}

#[cfg(test)]
mod cost_tests {
    use super::*;
    use std::time::Duration;

    fn graph(spec: &[(usize, usize, usize, bool, f64)]) -> Vec<Vec<Edge>> {
        let mut edges = vec![Vec::new(); 4];
        for &(a, b, lost, terminal, distance) in spec {
            let edge = Edge {
                other: b,
                lost_continuations: lost,
                owner_flexibility_lost: 0,
                terminal_continuation: terminal,
                distance,
            };
            edges[a].push(edge);
            edges[b].push(Edge { other: a, ..edge });
        }
        edges
    }

    #[test]
    fn total_distance_improves_without_reducing_maximum_cardinality() {
        let edges = graph(&[
            (0, 2, 0, true, 1.),
            (0, 3, 0, true, 2.),
            (1, 2, 0, true, 2.),
            (1, 3, 0, true, 100.),
        ]);
        let colors = [Some(false), Some(false), Some(true), Some(true)];
        assert_eq!(
            min_cost_component(
                &[0, 1, 2, 3],
                &colors,
                &edges,
                2,
                Instant::now() + Duration::from_secs(1)
            ),
            Some(vec![(0, 3), (1, 2)])
        );
    }

    #[test]
    fn preserving_continuations_precedes_distance_in_total_objective() {
        // Both adjacency lists already prefer C. Ordinary BFS takes A-C,
        // then the one-edge B-D augmentation, losing two continuations.
        // Replacing A-C by A-D lets B-C lose only one in total.
        let edges = graph(&[
            (0, 2, 0, true, 1.),
            (0, 3, 1, true, 1.),
            (1, 2, 0, true, 1.),
            (1, 3, 2, true, 1.),
        ]);
        let colors = [Some(false), Some(false), Some(true), Some(true)];
        let mut baseline = vec![None; 4];
        let deadline = Instant::now() + Duration::from_secs(1);
        assert!(augment(0, &edges, &mut baseline, deadline));
        assert!(augment(1, &edges, &mut baseline, deadline));
        assert_eq!(baseline, vec![Some(2), Some(3), Some(0), Some(1)]);
        assert_eq!(
            min_cost_component(&[0, 1, 2, 3], &colors, &edges, 2, deadline),
            Some(vec![(0, 3), (1, 2)])
        );
    }

    #[test]
    fn terminal_continuations_are_optimized_after_total_lost_continuations() {
        let edges = graph(&[
            (0, 2, 0, true, 1.),
            (0, 3, 0, true, 100.),
            (1, 2, 0, true, 100.),
            (1, 3, 0, false, 1.),
        ]);
        let colors = [Some(false), Some(false), Some(true), Some(true)];
        assert_eq!(
            min_cost_component(
                &[0, 1, 2, 3],
                &colors,
                &edges,
                2,
                Instant::now() + Duration::from_secs(1)
            ),
            Some(vec![(0, 3), (1, 2)])
        );
    }

    #[test]
    fn broad_jobs_keep_their_ordinary_fleet_instead_of_spending_specialized_slots() {
        // A/C need the dedicated compartment; B/D can use ordinary refrigerated
        // trucks too. Cross pairs are geometrically cheaper but restrict B/D.
        let mut edges = graph(&[
            (0, 2, 0, false, 100.),
            (0, 3, 0, true, 1.),
            (1, 2, 0, true, 1.),
            (1, 3, 0, false, 100.),
        ]);
        for (node, adjacency) in edges.iter_mut().enumerate() {
            for edge in adjacency {
                edge.owner_flexibility_lost = usize::from(node % 2 != edge.other % 2);
            }
        }
        let colors = [Some(false), Some(false), Some(true), Some(true)];
        assert_eq!(
            min_cost_component(
                &[0, 1, 2, 3],
                &colors,
                &edges,
                2,
                Instant::now() + Duration::from_secs(1)
            ),
            Some(vec![(0, 2), (1, 3)])
        );
    }

    #[test]
    fn continuation_loss_still_precedes_total_owner_flexibility() {
        let mut edges = graph(&[
            (0, 2, 1, true, 1.),
            (0, 3, 0, true, 100.),
            (1, 2, 0, true, 100.),
            (1, 3, 0, true, 1.),
        ]);
        for (node, adjacency) in edges.iter_mut().enumerate() {
            for edge in adjacency {
                edge.owner_flexibility_lost = if node % 2 != edge.other % 2 { 100 } else { 0 };
            }
        }
        let colors = [Some(false), Some(false), Some(true), Some(true)];
        assert_eq!(
            min_cost_component(
                &[0, 1, 2, 3],
                &colors,
                &edges,
                2,
                Instant::now() + Duration::from_secs(1)
            ),
            Some(vec![(0, 3), (1, 2)])
        );
    }

    #[test]
    fn interrupted_cost_trial_returns_unknown_without_changing_original_edges() {
        let edges = graph(&[(0, 2, 0, true, 1.), (1, 3, 0, true, 1.)]);
        let colors = [Some(false), Some(false), Some(true), Some(true)];
        assert!(min_cost_component(&[0, 1, 2, 3], &colors, &edges, 2, Instant::now()).is_none());
        assert_eq!(edges[0][0].other, 2);
        assert_eq!(edges[1][0].other, 3);
    }
}

/// Returns original-singleton usage plus appended matched blocks. An edge is
/// only a proposal, never a new ownership restriction or infeasibility fact.
pub(super) fn select(search: &Search<'_>, blocks: &mut Vec<Block>) -> (Vec<bool>, Vec<usize>) {
    let count = blocks.len();
    let mut used = vec![false; count];
    let mut selected = Vec::new();
    if search.expired() {
        return (used, selected);
    }
    let mut starts = HashMap::<usize, Vec<usize>>::new();
    for (index, block) in blocks.iter().enumerate() {
        starts.entry(block.entry).or_default().push(index);
    }
    for candidates in starts.values_mut() {
        candidates.sort_by(|&a, &b| blocks[a].start.total_cmp(&blocks[b].start).then(a.cmp(&b)));
    }
    let depots: HashSet<_> = search
        .p
        .vehicles
        .iter()
        .flat_map(|v| [v.start, v.end])
        .collect();
    let continuation: Vec<_> = blocks
        .iter()
        .map(|block| {
            if depots.contains(&block.exit) {
                return false;
            }
            starts.get(&block.exit).is_some_and(|candidates| {
                let begin = candidates.partition_point(|&b| blocks[b].start + EPS < block.finish);
                candidates
                    .get(begin)
                    .is_some_and(|&b| (blocks[b].start - block.finish).abs() <= EPS)
            })
        })
        .collect();
    let mut edges = vec![Vec::new(); count];
    let mut nominated = HashSet::new();
    for a in 0..count {
        if search.expired() {
            break;
        }
        if blocks[a].stops.len() != 2 {
            continue;
        }
        let first = blocks[a].stops[0];
        let service = search.p.jobs[first.job].activities[first.activity].places[0].service_s;
        let target = blocks[a].start + service;
        let candidates = &starts[&blocks[a].entry];
        let begin = candidates.partition_point(|&b| blocks[b].start + EPS < target);
        let mut proposals = Vec::new();
        for &b in candidates
            .iter()
            .skip(begin)
            .take_while(|&&b| blocks[b].start <= target + EPS)
            .take(MAX_SCANNED_MATES)
        {
            if search.expired() {
                break;
            }
            if a == b {
                continue;
            }
            let Some(joined) = join(search, blocks, a, b) else {
                continue;
            };
            if !windows_reachable(search, &joined) {
                continue;
            }
            let keeps_endpoint = |child: usize| {
                blocks[child].exit == joined.exit
                    && (blocks[child].finish - joined.finish).abs() <= EPS
            };
            let lost_continuations = [a, b]
                .into_iter()
                .filter(|&child| continuation[child] && !keeps_endpoint(child))
                .count();
            let terminal_continuation = [a, b]
                .into_iter()
                .any(|child| continuation[child] && keeps_endpoint(child));
            proposals.push(Edge {
                other: b,
                lost_continuations,
                // Bundling a broad job with a scarce one can spend a restricted
                // vehicle slot unnecessarily. This is an additive nomination
                // proxy only; every genuine common owner remains eligible.
                owner_flexibility_lost: blocks[a].owners.len() + blocks[b].owners.len()
                    - 2 * joined.owners.len(),
                terminal_continuation,
                distance: joined.distance,
            });
        }
        proposals.sort_by(Edge::compare);
        for edge in proposals.into_iter().take(MAX_NOMINATED_MATES) {
            let b = edge.other;
            if nominated.insert((a.min(b), a.max(b))) {
                edges[a].push(edge);
                edges[b].push(Edge { other: a, ..edge });
            }
        }
    }
    for adjacency in &mut edges {
        adjacency.sort_by(Edge::compare)
    }
    for (a, b) in nominated_pairs(&edges, search.deadline) {
        if search.expired() {
            break;
        }
        // Rebuild rather than storing O(E * owners) copies of proposed blocks.
        if let Some(joined) = join(search, blocks, a, b) {
            used[a] = true;
            used[b] = true;
            selected.push(blocks.len());
            blocks.push(joined);
        }
    }
    (used, selected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{model::Problem, solver::Rng, travel::Network};
    use serde_json::json;
    use std::time::Duration;

    fn graph(count: usize, pairs: &[(usize, usize)]) -> Vec<Vec<Edge>> {
        let mut graph = vec![Vec::new(); count];
        for &(a, b) in pairs {
            let edge = Edge {
                other: b,
                lost_continuations: 0,
                owner_flexibility_lost: 0,
                terminal_continuation: false,
                distance: 1.,
            };
            graph[a].push(edge);
            graph[b].push(Edge { other: a, ..edge });
        }
        graph
    }

    #[test]
    fn global_pairs_do_not_steal_the_only_mate_of_another_pickup() {
        // Greedy A-C leaves B unmatched; A-D and B-C cover all four vertices.
        let pairs = nominated_pairs(
            &graph(4, &[(0, 2), (0, 3), (1, 2)]),
            Instant::now() + Duration::from_secs(1),
        );
        assert_eq!(pairs, vec![(0, 3), (1, 2)]);
    }

    #[test]
    fn alternating_path_reassigns_an_already_committed_pickup_pair() {
        let edges = graph(4, &[(0, 2), (0, 3), (1, 2)]);
        let mut mate = vec![None; 4];
        let deadline = Instant::now() + Duration::from_secs(1);
        assert!(augment(0, &edges, &mut mate, deadline));
        assert_eq!(mate[0], Some(2));
        assert!(augment(1, &edges, &mut mate, deadline));
        assert_eq!(mate, vec![Some(3), Some(2), Some(1), Some(0)]);
    }

    #[test]
    fn odd_component_keeps_every_vertex_for_fallback() {
        let pairs = nominated_pairs(
            &graph(5, &[(0, 1), (1, 2), (2, 0), (3, 4)]),
            Instant::now() + Duration::from_secs(1),
        );
        assert_eq!(pairs, vec![(3, 4)]);
        let used: HashSet<_> = pairs.iter().flat_map(|&(a, b)| [a, b]).collect();
        assert!((0..3).all(|vertex| !used.contains(&vertex)));
    }

    #[test]
    fn expired_matching_leaves_every_vertex_for_fallback() {
        assert!(nominated_pairs(&graph(4, &[(0, 2), (0, 3), (1, 2)]), Instant::now()).is_empty());
    }

    #[test]
    fn completed_augmentations_remain_disjoint_and_do_not_drop_isolated_vertices() {
        let edges = graph(7, &[(0, 3), (0, 4), (1, 3), (2, 4), (2, 5)]);
        let pairs = nominated_pairs(&edges, Instant::now() + Duration::from_secs(1));
        let used: HashSet<_> = pairs.iter().flat_map(|&(a, b)| [a, b]).collect();
        assert_eq!(pairs.len(), 3);
        assert_eq!(used.len(), 6);
        assert!(!used.contains(&6));
    }

    fn mixed_problem() -> Problem {
        serde_json::from_value(json!({
            "locations":["depot","food","parcel"],"resources":["kg","seats"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.],[2.,0.]],"speed_mps":1.},
            "vehicles":[
                {"id":"cold","start":0,"end":0,"capacity":[2.,2.],"shift":{"start_s":0.,"end_s":20.},"cargo":{"equipment":["fridge"]}},
                {"id":"plain","start":0,"end":0,"capacity":[2.,2.],"shift":{"start_s":0.,"end_s":20.}}
            ],
            "cargo_policy":{"classes":["food","parcel"]},
            "jobs":[
                {"id":"food","cargo":{"class_id":"food","resource":"kg","required_equipment":["fridge"]},"activities":[
                    {"id":"pickup","kind":"pickup","load_change":[1.,0.],"places":[{"location":0,"service_s":1.,"windows":[{"start_s":0.,"end_s":4.}]}]},
                    {"id":"drop","kind":"delivery","load_change":[-1.,0.],"places":[{"location":1,"service_s":1.,"windows":[{"start_s":3.,"end_s":8.}]}]}
                ]},
                {"id":"parcel","cargo":{"class_id":"parcel","resource":"kg"},"activities":[
                    {"id":"pickup","kind":"pickup","load_change":[1.,0.],"places":[{"location":0,"service_s":1.,"windows":[{"start_s":1.,"end_s":5.}]}]},
                    {"id":"drop","kind":"delivery","load_change":[-1.,0.],"places":[{"location":2,"service_s":1.,"windows":[{"start_s":5.,"end_s":10.}]}]}
                ]}
            ]
        })).unwrap()
    }

    fn selected_fixture(p: &Problem) -> (Vec<Block>, Vec<bool>, Vec<usize>) {
        let eligible = crate::solver::eligibility(p);
        let search = Search {
            p,
            net: Network::new(p),
            deadline: Instant::now() + Duration::from_secs(1),
            evaluations: 0,
            granular_evaluations: 0,
            rich_scheduled: 0,
            rich_accepted: 0,
            suffix_evaluations: 0,
            suffix_improvements: 0,
            eligible: &eligible,
            protected: vec![false; p.jobs.len()],
            frozen: vec![false; p.jobs.len()],
            order_variant: 0,
            fast_mode: false,
            rng: Rng(p.config.seed),
        };
        let mut blocks: Vec<_> = (0..p.jobs.len())
            .filter_map(|job| {
                block(
                    &search,
                    vec![StopRef { job, activity: 0 }, StopRef { job, activity: 1 }],
                    vec![job],
                    eligible[job].to_vec(),
                )
            })
            .collect();
        let (used, selected) = select(&search, &mut blocks);
        (blocks, used, selected)
    }

    #[test]
    fn compatible_cargo_keeps_equipment_owners_and_capacity_without_forcing_nonmixing() {
        let p = mixed_problem();
        let (blocks, used, selected) = selected_fixture(&p);
        assert_eq!(used, vec![true, true]);
        assert_eq!(selected.len(), 1);
        assert_eq!(blocks[selected[0]].owners, vec![0]);
        assert_eq!(blocks[selected[0]].jobs, vec![0, 1]);
        assert_eq!(blocks[selected[0]].children, vec![0, 1]);

        let mut incompatible = p.clone();
        incompatible
            .cargo_policy
            .incompatible_pairs
            .push(["food".into(), "parcel".into()]);
        assert!(selected_fixture(&incompatible).2.is_empty());
        let mut nonmixed = p.clone();
        nonmixed.vehicles[0]
            .cargo
            .as_mut()
            .unwrap()
            .no_mixed_classes = true;
        assert!(selected_fixture(&nonmixed).2.is_empty());
        let mut smaller = p;
        smaller.vehicles[0].capacity[0] = 1.;
        assert!(selected_fixture(&smaller).2.is_empty());
    }
}
