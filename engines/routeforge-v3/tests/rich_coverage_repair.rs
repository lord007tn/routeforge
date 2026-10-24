use routeforge::{model::*, schedule::schedule, solve, solve_seeded, travel::Network, verify};
use serde_json::json;

fn problem() -> Problem {
    serde_json::from_value(json!({
        "locations":["depot","appointment","long-trip"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[4.,0.],[20.,0.]],"speed_mps":1.},
        "cargo_policy":{"classes":["food"]},
        "vehicles":[
            {"id":"early","start":0,"end":0,"capacity":[1.],"shift":{"start_s":0.,"end_s":100.}},
            {"id":"later","start":0,"end":0,"capacity":[1.],"shift":{"start_s":6.,"end_s":100.}}
        ],
        "jobs":[
            {"id":"flexible-owner","priority":2,"cargo":{"class_id":"food","resource":"kg"},"activities":[
                {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":0,"windows":[{"start_s":0.,"end_s":100.}]}]},
                {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":1,"windows":[{"start_s":10.,"end_s":10.}]}]}
            ]},
            {"id":"early-pickup","priority":1,"cargo":{"class_id":"food","resource":"kg"},"activities":[
                {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":0,"windows":[{"start_s":0.,"end_s":5.}]}]},
                {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":2,"windows":[{"start_s":0.,"end_s":100.}]}]}
            ]}
        ],
        "required_job_ids":["flexible-owner","early-pickup"],
        "config":{"time_limit_ms":1000,"max_iterations":0,"parallelism":1,"candidate_vehicles":4,"insertion_beam":32,"schedule_beam":8}
    })).unwrap()
}

fn owner<'a>(p: &Problem, s: &'a Solution, id: &str) -> Option<&'a str> {
    s.routes
        .iter()
        .find(|r| r.stops.iter().any(|stop| p.jobs[stop.job].id == id))
        .map(|r| r.vehicle_id.as_str())
}

#[test]
fn future_mandatory_blocker_moves_to_restore_all_required_coverage() {
    let p = problem();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    // Greedy construction first uses the early vehicle for its higher-priority
    // appointment. Capacity prevents sharing that trip, and its t=10 drop
    // prevents inserting the long trip before or after it. Recovery must move
    // the existing mandatory appointment to the vehicle starting at t=6.
    assert!(
        s.dispatchable && s.unassigned.is_empty(),
        "{:?}",
        s.unassigned
    );
    assert_eq!(owner(&p, &s, "flexible-owner"), Some("later"));
    assert_eq!(owner(&p, &s, "early-pickup"), Some("early"));
    assert!((s.total_distance_m - 48.).abs() < EPS);
    assert_eq!(
        s.statistics.iterations, 0,
        "bounded construction repair must work without ALNS luck"
    );
}

#[test]
fn an_accepted_mandatory_prefix_remains_on_its_original_vehicle() {
    let mut p = problem();
    p.vehicles[0].locked_prefix = vec![LockedActivity {
        job_id: "flexible-owner".into(),
        activity_id: "pickup".into(),
        place_index: 0,
    }];
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(!s.dispatchable);
    assert_eq!(owner(&p, &s, "flexible-owner"), Some("early"));
    assert!(s.unassigned.iter().any(|u| u.job_id == "early-pickup"));
    let early = s.routes.iter().find(|r| r.vehicle_id == "early").unwrap();
    assert_eq!(p.jobs[early.stops[0].job].id, "flexible-owner");
    assert_eq!(early.stops[0].activity, 0);
}

#[test]
fn unsuccessful_ejection_cannot_discard_a_mandatory_blocker_for_priority() {
    let mut p = problem();
    p.vehicles[1].shift.start_s = 20.;
    p.jobs[1].priority = 100;
    let route = schedule(
        &p,
        &Network::new(&p),
        0,
        &[
            StopRef {
                job: 0,
                activity: 0,
            },
            StopRef {
                job: 0,
                activity: 1,
            },
        ],
        None,
    )
    .unwrap();
    let seed = Solution {
        schema_version: 1,
        status: "partial_feasible".into(),
        dispatchable: false,
        termination: "existing-mandatory-obligation".into(),
        total_distance_m: route.distance_m,
        total_duration_s: route.duration_s,
        total_fuel_used_l: route.fuel_used_l,
        objective_cost: route.objective_cost,
        routes: vec![route],
        unassigned: vec![Unassigned {
            job_id: "early-pickup".into(),
            code: "fixture".into(),
            detail: "not yet assigned".into(),
        }],
        unassigned_priority: 100,
        statistics: Statistics::default(),
        data: p.provenance.clone(),
        warnings: vec![],
    };
    verify(&p, &seed).unwrap();
    let s = solve_seeded(&p, Some(&seed)).unwrap();
    verify(&p, &s).unwrap();
    assert!(!s.dispatchable);
    assert_eq!(owner(&p, &s, "flexible-owner"), Some("early"));
    assert!(s.unassigned.iter().any(|u| u.job_id == "early-pickup"));
    assert!(!s.unassigned.iter().any(|u| u.job_id == "flexible-owner"));
}

fn pickup_anchor_problem() -> Problem {
    serde_json::from_value(json!({
        "locations":["depot","shared-pickup","first-drop","second-drop"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1000.,0.],[10000.,0.],[11000.,0.]],"speed_mps":1.},
        "cargo_policy":{"classes":["food"]},
        "vehicles":[{"id":"truck","start":0,"end":0,"capacity":[2.],"shift":{"start_s":0.,"end_s":30000.}}],
        "jobs":[
            {"id":"existing","priority":2,"cargo":{"class_id":"food","resource":"kg"},"activities":[
                {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":1,"service_s":20.,"windows":[{"start_s":1020.,"end_s":1020.}]}]},
                {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":2,"windows":[{"start_s":10040.,"end_s":10040.}]}]}
            ]},
            {"id":"incoming","priority":1,"cargo":{"class_id":"food","resource":"kg"},"activities":[
                {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":1,"service_s":10.,"windows":[{"start_s":1000.,"end_s":1000.}]}]},
                {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":3,"windows":[{"start_s":11040.,"end_s":20000.}]}]}
            ]}
        ],
        "required_job_ids":["existing","incoming"],
        "config":{"time_limit_ms":1000,"max_iterations":0,"parallelism":1,"candidate_vehicles":4,"insertion_beam":16,"schedule_beam":8}
    })).unwrap()
}

#[test]
fn nondepot_pickup_anchor_retains_before_run_order_and_pays_each_service() {
    let p = pickup_anchor_problem();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(
        s.dispatchable && s.unassigned.is_empty(),
        "{:?}",
        s.unassigned
    );
    let visits: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|v| v.kind == "activity")
        .collect();
    assert_eq!(visits[0].job_id.as_deref(), Some("incoming"));
    assert_eq!(
        (visits[0].service_start_s, visits[0].departure_s),
        (1000., 1010.)
    );
    assert_eq!(visits[1].job_id.as_deref(), Some("existing"));
    assert_eq!(
        (visits[1].service_start_s, visits[1].departure_s),
        (1020., 1040.)
    );
    assert_eq!(visits[2].service_start_s, 10040.);
    assert!((s.total_distance_m - 22000.).abs() < EPS);
}

#[test]
fn nondepot_anchor_cannot_insert_before_an_accepted_pickup_prefix() {
    let mut p = pickup_anchor_problem();
    p.vehicles[0].locked_prefix = vec![LockedActivity {
        job_id: "existing".into(),
        activity_id: "pickup".into(),
        place_index: 0,
    }];
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(!s.dispatchable);
    assert_eq!(p.jobs[s.routes[0].stops[0].job].id, "existing");
    assert_eq!(s.routes[0].stops[0].activity, 0);
    assert!(s.unassigned.iter().any(|u| u.job_id == "incoming"));
}
