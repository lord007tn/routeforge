//! Read-only nearest-neighbor diagnosis against the exact frozen x-rank pool.
#[path = "../src/spatial.rs"]
#[allow(dead_code)] // Search convenience wrapper is unused by this diagnostic.
mod spatial;
use routeforge::{model::*, schedule::schedule, travel::Network};
use std::{collections::HashSet, fs, time::Instant};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 4, "spatial_probe problem solution samples");
    let p: Problem = serde_json::from_slice(&fs::read(&args[1]).unwrap()).unwrap();
    let s: Solution = serde_json::from_slice(&fs::read(&args[2]).unwrap()).unwrap();
    routeforge::verify(&p, &s).unwrap();
    let TravelData::SyntheticEuclidean { coordinates_m, .. } = &p.travel else {
        panic!("geometry only");
    };
    let points: Vec<_> = p
        .jobs
        .iter()
        .map(|j| coordinates_m[j.activities[0].places[0].location])
        .collect();
    let n = points.len();
    let k = 32.min(n.saturating_sub(1));
    let started = Instant::now();
    let tree = spatial::KdTree::new(&points).unwrap();
    let build_s = started.elapsed().as_secs_f64();
    let mut order: Vec<_> = (0..n).collect();
    order.sort_unstable_by(|&a, &b| points[a][0].total_cmp(&points[b][0]));
    let mut position = vec![0; n];
    for (i, &j) in order.iter().enumerate() {
        position[j] = i;
    }
    let net = Network::new(&p);
    let loc = |j: usize| p.jobs[j].activities[0].places[0].location;
    let rank = |a: usize, b: usize| {
        let u = &p.jobs[a].activities[0].places[0];
        let v = &p.jobs[b].activities[0].places[0];
        let (d, t) = net.base(loc(a), loc(b)).unwrap();
        d + (u.windows[0].start_s + u.service_s + t - v.windows[0].end_s).max(0.) * 0.1
    };
    let samples = args[3].parse::<usize>().unwrap().min(n);
    let mut recall = 0;
    let mut strict_misses = 0;
    let mut oracle_mismatches = 0;
    let mut visits = 0;
    let mut old_rank_sum = 0.;
    let mut exact_rank_sum = 0.;
    let started = Instant::now();
    let all_near: Vec<_> = (0..n)
        .map(|u| {
            let (v, count) = tree.nearest_with_visits(points[u], Some(u), k);
            visits += count;
            v
        })
        .collect();
    let query_s = started.elapsed().as_secs_f64();
    let started = Instant::now();
    let mut missed_pairs = vec![];
    for sample in 0..samples {
        let u = sample * n / samples;
        let pool: HashSet<_> = order[position[u].saturating_sub(96)..(position[u] + 97).min(n)]
            .iter()
            .copied()
            .collect();
        let mut old: Vec<_> = pool.iter().copied().filter(|&v| v != u).collect();
        old.sort_unstable_by(|&a, &b| rank(u, a).total_cmp(&rank(u, b)).then(a.cmp(&b)));
        old.truncate(k);
        let mut full: Vec<_> = (0..n).filter(|&v| v != u).collect();
        full.sort_unstable_by(|&a, &b| rank(u, a).total_cmp(&rank(u, b)).then(a.cmp(&b)));
        full.truncate(k);
        let mut kd = all_near[u].clone();
        kd.sort_unstable_by(|&a, &b| rank(u, a).total_cmp(&rank(u, b)).then(a.cmp(&b)));
        // Rounding permits different IDs at the same cutoff: compare sorted
        // actual rank values, not arbitrary membership inside distance ties.
        oracle_mismatches += usize::from(
            kd.iter()
                .zip(&full)
                .any(|(&a, &b)| (rank(u, a) - rank(u, b)).abs() > 1e-8),
        );
        recall += full.iter().filter(|&&v| pool.contains(&v)).count();
        let old_cutoff = old.last().map_or(f64::INFINITY, |&v| rank(u, v));
        for &v in &full {
            if !pool.contains(&v) && rank(u, v) < old_cutoff - 1e-8 {
                strict_misses += 1;
                missed_pairs.push((u, v));
            }
        }
        old_rank_sum += old.iter().map(|&v| rank(u, v)).sum::<f64>();
        exact_rank_sum += full.iter().map(|&v| rank(u, v)).sum::<f64>();
    }
    let oracle_s = started.elapsed().as_secs_f64();
    let vehicle: std::collections::HashMap<_, _> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(v, x)| (x.id.as_str(), v))
        .collect();
    let mut owner = vec![usize::MAX; n];
    let mut index = vec![0; n];
    let mut route_vehicles = vec![];
    for (r, route) in s.routes.iter().enumerate() {
        route_vehicles.push(vehicle[route.vehicle_id.as_str()]);
        for (i, stop) in route.stops.iter().enumerate() {
            owner[stop.job] = r;
            index[stop.job] = i;
        }
    }
    let mut proposals = vec![];
    for (u, v) in missed_pairs {
        let a = owner[u];
        let b = owner[v];
        if a == b || a == usize::MAX || b == usize::MAX {
            continue;
        }
        let ra = &s.routes[a];
        let rb = &s.routes[b];
        let i = index[u];
        let j = index[v];
        let av = route_vehicles[a];
        let bv = route_vehicles[b];
        let prev = if i == 0 {
            p.vehicles[av].start
        } else {
            loc(ra.stops[i - 1].job)
        };
        let next = if i + 1 == ra.stops.len() {
            p.vehicles[av].end
        } else {
            loc(ra.stops[i + 1].job)
        };
        for gap in [j, j + 1] {
            let before = if gap == 0 {
                p.vehicles[bv].start
            } else {
                loc(rb.stops[gap - 1].job)
            };
            let after = if gap == rb.stops.len() {
                p.vehicles[bv].end
            } else {
                loc(rb.stops[gap].job)
            };
            let delta =
                net.distance(prev, next) - net.distance(prev, loc(u)) - net.distance(loc(u), next)
                    + net.distance(before, loc(u))
                    + net.distance(loc(u), after)
                    - net.distance(before, after);
            if delta < -1e-6 {
                proposals.push((delta, u, a, b, i, gap));
            }
        }
    }
    proposals.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let improving_distance_proposals = proposals.len();
    let mut verified_moves = vec![];
    let mut replayed = 0;
    for (_, u, a, b, i, gap) in proposals.into_iter().take(1000) {
        replayed += 1;
        let mut aa = s.routes[a].stops.clone();
        let mut bb = s.routes[b].stops.clone();
        aa.remove(i);
        bb.insert(
            gap,
            StopRef {
                job: u,
                activity: 0,
            },
        );
        if let (Ok(ar), Ok(br)) = (
            schedule(&p, &net, route_vehicles[a], &aa, None),
            schedule(&p, &net, route_vehicles[b], &bb, None),
        ) {
            let saving = s.routes[a].objective_cost + s.routes[b].objective_cost
                - ar.objective_cost
                - br.objective_cost;
            if saving > 1e-6 {
                verified_moves.push(serde_json::json!({"job":u,"from_route":a,"to_route":b,"gap":gap,"objective_saving":saving}));
            }
        }
        if verified_moves.len() >= 20 {
            break;
        }
    }
    println!(
        "{}",
        serde_json::json!({"n":n,"samples":samples,"k":k,"build_s":build_s,"all_query_s":query_s,"oracle_s":oracle_s,"index_bytes":tree.index_storage_bytes(),"mean_nodes_per_query":visits as f64/n as f64,"old_pool_exact_ID_recall":recall as f64/(samples*k) as f64,"strict_rank_misses":strict_misses,"old_selected_rank_sum":old_rank_sum,"exact_selected_rank_sum":exact_rank_sum,"kd_rank_oracle_mismatches":oracle_mismatches,"improving_distance_proposals":improving_distance_proposals,"replayed_proposals":replayed,"feasible_improving_moves_absent_old_pool":verified_moves})
    );
}
