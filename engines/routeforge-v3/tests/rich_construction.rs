use routeforge::{model::*, solve, verify};
use serde_json::{Value, json};

fn pair(id: &str, drop: usize) -> Value {
    json!({"id":id,"cargo":{"class_id":"food","resource":"kg"},"activities":[
        {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":0,"windows":[{"start_s":0.,"end_s":2.}]}]},
        {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":drop,"windows":[{"start_s":0.,"end_s":100.}]}]}
    ]})
}
fn problem() -> Problem {
    serde_json::from_value(json!({"locations":["depot","a","b","c"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.],[20.,0.],[30.,0.]],"speed_mps":1.},
        "cargo_policy":{"classes":["food","chemical"],"incompatible_pairs":[["food","chemical"]]},
        "vehicles":[{"id":"truck","start":0,"end":0,"capacity":[3.],"shift":{"start_s":0.,"end_s":100.}}],
        "jobs":[pair("a",1),pair("b",2),pair("c",3)],
        "config":{"time_limit_ms":1000,"max_iterations":0,"candidate_vehicles":4,"insertion_beam":32,"schedule_beam":8}
    })).unwrap()
}

#[test]
fn depot_pickups_coalesce_before_tail_deliveries_under_tight_pickup_windows() {
    let p = problem();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty());
    let activities: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|v| v.kind == "activity")
        .collect();
    assert!(
        activities[..3]
            .iter()
            .all(|v| v.activity_id.as_deref() == Some("pickup") && v.service_start_s <= 2. + EPS)
    );
    assert!(
        activities[3..]
            .iter()
            .all(|v| v.activity_id.as_deref() == Some("drop"))
    );
}

#[test]
fn coalescing_does_not_waive_nonmixed_cargo_or_capacity() {
    let mut p = problem();
    p.jobs[1].cargo.as_mut().unwrap().class_id = "chemical".into();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(!s.unassigned.is_empty());
    let served: Vec<_> = s
        .routes
        .iter()
        .flat_map(|r| {
            r.stops
                .iter()
                .map(|stop| p.jobs[stop.job].cargo.as_ref().unwrap().class_id.as_str())
        })
        .collect();
    assert!(!(served.contains(&"food") && served.contains(&"chemical")));
    let mut p = problem();
    p.vehicles[0].capacity[0] = 2.;
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(!s.unassigned.is_empty());
}

#[test]
fn initial_onboard_lock_stays_a_prefix_during_coverage_construction() {
    let mut p = problem();
    p.jobs.truncate(2);
    p.jobs[0].activities.remove(0);
    p.jobs[0].already_onboard = true;
    p.jobs[0].initial_load = vec![1.];
    p.jobs[0].allowed_vehicle_ids = Some(vec!["truck".into()]);
    p.jobs[1].activities[0].places[0].windows[0].end_s = 100.;
    p.vehicles[0].fixed_start = true;
    p.vehicles[0].depot_loading_allowed = false;
    p.vehicles[0].locked_prefix = vec![LockedActivity {
        job_id: "a".into(),
        activity_id: "drop".into(),
        place_index: 0,
    }];
    p.required_job_ids = vec!["a".into()];
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty());
    assert_eq!(p.jobs[s.routes[0].stops[0].job].id, "a");
    assert_eq!(s.routes[0].stops[0].activity, 0);
}

#[test]
fn deferred_append_failure_can_use_existing_full_insertion_repair() {
    let mut p = problem();
    p.jobs=serde_json::from_value(json!([
        {"id":"long-job","cargo":{"class_id":"food","resource":"kg"},"activities":[
            {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":0,"windows":[{"start_s":0.,"end_s":1.}]}]},
            {"id":"appointment","kind":"visit","load_change":[0.],"places":[{"location":1,"windows":[{"start_s":20.,"end_s":100.}]}]},
            {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":1,"windows":[{"start_s":20.,"end_s":100.}]}]}
        ]},
        {"id":"short-window","activities":[{"id":"visit","kind":"visit","load_change":[0.],"places":[{"location":2,"windows":[{"start_s":5.,"end_s":6.}]}]}]}
    ])).unwrap();
    if let TravelData::SyntheticEuclidean { coordinates_m, .. } = &mut p.travel {
        coordinates_m[2] = [5., 0.];
    }
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
    let short = s.routes[0]
        .visits
        .iter()
        .find(|v| v.job_id.as_deref() == Some("short-window"))
        .unwrap();
    assert!(short.service_start_s <= 6. + EPS);
}
