//! Passenger-to-driver group matching: a passenger rides only while a driver
//! permitted to carry their group is in control of the vehicle.
use routeforge::{
    dynamic::{ReplanRequest, replan},
    model::*,
    solve, verify,
};
use serde_json::{Value, json};

fn rider(id: &str, group: &str, pick: usize, drop: usize, window: [f64; 2]) -> Value {
    let place = |loc: usize, end: f64| json!({"location":loc,"service_s":5.,"windows":[{"start_s":window[0],"end_s":end}]});
    json!({"id":id,"passenger_group":group,"activities":[
        {"id":"board","kind":"pickup","load_change":[1.],"places":[place(pick, window[1])]},
        {"id":"alight","kind":"delivery","load_change":[-1.],"places":[place(drop, window[1] + 600.)]}]})
}

fn bus(id: &str) -> Value {
    json!({"id":id,"start":0,"end":0,"shift":{"start_s":0.,"end_s":3000.},"capacity":[4.]})
}

fn driver(id: &str, groups: Option<&[&str]>, window: [f64; 2]) -> Value {
    let mut d = json!({"id":id,"working_windows":[{"start_s":window[0],"end_s":window[1]}]});
    if let Some(g) = groups {
        d["allowed_passenger_groups"] = json!(g);
    }
    d
}

fn problem(
    vehicles: Vec<Value>,
    drivers: Vec<Value>,
    assignments: Vec<Value>,
    jobs: Vec<Value>,
) -> Problem {
    serde_json::from_value(json!({
        "locations":["depot","a","b","c","d"],"resources":["seats"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[100.,0.],[200.,0.],[300.,0.],[400.,0.]],"speed_mps":1.},
        "vehicles":vehicles,"jobs":jobs,
        "driver_policy":{"drivers":drivers,"assignments":assignments},
        "config":{"time_limit_ms":2000,"max_iterations":200,"seed":3}
    }))
    .unwrap()
}

fn owner<'a>(s: &'a Solution, p: &Problem, job: &str) -> Option<&'a str> {
    s.routes
        .iter()
        .find(|r| r.stops.iter().any(|st| p.jobs[st.job].id == job))
        .map(|r| r.vehicle_id.as_str())
}

#[test]
fn a_driver_limited_to_male_riders_leaves_a_female_rider_unassigned() {
    let p = problem(
        vec![bus("bus")],
        vec![driver("dan", Some(&["male"]), [0., 3000.])],
        vec![json!({"vehicle_id":"bus","initial_driver_id":"dan"})],
        vec![
            rider("f1", "female", 1, 2, [0., 1000.]),
            rider("m1", "male", 3, 4, [0., 1000.]),
        ],
    );
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert_eq!(s.unassigned.len(), 1);
    assert_eq!(s.unassigned[0].job_id, "f1");
    assert_eq!(s.unassigned[0].code, "no_eligible_vehicle");
    assert_eq!(owner(&s, &p, "m1"), Some("bus"));
}

#[test]
fn female_riders_go_to_the_bus_whose_driver_may_carry_them() {
    let mut p = problem(
        vec![bus("bus-a"), bus("bus-b")],
        vec![
            driver("dan", Some(&["male"]), [0., 3000.]),
            driver("erin", None, [0., 3000.]),
        ],
        vec![
            json!({"vehicle_id":"bus-a","initial_driver_id":"dan"}),
            json!({"vehicle_id":"bus-b","initial_driver_id":"erin"}),
        ],
        vec![
            rider("f1", "female", 1, 2, [0., 1000.]),
            rider("f2", "female", 3, 4, [0., 1000.]),
            rider("m1", "male", 1, 4, [0., 1000.]),
            rider("m2", "male", 2, 3, [0., 1000.]),
        ],
    );
    // Roster order is unrelated to vehicle/driver identity.
    p.driver_policy.drivers.reverse();
    p.driver_policy.assignments.reverse();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
    assert_eq!(owner(&s, &p, "f1"), Some("bus-b"));
    assert_eq!(owner(&s, &p, "f2"), Some("bus-b"));
    // The same plan is invalid once erin may no longer carry female riders.
    let mut changed = p.clone();
    changed
        .driver_policy
        .drivers
        .iter_mut()
        .find(|d| d.id == "erin")
        .unwrap()
        .allowed_passenger_groups = vec![PassengerGroup::Male];
    let errors = verify(&changed, &s).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.contains("not permitted for the driver")),
        "{errors:?}"
    );
}

#[test]
fn a_female_rider_boards_only_after_the_handover_to_a_permitted_driver() {
    let p = problem(
        vec![bus("bus")],
        vec![
            // Dan could drive all day; only the passenger groups force the swap.
            driver("dan", Some(&["male"]), [0., 3000.]),
            driver("erin", Some(&["female"]), [450., 3000.]),
        ],
        vec![
            json!({"vehicle_id":"bus","initial_driver_id":"dan","handovers":[
            {"id":"swap","to_driver_id":"erin","location":0,"window":{"start_s":450.,"end_s":700.},
             "buffer_s":20.,"replacement_ready_at_s":450.}]}),
        ],
        vec![
            rider("m1", "male", 1, 2, [0., 300.]),
            rider("f1", "female", 3, 4, [0., 1300.]),
        ],
    );
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
    let visits = &s.routes[0].visits;
    let swap = visits
        .iter()
        .position(|v| v.kind == "driver_handover")
        .unwrap();
    let boards: Vec<_> = visits
        .iter()
        .enumerate()
        .filter(|(_, v)| v.activity_id.as_deref() == Some("board"))
        .collect();
    for (i, v) in boards {
        let job = v.job_id.as_deref().unwrap();
        assert_eq!(
            i > swap,
            job == "f1",
            "{job} boards on the wrong side of the handover"
        );
        assert_eq!(
            v.driver_id.as_deref(),
            Some(if job == "f1" { "erin" } else { "dan" })
        );
    }
}

#[test]
fn an_onboard_rider_with_a_forbidden_current_driver_is_rejected() {
    let p = problem(
        vec![bus("bus")],
        vec![driver("dan", Some(&["male"]), [0., 3000.])],
        vec![json!({"vehicle_id":"bus","initial_driver_id":"dan"})],
        vec![rider("f1", "female", 1, 2, [0., 1000.])],
    );
    let request: ReplanRequest = serde_json::from_value(json!({
        "revision":2,"previous_revision":1,"now_s":110.,"problem":p,
        "vehicle_states":[{"vehicle_id":"bus","location":1,"available_from_s":110.,"fuel_l":null,
            "distance_consumed_m":100.,"stops_consumed":1,"route_started_at_s":0.,"visited_locations":[1],
            "current_driver_id":"dan","onboard":[{"job_id":"f1","load":[1.]}]}],
        "completed":[{"vehicle_id":"bus","job_id":"f1","activity_id":"board","place_index":0,"departure_s":110.}]
    }))
    .unwrap();
    let errors = replan(&request).unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("current driver")),
        "{errors:?}"
    );
}
