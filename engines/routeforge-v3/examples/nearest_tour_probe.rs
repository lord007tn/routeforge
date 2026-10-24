//! Exact old-constructor tour identity and timing, no route witness as seed.
#[path = "../src/spatial.rs"]
#[allow(dead_code)]
mod spatial;
use routeforge::{model::*, travel::Network};
use std::{fs, time::Instant};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 2);
    let p: Problem = serde_json::from_slice(&fs::read(&args[1]).unwrap()).unwrap();
    p.validate().unwrap();
    let TravelData::SyntheticEuclidean {
        coordinates_m,
        distance_rounding_m,
        ..
    } = &p.travel
    else {
        panic!("geometry");
    };
    let net = Network::new(&p);
    let n = p.jobs.len();
    let loc: Vec<_> = p
        .jobs
        .iter()
        .map(|j| j.activities[0].places[0].location)
        .collect();
    let first = (0..n)
        .max_by(|&a, &b| {
            net.distance(p.vehicles[0].start, loc[a])
                .total_cmp(&net.distance(p.vehicles[0].start, loc[b]))
        })
        .unwrap();
    let started = Instant::now();
    let points: Vec<_> = loc.iter().map(|&l| coordinates_m[l]).collect();
    let mut index = spatial::ActiveIndex::new(&points).unwrap();
    let mut order = vec![first];
    index.remove(first);
    let mut current = first;
    while let Some(next) = index.take_nearest_ranked(points[current], *distance_rounding_m, false) {
        order.push(next);
        current = next;
    }
    let indexed_s = started.elapsed().as_secs_f64();
    let started = Instant::now();
    let mut used = vec![false; n];
    let mut scan = Vec::with_capacity(n);
    let mut current = first;
    loop {
        used[current] = true;
        scan.push(current);
        if scan.len() == n {
            break;
        }
        current = (0..n)
            .filter(|&i| !used[i])
            .min_by(|&a, &b| {
                net.distance(loc[current], loc[a])
                    .total_cmp(&net.distance(loc[current], loc[b]))
            })
            .unwrap();
    }
    let scan_s = started.elapsed().as_secs_f64();
    assert_eq!(order, scan);
    let hash = order.iter().fold(0xcbf29ce484222325u64, |h, &j| {
        (h ^ j as u64).wrapping_mul(0x100000001b3)
    });
    println!(
        "{}",
        serde_json::json!({"n":n,"same_tour":true,"tour_hash_fnv64":format!("{hash:016x}"),"indexed_s":indexed_s,"full_scan_s":scan_s,"speedup":scan_s/indexed_s})
    );
}
