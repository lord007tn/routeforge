use routeforge::{model::*, solve, verify};
use serde_json::json;

fn problem(remote_capacity: f64) -> Problem {
    serde_json::from_value(json!({
        "locations":["local-depot","first-customer","second-customer","oversize-customer","remote-depot"],
        "resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.],[2.,0.],[3.,0.],[100.,0.]],"speed_mps":1.},
        "cargo_policy":{"classes":["food"]},
        "vehicles":[
            {"id":"local","start":0,"end":0,"skills":["oversize"],"capacity":[8.],"shift":{"start_s":0.,"end_s":1000.}},
            {"id":"remote","start":4,"end":4,"capacity":[remote_capacity],"shift":{"start_s":0.,"end_s":1000.}}
        ],
        "jobs":[
            {"id":"first","priority":2,"initial_load":[4.],"cargo":{"class_id":"food","resource":"kg"},
                "activities":[{"id":"drop","kind":"delivery","load_change":[-4.],"places":[
                    {"location":1,"windows":[{"start_s":0.,"end_s":1000.}]}
                ]}]},
            {"id":"second","priority":2,"initial_load":[4.],"cargo":{"class_id":"food","resource":"kg"},
                "activities":[{"id":"drop","kind":"delivery","load_change":[-4.],"places":[
                    {"location":2,"windows":[{"start_s":0.,"end_s":1000.}]}
                ]}]},
            {"id":"oversize","priority":1,"initial_load":[6.],"required_skills":["oversize"],
                "cargo":{"class_id":"food","resource":"kg"},
                "activities":[{"id":"drop","kind":"delivery","load_change":[-6.],"places":[
                    {"location":3,"windows":[{"start_s":0.,"end_s":1000.}]}
                ]}]}
        ],
        "required_job_ids":["first","second","oversize"],
        "config":{"time_limit_ms":1000,"max_iterations":0,"parallelism":1,"candidate_vehicles":4,
            "insertion_beam":8,"schedule_beam":8}
    })).unwrap()
}

fn owner<'a>(p: &Problem, s: &'a Solution, id: &str) -> Option<&'a str> {
    s.routes
        .iter()
        .find(|route| route.stops.iter().any(|stop| p.jobs[stop.job].id == id))
        .map(|route| route.vehicle_id.as_str())
}

#[test]
fn two_required_blockers_can_move_together_before_the_target_fits() {
    let p = problem(8.);
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    // Removing either4kg delivery alone leaves4+6>8kg on the local vehicle.
    // Both deliveries must move before the mandatory oversize job can fit.
    assert!(
        s.dispatchable && s.unassigned.is_empty(),
        "{:?}",
        s.unassigned
    );
    assert_eq!(s.statistics.iterations, 0);
    assert_eq!(owner(&p, &s, "first"), Some("remote"));
    assert_eq!(owner(&p, &s, "second"), Some("remote"));
    assert_eq!(owner(&p, &s, "oversize"), Some("local"));
    assert!((s.total_distance_m - 204.).abs() < EPS);
}

#[test]
fn failed_second_reinsertion_rolls_back_both_required_blockers() {
    let p = problem(4.);
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(!s.dispatchable);
    assert_eq!(s.statistics.iterations, 0);
    assert_eq!(owner(&p, &s, "first"), Some("local"));
    assert_eq!(owner(&p, &s, "second"), Some("local"));
    assert_eq!(owner(&p, &s, "oversize"), None);
    assert_eq!(s.unassigned.len(), 1);
    assert_eq!(s.unassigned[0].job_id, "oversize");
    assert!((s.total_distance_m - 4.).abs() < EPS);
}
