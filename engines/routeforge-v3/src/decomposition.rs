//! Independent compatibility components, and balanced spatial partitions of
//! large fleets for parallel kernel search. No shared station queues, stock,
//! transfers or global resource budgets exist in the current problem model.
use super::{State, empty_route, solve_seeded};
use crate::{drivers::DriverPolicy, model::*, travel::Network};
use rayon::prelude::*;
use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    sync::Arc,
    time::Instant,
};

struct Component {
    jobs: Vec<usize>,
    vehicles: Vec<usize>,
}

pub(super) struct Outcome {
    pub state: State,
    pub iterations: usize,
    pub evaluations: usize,
    pub workers: usize,
}

fn root(parents: &mut [usize], mut vertex: usize) -> usize {
    while parents[vertex] != vertex {
        parents[vertex] = parents[parents[vertex]];
        vertex = parents[vertex];
    }
    vertex
}

fn components(p: &Problem, eligible: &[Arc<[usize]>]) -> Option<(Vec<Component>, Vec<usize>)> {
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
    let mut groups = HashMap::<usize, Component>::new();
    let mut impossible = Vec::new();
    for (job, vehicles) in eligible.iter().enumerate() {
        if let Some(&vehicle) = vehicles.first() {
            groups
                .entry(root(&mut parents, vehicle))
                .or_insert_with(|| Component {
                    jobs: vec![],
                    vehicles: vec![],
                })
                .jobs
                .push(job);
            if groups.len() > 128 {
                return None;
            }
        } else {
            impossible.push(job);
        }
    }
    for vehicle in 0..p.vehicles.len() {
        if let Some(group) = groups.get_mut(&root(&mut parents, vehicle)) {
            group.vehicles.push(vehicle);
        }
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    if groups.len() < 2 || groups.iter().any(|group| group.jobs.len() < 32) {
        return None;
    }
    groups.sort_by_key(|group| group.vehicles[0]);
    Some((groups, impossible))
}

fn restrict(ids: &mut Option<Vec<String>>, allowed: &HashSet<&str>) {
    if let Some(ids) = ids {
        ids.retain(|id| allowed.contains(id.as_str()));
    }
}

fn derive(p: &Problem, group: &Component, budget_ms: u64) -> (Problem, Vec<usize>) {
    let mut vehicles: Vec<_> = group
        .vehicles
        .iter()
        .map(|&vehicle| p.vehicles[vehicle].clone())
        .collect();
    let ids: HashSet<_> = vehicles.iter().map(|vehicle| vehicle.id.as_str()).collect();
    let mut jobs: Vec<_> = group.jobs.iter().map(|&job| p.jobs[job].clone()).collect();
    for job in &mut jobs {
        restrict(&mut job.allowed_vehicle_ids, &ids);
        job.forbidden_vehicle_ids
            .retain(|id| ids.contains(id.as_str()));
        for activity in &mut job.activities {
            for place in &mut activity.places {
                restrict(&mut place.allowed_vehicle_ids, &ids);
            }
        }
    }
    let job_ids: HashSet<_> = jobs.iter().map(|job| job.id.as_str()).collect();
    let required_job_ids = p
        .required_job_ids
        .iter()
        .filter(|id| job_ids.contains(id.as_str()))
        .cloned()
        .collect();
    let mut fuel_stations: Vec<_> = p
        .fuel_stations
        .iter()
        .filter_map(|station| {
            if station
                .allowed_vehicle_ids
                .as_ref()
                .is_some_and(|allowed| !allowed.iter().any(|id| ids.contains(id.as_str())))
            {
                return None;
            }
            let mut station = station.clone();
            restrict(&mut station.allowed_vehicle_ids, &ids);
            Some(station)
        })
        .collect();
    let mut config = p.config.clone();
    config.time_limit_ms = budget_ms.max(1);
    config.parallelism = 1; // Also prevents recursive component decomposition.
    config.regret_batch = 1;
    // Each vehicle keeps its own exclusive driver chain.
    let assignments: Vec<_> = p
        .driver_policy
        .assignments
        .iter()
        .filter(|a| ids.contains(a.vehicle_id.as_str()))
        .cloned()
        .collect();
    let used: HashSet<&str> = assignments
        .iter()
        .flat_map(|a| {
            std::iter::once(a.initial_driver_id.as_str())
                .chain(a.handovers.iter().map(|h| h.to_driver_id.as_str()))
        })
        .collect();
    let mut driver_policy = if p.driver_policy.is_empty() {
        p.driver_policy.clone()
    } else {
        DriverPolicy {
            drivers: p
                .driver_policy
                .drivers
                .iter()
                .filter(|d| used.contains(d.id.as_str()))
                .cloned()
                .collect(),
            assignments,
        }
    };
    // A part needs only its referenced locations. Copying a million names and
    // points, or a whole travel matrix, for every small part spent the wave's
    // allocation on setup. Keep every facility, historical place and directed
    // condition endpoint; a matrix part keeps the directed costs between them.
    let mut rest_areas = p.rest_areas.clone();
    let mut conditions = p.conditions.clone();
    let mut locations = Vec::new();
    {
        for v in &vehicles {
            locations.extend([v.start, v.end]);
            locations.extend(&v.visited_locations);
            locations.extend(v.reload.as_ref().and_then(|r| r.location));
        }
        locations.extend(
            jobs.iter()
                .flat_map(|j| &j.activities)
                .flat_map(|a| &a.places)
                .map(|pl| pl.location),
        );
        locations.extend(fuel_stations.iter().map(|s| s.location));
        locations.extend(rest_areas.iter().map(|a| a.location));
        locations.extend(
            driver_policy
                .assignments
                .iter()
                .flat_map(|a| &a.handovers)
                .map(|h| h.location),
        );
        locations.extend(conditions.iter().filter_map(|c| c.arc).flatten());
        locations.sort_unstable();
        locations.dedup();
        let local: HashMap<_, _> = locations
            .iter()
            .enumerate()
            .map(|(i, &global)| (global, i))
            .collect();
        for v in &mut vehicles {
            v.start = local[&v.start];
            v.end = local[&v.end];
            for l in &mut v.visited_locations {
                *l = local[l];
            }
            if let Some(l) = v.reload.as_mut().and_then(|r| r.location.as_mut()) {
                *l = local[l];
            }
        }
        for pl in jobs
            .iter_mut()
            .flat_map(|j| &mut j.activities)
            .flat_map(|a| &mut a.places)
        {
            pl.location = local[&pl.location];
        }
        for s in &mut fuel_stations {
            s.location = local[&s.location];
        }
        for a in &mut rest_areas {
            a.location = local[&a.location];
        }
        for h in driver_policy
            .assignments
            .iter_mut()
            .flat_map(|a| &mut a.handovers)
        {
            h.location = local[&h.location];
        }
        for arc in conditions.iter_mut().filter_map(|c| c.arc.as_mut()) {
            for l in arc {
                *l = local[l];
            }
        }
    }
    let travel = match &p.travel {
        TravelData::SyntheticEuclidean {
            coordinates_m,
            speed_mps,
            distance_rounding_m,
        } => TravelData::SyntheticEuclidean {
            coordinates_m: locations.iter().map(|&l| coordinates_m[l]).collect(),
            speed_mps: *speed_mps,
            distance_rounding_m: *distance_rounding_m,
        },
        TravelData::Matrix {
            distances_m,
            durations_s,
        } => {
            let part = |rows: &[Vec<Option<f64>>]| -> Vec<Vec<Option<f64>>> {
                locations
                    .iter()
                    .map(|&from| locations.iter().map(|&to| rows[from][to]).collect())
                    .collect()
            };
            TravelData::Matrix {
                distances_m: part(distances_m),
                durations_s: part(durations_s),
            }
        }
    };
    let problem = Problem {
        schema_version: p.schema_version,
        problem_type: p.problem_type,
        locations: locations.iter().map(|&l| p.locations[l].clone()).collect(),
        resources: p.resources.clone(),
        travel,
        vehicles,
        jobs,
        cargo_policy: p.cargo_policy.clone(),
        driver_policy,
        transfers: vec![], // Coupled transfers are coordinated before component routing.
        required_job_ids,
        fuel_stations,
        rest_areas,
        conditions,
        objective: p.objective.clone(),
        config,
        provenance: p.provenance.clone(),
    };
    (problem, locations)
}

fn seed_fragment(
    p: &Problem,
    group: &Component,
    incumbent: &State,
    locations: &[usize],
) -> Option<Solution> {
    let local: HashMap<_, _> = locations
        .iter()
        .enumerate()
        .map(|(i, &global)| (global, i))
        .collect();
    let indices: HashMap<_, _> = group
        .jobs
        .iter()
        .enumerate()
        .map(|(local, &global)| (global, local))
        .collect();
    let mut routes = Vec::new();
    for &vehicle in &group.vehicles {
        if incumbent.routes[vehicle].stops.is_empty() {
            continue;
        }
        let mut route = incumbent.routes[vehicle].clone();
        for stop in &mut route.stops {
            stop.job = *indices.get(&stop.job)?;
        }
        for visit in &mut route.visits {
            visit.location = *local.get(&visit.location)?;
        }
        routes.push(route);
    }
    Some(Solution {
        schema_version: 1,
        status: "partial_feasible".into(),
        dispatchable: false,
        termination: "component_hint".into(),
        routes,
        unassigned: vec![],
        total_distance_m: 0.,
        total_duration_s: 0.,
        total_fuel_used_l: 0.,
        objective_cost: 0.,
        unassigned_priority: 0,
        statistics: Statistics::default(),
        data: p.provenance.clone(),
        warnings: vec![],
    })
}

fn copied_shared_bytes(p: &Problem) -> usize {
    let locations = p.locations.iter().fold(0usize, |sum, name| {
        sum.saturating_add(std::mem::size_of::<String>() + name.len())
    });
    let travel = match &p.travel {
        TravelData::Matrix {
            distances_m,
            durations_s,
        } => distances_m
            .iter()
            .chain(durations_s)
            .fold(0usize, |sum, row| {
                sum.saturating_add(row.len().saturating_mul(std::mem::size_of::<Option<f64>>()))
            }),
        TravelData::SyntheticEuclidean { coordinates_m, .. } => coordinates_m
            .len()
            .saturating_mul(std::mem::size_of::<[f64; 2]>()),
    };
    locations.saturating_add(travel)
}

fn replay(p: &Problem, state: &mut State) -> Option<()> {
    let full = state.unassigned.is_empty();
    let routes: Vec<_> = std::mem::take(&mut state.routes)
        .into_iter()
        .filter(|route| !route.stops.is_empty())
        .collect();
    let candidate = Solution {
        schema_version:1,status:if full {"complete_feasible"} else {"partial_feasible"}.into(),
        dispatchable:state.missing_required(p)==0 && (full || p.config.allow_partial),termination:"independent_components".into(),
        unassigned:state.unassigned.iter().map(|&job| Unassigned { job_id:p.jobs[job].id.clone(),code:"component_search_unassigned".into(),
            detail:"The bounded component search did not assign this job; no infeasibility proof is implied.".into() }).collect(),
        total_distance_m:routes.iter().map(|route| route.distance_m).sum(),
        total_duration_s:routes.iter().map(|route| route.duration_s).sum(),
        total_fuel_used_l:routes.iter().map(|route| route.fuel_used_l).sum(),
        objective_cost:routes.iter().map(|route| route.objective_cost).sum(),routes,
        unassigned_priority:state.priority(p),statistics:Statistics::default(),data:p.provenance.clone(),warnings:vec![],
    };
    crate::verify::verify(p, &candidate).ok()?;
    let vehicles: HashMap<_, _> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(index, vehicle)| (vehicle.id.as_str(), index))
        .collect();
    state.routes = p
        .vehicles
        .iter()
        .map(|vehicle| empty_route(&vehicle.id))
        .collect();
    for route in candidate.routes {
        let vehicle = *vehicles.get(route.vehicle_id.as_str())?;
        state.routes[vehicle] = route;
    }
    Some(())
}

/// Balanced spatial partitions of a large fleet problem, solved in parallel by
/// the fleet kernel until `deadline`. Jobs anchored at one location stay
/// together; incumbent routes, single-vehicle work and locked prefixes stay
/// with their vehicle; synchronized transfer pairs stay together; each part
/// receives vehicles of every eligibility role in proportion to its demand.
/// Every part's plan passed independent verification on its derived problem,
/// which keeps the whole problem's travel, vehicles and driver chains. The
/// caller repairs and improves the merged plan across parts. Requests below
/// `min_jobs` are not split; `construct_only` parts build their plans and do
/// not search. None when partitioning does not apply or a part fails.
#[allow(clippy::too_many_arguments)]
pub(super) fn partition(
    p: &Problem,
    eligible: &[Arc<[usize]>],
    incumbent: Option<&State>,
    deadline: Instant,
    round: usize,
    warm: bool,
    min_jobs: usize,
    construct_only: bool,
) -> Option<Outcome> {
    let min_jobs = std::env::var("ROUTEFORGE_PARTITION_MIN_JOBS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(min_jobs);
    if p.config.parallelism < 2
        || p.vehicles.len() < 2
        || p.jobs.len() < min_jobs.max(2)
        || Instant::now() >= deadline
    {
        return None;
    }
    let net = Network::new(p);
    let far = 1e15;
    // The shorter direction, as in `Ctx::between`.
    let d = |a: usize, b: usize| net.distance(a, b).min(net.distance(b, a)).min(far);
    // Anchor: the first activity's location and 30-minute release bucket, so a
    // dense location (a depot) can spread over several parts.
    let mut anchor: Vec<(usize, i64)> = p
        .jobs
        .iter()
        .map(|j| {
            let place = j.activities.first().and_then(|a| a.places.first());
            let loc = place.map_or(0, |pl| pl.location);
            let release = place
                .and_then(|pl| pl.windows.first())
                .map_or(0., |w| w.start_s);
            (loc, (release / 1800.).floor() as i64)
        })
        .collect();
    // Keep insertion neighborhoods bounded as fleets grow. Several waves of
    // smaller parts share the same worker and wall-time allowance; creating one
    // huge part per worker made the million-activity constructor miss most work.
    let parts = p
        .config
        .parallelism
        .min((p.jobs.len() / 500).max(2))
        .max(p.jobs.len().div_ceil(8192))
        .min(128);
    let chunk = (p.jobs.len() / (3 * parts)).max(1);
    let mut sizes: HashMap<(usize, i64), usize> = HashMap::new();
    for &a in &anchor {
        *sizes.entry(a).or_default() += 1;
    }
    // A group larger than a third of a part (all depot pickups at the start,
    // say) is dealt out in chunks so no part has to take all of it.
    let mut seen: HashMap<(usize, i64), usize> = HashMap::new();
    for a in anchor.iter_mut() {
        if sizes[a] > chunk {
            let pieces = sizes[a].div_ceil(chunk) as i64;
            let i = seen.entry(*a).or_default();
            let piece = (*i as i64) % pieces;
            *i += 1;
            a.1 = a.1 * 1_000_000 + piece;
        }
    }
    let mut counts: HashMap<(usize, i64), usize> = HashMap::new();
    let mut per_location: HashMap<usize, usize> = HashMap::new();
    for &a in &anchor {
        *counts.entry(a).or_default() += 1;
        *per_location.entry(a.0).or_default() += 1;
    }
    let mut anchors: Vec<((usize, i64), usize)> = counts.into_iter().collect();
    anchors.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut locations: Vec<(usize, usize)> = per_location.into_iter().collect();
    locations.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let k = parts.min(anchors.len());
    if k < 2 {
        return None;
    }
    // Farthest-point centres over locations, then capacity-balanced assignment
    // of anchor groups to the nearest centre with room.
    // Later rounds start from another busy location, so borders move.
    let mut centers = vec![locations[(round * 7) % locations.len()].0];
    let mut gap: Vec<f64> = locations.iter().map(|&(a, _)| d(a, centers[0])).collect();
    while centers.len() < k {
        let (i, best) = gap.iter().enumerate().max_by(|x, y| x.1.total_cmp(y.1))?;
        // Fewer distinct locations than parts: reuse the busiest ones.
        let c = if *best > 0. {
            locations[i].0
        } else {
            locations[centers.len() % locations.len()].0
        };
        centers.push(c);
        for (x, &(a, _)) in locations.iter().enumerate() {
            gap[x] = gap[x].min(d(a, c));
        }
    }
    let cap = (p.jobs.len() as f64 / k as f64 * 1.1).ceil() as usize;
    let mut load = vec![0usize; k];
    let mut part_of_anchor: HashMap<(usize, i64), usize> = HashMap::new();
    for &(a, n) in &anchors {
        let mut order: Vec<usize> = (0..k).collect();
        order.sort_by(|&x, &y| {
            d(a.0, centers[x])
                .total_cmp(&d(a.0, centers[y]))
                .then(load[x].cmp(&load[y]))
        });
        let choice = order
            .iter()
            .copied()
            .find(|&x| load[x] + n <= cap)
            .unwrap_or_else(|| (0..k).min_by_key(|&x| load[x]).expect("k >= 2"));
        load[choice] += n;
        part_of_anchor.insert(a, choice);
    }
    let mut part: Vec<usize> = anchor.iter().map(|a| part_of_anchor[a]).collect();
    // Work that must stay with one vehicle follows the vehicle's majority part.
    let nv = p.vehicles.len();
    let job_index: HashMap<&str, usize> = p
        .jobs
        .iter()
        .enumerate()
        .map(|(i, j)| (j.id.as_str(), i))
        .collect();
    let mut fixed: Vec<Option<usize>> = vec![None; p.jobs.len()];
    if let Some(state) = incumbent {
        for (v, route) in state.routes.iter().enumerate() {
            for stop in &route.stops {
                fixed[stop.job] = Some(v);
            }
        }
    }
    for (v, vehicle) in p.vehicles.iter().enumerate() {
        for lock in &vehicle.locked_prefix {
            if let Some(&j) = job_index.get(lock.job_id.as_str()) {
                fixed[j] = Some(v);
            }
        }
    }
    for (j, vehicles) in eligible.iter().enumerate() {
        if vehicles.len() == 1 {
            fixed[j] = Some(vehicles[0]);
        }
    }
    let mut votes = vec![vec![0u32; k]; nv];
    for (j, owner) in fixed.iter().enumerate() {
        if let Some(v) = *owner {
            votes[v][part[j]] += 1;
        }
    }
    let mut vpart: Vec<Option<usize>> = votes
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .max_by_key(|(_, n)| **n)
                .filter(|(_, n)| **n > 0)
                .map(|(x, _)| x)
        })
        .collect();
    for (j, owner) in fixed.iter().enumerate() {
        if let Some(v) = *owner {
            part[j] = vpart[v].expect("voted");
        }
    }
    let pairs: Vec<(String, String)> =
        crate::transfers::KERNEL_TRANSFERS.with(|x| x.borrow().clone());
    for (a, b) in &pairs {
        if let (Some(&x), Some(&y)) = (job_index.get(a.as_str()), job_index.get(b.as_str())) {
            if fixed[y].is_none() {
                part[y] = part[x];
            } else if fixed[x].is_none() {
                part[x] = part[y];
            }
        }
    }
    // Vehicle roles: which large job classes (shared eligibility lists) they serve.
    let mut class_of: HashMap<usize, usize> = HashMap::new();
    let mut classes: Vec<(usize, Vec<usize>)> = Vec::new(); // (representative job, jobs per part)
    let mut job_class = vec![0usize; p.jobs.len()];
    for (j, vehicles) in eligible.iter().enumerate() {
        let key = vehicles.as_ptr() as usize;
        let c = *class_of.entry(key).or_insert_with(|| {
            classes.push((j, vec![0; k]));
            classes.len() - 1
        });
        job_class[j] = c;
        classes[c].1[part[j]] += 1;
    }
    let mut by_size: Vec<usize> = (0..classes.len()).collect();
    by_size.sort_by_key(|&c| std::cmp::Reverse(classes[c].1.iter().sum::<usize>()));
    let role_classes: Vec<usize> = by_size.into_iter().take(64).collect();
    let mut role = vec![0u64; nv];
    for (bit, &c) in role_classes.iter().enumerate() {
        for &v in eligible[classes[c].0].iter() {
            role[v] |= 1 << bit;
        }
    }
    let mut groups_by_role: HashMap<u64, Vec<usize>> = HashMap::new();
    for (v, &bits) in role.iter().enumerate() {
        groups_by_role.entry(bits).or_default().push(v);
    }
    let mut roles: Vec<(u64, Vec<usize>)> = groups_by_role.into_iter().collect();
    roles.sort_by_key(|(r, _)| *r);
    for (bits, vehicles) in &roles {
        let mut demand = vec![0f64; k];
        for (bit, &c) in role_classes.iter().enumerate() {
            if bits & (1 << bit) != 0 {
                for (x, n) in classes[c].1.iter().enumerate() {
                    demand[x] += *n as f64;
                }
            }
        }
        let total: f64 = demand.iter().sum();
        let n = vehicles.len() as f64;
        let quota: Vec<f64> = demand
            .iter()
            .map(|x| {
                if total > 0. {
                    n * x / total
                } else {
                    n / k as f64
                }
            })
            .collect();
        let mut target: Vec<usize> = quota.iter().map(|q| q.floor() as usize).collect();
        let mut rest: Vec<usize> = (0..k).collect();
        rest.sort_by(|&x, &y| {
            (quota[y] - quota[y].floor()).total_cmp(&(quota[x] - quota[x].floor()))
        });
        let mut missing = vehicles.len() - target.iter().sum::<usize>();
        for &x in rest.iter().cycle().take(missing.min(k * 2)) {
            if missing == 0 {
                break;
            }
            target[x] += 1;
            missing -= 1;
        }
        let mut have = vec![0usize; k];
        for &v in vehicles {
            if let Some(x) = vpart[v] {
                have[x] += 1;
            }
        }
        let mut free: Vec<usize> = vehicles
            .iter()
            .copied()
            .filter(|&v| vpart[v].is_none())
            .collect();
        let mut order: Vec<usize> = (0..k).collect();
        order.sort_by_key(|&x| std::cmp::Reverse(target[x].saturating_sub(have[x])));
        for &x in &order {
            let need = target[x].saturating_sub(have[x]);
            if need == 0 || free.is_empty() {
                continue;
            }
            free.sort_by(|&a, &b| {
                d(p.vehicles[a].start, centers[x]).total_cmp(&d(p.vehicles[b].start, centers[x]))
            });
            for v in free.drain(..need.min(free.len())) {
                vpart[v] = Some(x);
                have[x] += 1;
            }
        }
        for (i, v) in free.into_iter().enumerate() {
            vpart[v] = Some(order[i % k]);
        }
    }
    let vpart: Vec<usize> = vpart.into_iter().map(|x| x.unwrap_or(0)).collect();
    // Every job must keep an eligible vehicle in its part.
    let mut class_parts: Vec<Vec<u32>> = vec![vec![0; k]; classes.len()];
    for (c, (rep, _)) in classes.iter().enumerate() {
        for &v in eligible[*rep].iter() {
            class_parts[c][vpart[v]] += 1;
        }
    }
    let mut impossible = Vec::new();
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); k];
    let mut moved = 0usize;
    for j in 0..p.jobs.len() {
        let row = &class_parts[job_class[j]];
        if eligible[j].is_empty() {
            impossible.push(j);
            continue;
        }
        if row[part[j]] == 0 {
            part[j] = (0..k).max_by_key(|&x| row[x]).expect("k >= 2");
            moved += 1;
        }
        members[part[j]].push(j);
    }
    let mut fleets: Vec<Vec<usize>> = vec![Vec::new(); k];
    for (v, &x) in vpart.iter().enumerate() {
        fleets[x].push(v);
    }
    let groups: Vec<Component> = members
        .into_iter()
        .zip(fleets)
        .filter(|(jobs, vehicles)| !jobs.is_empty() || !vehicles.is_empty())
        .map(|(jobs, vehicles)| Component { jobs, vehicles })
        .collect();
    let budget_ms = deadline
        .saturating_duration_since(Instant::now())
        .as_millis() as u64;
    if budget_ms < 50
        || groups
            .iter()
            .any(|g| g.vehicles.is_empty() && !g.jobs.is_empty())
    {
        return None;
    }
    let diag = std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some();
    let started = Instant::now();
    let workers = p.config.parallelism.min(groups.len());
    let waves = groups.len().div_ceil(workers);
    let per_part_ms = budget_ms / waves as u64;
    let stay = super::fleet_kernel::Stay::current();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(workers)
        .build()
        .ok()?;
    let results = pool
        .install(|| {
            groups
                .par_iter()
                .map(|group| {
                    let remaining = deadline
                        .saturating_duration_since(Instant::now())
                        .as_millis() as u64;
                    let (mut derived, locations) =
                        derive(p, group, remaining.min(per_part_ms).max(1));
                    if construct_only {
                        derived.config.max_iterations = 0;
                    }
                    let ids: HashSet<&str> = derived.jobs.iter().map(|j| j.id.as_str()).collect();
                    let local: Vec<(String, String)> = pairs
                        .iter()
                        .filter(|(a, b)| ids.contains(a.as_str()) && ids.contains(b.as_str()))
                        .cloned()
                        .collect();
                    let hint = match incumbent {
                        Some(state) => {
                            Some(seed_fragment(p, group, state, &locations).ok_or_else(|| {
                                vec!["incumbent route crosses a partition".to_owned()]
                            })?)
                        }
                        None => None,
                    };
                    crate::transfers::KERNEL_TRANSFERS.with(|x| *x.borrow_mut() = local);
                    super::fleet_kernel::FORCE_PURE.with(|f| f.set(true));
                    // A later round, or a caller's plan, continues a search.
                    super::fleet_kernel::WARM_START.with(|w| w.set(warm));
                    let local = stay
                        .as_ref()
                        .map(|s| s.restricted(&group.jobs, &group.vehicles));
                    let solved = super::fleet_kernel::Stay::scoped(local, || {
                        solve_seeded(&derived, hint.as_ref())
                    });
                    super::fleet_kernel::WARM_START.with(|w| w.set(false));
                    super::fleet_kernel::FORCE_PURE.with(|f| f.set(false));
                    crate::transfers::KERNEL_TRANSFERS.with(|x| x.borrow_mut().clear());
                    let mut solution = solved?;
                    for route in &mut solution.routes {
                        for stop in &mut route.stops {
                            stop.job = group.jobs[stop.job];
                        }
                        for visit in &mut route.visits {
                            visit.location = locations[visit.location];
                        }
                    }
                    Ok::<_, Vec<String>>(solution)
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .ok()?;
    let by_id: HashMap<_, _> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(index, vehicle)| (vehicle.id.as_str(), index))
        .collect();
    let mut state = State {
        routes: p
            .vehicles
            .iter()
            .map(|vehicle| empty_route(&vehicle.id))
            .collect(),
        unassigned: impossible,
    };
    let (mut iterations, mut evaluations) = (0, 0);
    for solution in results {
        iterations += solution.statistics.iterations;
        evaluations += solution.statistics.candidate_evaluations;
        for route in solution.routes {
            let vehicle = *by_id.get(route.vehicle_id.as_str())?;
            state.routes[vehicle] = route;
        }
        for missing in solution.unassigned {
            state
                .unassigned
                .push(*job_index.get(missing.job_id.as_str())?);
        }
    }
    state.unassigned.sort_unstable();
    state.unassigned.dedup();
    if diag {
        eprintln!(
            "{}",
            serde_json::json!({"event":"fleet_partitions","round":round,"construct_only":construct_only,"parts":groups.len(),"workers":workers,"waves":waves,"elapsed_ms":started.elapsed().as_millis(),
            "roles":roles.len(),"classes":classes.len(),"moved_for_eligibility":moved,
            "jobs":groups.iter().map(|g| g.jobs.len()).collect::<Vec<_>>(),
            "vehicles":groups.iter().map(|g| g.vehicles.len()).collect::<Vec<_>>(),
            "served":p.jobs.len() - state.unassigned.len()})
        );
    }
    Some(Outcome {
        state,
        iterations,
        evaluations,
        workers,
    })
}

/// Return None without mutating the incumbent when a guard or derived solve
/// fails. The ordinary global search then uses the remaining deadline/floor.
pub(super) fn solve(
    p: &Problem,
    eligible: &[Arc<[usize]>],
    incumbent: Option<&State>,
    deadline: Instant,
) -> Option<Outcome> {
    // Driver identities and transfer rendezvous are coupled across components.
    if !p.driver_policy.is_empty() || !p.transfers.is_empty() {
        return None;
    }
    if p.config.parallelism < 2 || p.jobs.len() < 64 || Instant::now() >= deadline {
        return None;
    }
    if matches!(&p.travel, TravelData::Matrix { .. }) && p.locations.len() > 2000 {
        return None;
    }
    let (groups, impossible) = components(p, eligible)?;
    let workers = p.config.parallelism.min(groups.len());
    if copied_shared_bytes(p).saturating_mul(workers) > 512 * 1024 * 1024 {
        return None;
    }
    let waves = groups.len().div_ceil(workers);
    let budget_ms = deadline
        .saturating_duration_since(Instant::now())
        .as_millis() as u64
        / waves as u64;
    if budget_ms < 10 {
        return None;
    }
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(workers)
        .build()
        .ok()?;
    let stay = super::fleet_kernel::Stay::current();
    let results = pool
        .install(|| {
            groups
                .par_iter()
                .map(|group| {
                    let remaining_ms = deadline
                        .saturating_duration_since(Instant::now())
                        .as_millis() as u64;
                    let (derived, locations) = derive(p, group, budget_ms.min(remaining_ms).max(1));
                    let hint = match incumbent {
                        Some(state) => {
                            Some(seed_fragment(p, group, state, &locations).ok_or_else(|| {
                                vec!["cross-component incumbent route".to_owned()]
                            })?)
                        }
                        None => None,
                    };
                    let local = stay
                        .as_ref()
                        .map(|s| s.restricted(&group.jobs, &group.vehicles));
                    let mut solution = super::fleet_kernel::Stay::scoped(local, || {
                        solve_seeded(&derived, hint.as_ref())
                    })?;
                    for route in &mut solution.routes {
                        for stop in &mut route.stops {
                            stop.job = group.jobs[stop.job];
                        }
                        for visit in &mut route.visits {
                            visit.location = locations[visit.location];
                        }
                    }
                    Ok::<_, Vec<String>>(solution)
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .ok()?;
    let by_id: HashMap<_, _> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(index, vehicle)| (vehicle.id.as_str(), index))
        .collect();
    let by_job: HashMap<_, _> = p
        .jobs
        .iter()
        .enumerate()
        .map(|(index, job)| (job.id.as_str(), index))
        .collect();
    let mut state = State {
        routes: p
            .vehicles
            .iter()
            .map(|vehicle| empty_route(&vehicle.id))
            .collect(),
        unassigned: impossible,
    };
    let mut iterations = 0;
    let mut evaluations = 0;
    for solution in results {
        iterations += solution.statistics.iterations;
        evaluations += solution.statistics.candidate_evaluations;
        for route in solution.routes {
            let vehicle = *by_id.get(route.vehicle_id.as_str())?;
            state.routes[vehicle] = route;
        }
        for missing in solution.unassigned {
            state.unassigned.push(*by_job.get(missing.job_id.as_str())?);
        }
    }
    state.unassigned.sort_unstable();
    state.unassigned.dedup();
    replay(p, &mut state)?;
    if let Some(floor) = incumbent {
        if state.compare(floor, p) != Ordering::Less {
            state = floor.clone();
        }
    }
    if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
        eprintln!(
            "{}",
            serde_json::json!({"event":"independent_components","components":groups.len(),"workers":workers,
            "per_component_budget_ms":budget_ms,"served_jobs":p.jobs.len()-state.unassigned.len(),"iterations":iterations})
        );
    }
    Some(Outcome {
        state,
        iterations,
        evaluations,
        workers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn compact_oracle_preserves_facilities_history_arcs_and_warm_visit_identity() {
        let p: Problem = serde_json::from_value(json!({
            "locations":(0..16).map(|i|format!("loc-{i}")).collect::<Vec<_>>(),"resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":(0..16).map(|i|[100. * i as f64,0.]).collect::<Vec<_>>(),"speed_mps":100.},
            "vehicles":[
                {"id":"excluded","start":0,"end":0,"capacity":[1.],"shift":{"start_s":0.,"end_s":10000.}},
                {"id":"kept","start":1,"end":3,"capacity":[1.],"visited_locations":[9],"max_places":20,"shift":{"start_s":0.,"end_s":10000.}}
            ],
            "jobs":[
                {"id":"excluded-job","activities":[{"id":"visit","kind":"visit","load_change":[0.],"places":[{"location":2,"windows":[{"start_s":0.,"end_s":10000.}]}]}]},
                {"id":"kept-job","activities":[{"id":"visit","kind":"visit","load_change":[0.],"places":[{"location":4,"windows":[{"start_s":0.,"end_s":10000.}]},{"location":6,"windows":[{"start_s":0.,"end_s":10000.}]}]}]}
            ],"required_job_ids":["kept-job"],
            "fuel_stations":[{"id":"station","location":5,"litres_per_second":1.,"windows":[{"start_s":0.,"end_s":10000.}]}],
            "rest_areas":[{"id":"rest","location":7}],
            "conditions":[{"kind":"traffic","arc":[13,15],"start_s":0.,"end_s":10000.,"duration_multiplier":2.}],
            "driver_policy":{"drivers":[
                {"id":"d0","working_windows":[{"start_s":0.,"end_s":10000.}]},
                {"id":"d1","working_windows":[{"start_s":0.,"end_s":10000.}]},
                {"id":"relief","working_windows":[{"start_s":0.,"end_s":10000.}]}
            ],"assignments":[
                {"vehicle_id":"excluded","initial_driver_id":"d0"},
                {"vehicle_id":"kept","initial_driver_id":"d1","handovers":[{"id":"swap","to_driver_id":"relief","location":11,
                    "window":{"start_s":100.,"end_s":1000.},"buffer_s":10.,"replacement_ready_at_s":100.}]}
            ]}
        })).unwrap();
        p.validate().unwrap();
        let group = Component {
            jobs: vec![1],
            vehicles: vec![1],
        };
        let (local, locations) = derive(&p, &group, 1000);
        local.validate().unwrap();
        assert_eq!(locations, vec![1, 3, 4, 5, 6, 7, 9, 11, 13, 15]);
        let vehicle = &local.vehicles[0];
        assert_eq!((vehicle.start, vehicle.end), (0, 1));
        assert_eq!(vehicle.visited_locations, vec![6]);
        assert_eq!(local.fuel_stations[0].location, 3);
        assert_eq!(local.rest_areas[0].location, 5);
        assert_eq!(local.driver_policy.assignments[0].handovers[0].location, 7);
        assert_eq!(local.conditions[0].arc, Some([8, 9]));
        assert_eq!(local.jobs[0].activities[0].places[1].location, 4);
        let original = crate::schedule::schedule(
            &p,
            &Network::new(&p),
            1,
            &[StopRef {
                job: 1,
                activity: 0,
            }],
            None,
        )
        .unwrap();
        let retimed = crate::schedule::schedule(
            &local,
            &Network::new(&local),
            0,
            &[StopRef {
                job: 0,
                activity: 0,
            }],
            None,
        )
        .unwrap();
        assert_eq!(original.distance_m, retimed.distance_m);
        assert_eq!(original.duration_s, retimed.duration_s);
        let state = State {
            routes: vec![empty_route("excluded"), original],
            unassigned: vec![0],
        };
        let hint = seed_fragment(&p, &group, &state, &locations).unwrap();
        assert_eq!(
            hint.routes[0]
                .visits
                .iter()
                .map(|v| v.location)
                .collect::<Vec<_>>(),
            vec![0, 2, 1]
        );

        let mut reload = p.clone();
        reload.driver_policy.assignments[1].handovers.clear();
        reload.vehicles[1].reload = Some(Reload {
            location: Some(12),
            service_s: 1.,
            max_trips: Some(2),
        });
        let (local, _) = derive(&reload, &group, 1000);
        local.validate().unwrap();
        let depot = local.vehicles[0].reload.as_ref().unwrap().location.unwrap();
        assert_eq!(local.locations[depot], "loc-12");

        // A travel matrix is cut down to the same locations and keeps every
        // directed cost between them.
        let mut road = p.clone();
        let n = road.locations.len();
        let metres = |a: usize, b: usize| {
            if a == b {
                0.
            } else {
                100. * a.abs_diff(b) as f64 + if a > b { 7. } else { 0. }
            }
        };
        road.travel = TravelData::Matrix {
            distances_m: (0..n)
                .map(|a| (0..n).map(|b| Some(metres(a, b))).collect())
                .collect(),
            durations_s: (0..n)
                .map(|a| (0..n).map(|b| Some(metres(a, b) / 10.)).collect())
                .collect(),
        };
        road.validate().unwrap();
        let (local, kept) = derive(&road, &group, 1000);
        local.validate().unwrap();
        assert_eq!(kept, locations);
        let TravelData::Matrix {
            distances_m,
            durations_s,
        } = &local.travel
        else {
            panic!("a matrix part keeps a matrix");
        };
        assert_eq!(distances_m.len(), kept.len());
        for (i, &a) in kept.iter().enumerate() {
            assert_eq!(distances_m[i].len(), kept.len());
            for (j, &b) in kept.iter().enumerate() {
                assert_eq!(distances_m[i][j], Some(metres(a, b)));
                assert_eq!(durations_s[i][j], Some(metres(a, b) / 10.));
            }
        }
        let stop = |job: usize| [StopRef { job, activity: 0 }];
        let whole =
            crate::schedule::schedule(&road, &Network::new(&road), 1, &stop(1), None).unwrap();
        let part =
            crate::schedule::schedule(&local, &Network::new(&local), 0, &stop(0), None).unwrap();
        assert_eq!(whole.distance_m, part.distance_m);
        assert_eq!(whole.duration_s, part.duration_s);
    }
}
