use routeforge::{model::*, solve, verify};
use serde_json::{Value, json};

fn activity(id: &str, kind: &str, location: usize, load: f64, times: &[f64]) -> Value {
    json!({"id":id,"kind":kind,"load_change":[load],"places":[{
        "location":location,"windows":times.iter().map(|&time|json!({"start_s":time,"end_s":time})).collect::<Vec<_>>()
    }]})
}

fn request(vehicles: usize, jobs: Vec<Value>) -> Problem {
    let required: Vec<_> = jobs.iter().map(|job| job["id"].clone()).collect();
    serde_json::from_value(json!({
        "locations":["depot","pickup","near-drop","split-drop-a","split-drop-b","far-tail"],
        "resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.],[11.,0.],[12.,0.],[13.,0.],[100.,0.]],"speed_mps":1.},
        "vehicles":(0..vehicles).map(|i|json!({"id":format!("truck-{i}"),"start":0,"end":0,
            "capacity":[3.],"shift":{"start_s":0.,"end_s":300.}})).collect::<Vec<_>>(),
        "cargo_policy":{"classes":["food","chemical"],"incompatible_pairs":[["food","chemical"]]},
        "jobs":jobs,"required_job_ids":required,
        "config":{"time_limit_ms":1500,"max_iterations":0,"parallelism":1,"candidate_vehicles":4,
            "insertion_positions":8,"insertion_beam":8,"schedule_beam":8}
    }))
    .unwrap()
}

fn existing(id: &str, owner: &str, class: &str, tail: bool) -> Value {
    let mut activities = vec![
        activity("pickup", "pickup", 0, 1., &[0.]),
        activity(
            "drop",
            "delivery",
            if tail { 1 } else { 2 },
            -1.,
            &[if tail { 10. } else { 150. }],
        ),
    ];
    if tail {
        activities.push(activity("last-stop", "delivery", 5, 0., &[200.]));
    }
    json!({"id":id,"priority":2,"allowed_vehicle_ids":[owner],
        "cargo":{"class_id":class,"resource":"kg"},"activities":activities,
        "precedence":if tail {vec![[0,1],[1,2]]} else {vec![[0,1]]}})
}

fn complete(p: &Problem) -> Solution {
    let s = solve(p).unwrap();
    verify(p, &s).unwrap();
    assert!(
        s.dispatchable && s.unassigned.is_empty(),
        "{:?}",
        s.unassigned
    );
    assert_eq!(s.statistics.iterations, 0);
    s
}

#[test]
fn far_tail_owner_remains_available_after_cheaper_owners_fail() {
    let mut jobs: Vec<_> = (0..5)
        .map(|i| {
            existing(
                &format!("chemical-{i}"),
                &format!("truck-{i}"),
                "chemical",
                false,
            )
        })
        .collect();
    jobs.push(existing("far-route", "truck-5", "food", true));
    jobs.push(json!({"id":"interior-pair","priority":1,"cargo":{"class_id":"food","resource":"kg"},
        "activities":[activity("pickup","pickup",1,1.,&[11.]),activity("drop","delivery",2,-1.,&[12.])]}));
    let p = request(6, jobs);
    let s = complete(&p);
    let owner = s
        .routes
        .iter()
        .find(|route| {
            route
                .stops
                .iter()
                .any(|stop| p.jobs[stop.job].id == "interior-pair")
        })
        .unwrap();
    // The nearby tails remain occupied by incompatible chemical cargo. The
    // far-tail route can serve this pair between its10s and200s appointments.
    assert_eq!(owner.vehicle_id, "truck-5");
    assert!((s.total_distance_m - 310.).abs() < EPS);
}

#[test]
fn later_window_survives_when_first_window_interleaves_incompatible_cargo() {
    let old = json!({"id":"existing","priority":2,"cargo":{"class_id":"chemical","resource":"kg"},
        "activities":[activity("pickup","pickup",0,1.,&[0.]),
            activity("drop","delivery",1,-1.,&[100.]),activity("last-stop","delivery",5,0.,&[200.])],
        "precedence":[[0,1],[1,2]]});
    let new = json!({"id":"two-window-pair","priority":1,"max_ride_time_s":10.,
    "cargo":{"class_id":"food","resource":"kg"},"activities":[
        activity("pickup","pickup",1,1.,&[10.,101.]),
        activity("drop","delivery",2,-1.,&[12.,103.])
    ]});
    let p = request(1, vec![old, new]);
    let s = complete(&p);
    assert!((s.total_distance_m - 200.).abs() < EPS);
    let pickup = s.routes[0]
        .visits
        .iter()
        .find(|visit| {
            visit.job_id.as_deref() == Some("two-window-pair")
                && visit.activity_id.as_deref() == Some("pickup")
        })
        .unwrap();
    assert_eq!(pickup.service_start_s, 101.);
}

#[test]
fn four_activity_job_uses_a_temporal_block_before_a_far_tail() {
    let old = existing("existing", "truck-0", "food", true);
    let new = json!({"id":"split","priority":1,"cargo":{"class_id":"food","resource":"kg"},
        "activities":[activity("pickup-a","pickup",1,1.,&[11.]),
            activity("pickup-b","pickup",2,1.,&[13.]),
            activity("drop-a","delivery",3,-1.,&[15.]),
            activity("drop-b","delivery",4,-1.,&[17.])]});
    let p = request(1, vec![old, new]);
    let s = complete(&p);
    assert!((s.total_distance_m - 200.).abs() < EPS);
    let activities: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|visit| visit.job_id.as_deref() == Some("split"))
        .map(|visit| visit.activity_id.as_deref().unwrap())
        .collect();
    assert_eq!(activities, vec!["pickup-a", "pickup-b", "drop-a", "drop-b"]);
}
