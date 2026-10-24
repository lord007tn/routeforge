use routeforge::{model::*, schedule, split_population, travel};
use serde_json::json;
use std::time::{Duration, Instant};

fn problem(n: usize, vehicles: usize, capacity: f64) -> Problem {
    serde_json::from_value(json!({
        "locations":(0..=n).map(|i|format!("l{i}")).collect::<Vec<_>>(),"resources":["units"],
        "travel":{"kind":"matrix","distances_m":(0..=n).map(|a|(0..=n).map(|b|if a==b {0.} else {1.}).collect::<Vec<_>>()).collect::<Vec<_>>(),
            "durations_s":(0..=n).map(|a|(0..=n).map(|b|if a==b {0.} else {1.}).collect::<Vec<_>>()).collect::<Vec<_>>()},
        "vehicles":(0..vehicles).map(|i|json!({"id":format!("v{i}"),"start":0,"end":0,"capacity":[capacity],
            "shift":{"start_s":0.,"end_s":100.}})).collect::<Vec<_>>(),
        "jobs":(0..n).map(|i|json!({"id":format!("j{i}"),"initial_load":[1.],"activities":[
            {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":i+1,
                "service_s":1.,"windows":[{"start_s":0.,"end_s":100.}]}]}]})).collect::<Vec<_>>(),
        "config":{"parallelism":1,"max_iterations":0,"time_limit_ms":200}
    })).unwrap()
}

fn routes(p: &Problem, jobs: &[Vec<usize>]) -> Vec<Route> {
    let net = travel::Network::new(p);
    (0..p.vehicles.len())
        .map(|v| {
            let stops: Vec<_> = jobs
                .get(v)
                .into_iter()
                .flatten()
                .map(|&job| StopRef { job, activity: 0 })
                .collect();
            schedule::schedule(p, &net, v, &stops, None).unwrap()
        })
        .collect()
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

fn enumerate_partitions(p: &Problem, order: &[usize]) -> f64 {
    let net = travel::Network::new(p);
    (0..1usize << (order.len() - 1))
        .filter_map(|mask| {
            let mut pieces = vec![vec![]];
            for (i, &job) in order.iter().enumerate() {
                pieces
                    .last_mut()
                    .unwrap()
                    .push(StopRef { job, activity: 0 });
                if i + 1 < order.len() && mask & (1 << i) != 0 {
                    pieces.push(vec![]);
                }
            }
            if pieces.len() > p.vehicles.len() {
                return None;
            }
            pieces
                .iter()
                .enumerate()
                .map(|(v, stops)| {
                    schedule::schedule(p, &net, v, stops, None)
                        .ok()
                        .map(|r| r.objective_cost)
                })
                .sum::<Option<f64>>()
        })
        .min_by(f64::total_cmp)
        .unwrap_or(f64::INFINITY)
}

#[test]
fn fixed_order_matches_exhaustive_full_scheduler_partitions_with_directed_windows() {
    for seed in 0..6 {
        for fleet in [2, 3, 6] {
            let mut p = problem(6, fleet, 3.);
            p.objective.per_vehicle = (seed % 3) as f64 * 2.;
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
                            ((a * 17 + b * 13 + seed * 7) % 19 + 1) as f64
                        });
                        durations_s[a][b] = Some(if a == b {
                            0.
                        } else {
                            ((a * 3 + b * 11 + seed) % 7 + 1) as f64
                        });
                    }
                }
            }
            for (j, job) in p.jobs.iter_mut().enumerate() {
                let start = ((j * 7 + seed * 3) % 30) as f64;
                job.activities[0].places[0].windows = vec![Window {
                    start_s: start,
                    end_s: start + 20.,
                }];
                job.activities[0].places[0].service_s = (j % 3) as f64;
            }
            p.validate().unwrap();
            let order = [0, 2, 4, 1, 5, 3];
            let expected = enumerate_partitions(&p, &order);
            let split = split_population::split_fixed_order(
                &p,
                &order,
                Instant::now() + Duration::from_secs(1),
            );
            if expected.is_finite() {
                let split = split.unwrap();
                assert!(
                    (split.objective_cost - expected).abs() < EPS,
                    "seed{seed}/fleet{fleet}"
                );
                assert!(split.routes.len() <= fleet);
                let result = solution(&p, routes(&p, &split.routes));
                assert!((result.objective_cost - expected).abs() < EPS);
                routeforge::verify(&p, &result).unwrap();
            } else {
                assert!(split.is_none());
            }
        }
    }
}

#[test]
fn limited_fleet_split_and_nonmetric_later_depot_return_are_not_pruned() {
    let mut p = problem(6, 2, 3.);
    if let TravelData::Matrix { distances_m, .. } = &mut p.travel {
        for (a, row) in distances_m.iter_mut().enumerate() {
            for (b, value) in row.iter_mut().enumerate() {
                *value = Some(if a == b {
                    0.
                } else if a == 0 || b == 0 {
                    1.
                } else {
                    10.
                });
            }
        }
    }
    let split = split_population::split_fixed_order(
        &p,
        &[0, 1, 2, 3, 4, 5],
        Instant::now() + Duration::from_secs(1),
    )
    .unwrap();
    assert_eq!(split.routes.len(), 2);
    assert_eq!(split.objective_cost, 44.);
    routeforge::verify(&p, &solution(&p, routes(&p, &split.routes))).unwrap();

    let mut p = problem(2, 1, 2.);
    p.vehicles[0].shift.end_s = 20.;
    if let TravelData::Matrix {
        distances_m,
        durations_s,
    } = &mut p.travel
    {
        distances_m[1][0] = Some(100.);
        durations_s[1][0] = Some(100.);
    }
    let split =
        split_population::split_fixed_order(&p, &[0, 1], Instant::now() + Duration::from_secs(1))
            .unwrap();
    assert_eq!(split.routes, vec![vec![0, 1]]);
    assert_eq!(split.objective_cost, 3.);
    routeforge::verify(&p, &solution(&p, routes(&p, &split.routes))).unwrap();
}

#[test]
fn only_shift_implied_route_duration_limits_are_accepted_without_projection() {
    let mut p = problem(6, 2, 3.);
    for vehicle in &mut p.vehicles {
        vehicle.max_route_duration_s = Some(100.);
    }
    assert!(split_population::supports(&p));
    let order = [0, 1, 2, 3, 4, 5];
    let split =
        split_population::split_fixed_order(&p, &order, Instant::now() + Duration::from_secs(1))
            .unwrap();
    let expected = enumerate_partitions(&p, &order);
    assert!((split.objective_cost - expected).abs() < EPS);
    routeforge::verify(&p, &solution(&p, routes(&p, &split.routes))).unwrap();
    p.vehicles[0].max_route_duration_s = Some(99.);
    assert!(!split_population::supports(&p));
    assert!(
        split_population::split_fixed_order(&p, &order, Instant::now() + Duration::from_secs(1))
            .is_none()
    );
}

#[test]
fn population_keeps_verified_full_coverage_cost_floor_and_refuses_rich_or_malformed_inputs() {
    let mut p = problem(6, 2, 3.);
    p.travel = TravelData::SyntheticEuclidean {
        coordinates_m: vec![
            [0., 0.],
            [1., 0.],
            [2., 0.],
            [3., 0.],
            [100., 0.],
            [101., 0.],
            [102., 0.],
        ],
        speed_mps: 10.,
        distance_rounding_m: None,
    };
    let mut incumbent = routes(&p, &[vec![0, 3, 1], vec![4, 2, 5]]);
    let original = serde_json::to_vec(&incumbent).unwrap();
    let before: f64 = incumbent.iter().map(|r| r.objective_cost).sum();
    let stats = split_population::improve(
        &p,
        &mut incumbent,
        Instant::now() + Duration::from_millis(200),
    );
    assert!(stats.supported && stats.educated > 0 && stats.offspring > 0);
    let result = solution(&p, incumbent.clone());
    routeforge::verify(&p, &result).unwrap();
    assert!(result.objective_cost < before);
    assert_eq!(incumbent.iter().map(|r| r.stops.len()).sum::<usize>(), 6);
    let unchanged = serde_json::to_vec(&incumbent).unwrap();
    assert!(!split_population::improve(&p, &mut incumbent, Instant::now()).supported);
    assert_eq!(unchanged, serde_json::to_vec(&incumbent).unwrap());
    p.vehicles[1].capacity[0] = 4.;
    assert!(
        !split_population::improve(
            &p,
            &mut incumbent,
            Instant::now() + Duration::from_millis(100)
        )
        .supported
    );
    assert_eq!(unchanged, serde_json::to_vec(&incumbent).unwrap());
    p.vehicles[1].capacity[0] = 3.;
    p.objective.per_duration_s = 1.;
    assert!(!split_population::supports(&p));
    p.objective.per_duration_s = 0.;
    p.jobs[0].already_onboard = true;
    assert!(!split_population::supports(&p));
    p.jobs[0].already_onboard = false;
    let mut malformed: Vec<Route> = serde_json::from_slice(&original).unwrap();
    malformed[0].stops.push(StopRef {
        job: 0,
        activity: 0,
    });
    let bytes = serde_json::to_vec(&malformed).unwrap();
    assert!(
        !split_population::improve(
            &p,
            &mut malformed,
            Instant::now() + Duration::from_millis(100)
        )
        .supported
    );
    assert_eq!(bytes, serde_json::to_vec(&malformed).unwrap());
    assert!(
        split_population::split_fixed_order(
            &p,
            &[0, 0, 1, 2, 3, 4],
            Instant::now() + Duration::from_secs(1)
        )
        .is_none()
    );
}
