use routeforge::{model::*, solve, verify};
use serde_json::{Value, json};
use std::collections::HashSet;

fn activity(id: &str, kind: &str, location: usize, quantity: f64, start: f64, end: f64) -> Value {
    json!({"id":id,"kind":kind,"load_change":[quantity],"places":[{
        "location":location,"service_s":1.,"windows":[{"start_s":start,"end_s":end}]
    }]})
}

fn joint_chain(capacity: f64) -> Problem {
    let jobs = vec![
        json!({"id":"accepted","activities":[{"id":"marker","kind":"delivery","load_change":[0.],
            "places":[{"location":0,"windows":[{"start_s":0.,"end_s":0.}]}]}]}),
        json!({"id":"observed","already_onboard":true,"allowed_vehicle_ids":["truck"],"initial_load":[1.],
            "cargo":{"class_id":"chemical","resource":"kg"},"activities":[{"id":"unload","kind":"delivery","load_change":[-1.],
                "places":[{"location":0,"windows":[{"start_s":0.,"end_s":0.}]}]}]}),
        json!({"id":"food-a","cargo":{"class_id":"food","resource":"kg"},"max_ride_time_s":5.,"activities":[
            activity("pickup","pickup",1,1.,10.,11.),activity("drop","delivery",2,-1.,13.,13.)]}),
        json!({"id":"parcel-b","cargo":{"class_id":"parcel","resource":"kg"},"max_ride_time_s":5.,"activities":[
            activity("pickup","pickup",1,1.,11.,12.),activity("drop","delivery",3,-1.,15.,15.)]}),
        json!({"id":"split-food","cargo":{"class_id":"food","resource":"kg"},"activities":[
            activity("pickup-a","pickup",3,1.,16.,16.),activity("pickup-b","pickup",4,1.,18.,18.),
            activity("drop-a","delivery",5,-1.,20.,20.),activity("drop-b","delivery",6,-1.,22.,22.)]}),
        json!({"id":"parcel","cargo":{"class_id":"parcel","resource":"kg"},"activities":[
            activity("pickup","pickup",6,1.,23.,23.),activity("drop","delivery",7,-1.,25.,25.)]}),
    ];
    let required: Vec<_> = jobs.iter().map(|job| job["id"].clone()).collect();
    serde_json::from_value(json!({
        "locations":["depot","pickup","a","b","c","d","e","f"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.],[11.,0.],[12.,0.],[13.,0.],[14.,0.],[15.,0.],[16.,0.]],"speed_mps":1.},
        "vehicles":[{"id":"truck","start":0,"end":0,"capacity":[capacity],"max_distance_m":40.,
            "shift":{"start_s":0.,"end_s":60.},"locked_prefix":[{"job_id":"accepted","activity_id":"marker","place_index":0}]}],
        "cargo_policy":{"classes":["food","chemical","parcel"],"incompatible_pairs":[["food","chemical"],["parcel","chemical"]]},
        "jobs":jobs,"required_job_ids":required,
        "config":{"time_limit_ms":2000,"max_iterations":0,"parallelism":1,"candidate_vehicles":1,"regret_batch":1,
            "insertion_positions":1,"insertion_beam":1,"schedule_beam":8}
    })).unwrap()
}

fn accounted(p: &Problem, solution: &Solution) {
    verify(p, solution).unwrap();
    let assigned: HashSet<_> = solution
        .routes
        .iter()
        .flat_map(|route| &route.stops)
        .map(|stop| p.jobs[stop.job].id.as_str())
        .collect();
    let unassigned: HashSet<_> = solution
        .unassigned
        .iter()
        .map(|job| job.job_id.as_str())
        .collect();
    assert!(assigned.is_disjoint(&unassigned));
    assert_eq!(assigned.len() + unassigned.len(), p.jobs.len());
    assert_eq!(solution.statistics.iterations, 0);
}

#[test]
fn compatible_cargo_pickups_link_to_multi_activity_work_without_changing_observed_anchors() {
    let p = joint_chain(4.);
    let solution = solve(&p).unwrap();
    accounted(&p, &solution);
    assert!(
        solution.dispatchable && solution.unassigned.is_empty(),
        "{:?}",
        solution.unassigned
    );
    assert_eq!(solution.routes.len(), 1);
    assert_eq!(
        solution.routes[0].stops[0],
        StopRef {
            job: 0,
            activity: 0
        }
    );
    assert!(solution.routes[0].stops.contains(&StopRef {
        job: 1,
        activity: 0
    }));
    assert!((solution.total_distance_m - 32.).abs() < EPS);
    let food: Vec<_> = solution.routes[0]
        .stops
        .iter()
        .filter(|stop| [2, 3].contains(&stop.job))
        .copied()
        .collect();
    assert_eq!(
        food,
        vec![
            StopRef {
                job: 2,
                activity: 0
            },
            StopRef {
                job: 3,
                activity: 0
            },
            StopRef {
                job: 2,
                activity: 1
            },
            StopRef {
                job: 3,
                activity: 1
            }
        ]
    );
}

#[test]
fn rejected_backbone_keeps_observed_work_and_every_mandatory_job_record() {
    let p = joint_chain(1.);
    let solution = solve(&p).unwrap();
    accounted(&p, &solution);
    assert!(!solution.dispatchable && !solution.unassigned.is_empty());
    assert_eq!(
        solution.routes[0].stops[0],
        StopRef {
            job: 0,
            activity: 0
        }
    );
    assert!(solution.routes[0].stops.contains(&StopRef {
        job: 1,
        activity: 0
    }));
    assert!(
        solution
            .unassigned
            .iter()
            .any(|job| job.job_id == "split-food")
    );
}

#[test]
fn incompatible_joint_pickups_cannot_publish_full_coverage() {
    let mut p = joint_chain(4.);
    p.cargo_policy
        .incompatible_pairs
        .push(["food".into(), "parcel".into()]);
    let solution = solve(&p).unwrap();
    accounted(&p, &solution);
    assert!(!solution.dispatchable && !solution.unassigned.is_empty());
}

#[test]
fn shared_vehicle_matching_reserves_refrigeration_and_replays_driver_calendars() {
    let mut jobs = Vec::new();
    for (name, class, first, last) in [("cold", "food", 2, 3), ("flexible", "parcel", 4, 5)] {
        let cargo = if class == "food" {
            json!({"class_id":class,"resource":"kg","required_equipment":["fridge"]})
        } else {
            json!({"class_id":class,"resource":"kg"})
        };
        jobs.push(json!({"id":format!("{name}-a"),"cargo":cargo.clone(),"activities":[
            activity("pickup","pickup",1,1.,10.,10.),activity("drop","delivery",first,-1.,if class == "food" {12.} else {14.},if class == "food" {12.} else {14.})]}));
        jobs.push(json!({"id":format!("{name}-b"),"cargo":cargo,"activities":[
            activity("pickup","pickup",first,1.,if class == "food" {13.} else {15.},if class == "food" {13.} else {15.}),
            activity("drop","delivery",last,-1.,if class == "food" {15.} else {17.},if class == "food" {15.} else {17.})]}));
    }
    let required: Vec<_> = jobs.iter().map(|job| job["id"].clone()).collect();
    let p: Problem = serde_json::from_value(json!({
        "locations":["depot","pickup","cold-a","cold-b","parcel-a","parcel-b"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.],[11.,0.],[12.,0.],[13.,0.],[14.,0.]],"speed_mps":1.},
        "vehicles":[
            {"id":"fridge","start":0,"end":0,"capacity":[4.],"max_distance_m":40.,"shift":{"start_s":0.,"end_s":60.},"cargo":{"equipment":["fridge"]}},
            {"id":"plain","start":0,"end":0,"capacity":[4.],"max_distance_m":40.,"shift":{"start_s":0.,"end_s":60.}}
        ],
        "driver_policy":{"drivers":[
            {"id":"cold-driver","working_windows":[{"start_s":0.,"end_s":60.}]},
            {"id":"parcel-driver","working_windows":[{"start_s":0.,"end_s":60.}],"forbidden_windows":[{"start_s":20.,"end_s":25.}]}
        ],"assignments":[{"vehicle_id":"fridge","initial_driver_id":"cold-driver"},{"vehicle_id":"plain","initial_driver_id":"parcel-driver"}]},
        "cargo_policy":{"classes":["food","parcel"]},"jobs":jobs,"required_job_ids":required,
        "config":{"time_limit_ms":2000,"max_iterations":0,"parallelism":1,"candidate_vehicles":1,"regret_batch":1,"schedule_beam":8}
    })).unwrap();
    let solution = solve(&p).unwrap();
    accounted(&p, &solution);
    assert!(
        solution.dispatchable && solution.unassigned.is_empty(),
        "{:?}",
        solution.unassigned
    );
    for route in &solution.routes {
        for stop in &route.stops {
            assert_eq!(
                route.vehicle_id,
                if p.jobs[stop.job].id.starts_with("cold-") {
                    "fridge"
                } else {
                    "plain"
                }
            );
        }
    }
}

#[test]
fn augmented_temporal_links_keep_skill_owners_and_the_accepted_prefix() {
    let at = |id, kind, location, quantity, time| {
        let mut a = activity(id, kind, location, quantity, time, time);
        a["places"][0]["service_s"] = json!(0.);
        a
    };
    let jobs = vec![
        json!({"id":"accepted","activities":[at("marker","delivery",0,0.,0.)]}),
        json!({"id":"flexible-before","cargo":{"class_id":"food","resource":"kg"},"activities":[
            at("pickup","pickup",0,1.,0.),at("drop","delivery",1,-1.,10.)]}),
        json!({"id":"restricted-before","required_skills":["restricted"],"cargo":{"class_id":"chemical","resource":"kg"},"activities":[
            at("pickup","pickup",0,1.,0.),at("drop","delivery",1,-1.,10.)]}),
        json!({"id":"restricted-after","required_skills":["restricted"],"cargo":{"class_id":"chemical","resource":"kg"},"activities":[
            at("pickup","pickup",1,1.,10.),at("drop","delivery",2,-1.,11.)]}),
        json!({"id":"other-after","required_skills":["other"],"cargo":{"class_id":"food","resource":"kg"},"activities":[
            at("pickup","pickup",1,1.,20.),at("drop","delivery",3,-1.,22.)]}),
    ];
    let required: Vec<_> = jobs.iter().map(|job| job["id"].clone()).collect();
    let p: Problem = serde_json::from_value(json!({
        "locations":["depot","join","restricted-end","other-end"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.],[11.,0.],[12.,0.]],"speed_mps":1.},
        "vehicles":[
            {"id":"restricted","start":0,"end":0,"skills":["restricted"],"capacity":[1.],"max_distance_m":22.,
                "shift":{"start_s":0.,"end_s":50.},"locked_prefix":[{"job_id":"accepted","activity_id":"marker","place_index":0}]},
            {"id":"other","start":0,"end":0,"skills":["other"],"capacity":[1.],"max_distance_m":24.,"shift":{"start_s":0.,"end_s":50.}}
        ],
        "cargo_policy":{"classes":["food","chemical"],"incompatible_pairs":[["food","chemical"]]},
        "jobs":jobs,"required_job_ids":required,
        "config":{"time_limit_ms":2000,"max_iterations":0,"parallelism":1,"candidate_vehicles":1,"regret_batch":1,"schedule_beam":8}
    })).unwrap();
    let solution = solve(&p).unwrap();
    accounted(&p, &solution);
    assert!(
        solution.dispatchable && solution.unassigned.is_empty(),
        "{:?}",
        solution.unassigned
    );
    assert_eq!(solution.routes.len(), 2);
    for route in &solution.routes {
        let jobs: HashSet<_> = route
            .stops
            .iter()
            .map(|s| p.jobs[s.job].id.as_str())
            .collect();
        if route.vehicle_id == "restricted" {
            assert_eq!(
                route.stops[0],
                StopRef {
                    job: 0,
                    activity: 0
                }
            );
            assert_eq!(
                jobs,
                HashSet::from(["accepted", "restricted-before", "restricted-after"])
            );
        } else {
            assert_eq!(jobs, HashSet::from(["flexible-before", "other-after"]));
        }
    }
    assert!((solution.total_distance_m - 46.).abs() < EPS);
}

#[test]
fn paired_block_without_a_distance_fitting_owner_exposes_both_whole_jobs() {
    let mut pickup = activity("pickup", "pickup", 0, 1., 0., 0.);
    pickup["places"][0]["service_s"] = json!(0.);
    let mut jobs = Vec::new();
    for (id, location) in [("east", 1), ("west", 2)] {
        let mut drop = activity("drop", "delivery", location, -1., 10., 10.);
        drop["places"][0]["service_s"] = json!(0.);
        jobs.push(json!({"id":id,"activities":[pickup.clone(),drop]}));
    }
    let p: Problem = serde_json::from_value(json!({
        "locations":["depot","east","west"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.],[-10.,0.]],"speed_mps":1.},
        "vehicles":[
            {"id":"a","start":0,"end":0,"capacity":[2.],"max_distance_m":25.,"shift":{"start_s":0.,"end_s":40.}},
            {"id":"b","start":0,"end":0,"capacity":[2.],"max_distance_m":25.,"shift":{"start_s":0.,"end_s":40.}}
        ],"jobs":jobs,"required_job_ids":["east","west"],
        "config":{"time_limit_ms":2000,"max_iterations":0,"parallelism":1,"candidate_vehicles":1,"regret_batch":1,"schedule_beam":8}
    })).unwrap();
    let solution = solve(&p).unwrap();
    accounted(&p, &solution);
    assert!(
        solution.dispatchable && solution.unassigned.is_empty(),
        "{:?}",
        solution.unassigned
    );
    assert_eq!(solution.routes.len(), 2);
    assert!(solution.routes.iter().all(|route| route.stops.len() == 2));
    assert!((solution.total_distance_m - 40.).abs() < EPS);
}

#[test]
fn reachable_mates_keep_later_windows_closures_continuations_and_the_prefix() {
    let at = |id, kind, location, quantity, time| {
        let mut a = activity(id, kind, location, quantity, time, time);
        if kind == "pickup" || quantity == 0. {
            a["places"][0]["service_s"] = json!(0.);
        }
        a
    };
    let mut late_a = at("drop", "delivery", 3, -1., 10.);
    late_a["places"][0]["windows"] = json!([
        {"start_s":10.,"end_s":10.},{"start_s":22.,"end_s":22.}
    ]);
    let mut late_b = at("drop", "delivery", 4, -1., 11.);
    late_b["places"][0]["windows"] = json!([
        {"start_s":11.,"end_s":11.},{"start_s":23.,"end_s":23.}
    ]);
    let jobs = vec![
        json!({"id":"accepted","activities":[at("marker","delivery",0,0.,0.)]}),
        json!({"id":"early-a","activities":[at("pickup","pickup",0,1.,0.),at("drop","delivery",1,-1.,10.)]}),
        json!({"id":"early-b","activities":[at("pickup","pickup",0,1.,0.),at("drop","delivery",2,-1.,11.)]}),
        json!({"id":"late-a","activities":[at("pickup","pickup",0,1.,0.),late_a]}),
        json!({"id":"late-b","activities":[at("pickup","pickup",0,1.,0.),late_b]}),
        json!({"id":"tail-a","activities":[at("pickup","pickup",3,1.,23.),at("drop","delivery",5,-1.,25.)]}),
        json!({"id":"tail-b","activities":[at("pickup","pickup",4,1.,24.),at("drop","delivery",6,-1.,26.)]}),
    ];
    let required: Vec<_> = jobs.iter().map(|job| job["id"].clone()).collect();
    let p: Problem = serde_json::from_value(json!({
        "locations":["depot","early-a","early-b","late-a","late-b","tail-a","tail-b"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.],[11.,0.],[20.,0.],[21.,0.],[22.,0.],[23.,0.]],"speed_mps":1.},
        "conditions":[{"kind":"traffic","start_s":11.,"end_s":12.,"arc":[1,3],"closed":true}],
        "vehicles":[
            {"id":"a","start":0,"end":0,"capacity":[2.],"max_distance_m":46.,"shift":{"start_s":0.,"end_s":60.},
                "locked_prefix":[{"job_id":"accepted","activity_id":"marker","place_index":0}]},
            {"id":"b","start":0,"end":0,"capacity":[2.],"max_distance_m":46.,"shift":{"start_s":0.,"end_s":60.}}
        ],"jobs":jobs,"required_job_ids":required,
        "config":{"time_limit_ms":2000,"max_iterations":0,"parallelism":1,"candidate_vehicles":1,"regret_batch":1,"schedule_beam":8}
    })).unwrap();
    let solution = solve(&p).unwrap();
    accounted(&p, &solution);
    assert!(
        solution.dispatchable && solution.unassigned.is_empty(),
        "{:?}",
        solution.unassigned
    );
    assert_eq!(solution.routes.len(), 2);
    for route in &solution.routes {
        let jobs: HashSet<_> = route
            .stops
            .iter()
            .map(|s| p.jobs[s.job].id.as_str())
            .collect();
        assert_eq!(jobs.iter().filter(|id| id.starts_with("early-")).count(), 1);
        assert_eq!(jobs.iter().filter(|id| id.starts_with("late-")).count(), 1);
        assert_eq!(jobs.iter().filter(|id| id.starts_with("tail-")).count(), 1);
        if route.vehicle_id == "a" {
            assert_eq!(
                route.stops[0],
                StopRef {
                    job: 0,
                    activity: 0
                }
            );
        }
    }
    assert!((solution.total_distance_m - 90.).abs() < EPS);
}
