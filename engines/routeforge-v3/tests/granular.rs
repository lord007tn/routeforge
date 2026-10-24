use routeforge::{Problem, model::*, schedule::schedule, solve, travel::Network, verify};
use serde_json::json;
use std::time::{Duration, Instant};
fn problem(seed: usize) -> Problem {
    let n = 24;
    let matrix: Vec<Vec<f64>> = (0..=n)
        .map(|i| {
            (0..=n)
                .map(|j| {
                    if i == j {
                        0.
                    } else {
                        ((i * 17 + j * 13 + seed * 7) % 79 + 1) as f64
                    }
                })
                .collect()
        })
        .collect();
    serde_json::from_value(json!({"locations":(0..=n).map(|i|i.to_string()).collect::<Vec<_>>(),"resources":["units"],
        "travel":{"kind":"matrix","distances_m":matrix,"durations_s":matrix},
        "vehicles":(0..4).map(|i|json!({"id":format!("v{i}"),"start":0,"end":0,"capacity":[6.],
            "max_stops":6,"max_route_duration_s":1000.,"shift":{"start_s":0.,"end_s":10000.}})).collect::<Vec<_>>(),
        "jobs":(0..n).map(|i|json!({"id":i.to_string(),"initial_load":[1.],"activities":[{"id":"drop","kind":"delivery","load_change":[-1.],
            "places":[{"location":i+1,"service_s":1.,"windows":[{"start_s":0.,"end_s":10000.}]}]}]})).collect::<Vec<_>>(),
        "objective":{"per_distance_m":1.,"per_duration_s":2.,"per_vehicle":50.},
        "config":{"time_limit_ms":1000,"max_iterations":0}})).unwrap()
}
#[test]
fn compact_descent_improves_directed_routes_and_preserves_all_constraints() {
    for seed in 0..4 {
        let p = problem(seed);
        let net = Network::new(&p);
        let mut routes: Vec<_> = (0..4)
            .map(|v| {
                schedule(
                    &p,
                    &net,
                    v,
                    &(0..6)
                        .map(|i| StopRef {
                            job: v + i * 4,
                            activity: 0,
                        })
                        .collect::<Vec<_>>(),
                    None,
                )
                .unwrap()
            })
            .collect();
        let before: f64 = routes.iter().map(|r| r.objective_cost).sum();
        let eval =
            routeforge::granular::improve(&p, &mut routes, Instant::now() + Duration::from_secs(2));
        assert!(eval > 0);
        let after: f64 = routes.iter().map(|r| r.objective_cost).sum();
        assert!(after < before, "no improvement seed {seed}");
        let mut solution = solve(&p).unwrap();
        solution.routes = routes;
        solution.total_distance_m = solution.routes.iter().map(|r| r.distance_m).sum();
        solution.total_duration_s = solution.routes.iter().map(|r| r.duration_s).sum();
        solution.objective_cost = after;
        solution.unassigned.clear();
        solution.unassigned_priority = 0;
        solution.status = "complete_feasible".into();
        solution.dispatchable = true;
        verify(&p, &solution).unwrap();
    }
}
#[test]
fn compact_descent_does_not_touch_time_dependent_or_expired_work() {
    let mut p = problem(1);
    let net = Network::new(&p);
    let mut routes: Vec<_> = (0..4)
        .map(|v| {
            schedule(
                &p,
                &net,
                v,
                &(0..6)
                    .map(|i| StopRef {
                        job: v + i * 4,
                        activity: 0,
                    })
                    .collect::<Vec<_>>(),
                None,
            )
            .unwrap()
        })
        .collect();
    let prior = serde_json::to_string(&routes).unwrap();
    assert_eq!(
        routeforge::granular::improve(&p, &mut routes, Instant::now()),
        0
    );
    p.conditions.push(Condition {
        kind: ConditionKind::Traffic,
        arc: None,
        start_s: 0.,
        end_s: 100.,
        duration_multiplier: 1.2,
        fuel_multiplier: 1.,
        closed: false,
        source: None,
    });
    assert_eq!(
        routeforge::granular::improve(&p, &mut routes, Instant::now() + Duration::from_secs(1)),
        0
    );
    assert_eq!(prior, serde_json::to_string(&routes).unwrap());
}
