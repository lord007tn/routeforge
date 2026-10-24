use routeforge::{Problem, model::*, schedule::schedule, solve, travel::Network, verify};
use serde_json::json;
use std::time::{Duration, Instant};

fn problem() -> Problem {
    serde_json::from_value(json!({
        "locations":(0..=20).map(|i|i.to_string()).collect::<Vec<_>>(),"resources":["units"],
        "travel":{"kind":"synthetic_euclidean","speed_mps":10.,"coordinates_m":
            std::iter::once([0.,0.]).chain((0..20).map(|i|[if i%2==0 {100.} else {10000.}, (i/2) as f64*10.])).collect::<Vec<_>>()},
        "vehicles":(0..2).map(|i|json!({"id":format!("v{i}"),"start":0,"end":0,"capacity":[10.],
            "max_stops":10,"max_places":10,"shift":{"start_s":0.,"end_s":100000.},
            "fuel":{"tank_l":20.,"initial_l":20.,"reserve_l":1.,"litres_per_km":0.1}})).collect::<Vec<_>>(),
        "jobs":(0..20).map(|i|json!({"id":format!("j{i}"),"initial_load":[1.],"activities":[
            {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":i+1,
                "service_s":1.,"windows":[{"start_s":0.,"end_s":100000.}]}]}]})).collect::<Vec<_>>(),
        "required_job_ids":(0..20).map(|i|format!("j{i}")).collect::<Vec<_>>(),
        "conditions":[{"kind":"traffic","start_s":0.,"end_s":1000.,"duration_multiplier":1.5},
            {"kind":"weather","start_s":0.,"end_s":2000.,"fuel_multiplier":1.2}],
        "config":{"max_iterations":0,"time_limit_ms":300,"regret_batch":1}
    })).unwrap()
}

fn routes(p: &Problem) -> Vec<Route> {
    let net = Network::new(p);
    (0..2)
        .map(|v| {
            schedule(
                p,
                &net,
                v,
                &(v * 10..v * 10 + 10)
                    .map(|job| StopRef { job, activity: 0 })
                    .collect::<Vec<_>>(),
                None,
            )
            .unwrap()
        })
        .collect()
}

#[test]
fn rich_moves_keep_all_required_jobs_and_fuel_weather_capacity_constraints() {
    let p = problem();
    p.validate().unwrap();
    let mut routes = routes(&p);
    let before: f64 = routes.iter().map(|r| r.objective_cost).sum();
    let stats =
        routeforge::rich_descent::improve(&p, &mut routes, Instant::now() + Duration::from_secs(1));
    let after: f64 = routes.iter().map(|r| r.objective_cost).sum();
    assert!(stats.screened > stats.accepted && stats.accepted > 0);
    assert!(after < before * 0.5, "{before} -> {after}");
    let mut solution = solve(&p).unwrap();
    solution.routes = routes;
    solution.total_distance_m = solution.routes.iter().map(|r| r.distance_m).sum();
    solution.total_duration_s = solution.routes.iter().map(|r| r.duration_s).sum();
    solution.total_fuel_used_l = solution.routes.iter().map(|r| r.fuel_used_l).sum();
    solution.objective_cost = after;
    solution.unassigned.clear();
    solution.unassigned_priority = 0;
    solution.status = "complete_feasible".into();
    solution.dispatchable = true;
    verify(&p, &solution).unwrap();
}

#[test]
fn unsupported_or_locked_or_expired_profiles_are_unchanged() {
    let mut p = problem();
    let mut routes = routes(&p);
    let original = serde_json::to_string(&routes).unwrap();
    assert_eq!(
        routeforge::rich_descent::improve(&p, &mut routes, Instant::now()).screened,
        0
    );
    p.vehicles[0].locked_prefix.push(LockedActivity {
        job_id: "j0".into(),
        activity_id: "drop".into(),
        place_index: 0,
    });
    assert_eq!(
        routeforge::rich_descent::improve(&p, &mut routes, Instant::now() + Duration::from_secs(1))
            .screened,
        0
    );
    assert_eq!(original, serde_json::to_string(&routes).unwrap());
}

#[test]
fn directed_moves_preserve_eligibility_and_do_not_trust_geometric_feasibility() {
    for seed in 0..4 {
        let mut p = problem();
        let distances: Vec<Vec<_>> = (0..=20)
            .map(|a| {
                (0..=20)
                    .map(|b| {
                        Some(if a == b {
                            0.
                        } else {
                            ((a * 17 + b * 31 + seed * 13) % 113 + 1) as f64
                        })
                    })
                    .collect()
            })
            .collect();
        p.travel = TravelData::Matrix {
            distances_m: distances.clone(),
            durations_s: distances,
        };
        // Some geometrically attractive cross-route swaps are forbidden.
        p.jobs[0].allowed_vehicle_ids = Some(vec!["v0".into()]);
        p.jobs[10].allowed_vehicle_ids = Some(vec!["v1".into()]);
        let mut routes = routes(&p);
        let before: f64 = routes.iter().map(|route| route.objective_cost).sum();
        routeforge::rich_descent::improve(
            &p,
            &mut routes,
            Instant::now() + Duration::from_millis(300),
        );
        assert!(routes.iter().map(|route| route.objective_cost).sum::<f64>() <= before + EPS);
        assert!(routes[0].stops.iter().any(|stop| stop.job == 0));
        assert!(routes[1].stops.iter().any(|stop| stop.job == 10));
        let mut solution = solve(&p).unwrap();
        solution.routes = routes;
        solution.total_distance_m = solution.routes.iter().map(|r| r.distance_m).sum();
        solution.total_duration_s = solution.routes.iter().map(|r| r.duration_s).sum();
        solution.total_fuel_used_l = solution.routes.iter().map(|r| r.fuel_used_l).sum();
        solution.objective_cost = solution.routes.iter().map(|r| r.objective_cost).sum();
        solution.unassigned.clear();
        solution.unassigned_priority = 0;
        solution.status = "complete_feasible".into();
        solution.dispatchable = true;
        verify(&p, &solution).unwrap();
    }
}

#[test]
fn disjoint_static_windows_use_the_full_scheduler_instead_of_being_flattened() {
    let mut p = problem();
    p.conditions.clear();
    for vehicle in &mut p.vehicles {
        vehicle.fuel = None;
    }
    for job in &mut p.jobs {
        job.activities[0].places[0].windows = vec![
            Window {
                start_s: 0.,
                end_s: 30000.,
            },
            Window {
                start_s: 35000.,
                end_s: 100000.,
            },
        ];
    }
    assert!(!routeforge::static_search::supports(&p));
    let mut routes = routes(&p);
    let before: f64 = routes.iter().map(|r| r.objective_cost).sum();
    let stats =
        routeforge::rich_descent::improve(&p, &mut routes, Instant::now() + Duration::from_secs(1));
    assert!(stats.accepted > 0);
    assert!(routes.iter().map(|r| r.objective_cost).sum::<f64>() < before);
    let mut solution = solve(&p).unwrap();
    solution.routes = routes;
    solution.total_distance_m = solution.routes.iter().map(|r| r.distance_m).sum();
    solution.total_duration_s = solution.routes.iter().map(|r| r.duration_s).sum();
    solution.total_fuel_used_l = 0.;
    solution.objective_cost = solution.routes.iter().map(|r| r.objective_cost).sum();
    solution.unassigned.clear();
    solution.unassigned_priority = 0;
    solution.status = "complete_feasible".into();
    solution.dispatchable = true;
    verify(&p, &solution).unwrap();
}

#[test]
fn rich_block_relocation_escapes_a_directed_reversal_local_optimum() {
    let matrix = vec![
        vec![0, 29, 38, 76, 34, 1, 23],
        vec![17, 0, 9, 76, 34, 18, 40],
        vec![8, 37, 0, 69, 42, 9, 31],
        vec![9, 38, 47, 0, 43, 10, 32],
        vec![51, 80, 43, 42, 0, 52, 6],
        vec![45, 28, 37, 85, 62, 0, 22],
        vec![45, 74, 37, 78, 46, 46, 0],
    ];
    let p: Problem = serde_json::from_value(json!({
        "locations":(0..7).map(|i|i.to_string()).collect::<Vec<_>>(),"resources":["units"],
        "travel":{"kind":"matrix","distances_m":matrix,"durations_s":matrix},
        "vehicles":(0..3).map(|v|json!({"id":format!("v{v}"),"start":0,"end":0,
            "capacity":[6.],"max_stops":6,"fixed_start":true,"shift":{"start_s":0.,"end_s":10000.}})).collect::<Vec<_>>(),
        "jobs":(0..18).map(|j|json!({"id":format!("j{j}"),"initial_load":[1.],
            "allowed_vehicle_ids":[format!("v{}",j/6)],"activities":[{"id":"drop","kind":"delivery",
                "load_change":[-1.],"places":[{"location":j%6+1,"windows":[
                    {"start_s":if j%6==0 {0.} else {30.},"end_s":if j%6==0 {29.} else {10000.}}]}]}]})).collect::<Vec<_>>(),
        "required_job_ids":(0..18).map(|j|format!("j{j}")).collect::<Vec<_>>(),
        "config":{"max_iterations":0,"time_limit_ms":300,"parallelism":1}
    })).unwrap();
    p.validate().unwrap();
    let net = Network::new(&p);
    let mut routes: Vec<_> = (0..3)
        .map(|v| {
            schedule(
                &p,
                &net,
                v,
                &[0, 3, 2, 1, 4, 5].map(|j| StopRef {
                    job: v * 6 + j,
                    activity: 0,
                }),
                None,
            )
            .unwrap()
        })
        .collect();
    for (v, route) in routes.iter().enumerate() {
        assert_eq!(route.objective_cost, 228.);
        for i in 0..6 {
            for j in i + 1..6 {
                let mut stops = route.stops.clone();
                stops[i..=j].reverse();
                if let Ok(candidate) = schedule(&p, &net, v, &stops, None) {
                    assert!(candidate.objective_cost >= 228.);
                }
            }
        }
    }
    routeforge::rich_descent::improve_with_blocks(
        &p,
        &mut routes,
        Instant::now() + Duration::from_secs(1),
    );
    let mut solution = solve(&p).unwrap();
    solution.routes = routes;
    solution.objective_cost = solution.routes.iter().map(|r| r.objective_cost).sum();
    solution.total_distance_m = solution.routes.iter().map(|r| r.distance_m).sum();
    solution.total_duration_s = solution.routes.iter().map(|r| r.duration_s).sum();
    solution.total_fuel_used_l = 0.;
    solution.unassigned.clear();
    solution.unassigned_priority = 0;
    solution.status = "complete_feasible".into();
    solution.dispatchable = true;
    verify(&p, &solution).unwrap();
    assert!(solution.objective_cost <= 3. * 182.);
}
