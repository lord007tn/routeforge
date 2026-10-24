use routeforge::{model::*, solve, verify};
use serde_json::json;

fn problem() -> Problem {
    let mut jobs: Vec<_> = (0..3).map(|i| json!({
        "id":format!("food-{i}"),"priority":2,
        "cargo":{"class_id":"food","resource":"kg"},
        "activities":[
            {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":1,"windows":[{"start_s":105.,"end_s":105.}]}]},
            {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":1,"windows":[{"start_s":1000.,"end_s":1000.}]}]}
        ]
    })).collect();
    jobs.push(json!({
        "id":"urgent-chemical","priority":1,
        "cargo":{"class_id":"chemical","resource":"kg"},
        "activities":[
            {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":0,"windows":[{"start_s":5.,"end_s":10.}]}]},
            {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":3,"windows":[{"start_s":205.,"end_s":205.}]}]}
        ]
    }));
    serde_json::from_value(json!({
        "locations":["early-depot","warehouse","distant-return","chemical-customer"],
        "resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[100.,0.],[-1000.,0.],[200.,0.]],"speed_mps":1.},
        "cargo_policy":{"classes":["food","chemical"],"incompatible_pairs":[["food","chemical"]]},
        "vehicles":[
            {"id":"early","start":0,"end":1,"capacity":[3.],"shift":{"start_s":5.,"end_s":3000.}},
            {"id":"balanced-0","start":1,"end":2,"capacity":[3.],"shift":{"start_s":0.,"end_s":3000.}},
            {"id":"balanced-1","start":1,"end":2,"capacity":[3.],"shift":{"start_s":1.,"end_s":3000.}},
            {"id":"balanced-2","start":1,"end":2,"capacity":[3.],"shift":{"start_s":2.,"end_s":3000.}}
        ],
        "required_job_ids":["food-0","food-1","food-2","urgent-chemical"],"jobs":jobs,
        "config":{"time_limit_ms":1000,"max_iterations":0,"parallelism":1,"candidate_vehicles":4,"insertion_beam":16,"schedule_beam":8}
    })).unwrap()
}

#[test]
fn temporal_construction_diversity_restores_coverage_without_mixing_or_alns() {
    let p = problem();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    // Marginal distance packs all three food jobs on the cheap early truck.
    // Their fixed t=105 pickup overlaps the chemical trip (t=5..205), and no
    // single-blocker relocation can free that truck. The temporal constructor
    // instead uses three warehouse-start vehicles, leaving early access free.
    // Every food vehicle travels1100m to its declared return depot; the early
    // chemical route travels0->200->100=300m. Coverage precedes the cheap100m
    // partial food-only arrangement; no known routing witness is supplied.
    // One warehouse vehicle can also carry all three simultaneous food jobs
    // (300m + 1100m), which the fleet kernel finds; both are complete.
    assert!(
        s.dispatchable && s.unassigned.is_empty(),
        "{:?}",
        s.unassigned
    );
    assert_eq!(s.statistics.iterations, 0);
    assert!(s.routes.len() >= 2);
    assert!(s.total_distance_m <= 3600. + EPS);
    let early = s.routes.iter().find(|r| r.vehicle_id == "early").unwrap();
    assert!(
        early
            .stops
            .iter()
            .all(|stop| p.jobs[stop.job].id == "urgent-chemical")
    );
    let pickup = early
        .visits
        .iter()
        .find(|v| v.activity_id.as_deref() == Some("pickup"))
        .unwrap();
    let drop = early
        .visits
        .iter()
        .find(|v| v.activity_id.as_deref() == Some("drop"))
        .unwrap();
    assert!((5. - EPS..=10. + EPS).contains(&pickup.service_start_s));
    assert_eq!(drop.service_start_s, 205.);
    for route in s.routes.iter().filter(|r| r.vehicle_id != "early") {
        let jobs: std::collections::HashSet<_> = route
            .stops
            .iter()
            .map(|stop| p.jobs[stop.job].id.as_str())
            .collect();
        assert!(!jobs.is_empty());
        assert!(jobs.iter().all(|id| id.starts_with("food-")));
    }
}

#[test]
fn broad_windows_keep_the_cheaper_complete_construction() {
    let mut p = problem();
    for job in &mut p.jobs {
        for activity in &mut job.activities {
            activity.places[0].windows = vec![Window {
                start_s: 0.,
                end_s: 3000.,
            }];
        }
    }
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(
        s.dispatchable && s.unassigned.is_empty(),
        "{:?}",
        s.unassigned
    );
    assert_eq!(s.statistics.iterations, 0);
    // With flexible appointments the early truck can unload all food before
    // collecting the chemical consignment:0->100->0->200->100 costs500m.
    // Delivering the chemical first (0->200->100) costs 300m.
    assert_eq!(s.routes.len(), 1);
    assert_eq!(s.routes[0].vehicle_id, "early");
    assert!(s.total_distance_m <= 500. + EPS);
}
