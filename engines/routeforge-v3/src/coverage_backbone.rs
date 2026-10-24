//! Request-derived timed bundles and route backbones. All timing/distance
//! summaries below are search proxies; only the rich scheduler admits a route.
use super::{CoverageOrder, Search, State};
use crate::{model::*, schedule::passenger_group};
use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Instant;

#[path = "pickup_matching.rs"]
mod pickup_matching;

#[path = "component_rebuild.rs"]
mod component_rebuild;

pub(super) fn repair_component_until(
    search: &mut Search<'_>,
    initial: &State,
    until: Instant,
) -> State {
    component_rebuild::repair_until(search, initial, until)
}

#[derive(Clone)]
struct Block {
    stops: Vec<StopRef>,
    jobs: Vec<usize>,
    owners: Vec<usize>,
    entry: usize,
    exit: usize,
    start: f64,
    finish: f64,
    distance: f64,
    children: Vec<usize>,
}

#[derive(Clone)]
struct Path {
    blocks: Vec<usize>,
    owners: Vec<usize>,
    distance: f64,
    stops: usize,
}

struct Anchor {
    tail: usize,
    distance: f64,
}

fn intersection(a: &[usize], b: &[usize]) -> Vec<usize> {
    let (mut i, mut j) = (0, 0);
    let mut result = Vec::new();
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                result.push(a[i]);
                i += 1;
                j += 1;
            }
        }
    }
    result
}

fn first_start(place: &Place) -> f64 {
    place
        .windows
        .iter()
        .map(|w| w.start_s)
        .fold(f64::INFINITY, f64::min)
}

fn block(
    search: &Search<'_>,
    stops: Vec<StopRef>,
    jobs: Vec<usize>,
    mut owners: Vec<usize>,
) -> Option<Block> {
    let p = search.p;
    let mut load = vec![0.; p.resources.len()];
    let mut peak = load.clone();
    let mut distance = 0.;
    let mut previous = None;
    for stop in &stops {
        let activity = &p.jobs[stop.job].activities[stop.activity];
        let [place] = activity.places.as_slice() else {
            return None;
        };
        if let Some(from) = previous {
            distance += search.net.base(from, place.location)?.0;
        }
        previous = Some(place.location);
        for (d, &change) in activity.load_change.iter().enumerate() {
            load[d] += change;
            if load[d] < -EPS {
                return None;
            }
            peak[d] = peak[d].max(load[d]);
        }
    }
    if load.iter().any(|quantity| quantity.abs() > EPS) {
        return None;
    }
    owners.retain(|&owner| {
        let vehicle = &p.vehicles[owner];
        vehicle.max_stops.is_none_or(|limit| stops.len() <= limit)
            && peak
                .iter()
                .zip(&vehicle.capacity)
                .all(|(load, cap)| *load <= *cap + EPS)
    });
    if owners.is_empty() {
        return None;
    }
    let first = stops.first()?;
    let last = stops.last()?;
    let a = &p.jobs[first.job].activities[first.activity].places[0];
    let b = &p.jobs[last.job].activities[last.activity].places[0];
    Some(Block {
        entry: a.location,
        exit: b.location,
        start: first_start(a),
        finish: first_start(b) + b.service_s,
        distance,
        stops,
        jobs,
        owners,
        children: vec![],
    })
}

fn pairable(search: &Search<'_>, a: &Block, b: &Block) -> bool {
    if a.stops.len() != 2 || b.stops.len() != 2 || a.entry != b.entry {
        return false;
    }
    let p = search.p;
    let x = &p.jobs[a.jobs[0]];
    let y = &p.jobs[b.jobs[0]];
    if x.activities[a.stops[0].activity].kind != ActivityKind::Pickup
        || y.activities[b.stops[0].activity].kind != ActivityKind::Pickup
        || x.activities[a.stops[1].activity].kind != ActivityKind::Delivery
        || y.activities[b.stops[1].activity].kind != ActivityKind::Delivery
    {
        return false;
    }
    if let (Some(a), Some(b)) = (&x.cargo, &y.cargo) {
        if p.cargo_policy.incompatible_pairs.iter().any(|[x, y]| {
            (x == &a.class_id && y == &b.class_id) || (y == &a.class_id && x == &b.class_id)
        }) {
            return false;
        }
    }
    let a = &x.activities[a.stops[0].activity].places[0];
    let b = &y.activities[b.stops[0].activity].places[0];
    a.windows.iter().any(|x| {
        b.windows
            .iter()
            .any(|y| x.start_s.max(y.start_s) <= x.end_s.min(y.end_s) + EPS)
    })
}

fn make_blocks(search: &Search<'_>, initial: &State) -> (Vec<Block>, Vec<usize>) {
    let mut blocks = Vec::new();
    for &job in &initial.unassigned {
        if search.expired() {
            break;
        }
        if search.frozen[job]
            || (0..search.p.resources.len()).any(|d| search.p.jobs[job].initial(d) > EPS)
            || search.p.jobs[job]
                .activities
                .iter()
                .any(|a| a.places.len() != 1)
        {
            continue;
        }
        let stops = search.job_block(job);
        if stops.len() != search.p.jobs[job].activities.len() {
            continue;
        }
        if let Some(candidate) = block(search, stops, vec![job], search.eligible[job].to_vec()) {
            blocks.push(candidate);
        }
    }
    let mut by_location = HashMap::<usize, Vec<usize>>::new();
    for (index, block) in blocks.iter().enumerate() {
        by_location.entry(block.entry).or_default().push(index);
    }
    let mut order: Vec<_> = (0..blocks.len()).collect();
    order.sort_by(|&a, &b| {
        blocks[a]
            .start
            .total_cmp(&blocks[b].start)
            .then(blocks[a].finish.total_cmp(&blocks[b].finish))
            .then(blocks[a].entry.cmp(&blocks[b].entry))
    });
    // Match nominally consecutive pickups globally before the ordinary
    // greedy fallback can consume another pickup's only compatible mate.
    let (mut used, mut selected) = pickup_matching::select(search, &mut blocks);
    for index in order {
        if search.expired() {
            break;
        }
        if used[index] {
            continue;
        }
        let mut best: Option<(f64, f64, usize, Block)> = None;
        for &other in &by_location[&blocks[index].entry] {
            if search.expired() {
                break;
            }
            if other == index || used[other] || !pairable(search, &blocks[index], &blocks[other]) {
                continue;
            }
            let mut owners = intersection(&blocks[index].owners, &blocks[other].owners);
            let a = &search.p.jobs[blocks[index].jobs[0]];
            let b = &search.p.jobs[blocks[other].jobs[0]];
            let mixed_cargo = a
                .cargo
                .as_ref()
                .zip(b.cargo.as_ref())
                .is_some_and(|(x, y)| x.class_id != y.class_id);
            let mixed_passengers = passenger_group(search.p, a)
                .zip(passenger_group(search.p, b))
                .is_some_and(|(x, y)| x != y);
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
                continue;
            }
            let mut pickups = [blocks[index].stops[0], blocks[other].stops[0]];
            let mut drops = [blocks[index].stops[1], blocks[other].stops[1]];
            let time = |stop: &StopRef| {
                first_start(&search.p.jobs[stop.job].activities[stop.activity].places[0])
            };
            pickups.sort_by(|a, b| time(a).total_cmp(&time(b)));
            drops.sort_by(|a, b| time(a).total_cmp(&time(b)));
            let stops = pickups.into_iter().chain(drops).collect();
            let Some(mut joined) = block(
                search,
                stops,
                vec![blocks[index].jobs[0], blocks[other].jobs[0]],
                owners,
            ) else {
                continue;
            };
            let first = pickups[0];
            let service = search.p.jobs[first.job].activities[first.activity].places[0].service_s;
            let time_gap = (time(&pickups[1]) - time(&first) - service).abs();
            let distance = joined.distance;
            if best.as_ref().is_none_or(|old| {
                time_gap
                    .total_cmp(&old.0)
                    .then(distance.total_cmp(&old.1))
                    .is_lt()
            }) {
                joined.children = vec![index, other];
                best = Some((time_gap, distance, other, joined));
            }
        }
        used[index] = true;
        if let Some((_, _, other, joined)) = best {
            used[other] = true;
            selected.push(blocks.len());
            blocks.push(joined);
        } else {
            selected.push(index);
        }
    }
    // A deadline during bundling leaves untouched singleton blocks available.
    selected.extend(
        used.iter()
            .enumerate()
            .filter_map(|(i, &used)| (!used).then_some(i)),
    );
    (blocks, selected)
}

fn anchors(search: &Search<'_>, state: &State) -> Vec<Anchor> {
    state
        .routes
        .iter()
        .enumerate()
        .map(|(vehicle, route)| {
            if let Some(last) = route
                .visits
                .iter()
                .rposition(|visit| visit.kind == "activity")
            {
                Anchor {
                    tail: route.visits[last].location,
                    distance: route.visits[..=last]
                        .iter()
                        .map(|visit| visit.distance_from_previous_m)
                        .sum(),
                }
            } else {
                Anchor {
                    tail: search.p.vehicles[vehicle].start,
                    distance: 0.,
                }
            }
        })
        .collect()
}

fn path(
    search: &Search<'_>,
    anchors: &[Anchor],
    blocks: &[Block],
    members: Vec<usize>,
) -> Option<Path> {
    let first = *members.first()?;
    let last = *members.last()?;
    let mut owners = blocks[first].owners.clone();
    let mut distance = 0.;
    let mut stops = 0;
    for (i, &member) in members.iter().enumerate() {
        owners = intersection(&owners, &blocks[member].owners);
        distance += blocks[member].distance;
        stops += blocks[member].stops.len();
        if i > 0 {
            distance += search
                .net
                .distance(blocks[members[i - 1]].exit, blocks[member].entry);
        }
    }
    // These summaries only choose candidate links. A rejected link never
    // declares its jobs infeasible; shorter chains and ordinary repair remain.
    owners.retain(|&vehicle| {
        let v = &search.p.vehicles[vehicle];
        let estimate = anchors[vehicle].distance
            + search
                .net
                .distance(anchors[vehicle].tail, blocks[first].entry)
            + distance
            + search.net.distance(blocks[last].exit, v.end);
        v.max_distance_m.is_none_or(|limit| estimate <= limit + EPS)
            && v.max_stops.is_none_or(|limit| stops <= limit)
    });
    (!owners.is_empty()).then_some(Path {
        blocks: members,
        owners,
        distance,
        stops,
    })
}

struct Linking {
    edges: Vec<Vec<usize>>,
    next: Vec<Option<usize>>,
    previous: Vec<Option<usize>>,
    layer: Vec<usize>,
    shortest: usize,
    deadline: Instant,
}

impl Linking {
    fn new(edges: Vec<Vec<usize>>, deadline: Instant) -> Self {
        let count = edges.len();
        Self {
            edges,
            next: vec![None; count],
            previous: vec![None; count],
            layer: vec![usize::MAX; count],
            shortest: usize::MAX,
            deadline,
        }
    }

    fn layers(&mut self) -> bool {
        self.layer.fill(usize::MAX);
        self.shortest = usize::MAX;
        let mut queue = VecDeque::new();
        for node in 0..self.edges.len() {
            if self.next[node].is_none() {
                self.layer[node] = 0;
                queue.push_back(node);
            }
        }
        while let Some(node) = queue.pop_front() {
            if Instant::now() >= self.deadline {
                return false;
            }
            if self.layer[node] >= self.shortest {
                continue;
            }
            for &successor in &self.edges[node] {
                if let Some(matched) = self.previous[successor] {
                    if self.layer[matched] == usize::MAX {
                        self.layer[matched] = self.layer[node] + 1;
                        queue.push_back(matched);
                    }
                } else {
                    self.shortest = self.layer[node] + 1;
                }
            }
        }
        self.shortest != usize::MAX
    }

    fn augment(&mut self, node: usize) -> bool {
        if Instant::now() >= self.deadline {
            return false;
        }
        for edge in 0..self.edges[node].len() {
            let successor = self.edges[node][edge];
            let available = match self.previous[successor] {
                Some(matched) => {
                    self.layer[matched] == self.layer[node] + 1 && self.augment(matched)
                }
                None => self.layer[node] + 1 == self.shortest,
            };
            if available {
                self.next[node] = Some(successor);
                self.previous[successor] = Some(node);
                return true;
            }
        }
        self.layer[node] = usize::MAX;
        false
    }

    fn solve(&mut self) {
        // Maximum-cardinality matching on the sparse proposed DAG, unless the
        // shared deadline interrupts it. Every completed augmentation is valid.
        while self.layers() {
            for node in 0..self.edges.len() {
                if Instant::now() >= self.deadline {
                    return;
                }
                if self.next[node].is_none() {
                    self.augment(node);
                }
            }
        }
    }
}

#[derive(Clone)]
struct LinkCover {
    // Members are ranks in the unchanged, sorted selected-vertex list.
    members: Vec<Vec<usize>>,
    raw_paths: usize,
    last_cuts: Vec<(usize, usize)>,
    first_cuts: Vec<(usize, usize)>,
    distance: f64,
}

impl LinkCover {
    fn improves(&self, other: &Self) -> bool {
        self.members
            .len()
            .cmp(&other.members.len())
            .then(self.distance.total_cmp(&other.distance))
            .is_lt()
    }
}

/// Decompose only complete covers. A matching interrupted during augmentation
/// is still valid; an interrupted decomposition cannot win by omitting vertices.
fn decompose_links(
    linking: &Linking,
    deadline: Instant,
    fit: &mut impl FnMut(&[usize]) -> Option<f64>,
) -> Option<LinkCover> {
    let mut cover = LinkCover {
        members: Vec::new(),
        raw_paths: 0,
        last_cuts: Vec::new(),
        first_cuts: Vec::new(),
        distance: 0.,
    };
    let mut visited = vec![false; linking.next.len()];
    for head in 0..linking.next.len() {
        if Instant::now() >= deadline {
            return None;
        }
        if linking.previous[head].is_some() {
            continue;
        }
        cover.raw_paths += 1;
        let mut node = Some(head);
        let mut current = Vec::new();
        let mut current_distance = 0.;
        while let Some(rank) = node {
            if Instant::now() >= deadline || visited[rank] {
                return None;
            }
            visited[rank] = true;
            let mut joined = current.clone();
            joined.push(rank);
            if let Some(distance) = fit(&joined) {
                current = joined;
                current_distance = distance;
            } else {
                let previous = *current.last()?;
                cover.last_cuts.push((previous, rank));
                // The final edge can fit on its own while an earlier owner
                // intersection or cumulative cap caused the conflict. Trying
                // the prefix's first edge is a separate search nomination.
                cover.first_cuts.push(if current.len() > 1 {
                    (current[0], current[1])
                } else {
                    (previous, rank)
                });
                cover.members.push(current);
                cover.distance += current_distance;
                current = vec![rank];
                current_distance = fit(&current)?;
            }
            node = linking.next[rank];
        }
        if !current.is_empty() {
            cover.members.push(current);
            cover.distance += current_distance;
        }
    }
    visited.iter().all(|visited| *visited).then_some(cover)
}

/// Four matching rounds at most: the baseline, final-cut feedback, earliest-
/// prefix feedback, and one further earliest-prefix round. Every trial starts
/// from the original graph; removed links are proposals, never forbidden work.
fn feedback_links(
    edges: &[Vec<usize>],
    deadline: Instant,
    fit: &mut impl FnMut(&[usize]) -> Option<f64>,
) -> Option<(LinkCover, usize, usize, usize)> {
    if Instant::now() >= deadline {
        return None;
    }
    let mut linking = Linking::new(edges.to_vec(), deadline);
    linking.solve();
    let initial = decompose_links(&linking, deadline, fit)?;
    let initial_raw = initial.raw_paths;
    let initial_cuts = initial.last_cuts.len();
    let late_bans: HashSet<_> = initial.last_cuts.iter().copied().collect();
    let mut early_bans: HashSet<_> = initial.first_cuts.iter().copied().collect();
    let mut best = initial;
    let mut rounds = 1;
    for round in 1..4 {
        if Instant::now() >= deadline || initial_cuts == 0 {
            break;
        }
        let banned = if round == 1 { &late_bans } else { &early_bans };
        if banned.is_empty() {
            continue;
        }
        let mut trial_edges = edges.to_vec();
        for (from, successors) in trial_edges.iter_mut().enumerate() {
            successors.retain(|&to| !banned.contains(&(from, to)));
        }
        if Instant::now() >= deadline {
            break;
        }
        let mut linking = Linking::new(trial_edges, deadline);
        rounds += 1;
        linking.solve();
        let Some(trial) = decompose_links(&linking, deadline, fit) else {
            break;
        };
        let previous_early_bans = early_bans.len();
        if round > 1 {
            early_bans.extend(trial.first_cuts.iter().copied());
        }
        if trial.improves(&best) {
            best = trial;
        }
        if round == 2 && early_bans.len() == previous_early_bans {
            break;
        }
    }
    Some((best, initial_raw, initial_cuts, rounds))
}

fn fitting_blocks(
    search: &Search<'_>,
    anchors: &[Anchor],
    blocks: &[Block],
    selected: &[usize],
) -> Vec<usize> {
    let mut pending: Vec<_> = selected.iter().rev().copied().collect();
    let mut fitting = Vec::new();
    while let Some(member) = pending.pop() {
        if search.expired() {
            break;
        }
        if path(search, anchors, blocks, vec![member]).is_some() {
            fitting.push(member);
        } else {
            // An ownerless bundle must expose its whole-job children before
            // linking, so they can recover both owners and continuation edges.
            // Unsupported leaves stay unassigned for ordinary repair.
            pending.extend(blocks[member].children.iter().rev().copied());
        }
    }
    fitting
}

fn chains(
    search: &Search<'_>,
    anchors: &[Anchor],
    blocks: &[Block],
    selected: &[usize],
) -> Vec<Path> {
    let mut selected = fitting_blocks(search, anchors, blocks, selected);
    selected.sort_by(|&a, &b| {
        blocks[a]
            .start
            .total_cmp(&blocks[b].start)
            .then(blocks[a].finish.total_cmp(&blocks[b].finish))
            .then(a.cmp(&b))
    });
    // Strict rank also orders zero-service, equal-time blocks, so matching
    // cannot introduce cycles even when nominal windows tie.
    let depots: HashSet<_> = search
        .p
        .vehicles
        .iter()
        .flat_map(|v| [v.start, v.end])
        .collect();
    let mut starts = HashMap::<usize, Vec<usize>>::new();
    for (rank, &member) in selected.iter().enumerate() {
        starts.entry(blocks[member].entry).or_default().push(rank);
    }
    let mut edges = vec![Vec::new(); selected.len()];
    for (rank, &a) in selected.iter().enumerate() {
        if search.expired() {
            break;
        }
        // A shared depot is a source/sink, not evidence that two trips belong
        // on one vehicle. Nondepot spatial continuity is still only a ranking.
        if depots.contains(&blocks[a].exit) {
            continue;
        }
        let Some(candidates) = starts.get(&blocks[a].exit) else {
            continue;
        };
        let begin =
            candidates.partition_point(|&b| blocks[selected[b]].start + EPS < blocks[a].finish);
        for &successor in candidates.iter().skip(begin).take(16) {
            let b = selected[successor];
            if successor <= rank || path(search, anchors, blocks, vec![a, b]).is_none() {
                continue;
            }
            edges[rank].push(successor);
        }
    }
    let mut fit = |ranks: &[usize]| {
        let members: Vec<_> = ranks.iter().map(|&rank| selected[rank]).collect();
        let candidate = path(search, anchors, blocks, members)?;
        let first = &blocks[*candidate.blocks.first()?];
        let last = &blocks[*candidate.blocks.last()?];
        let closed = candidate
            .owners
            .iter()
            .map(|&vehicle| {
                anchors[vehicle].distance
                    + search.net.distance(anchors[vehicle].tail, first.entry)
                    + candidate.distance
                    + search
                        .net
                        .distance(last.exit, search.p.vehicles[vehicle].end)
            })
            .fold(f64::INFINITY, f64::min);
        Some(closed)
    };
    let Some((cover, raw_paths, cuts, rounds)) = feedback_links(&edges, search.deadline, &mut fit)
    else {
        // All original jobs remain in State::unassigned. An expired proposal
        // pass cannot publish a shortened cover as an apparent improvement.
        return Vec::new();
    };
    if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
        eprintln!(
            "{}",
            serde_json::json!({"event":"coverage_link_feedback",
                "vertices":selected.len(),"raw_paths":raw_paths,"cuts":cuts,
                "selected_best_paths":cover.members.len(),"best_raw_paths":cover.raw_paths,
                "best_cuts":cover.last_cuts.len(),"rounds":rounds})
        );
    }
    cover
        .members
        .into_iter()
        .filter_map(|ranks| {
            path(
                search,
                anchors,
                blocks,
                ranks.into_iter().map(|rank| selected[rank]).collect(),
            )
        })
        .collect()
}

/// Exact maximum cardinality on the current relaxed path-owner graph if the
/// pass completes. None means unknown after deadline expiry or invalid owner
/// indices. Interrupted internal matching is never exposed as a deficiency.
fn proxy_owner_matching(paths: &[Path], vehicles: usize, deadline: Instant) -> Option<usize> {
    if Instant::now() >= deadline {
        return None;
    }
    for path in paths {
        for &owner in &path.owners {
            if Instant::now() >= deadline || owner >= vehicles {
                return None;
            }
        }
    }
    let mut path_owner: Vec<Option<usize>> = vec![None; paths.len()];
    let mut owner_path: Vec<Option<usize>> = vec![None; vehicles];
    let mut matched = 0;
    for root in 0..paths.len() {
        if Instant::now() >= deadline {
            return None;
        }
        // Matching every owner reaches the graph's absolute upper bound, even
        // if more paths remain. No unfinished search count is returned here.
        if matched == vehicles {
            return Some(matched);
        }
        let mut from_owner = vec![None; vehicles];
        let mut seen_path = vec![false; paths.len()];
        let mut queue = VecDeque::from([root]);
        seen_path[root] = true;
        let mut free_owner = None;
        'search: while let Some(path) = queue.pop_front() {
            if Instant::now() >= deadline {
                return None;
            }
            for &owner in &paths[path].owners {
                if Instant::now() >= deadline {
                    return None;
                }
                if from_owner[owner].is_some() {
                    continue;
                }
                from_owner[owner] = Some(path);
                if let Some(next) = owner_path[owner] {
                    if !seen_path[next] {
                        seen_path[next] = true;
                        queue.push_back(next);
                    }
                } else {
                    free_owner = Some(owner);
                    break 'search;
                }
            }
        }
        if let Some(mut owner) = free_owner {
            // Commit the completed alternating path atomically. Its length
            // is bounded by the number of paths and owners, without recursion.
            loop {
                let path = from_owner[owner].expect("discovered alternating path");
                let displaced = path_owner[path];
                path_owner[path] = Some(owner);
                owner_path[owner] = Some(path);
                let Some(previous) = displaced else { break };
                owner = previous;
            }
            matched += 1;
        }
    }
    Some(matched)
}

#[cfg(test)]
mod proxy_owner_matching_tests {
    use super::*;
    use std::time::Duration;

    fn path(owners: &[usize]) -> Path {
        Path {
            blocks: Vec::new(),
            owners: owners.to_vec(),
            distance: 0.,
            stops: 0,
        }
    }

    #[test]
    fn hall_shortage_remains_when_path_count_does_not_exceed_fleet_count() {
        let paths = vec![path(&[0, 1]), path(&[0, 1]), path(&[0, 1])];
        let before: Vec<_> = paths.iter().map(|path| path.owners.clone()).collect();
        assert!(paths.len() <= 4);
        assert_eq!(
            proxy_owner_matching(&paths, 4, Instant::now() + Duration::from_secs(1)),
            Some(2)
        );
        assert_eq!(
            paths
                .iter()
                .map(|path| path.owners.clone())
                .collect::<Vec<_>>(),
            before
        );
    }

    #[test]
    fn flexible_paths_can_be_reassigned_to_cover_scarce_paths() {
        let paths = vec![path(&[0, 1]), path(&[0]), path(&[1, 2])];
        assert_eq!(
            proxy_owner_matching(&paths, 3, Instant::now() + Duration::from_secs(1)),
            Some(3)
        );
    }

    #[test]
    fn expired_owner_matching_is_unknown_instead_of_a_false_hall_shortage() {
        assert_eq!(proxy_owner_matching(&[path(&[0])], 1, Instant::now()), None);
    }

    #[test]
    fn graph_with_no_eligible_owner_has_a_complete_known_shortage() {
        assert_eq!(
            proxy_owner_matching(&[path(&[])], 1, Instant::now() + Duration::from_secs(1)),
            Some(0)
        );
    }
}

/// Merge a bounded set of whole path fragments across spatial gaps before
/// vehicle matching commits flexible long chains. Every accepted bridge has a
/// rich-scheduled whole-route witness; owners remain free search candidates.
fn bridge_fragments(
    search: &mut Search<'_>,
    initial: &State,
    anchors: &[Anchor],
    blocks: &[Block],
    mut paths: Vec<Path>,
) -> Vec<Path> {
    if search.expired() {
        return paths;
    }
    // Preserve time for final ownership matching and ordinary repair. This is
    // part of the existing shared construction budget, not additional runtime.
    let original_deadline = search.deadline;
    let before = paths.len();
    let evaluations_before = search.evaluations;
    let now = Instant::now();
    search.deadline = now + original_deadline.saturating_duration_since(now) / 4;
    // Path count alone misses Hall shortages within restricted owner groups.
    // A complete relaxed matching is still only a proposal feasibility test.
    let matched_before = proxy_owner_matching(&paths, search.p.vehicles.len(), search.deadline);
    let mut matched_after = matched_before;
    let mut matching_unknown = matched_before.is_none();
    while !search.expired() {
        let Some(current_matched) = matched_after else {
            break;
        };
        if current_matched == paths.len() {
            break;
        }
        let mut proposals = Vec::new();
        for (from, source) in paths.iter().enumerate() {
            if search.expired() {
                break;
            }
            let Some(&tail) = source.blocks.last() else {
                continue;
            };
            let mut nearby = Vec::new();
            for (to, target) in paths.iter().enumerate() {
                if search.expired() {
                    break;
                }
                if from == to || intersection(&source.owners, &target.owners).is_empty() {
                    continue;
                }
                let Some(&head) = target.blocks.first() else {
                    continue;
                };
                let Some(first) = blocks[head].stops.first() else {
                    continue;
                };
                let Some((distance, duration)) =
                    search.net.base(blocks[tail].exit, blocks[head].entry)
                else {
                    continue;
                };
                let ready = blocks[tail].finish + duration;
                let place = &search.p.jobs[first.job].activities[first.activity].places[0];
                let earliest = place
                    .windows
                    .iter()
                    .filter(|window| window.end_s + EPS >= ready)
                    .map(|window| window.start_s.max(ready))
                    .fold(f64::INFINITY, f64::min);
                if earliest.is_finite() {
                    nearby.push((earliest - blocks[tail].finish, distance, to));
                }
            }
            nearby.sort_by(|a, b| {
                a.0.total_cmp(&b.0)
                    .then(a.1.total_cmp(&b.1))
                    .then(a.2.cmp(&b.2))
            });
            proposals.extend(
                nearby
                    .into_iter()
                    .take(16)
                    .map(|(gap, distance, to)| (gap, distance, from, to)),
            );
        }
        proposals.sort_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then(a.1.total_cmp(&b.1))
                .then(a.2.cmp(&b.2))
                .then(a.3.cmp(&b.3))
        });
        let mut merged = false;
        for (_, _, from, to) in proposals {
            if search.expired() {
                break;
            }
            let mut members = paths[from].blocks.clone();
            members.extend_from_slice(&paths[to].blocks);
            let Some(candidate) = path(search, anchors, blocks, members) else {
                continue;
            };
            let mut owners = candidate.owners.clone();
            owners.sort_by(|&a, &b| {
                let estimate = |vehicle: usize| {
                    let first = &blocks[*candidate.blocks.first().unwrap()];
                    let last = &blocks[*candidate.blocks.last().unwrap()];
                    anchors[vehicle].distance
                        + search.net.distance(anchors[vehicle].tail, first.entry)
                        + candidate.distance
                        + search
                            .net
                            .distance(last.exit, search.p.vehicles[vehicle].end)
                };
                let slack = |vehicle: usize| {
                    search.p.vehicles[vehicle]
                        .max_distance_m
                        .map_or(f64::INFINITY, |limit| limit - estimate(vehicle))
                };
                slack(a).total_cmp(&slack(b)).then(a.cmp(&b))
            });
            let mut admitted = false;
            for vehicle in owners.into_iter().take(8) {
                if search.expired() {
                    break;
                }
                let mut sequence = initial.routes[vehicle].stops.clone();
                for &member in &candidate.blocks {
                    sequence.extend_from_slice(&blocks[member].stops);
                }
                if search
                    .coverage_candidate(vehicle, &initial.routes[vehicle], &sequence)
                    .is_some()
                {
                    admitted = true;
                    break;
                }
            }
            if admitted {
                // The two old paths are disjoint members of the complete
                // cover. Consuming both and adding their ordered union cannot
                // duplicate work or introduce a path cycle. Original within-
                // block precedence and the operational prefix are unchanged.
                let high = from.max(to);
                let low = from.min(to);
                let mut trial = paths.clone();
                trial.swap_remove(high);
                trial.swap_remove(low);
                trial.push(candidate);
                let Some(trial_matched) =
                    proxy_owner_matching(&trial, search.p.vehicles.len(), search.deadline)
                else {
                    // Unknown is not a shortage and cannot authorize a merge.
                    // The original path list and its known matching stay intact.
                    matching_unknown = true;
                    break;
                };
                // This variant requires a completed strict decrease in Hall
                // deficit. Equal-deficit geometric progress is not committed
                // in this variant; its trial still uses the shared budget.
                if trial.len() - trial_matched >= paths.len() - current_matched {
                    continue;
                }
                paths = trial;
                matched_after = Some(trial_matched);
                merged = true;
                break;
            }
        }
        if !merged {
            break;
        }
    }
    search.deadline = original_deadline;
    if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
        eprintln!(
            "{}",
            serde_json::json!({"event":"coverage_fragment_bridges",
            "before":before,"after":paths.len(),
            "matched_before":matched_before,"matched_after":matched_after,
            "owner_matching_unknown":matching_unknown,
            "scheduled":search.evaluations - evaluations_before})
        );
    }
    paths
}

struct Assignment<'a, 'p> {
    search: &'a mut Search<'p>,
    initial: &'a State,
    anchors: &'a [Anchor],
    blocks: &'a [Block],
    paths: Vec<Path>,
    owners: Vec<Option<usize>>,
    cache: HashMap<(usize, usize), Option<Route>>,
}

impl Assignment<'_, '_> {
    fn sequence(&self, member: usize, vehicle: usize) -> Vec<StopRef> {
        let mut sequence = self.initial.routes[vehicle].stops.clone();
        for &block in &self.paths[member].blocks {
            sequence.extend_from_slice(&self.blocks[block].stops);
        }
        sequence
    }

    fn candidates(&self, member: usize) -> Vec<usize> {
        let path = &self.paths[member];
        let a = &self.blocks[*path.blocks.first().unwrap()];
        let b = &self.blocks[*path.blocks.last().unwrap()];
        let estimate = |vehicle: usize| {
            self.anchors[vehicle].distance
                + self
                    .search
                    .net
                    .distance(self.anchors[vehicle].tail, a.entry)
                + path.distance
                + self
                    .search
                    .net
                    .distance(b.exit, self.search.p.vehicles[vehicle].end)
        };
        let mut owners = path.owners.clone();
        owners.sort_by(|&x, &y| {
            // Best fit preserves longer physical budgets for longer paths.
            let slack = |v: usize| {
                self.search.p.vehicles[v]
                    .max_distance_m
                    .map_or(f64::INFINITY, |cap| cap - estimate(v))
            };
            slack(x)
                .total_cmp(&slack(y))
                .then(estimate(x).total_cmp(&estimate(y)))
                .then(x.cmp(&y))
        });
        owners
    }

    fn admitted(&mut self, member: usize, vehicle: usize) -> bool {
        let key = (member, vehicle);
        if !self.cache.contains_key(&key) {
            if self.search.expired() {
                return false;
            }
            let sequence = self.sequence(member, vehicle);
            let candidate = self
                .search
                .coverage_candidate(vehicle, &self.initial.routes[vehicle], &sequence)
                .map(|c| c.route);
            self.cache.insert(key, candidate);
        }
        self.cache[&key].is_some()
    }

    fn augment(&mut self, member: usize, seen: &mut [bool]) -> bool {
        for vehicle in self.candidates(member) {
            if self.search.expired() {
                return false;
            }
            if seen[vehicle] {
                continue;
            }
            if !self.admitted(member, vehicle) {
                continue;
            }
            seen[vehicle] = true;
            if self.owners[vehicle].is_none_or(|previous| self.augment(previous, seen)) {
                self.owners[vehicle] = Some(member);
                return true;
            }
        }
        false
    }

    fn split(&mut self, member: usize) -> Vec<usize> {
        let members = &self.paths[member].blocks;
        let pieces = if members.len() > 1 {
            let cut = (1..members.len())
                .max_by(|&a, &b| {
                    let gap = |index: usize| {
                        (self.blocks[members[index]].start - self.blocks[members[index - 1]].finish)
                            .abs()
                    };
                    gap(a).total_cmp(&gap(b)).then_with(|| {
                        let middle = members.len() / 2;
                        b.abs_diff(middle).cmp(&a.abs_diff(middle))
                    })
                })
                .unwrap();
            vec![members[..cut].to_vec(), members[cut..].to_vec()]
        } else {
            self.blocks[members[0]]
                .children
                .iter()
                .map(|&child| vec![child])
                .collect()
        };
        let mut children = Vec::new();
        for piece in pieces {
            if let Some(path) = path(self.search, self.anchors, self.blocks, piece) {
                children.push(self.paths.len());
                self.paths.push(path);
            }
        }
        children
    }

    fn run(mut self) -> State {
        let mut order: Vec<_> = (0..self.paths.len()).collect();
        order.sort_by(|&a, &b| {
            self.paths[a]
                .owners
                .len()
                .cmp(&self.paths[b].owners.len())
                .then(self.paths[b].distance.total_cmp(&self.paths[a].distance))
                .then(self.paths[b].stops.cmp(&self.paths[a].stops))
        });
        let mut queue: VecDeque<_> = order.into();
        let mut unmatched = Vec::new();
        while let Some(member) = queue.pop_front() {
            if self.search.expired() {
                break;
            }
            let mut seen = vec![false; self.owners.len()];
            if !self.augment(member, &mut seen) {
                let children = self.split(member);
                if children.is_empty() {
                    unmatched.push(member);
                } else {
                    queue.extend(children);
                }
            }
        }
        let mut result = self.initial.clone();
        let mut assigned = vec![Vec::<usize>::new(); self.owners.len()];
        for (vehicle, owner) in self.owners.iter().enumerate() {
            if let Some(member) = owner {
                if let Some(Some(route)) = self.cache.remove(&(*member, vehicle)) {
                    result.routes[vehicle] = route;
                    assigned[vehicle] = self.paths[*member].blocks.clone();
                }
            }
        }
        // Several short paths can share one vehicle. Merge their timed blocks
        // transactionally rather than treating a path-cover root as an owner.
        for member in unmatched {
            if self.search.expired() {
                break;
            }
            for vehicle in self.candidates(member) {
                if self.search.expired() {
                    break;
                }
                let mut members = assigned[vehicle].clone();
                members.extend_from_slice(&self.paths[member].blocks);
                members.sort_by(|&a, &b| {
                    self.blocks[a]
                        .start
                        .total_cmp(&self.blocks[b].start)
                        .then(self.blocks[a].finish.total_cmp(&self.blocks[b].finish))
                });
                let mut sequence = self.initial.routes[vehicle].stops.clone();
                for &block in &members {
                    sequence.extend_from_slice(&self.blocks[block].stops);
                }
                if let Some(candidate) =
                    self.search
                        .coverage_candidate(vehicle, &result.routes[vehicle], &sequence)
                {
                    result.routes[vehicle] = candidate.route;
                    assigned[vehicle] = members;
                    break;
                }
            }
        }
        let served: HashSet<_> = result
            .routes
            .iter()
            .flat_map(|route| route.stops.iter().map(|stop| stop.job))
            .collect();
        result.unassigned.retain(|job| !served.contains(job));
        result
    }
}

pub(super) fn construct(search: &mut Search<'_>, initial: &State) -> Option<State> {
    if initial.unassigned.is_empty() || search.expired() {
        return None;
    }
    let mut operational = initial.clone();
    let future: Vec<_> = operational
        .unassigned
        .iter()
        .copied()
        .filter(|&job| !search.frozen[job])
        .collect();
    operational.unassigned.retain(|&job| search.frozen[job]);
    if !operational.unassigned.is_empty() {
        search.append_construct(&mut operational, CoverageOrder::MarginalCost);
        if !operational.unassigned.is_empty() {
            return None;
        }
    }
    operational.unassigned = future;
    let (blocks, selected) = make_blocks(search, &operational);
    if selected.is_empty() {
        return Some(operational);
    }
    let anchors = anchors(search, &operational);
    let paths = chains(search, &anchors, &blocks, &selected);
    let paths = bridge_fragments(search, &operational, &anchors, &blocks, paths);
    let diagnostics = std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some();
    let path_count = paths.len();
    let assignment = Assignment {
        owners: vec![None; search.p.vehicles.len()],
        search,
        initial: &operational,
        anchors: &anchors,
        blocks: &blocks,
        paths,
        cache: HashMap::new(),
    };
    let result = assignment.run();
    if diagnostics {
        eprintln!(
            "{}",
            serde_json::json!({"event":"coverage_backbone",
            "bundles":selected.len(),"paths":path_count,"pending":initial.unassigned.len(),
            "unassigned":result.unassigned.len()})
        );
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn sparse_linking_reassigns_an_earlier_link_to_cover_two_predecessors() {
        // A can precede C or D; B can only precede C. Taking A->C greedily
        // loses a link. The augmenting path B->C->A->D recovers both.
        let mut linking = Linking::new(
            vec![vec![2, 3], vec![2], vec![], vec![]],
            Instant::now() + Duration::from_secs(1),
        );
        linking.solve();
        assert_eq!(linking.next, vec![Some(3), Some(2), None, None]);
        assert_eq!(linking.previous, vec![None, None, Some(1), Some(0)]);
    }

    #[test]
    fn whole_path_owner_feedback_recovers_two_paths_instead_of_three_fragments() {
        // AB fits owner1, BC fits owner2, but ABC has no common owner.
        // Baseline matching picks ABC and D; splitting yields AB, C, D.
        // Removing BC alone cannot help. Trying the earlier AB nomination
        // instead exposes AD plus BC, which cover all four vertices legally.
        let edges = vec![vec![1, 3], vec![2], vec![], vec![]];
        let original = edges.clone();
        let owners = [1u8, 3, 2, 1];
        let mut fit = |members: &[usize]| {
            let common = members
                .iter()
                .fold(3, |common, &member| common & owners[member]);
            (common != 0).then_some(members.len() as f64)
        };
        let (cover, raw, cuts, rounds) =
            feedback_links(&edges, Instant::now() + Duration::from_secs(1), &mut fit).unwrap();
        assert_eq!((raw, cuts), (2, 1));
        assert_eq!(cover.members, vec![vec![0, 3], vec![1, 2]]);
        assert_eq!(
            cover
                .members
                .iter()
                .flatten()
                .copied()
                .collect::<HashSet<_>>(),
            HashSet::from([0, 1, 2, 3])
        );
        assert!(cover.last_cuts.is_empty());
        assert!((3..=4).contains(&rounds));
        assert_eq!(edges, original);
    }

    #[test]
    fn feedback_retains_baseline_when_alternate_proposals_cannot_improve_it() {
        let edges = vec![vec![1], vec![2], vec![]];
        let mut fit = |members: &[usize]| (members.len() <= 2).then_some(members.len() as f64);
        let (cover, raw, cuts, rounds) =
            feedback_links(&edges, Instant::now() + Duration::from_secs(1), &mut fit).unwrap();
        assert_eq!((raw, cuts), (1, 1));
        assert_eq!(cover.members, vec![vec![0, 1], vec![2]]);
        assert!(rounds <= 4);
        assert_eq!(cover.members.iter().map(Vec::len).sum::<usize>(), 3);
    }

    #[test]
    fn expired_feedback_cannot_report_an_incomplete_cover_as_an_improvement() {
        let mut evaluations = 0;
        let mut fit = |members: &[usize]| {
            evaluations += 1;
            Some(members.len() as f64)
        };
        assert!(feedback_links(&[vec![1], vec![]], Instant::now(), &mut fit).is_none());
        assert_eq!(evaluations, 0);
    }

    #[test]
    fn spatial_fragment_bridge_preserves_prefix_cargo_and_free_future_owners() {
        use super::super::{Rng, eligibility};
        use crate::{schedule::schedule, travel::Network};
        use serde_json::json;
        let at = |id, kind, location, quantity, time| {
            json!({
                "id":id,"kind":kind,"load_change":[quantity],"places":[{
                    "location":location,"service_s":0.,"windows":[{"start_s":time,"end_s":time}]
                }]
            })
        };
        let p: Problem = serde_json::from_value(json!({
            "locations":["depot","first-drop","next-pickup","last-drop","west"],"resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.],[11.,0.],[12.,0.],[-1.,0.]],"speed_mps":1.},
            "vehicles":[
                {"id":"east","start":0,"end":0,"capacity":[1.],"max_distance_m":24.,"cargo":{"equipment":["fridge"]},
                    "shift":{"start_s":0.,"end_s":60.},"locked_prefix":[{"job_id":"accepted","activity_id":"marker","place_index":0}]},
                {"id":"west","start":0,"end":0,"capacity":[1.],"max_distance_m":2.,"shift":{"start_s":0.,"end_s":60.}}
            ],
            "cargo_policy":{"classes":["chemical","food"],"incompatible_pairs":[["chemical","food"]]},
            "driver_policy":{"drivers":[{"id":"driver","working_windows":[{"start_s":0.,"end_s":60.}],
                "forbidden_windows":[{"start_s":30.,"end_s":40.}]},
                {"id":"west-driver","working_windows":[{"start_s":0.,"end_s":60.}]}],
                "assignments":[{"vehicle_id":"east","initial_driver_id":"driver"},
                    {"vehicle_id":"west","initial_driver_id":"west-driver"}]},
            "jobs":[
                {"id":"accepted","activities":[at("marker","delivery",0,0.,0.)]},
                {"id":"before-gap","cargo":{"class_id":"chemical","resource":"kg"},"activities":[
                    at("pickup","pickup",0,1.,0.),at("drop","delivery",1,-1.,10.)]},
                {"id":"after-gap","cargo":{"class_id":"food","resource":"kg","required_equipment":["fridge"]},
                    "max_ride_time_s":2.,"activities":[at("pickup","pickup",2,1.,11.),at("drop","delivery",3,-1.,12.)]},
                {"id":"west","activities":[at("pickup","pickup",0,1.,0.),at("drop","delivery",4,-1.,1.)]}
            ],"required_job_ids":["accepted","before-gap","after-gap","west"],
            "config":{"time_limit_ms":2000,"max_iterations":0,"parallelism":1,"candidate_vehicles":1,"regret_batch":1,"schedule_beam":8}
        })).unwrap();
        p.validate().unwrap();
        let unchanged = serde_json::to_value(&p).unwrap();
        assert!(
            p.jobs[1..]
                .iter()
                .all(|job| job.allowed_vehicle_ids.is_none())
        );
        let net = Network::new(&p);
        let prefix = vec![StopRef {
            job: 0,
            activity: 0,
        }];
        let initial = State {
            routes: vec![
                schedule(&p, &net, 0, &prefix, None).unwrap(),
                schedule(&p, &net, 1, &[], None).unwrap(),
            ],
            unassigned: vec![1, 2, 3],
        };
        let eligible = eligibility(&p);
        let mut search = Search {
            p: &p,
            net,
            deadline: Instant::now() + Duration::from_secs(2),
            evaluations: 0,
            granular_evaluations: 0,
            rich_scheduled: 0,
            rich_accepted: 0,
            suffix_evaluations: 0,
            suffix_improvements: 0,
            eligible: &eligible,
            protected: vec![true; p.jobs.len()],
            frozen: vec![true, false, false, false],
            order_variant: 0,
            fast_mode: false,
            rng: Rng(p.config.seed),
        };
        let original_deadline = search.deadline;
        let (blocks, selected) = make_blocks(&search, &initial);
        let anchors = anchors(&search, &initial);
        let paths = chains(&search, &anchors, &blocks, &selected);
        assert_eq!(
            paths.len(),
            3,
            "The exact-endpoint graph cannot bridge the physical gap"
        );
        let paths = bridge_fragments(&mut search, &initial, &anchors, &blocks, paths);
        assert_eq!(paths.len(), 2);
        assert_eq!(search.deadline, original_deadline);
        let members: HashSet<_> = paths
            .iter()
            .flat_map(|path| &path.blocks)
            .flat_map(|&block| blocks[block].jobs.iter().copied())
            .collect();
        assert_eq!(members, HashSet::from([1, 2, 3]));
        let assignment = Assignment {
            owners: vec![None; p.vehicles.len()],
            search: &mut search,
            initial: &initial,
            anchors: &anchors,
            blocks: &blocks,
            paths,
            cache: HashMap::new(),
        };
        let result = assignment.run();
        assert!(result.unassigned.is_empty(), "{:?}", result.unassigned);
        assert_eq!(result.routes[0].stops[0], prefix[0]);
        assert_eq!(serde_json::to_value(&p).unwrap(), unchanged);
        let routes = result.routes;
        let solution = Solution {
            schema_version: 1,
            status: "complete_feasible".into(),
            dispatchable: true,
            termination: "iteration_limit".into(),
            total_distance_m: routes.iter().map(|r| r.distance_m).sum(),
            total_duration_s: routes.iter().map(|r| r.duration_s).sum(),
            total_fuel_used_l: routes.iter().map(|r| r.fuel_used_l).sum(),
            objective_cost: routes.iter().map(|r| r.objective_cost).sum(),
            routes,
            unassigned: Vec::new(),
            unassigned_priority: 0,
            statistics: Statistics::default(),
            data: p.provenance.clone(),
            warnings: Vec::new(),
        };
        crate::verify(&p, &solution).unwrap();
        assert!((solution.total_distance_m - 26.).abs() < EPS);
    }
}
