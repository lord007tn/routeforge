use routeforge::{model::*, penalized_population as penalty, schedule::schedule, travel::Network};
use serde_json::json;
use std::time::{Duration, Instant};

fn problem(n: usize, vehicles: usize, capacity: f64) -> Problem {
    serde_json::from_value(json!({
        "locations":(0..=n).map(|i|format!("l{i}")).collect::<Vec<_>>(),"resources":["units"],
        "travel":{"kind":"matrix","distances_m":(0..=n).map(|a|(0..=n).map(|b|if a==b {0.}else{1.}).collect::<Vec<_>>()).collect::<Vec<_>>(),
            "durations_s":(0..=n).map(|a|(0..=n).map(|b|if a==b {0.}else{1.}).collect::<Vec<_>>()).collect::<Vec<_>>()},
        "vehicles":(0..vehicles).map(|i|json!({"id":format!("v{i}"),"start":0,"end":0,"capacity":[capacity],
            "fixed_start":true,"shift":{"start_s":0.,"end_s":100.}})).collect::<Vec<_>>(),
        "jobs":(0..n).map(|i|json!({"id":format!("j{i}"),"initial_load":[1.],"activities":[{"id":"drop","kind":"delivery","load_change":[-1.],
            "places":[{"location":i+1,"service_s":0.,"windows":[{"start_s":0.,"end_s":100.}]}]}]})).collect::<Vec<_>>()
    })).unwrap()
}
fn solution(p: &Problem, routes: Vec<Route>) -> Solution {
    let routes: Vec<_> = routes.into_iter().filter(|r| !r.stops.is_empty()).collect();
    Solution {
        schema_version: 1,
        status: "complete_feasible".into(),
        dispatchable: true,
        termination: "test".into(),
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
fn permutations(values: &mut [usize], position: usize, result: &mut Vec<Vec<usize>>) {
    if position == values.len() {
        result.push(values.to_vec());
        return;
    }
    for i in position..values.len() {
        values.swap(i, position);
        permutations(values, position + 1, result);
        values.swap(i, position);
    }
}
#[test]
fn time_warp_counts_each_lateness_once_and_includes_service_depot_and_capacity() {
    let mut p = problem(2, 2, 1.);
    p.vehicles.iter_mut().for_each(|v| v.shift.end_s = 10.);
    p.objective.per_distance_m = 2.;
    p.objective.per_vehicle = 7.;
    p.jobs[0].activities[0].places[0].service_s = 2.;
    p.jobs[0].activities[0].places[0].windows[0].end_s = 5.;
    p.jobs[1].activities[0].places[0].service_s = 1.;
    p.jobs[1].activities[0].places[0].windows[0].end_s = 8.;
    let matrix = vec![
        vec![Some(0.), Some(8.), Some(1.)],
        vec![Some(1.), Some(0.), Some(4.)],
        vec![Some(3.), Some(1.), Some(0.)],
    ];
    p.travel = TravelData::Matrix {
        distances_m: matrix.clone(),
        durations_s: matrix,
    };
    p.validate().unwrap();
    let penalties = penalty::Penalties {
        capacity: vec![10.],
        time_warp: 2.,
    };
    let score = penalty::score_route(&p, &[0, 1], &penalties).unwrap();
    assert_eq!(score.distance, 15.);
    assert_eq!(score.base_cost, 37.);
    assert_eq!(score.capacity_excess, vec![1.]);
    // A: arrive8,warp3,service at5..7. B: arrive11,warp3,service8..9.
    // Return at12 adds2 beyond the depot close10. This is not 3+6+8.
    assert_eq!(score.time_warp, 8.);
    assert_eq!(score.penalized(&penalties), 63.);
    assert!(!score.feasible());
    let empty = penalty::score_route(&p, &[], &penalties).unwrap();
    assert_eq!(empty.base_cost, 0.);
    assert!(empty.feasible());
}

#[test]
fn high_penalty_repair_can_open_empty_vehicles_instead_of_truncating_cargo() {
    let p = problem(4, 4, 1.);
    let repaired = penalty::educate_candidate(
        &p,
        &[vec![0, 1, 2, 3]],
        &penalty::Penalties {
            capacity: vec![10.],
            time_warp: 10.,
        },
        // This asserts complete cargo-preserving repair, not a 100 ms SLA.
        Instant::now() + Duration::from_secs(1),
    )
    .unwrap();
    let result = solution(&p, repaired.feasible_routes.unwrap());
    routeforge::verify(&p, &result).unwrap();
    assert_eq!(result.routes.len(), 4);
    assert_eq!(result.objective_cost, 8.);
    assert_eq!(
        result.routes.iter().map(|r| r.stops.len()).sum::<usize>(),
        4
    );
}

#[test]
fn normalized_penalties_preserve_resource_units_and_scale_with_objective_cost() {
    let p = problem(4, 4, 2.);
    let initial = penalty::normalized_penalties(&p).unwrap();
    let old = penalty::score_route(&p, &[0, 1, 2, 3], &initial)
        .unwrap()
        .penalized(&initial);
    let mut scaled = p.clone();
    for v in &mut scaled.vehicles {
        v.capacity[0] *= 0.01;
    }
    for job in &mut scaled.jobs {
        job.initial_load[0] *= 0.01;
        job.activities[0].load_change[0] *= 0.01;
    }
    let weights = penalty::normalized_penalties(&scaled).unwrap();
    assert!((weights.capacity[0] - initial.capacity[0] * 100.).abs() < EPS);
    let score = penalty::score_route(&scaled, &[0, 1, 2, 3], &weights)
        .unwrap()
        .penalized(&weights);
    assert!((score - old).abs() < EPS);
    scaled.objective.per_distance_m *= 3.;
    let tripled = penalty::normalized_penalties(&scaled).unwrap();
    assert!((tripled.capacity[0] - weights.capacity[0] * 3.).abs() < EPS);
    assert!((tripled.time_warp - weights.time_warp * 3.).abs() < EPS);
}

#[test]
fn zero_penalties_match_full_scheduler_feasibility_on_directed_service_window_oracle() {
    let mut p = problem(6, 3, 3.);
    if let TravelData::Matrix {
        distances_m,
        durations_s,
    } = &mut p.travel
    {
        for a in 0..7 {
            for b in 0..7 {
                distances_m[a][b] = Some(if a == b {
                    0.
                } else {
                    ((a * 17 + b * 13) % 19 + 1) as f64
                });
                durations_s[a][b] = Some(if a == b {
                    0.
                } else {
                    ((a * 3 + b * 11) % 7 + 1) as f64
                });
            }
        }
    }
    for (j, job) in p.jobs.iter_mut().enumerate() {
        let place = &mut job.activities[0].places[0];
        place.service_s = (j % 3) as f64;
        place.windows[0] = Window {
            start_s: (j * 3) as f64,
            end_s: (j * 3 + 15) as f64,
        };
    }
    let weights = penalty::Penalties {
        capacity: vec![2.],
        time_warp: 3.,
    };
    let net = Network::new(&p);
    let mut all = vec![];
    permutations(&mut [0, 1, 2, 3, 4, 5], 0, &mut all);
    for order in all {
        for count in [1, 2, 3, 4] {
            let order = &order[..count];
            let score = penalty::score_route(&p, order, &weights).unwrap();
            let stops: Vec<_> = order
                .iter()
                .map(|&job| StopRef { job, activity: 0 })
                .collect();
            let scheduled = schedule(&p, &net, 0, &stops, None);
            assert_eq!(score.feasible(), scheduled.is_ok(), "{order:?}");
            if let Ok(route) = scheduled {
                assert!((score.base_cost - route.objective_cost).abs() < EPS);
            }
        }
    }
}

fn barrier() -> (Problem, Vec<Vec<usize>>) {
    let mut p = problem(6, 3, 2.);
    let mut distance = vec![vec![Some(100.); 7]; 7];
    let mut duration = distance.clone();
    for i in 0..7 {
        distance[i][i] = Some(0.);
        duration[i][i] = Some(0.);
    }
    for i in 0..3 {
        let a = i + 1;
        let m = i + 4;
        let next = (i + 1) % 3 + 4;
        distance[0][a] = Some(1.);
        duration[0][a] = Some(1.);
        distance[a][0] = Some(1.);
        duration[a][0] = Some(1.);
        distance[m][0] = Some(1.);
        duration[m][0] = Some(1.);
        distance[a][m] = Some(10.);
        duration[a][m] = Some(10.);
        distance[a][next] = Some(1.);
        duration[a][next] = Some(10.);
        p.jobs[i].activities[0].places[0].windows[0] = Window {
            start_s: 1.,
            end_s: 1.,
        };
        p.jobs[i + 3].activities[0].places[0].windows[0] = Window {
            start_s: 11.,
            end_s: 20.,
        };
    }
    for a in 4..7 {
        for b in 4..7 {
            if a != b {
                distance[a][b] = Some(1.);
                duration[a][b] = Some(1.);
            }
        }
    }
    p.travel = TravelData::Matrix {
        distances_m: distance,
        durations_s: duration,
    };
    p.validate().unwrap();
    (p, vec![vec![0, 3], vec![1, 4], vec![2, 5]])
}

#[test]
fn capacity_infeasible_bridge_escapes_a_proven_two_route_feasible_barrier() {
    let (p, initial) = barrier();
    let net = Network::new(&p);
    let routes: Vec<_> = initial
        .iter()
        .enumerate()
        .map(|(v, jobs)| {
            schedule(
                &p,
                &net,
                v,
                &jobs
                    .iter()
                    .map(|&job| StopRef { job, activity: 0 })
                    .collect::<Vec<_>>(),
                None,
            )
            .unwrap()
        })
        .collect();
    let incumbent = solution(&p, routes);
    assert_eq!(incumbent.objective_cost, 36.);
    routeforge::verify(&p, &incumbent).unwrap();
    // Exhaust every ordering and split of every two-route union, beyond just
    // swap/relocate. No feasible two-route reoptimization improves cost24.
    for a in 0..3 {
        for b in a + 1..3 {
            let mut jobs: Vec<_> = initial[a].iter().chain(&initial[b]).copied().collect();
            let mut orders = vec![];
            permutations(&mut jobs, 0, &mut orders);
            let mut best = f64::INFINITY;
            for order in orders {
                for split in 1..4 {
                    let left: Vec<_> = order[..split]
                        .iter()
                        .map(|&job| StopRef { job, activity: 0 })
                        .collect();
                    let right: Vec<_> = order[split..]
                        .iter()
                        .map(|&job| StopRef { job, activity: 0 })
                        .collect();
                    if let (Ok(left), Ok(right)) = (
                        schedule(&p, &net, a, &left, None),
                        schedule(&p, &net, b, &right, None),
                    ) {
                        best = best.min(left.objective_cost + right.objective_cost);
                    }
                }
            }
            assert_eq!(best, 24.);
        }
    }
    let result = penalty::educate_candidate(
        &p,
        &initial,
        &penalty::Penalties {
            capacity: vec![5.],
            time_warp: 100.,
        },
        Instant::now() + Duration::from_millis(200),
    )
    .unwrap();
    assert!(
        result.statistics.infeasible_accepted > 0,
        "the test must cross a real infeasible intermediate assignment"
    );
    let improved = solution(&p, result.feasible_routes.unwrap());
    routeforge::verify(&p, &improved).unwrap();
    assert_eq!(improved.objective_cost, 9.);
    assert_eq!(
        improved.routes.iter().map(|r| r.stops.len()).sum::<usize>(),
        6
    );
}

#[test]
fn public_search_preserves_feasible_floor_and_rejects_unmodeled_live_and_distance_state() {
    let (mut p, jobs) = barrier();
    let net = Network::new(&p);
    let mut routes: Vec<_> = jobs
        .iter()
        .enumerate()
        .map(|(v, r)| {
            schedule(
                &p,
                &net,
                v,
                &r.iter()
                    .map(|&job| StopRef { job, activity: 0 })
                    .collect::<Vec<_>>(),
                None,
            )
            .unwrap()
        })
        .collect();
    let original = serde_json::to_vec(&routes).unwrap();
    assert!(!penalty::improve(&p, &mut routes, Instant::now()).supported);
    assert_eq!(serde_json::to_vec(&routes).unwrap(), original);
    p.vehicles[0].max_distance_m = Some(1000.);
    assert!(!penalty::supports(&p));
    p.vehicles[0].max_distance_m = None;
    p.jobs[0].already_onboard = true;
    assert!(!penalty::supports(&p));
    p.jobs[0].already_onboard = false;
    let stats = penalty::improve(&p, &mut routes, Instant::now() + Duration::from_millis(200));
    assert!(stats.supported && stats.offspring > 0);
    let result = solution(&p, routes);
    routeforge::verify(&p, &result).unwrap();
    assert!(result.objective_cost <= 36.);
    let mut star = result.routes.clone();
    let stats = penalty::improve_with_config(
        &p,
        &mut star,
        Instant::now() + Duration::from_millis(200),
        penalty::PopulationConfig {
            swap_star: true,
            ..penalty::PopulationConfig::default()
        },
    );
    assert!(
        stats.swap_star_evaluations > 0,
        "the optional full-gap phase must actually run"
    );
    let star = solution(&p, star);
    routeforge::verify(&p, &star).unwrap();
    assert!(star.objective_cost <= result.objective_cost);
    assert!(
        penalty::educate_candidate(
            &p,
            &[vec![0, 0, 1, 2, 3, 4]],
            &penalty::Penalties {
                capacity: vec![5.],
                time_warp: 1.
            },
            Instant::now() + Duration::from_millis(100)
        )
        .is_none()
    );
}

#[test]
fn worker_seeded_search_preserves_the_verified_floor_and_rejects_live_state() {
    let (p, jobs) = barrier();
    let net = Network::new(&p);
    let initial: Vec<_> = jobs
        .iter()
        .enumerate()
        .map(|(v, jobs)| {
            schedule(
                &p,
                &net,
                v,
                &jobs
                    .iter()
                    .map(|&job| StopRef { job, activity: 0 })
                    .collect::<Vec<_>>(),
                None,
            )
            .unwrap()
        })
        .collect();
    for seed in [0, 7, 0x9e37_79b9_7f4a_7c15] {
        let mut routes = initial.clone();
        let stats = penalty::improve_seeded(
            &p,
            &mut routes,
            Instant::now() + Duration::from_millis(150),
            seed,
        );
        assert!(stats.supported && stats.offspring > 0);
        let result = solution(&p, routes);
        routeforge::verify(&p, &result).unwrap();
        assert!(result.objective_cost <= 36.);
        assert_eq!(
            result.routes.iter().map(|r| r.stops.len()).sum::<usize>(),
            6
        );
    }
    let mut live = p.clone();
    live.jobs[0].already_onboard = true;
    let mut routes = initial.clone();
    let original = serde_json::to_vec(&routes).unwrap();
    let stats = penalty::improve_with_config_seeded(
        &live,
        &mut routes,
        Instant::now() + Duration::from_millis(100),
        penalty::PopulationConfig::default(),
        17,
    );
    assert!(!stats.supported);
    assert_eq!(serde_json::to_vec(&routes).unwrap(), original);
    assert!(!penalty::improve_seeded(&p, &mut routes, Instant::now(), 31).supported);
    assert_eq!(serde_json::to_vec(&routes).unwrap(), original);
}
