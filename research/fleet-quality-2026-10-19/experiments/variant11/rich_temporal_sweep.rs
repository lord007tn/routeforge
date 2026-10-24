use routeforge::{model::*, solve, verify};
use serde_json::json;
use std::collections::HashSet;

fn backlog(capacity: f64) -> Problem {
    let mut jobs = vec![
        json!({"id":"accepted-marker","activities":[
            {"id":"marker","kind":"delivery","load_change":[0.],"places":[{"location":0,"windows":[{"start_s":0.,"end_s":0.}]}]}
        ]}),
        json!({"id":"observed-chemical","already_onboard":true,"allowed_vehicle_ids":["truck"],
        "initial_load":[1.],"cargo":{"class_id":"chemical","resource":"kg"},"precedence":[[0,1],[1,2]],
        "activities":[
            {"id":"departure-marker","kind":"delivery","load_change":[0.],"places":[{"location":0,"windows":[{"start_s":0.,"end_s":0.}]}]},
            {"id":"unload","kind":"delivery","load_change":[-1.],"places":[{"location":1,"windows":[{"start_s":100.,"end_s":100.}]}]},
            {"id":"far-marker","kind":"delivery","load_change":[0.],"places":[{"location":3,"windows":[{"start_s":200.,"end_s":200.}]}]}
        ]}),
    ];
    jobs.extend((0..12).map(|i| {
        json!({"id":format!("food-{i}"),"max_ride_time_s":10.,
        "cargo":{"class_id":"food","resource":"kg"},"activities":[
            {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":1,"windows":[
                {"start_s":10.,"end_s":10.},{"start_s":101.,"end_s":101.}]}]},
            {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":2,"windows":[
                {"start_s":12.,"end_s":12.},{"start_s":103.,"end_s":103.}]}]}
        ]})
    }));
    let required: Vec<_> = jobs.iter().map(|job| job["id"].clone()).collect();
    serde_json::from_value(json!({
        "locations":["depot","pickup","drop","far"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.],[11.,0.],[100.,0.]],"speed_mps":1.},
        "vehicles":[{"id":"truck","start":0,"end":0,"capacity":[capacity],
            "shift":{"start_s":0.,"end_s":300.},
            "locked_prefix":[{"job_id":"accepted-marker","activity_id":"marker","place_index":0}]}],
        "cargo_policy":{"classes":["food","chemical"],"incompatible_pairs":[["food","chemical"]]},
        "jobs":jobs,"required_job_ids":required,
        "config":{"time_limit_ms":2000,"max_iterations":0,"parallelism":1,"candidate_vehicles":1,
            "regret_batch":8,"insertion_positions":1,"insertion_beam":1,"schedule_beam":8}
    })).unwrap()
}

fn check_observed_work(p: &Problem, solution: &Solution) {
    verify(p, solution).unwrap();
    assert_eq!(solution.statistics.iterations, 0);
    assert_eq!(solution.routes.len(), 1);
    assert_eq!(
        solution.routes[0].stops[0],
        StopRef {
            job: 0,
            activity: 0
        }
    );
    for activity in 0..3 {
        assert!(
            solution.routes[0]
                .stops
                .contains(&StopRef { job: 1, activity })
        );
    }
    let assigned: HashSet<_> = solution.routes[0]
        .stops
        .iter()
        .map(|stop| p.jobs[stop.job].id.as_str())
        .collect();
    let missing: HashSet<_> = solution
        .unassigned
        .iter()
        .map(|job| job.job_id.as_str())
        .collect();
    assert!(assigned.is_disjoint(&missing));
    assert_eq!(assigned.len() + missing.len(), p.jobs.len());
}

#[test]
fn initial_temporal_sweep_covers_interleaved_pairs_after_a_frozen_unload() {
    let p = backlog(12.);
    let solution = solve(&p).unwrap();
    check_observed_work(&p, &solution);
    assert!(
        solution.dispatchable && solution.unassigned.is_empty(),
        "{:?}",
        solution.unassigned
    );
    assert!((solution.total_distance_m - 200.).abs() < EPS);
    // Chemical custody excludes the early windows. All twelve pickups must
    // precede the shared drops; contiguous whole-job blocks cannot serve them.
    for visit in &solution.routes[0].visits {
        if visit
            .job_id
            .as_deref()
            .is_some_and(|id| id.starts_with("food-"))
        {
            assert_eq!(
                visit.service_start_s,
                if visit.activity_id.as_deref() == Some("pickup") {
                    101.
                } else {
                    103.
                }
            );
        }
    }
}

#[test]
fn unsuccessful_sweep_keeps_mandatory_records_and_observed_work() {
    let p = backlog(3.);
    let solution = solve(&p).unwrap();
    check_observed_work(&p, &solution);
    assert!(!solution.dispatchable && !solution.unassigned.is_empty());
    assert!(
        solution
            .unassigned
            .iter()
            .all(|job| job.job_id.starts_with("food-"))
    );
    // Every remaining food pickup is fixed at 101 and its drop at 103, so at
    // most three one-kilogram jobs can be on this truck during that interval.
    assert!(12 - solution.unassigned.len() <= 3);
}
