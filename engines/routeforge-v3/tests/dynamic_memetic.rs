// Compile the same production source with cfg(test) for the exhaustive,
// test-only exchange and exact-cover diagnostic entry points.
use routeforge::{model, penalized_population, schedule, static_search, travel, verify};
#[path = "../src/dynamic_memetic.rs"]
mod dynamic_memetic;
use model::*;
use serde_json::json;
use std::time::{Duration, Instant};
fn problem(n: usize) -> Problem {
    serde_json::from_value(json!({"locations":(0..=n).map(|i|format!("l{i}")).collect::<Vec<_>>(),"resources":["units"],
      "travel":{"kind":"matrix","distances_m":(0..=n).map(|a|(0..=n).map(|b|if a==b{0.}else{1.}).collect::<Vec<_>>()).collect::<Vec<_>>(),
      "durations_s":(0..=n).map(|a|(0..=n).map(|b|if a==b{0.}else{1.}).collect::<Vec<_>>()).collect::<Vec<_>>()},
      "vehicles":(0..n).map(|i|json!({"id":format!("v{i}"),"start":0,"end":0,"capacity":[3.],"fixed_start":true,"shift":{"start_s":0.,"end_s":100.}})).collect::<Vec<_>>(),
      "jobs":(0..n).map(|i|json!({"id":format!("j{i}"),"initial_load":[1.],"activities":[{"id":"drop","kind":"delivery","load_change":[-1.],
         "places":[{"location":i+1,"service_s":0.,"windows":[{"start_s":0.,"end_s":100.}]}]}]})).collect::<Vec<_>>()
    })).unwrap()
}
fn permutations(a: &mut [usize], i: usize, result: &mut Vec<Vec<usize>>) {
    if i == a.len() {
        result.push(a.to_vec());
        return;
    }
    for k in i..a.len() {
        a.swap(i, k);
        permutations(a, i + 1, result);
        a.swap(i, k);
    }
}
#[test]
fn composable_warp_matches_sequential_directed_service_windows_and_capacity() {
    let mut p = problem(5);
    let mut permutations_list = vec![];
    permutations(&mut [0, 1, 2, 3, 4], 0, &mut permutations_list);
    let mut count = 0;
    for variant in 0..24 {
        let mut matrix = vec![vec![Some(0.); 6]; 6];
        for (a, row) in matrix.iter_mut().enumerate() {
            for (b, x) in row.iter_mut().enumerate() {
                if a != b {
                    *x = Some(((a * 37 + b * 17 + variant * 11) % 29) as f64 / 4.);
                }
            }
        }
        p.travel = TravelData::Matrix {
            distances_m: matrix.clone(),
            durations_s: matrix,
        };
        for (i, j) in p.jobs.iter_mut().enumerate() {
            let place = &mut j.activities[0].places[0];
            let start = ((i * 7 + variant * 3) % 17) as f64 / 2.;
            place.windows = vec![Window {
                start_s: start,
                end_s: start + ((i + variant) % 8 + 1) as f64,
            }];
            place.service_s = ((i + variant) % 5) as f64 / 4.;
        }
        for v in &mut p.vehicles {
            v.shift.end_s = 12. + variant as f64 / 2.;
        }
        let weights = penalized_population::Penalties {
            capacity: vec![2.],
            time_warp: 3.,
        };
        for order in &permutations_list {
            let expected = penalized_population::score_route(&p, order, &weights).unwrap();
            let (cost, warp, capacity) = dynamic_memetic::diagnostic_score(&p, order).unwrap();
            assert!((cost - expected.base_cost).abs() < 1e-8);
            assert!(
                (warp - expected.time_warp).abs() < 1e-8,
                "variant={variant},order={order:?},got={warp},expected={}",
                expected.time_warp
            );
            assert_eq!(capacity, expected.capacity_excess);
            count += 1;
        }
    }
    assert_eq!(count, 2880);
}
#[test]
fn no_deadline_floor_or_incomplete_hint_regression() {
    let p = problem(8);
    let net = travel::Network::new(&p);
    let original: Vec<_> = (0..8)
        .map(|v| {
            schedule::schedule(
                &p,
                &net,
                v,
                &[StopRef {
                    job: v,
                    activity: 0,
                }],
                None,
            )
            .unwrap()
        })
        .collect();
    let mut routes = original.clone();
    let stats = dynamic_memetic::improve(
        &p,
        &mut routes,
        Instant::now(),
        dynamic_memetic::Config::default(),
    );
    assert!(!stats.supported);
    assert_eq!(
        serde_json::to_value(&routes).unwrap(),
        serde_json::to_value(&original).unwrap()
    );
    let stats = dynamic_memetic::improve(
        &p,
        &mut routes,
        Instant::now() + Duration::from_millis(100),
        dynamic_memetic::Config::default(),
    );
    assert!(stats.supported);
    assert!(routes.iter().map(|r| r.objective_cost).sum::<f64>() <= 16. + EPS);
    let mut seen: Vec<_> = routes
        .iter()
        .flat_map(|r| r.stops.iter().map(|s| s.job))
        .collect();
    seen.sort_unstable();
    assert_eq!(seen, (0..8).collect::<Vec<_>>());
    let mut incomplete = original;
    incomplete[0] = schedule::schedule(&p, &net, 0, &[], None).unwrap();
    assert!(
        !dynamic_memetic::improve(
            &p,
            &mut incomplete,
            Instant::now() + Duration::from_millis(100),
            dynamic_memetic::Config::default()
        )
        .supported
    );
}
#[test]
fn operational_rich_profiles_are_not_relaxed_into_static_labels() {
    let mut p = problem(5);
    assert!(dynamic_memetic::supports(&p));
    p.jobs[0].activities[0].places[0].windows.push(Window {
        start_s: 110.,
        end_s: 120.,
    });
    assert!(!dynamic_memetic::supports(&p));
    p.jobs[0].activities[0].places[0].windows.pop();
    p.vehicles[0].max_route_duration_s = Some(10.);
    assert!(!dynamic_memetic::supports(&p));
}

#[test]
fn full_gap_exchange_matches_independent_cartesian_removal_insertion_oracle() {
    let mut p = problem(5);
    let mut orders = vec![];
    permutations(&mut [0, 1, 2, 3, 4], 0, &mut orders);
    let weights = penalized_population::Penalties {
        capacity: vec![17.],
        time_warp: 2.3,
    };
    let mut cases = 0;
    for variant in 0..4 {
        let mut matrix = vec![vec![Some(0.); 6]; 6];
        for (a, row) in matrix.iter_mut().enumerate() {
            for (b, x) in row.iter_mut().enumerate() {
                if a != b {
                    *x = Some(((a * 13 + b * 7 + variant * 5) % 23) as f64 / 4.);
                }
            }
        }
        p.travel = TravelData::Matrix {
            distances_m: matrix.clone(),
            durations_s: matrix,
        };
        for (i, j) in p.jobs.iter_mut().enumerate() {
            let start = ((i * 3 + variant) % 7) as f64;
            j.activities[0].places[0].windows = vec![Window {
                start_s: start,
                end_s: start + 3.,
            }];
        }
        for order in orders.iter().step_by(5) {
            let routes = vec![order[..3].to_vec(), order[3..].to_vec()];
            for i in 0..3 {
                for j in 0..2 {
                    let jobs = [routes[0][i], routes[1][j]];
                    let candidate =
                        dynamic_memetic::diagnostic_exchange(&p, routes.clone(), jobs, &weights)
                            .unwrap();
                    let score = |r: &[usize]| {
                        penalized_population::score_route(&p, r, &weights)
                            .unwrap()
                            .penalized(&weights)
                    };
                    let actual = score(&candidate[0]) + score(&candidate[1]);
                    let mut a = routes[0].clone();
                    a.remove(i);
                    let mut b = routes[1].clone();
                    b.remove(j);
                    let mut expected = f64::INFINITY;
                    for x in 0..=a.len() {
                        for y in 0..=b.len() {
                            let mut left = a.clone();
                            left.insert(x, jobs[1]);
                            let mut right = b.clone();
                            right.insert(y, jobs[0]);
                            expected = expected.min(score(&left) + score(&right));
                        }
                    }
                    assert!(
                        (actual - expected).abs() < 1e-8,
                        "variant={variant},routes={routes:?},jobs={jobs:?}"
                    );
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 576);
}

#[test]
fn restricted_column_dual_branch_search_matches_independent_fleet_bounded_subset_dp() {
    let n = 6;
    let full = (1usize << n) - 1;
    for variant in 0..40 {
        let columns: Vec<_> = (1..=full)
            .filter(|&mask| mask.count_ones() <= 1 || (mask * 17 + variant * 23) % 7 < 3)
            .map(|mask| {
                let jobs = (0..n).filter(|&j| mask & (1 << j) != 0).collect::<Vec<_>>();
                let cost = ((mask * 31 + variant * 17) % 37) as f64 / 4.;
                (jobs, cost)
            })
            .collect();
        for fleet in 1..=6 {
            let mut dp = vec![vec![f64::INFINITY; full + 1]; fleet + 1];
            dp[0][0] = 0.;
            for k in 0..fleet {
                for mask in 0..=full {
                    for (jobs, cost) in &columns {
                        let bits = jobs.iter().fold(0usize, |m, &j| m | (1 << j));
                        if mask & bits == 0 {
                            dp[k + 1][mask | bits] = dp[k + 1][mask | bits].min(dp[k][mask] + cost);
                        }
                    }
                }
            }
            let expected = (1..=fleet)
                .map(|k| dp[k][full])
                .fold(f64::INFINITY, f64::min);
            let found = dynamic_memetic::diagnostic_cover(
                n,
                &columns,
                fleet,
                1e9,
                Instant::now() + Duration::from_secs(1),
            );
            if expected.is_finite() {
                let (cost, selected) = found.unwrap();
                assert!(
                    (cost - expected).abs() < 1e-8,
                    "variant={variant},fleet={fleet}"
                );
                let mut seen = vec![false; n];
                for i in selected {
                    for &j in &columns[i].0 {
                        assert!(!seen[j]);
                        seen[j] = true;
                    }
                }
                assert!(seen.iter().all(|v| *v));
            } else {
                assert!(found.is_none());
            }
        }
    }
    assert!(
        dynamic_memetic::diagnostic_cover(n, &[(vec![0], 1.)], 6, 1e9, Instant::now()).is_none()
    );
}

#[test]
fn route_cover_word_boundaries_and_vehicle_count_are_exact() {
    let n = 130;
    let mut columns = vec![
        ((0..n).collect(), 2.),
        ((0..64).collect(), 0.75),
        ((64..n).collect(), 0.75),
    ];
    for group in 0..3 {
        columns.push(((0..n).filter(|j| j % 3 == group).collect(), 0.1));
    }
    for (fleet, expected) in [(1, 2.), (2, 1.5), (3, 0.3)] {
        let (cost, selected) = dynamic_memetic::diagnostic_cover(
            n,
            &columns,
            fleet,
            1e9,
            Instant::now() + Duration::from_secs(1),
        )
        .unwrap();
        assert!((cost - expected).abs() < 1e-8);
        assert!(selected.len() <= fleet);
    }
}
