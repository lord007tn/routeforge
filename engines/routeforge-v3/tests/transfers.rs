use routeforge::{
    dynamic::{ReplanRequest, replan, verify_replan},
    model::*,
    solve, verify,
};
use serde_json::{Value, json};

fn problem() -> Problem {
    serde_json::from_value(json!({
        "locations":["depot","farm","cold-hub","shop"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.],[4.,0.],[8.,0.]],"speed_mps":1.},
        "cargo_policy":{"classes":["food"]},
        "vehicles":[
            {"id":"first","start":0,"end":0,"capacity":[2.],"shift":{"start_s":0.,"end_s":100.}},
            {"id":"second","start":0,"end":0,"capacity":[2.],"shift":{"start_s":0.,"end_s":100.}}
        ],
        "jobs":[leg("farm-hub",1,2,0.,2.),leg("hub-shop",2,3,2.,0.)],
        "transfers":[{"id":"crossdock","cargo_id":"order-17","from_job_id":"farm-hub","from_activity_id":"drop","to_job_id":"hub-shop","to_activity_id":"pickup","location":2,"handling_s":2.}],
        "config":{"time_limit_ms":1000,"max_iterations":0,"insertion_beam":64,"schedule_beam":16}
    })).unwrap()
}
fn leg(id: &str, pickup: usize, drop: usize, pickup_service: f64, drop_service: f64) -> Value {
    json!({"id":id,"cargo":{"class_id":"food","resource":"kg"},"activities":[
        {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":pickup,"service_s":pickup_service,"windows":[{"start_s":0.,"end_s":100.}]}]},
        {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":drop,"service_s":drop_service,"windows":[{"start_s":0.,"end_s":100.}]}]}
    ]})
}
fn exposure(p: &mut Problem, time: f64, distance: f64) {
    for j in &mut p.jobs {
        j.cargo_exposure = Some(CargoExposure {
            resource: "kg".into(),
            max_duration_s: Some(time),
            max_distance_m: Some(distance),
            carry: None,
        });
    }
}
fn event(p: Problem) -> ReplanRequest {
    serde_json::from_value(json!({"revision":2,"previous_revision":1,"now_s":8.,"problem":p,
        "vehicle_states":[
            {"vehicle_id":"first","location":2,"available_from_s":8.,"fuel_l":null,"distance_consumed_m":4.,"stops_consumed":2,"visited_locations":[1,2],"route_started_at_s":0.,"onboard":[]},
            {"vehicle_id":"second","location":2,"available_from_s":8.,"fuel_l":null,"distance_consumed_m":4.,"stops_consumed":1,"visited_locations":[2],"route_started_at_s":0.,"onboard":[{"job_id":"hub-shop","load":[1.]}]}
        ],"completed":[
            {"vehicle_id":"first","job_id":"farm-hub","activity_id":"pickup","place_index":0,"departure_s":1.,"distance_consumed_m":1.},
            {"vehicle_id":"first","job_id":"farm-hub","activity_id":"drop","place_index":0,"departure_s":8.,"distance_consumed_m":4.},
            {"vehicle_id":"second","job_id":"hub-shop","activity_id":"pickup","place_index":0,"departure_s":8.,"distance_consumed_m":4.}
        ]})).unwrap()
}

#[test]
fn free_assignment_solver_coordinates_distinct_vehicles_and_complete_handling() {
    let p = problem();
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
    verify(&p, &s).unwrap();
    let send = s
        .routes
        .iter()
        .find_map(|r| {
            r.visits
                .iter()
                .find(|v| {
                    v.job_id.as_deref() == Some("farm-hub")
                        && v.activity_id.as_deref() == Some("drop")
                })
                .map(|v| (r, v))
        })
        .unwrap();
    let receive = s
        .routes
        .iter()
        .find_map(|r| {
            r.visits
                .iter()
                .find(|v| {
                    v.job_id.as_deref() == Some("hub-shop")
                        && v.activity_id.as_deref() == Some("pickup")
                })
                .map(|v| (r, v))
        })
        .unwrap();
    assert_ne!(send.0.vehicle_id, receive.0.vehicle_id);
    assert!((send.1.service_start_s - receive.1.service_start_s).abs() < EPS);
    assert!((send.1.departure_s - send.1.service_start_s - 2.).abs() < EPS);
}

#[test]
fn invalid_quantity_facility_cargo_and_cycles_are_rejected() {
    let p = problem();
    let mut bad = p.clone();
    bad.jobs[1].activities[0].load_change[0] = 2.;
    assert!(bad.validate().is_err());
    let mut bad = p.clone();
    bad.jobs[1].activities[0].places[0].location = 1;
    assert!(bad.validate().is_err());
    let mut bad = p.clone();
    bad.jobs[1]
        .cargo
        .as_mut()
        .unwrap()
        .required_equipment
        .push("different".into());
    assert!(bad.validate().is_err());
    let mut bad = p.clone();
    let mut back = bad.transfers[0].clone();
    back.id = "cycle".into();
    back.from_job_id = "hub-shop".into();
    back.to_job_id = "farm-hub".into();
    back.location = 1;
    bad.transfers.push(back);
    assert!(
        bad.validate()
            .unwrap_err()
            .iter()
            .any(|s| s.contains("cyclic"))
    );
}

#[test]
fn receive_only_same_vehicle_and_timing_tampering_fail_independent_replay() {
    let p = problem();
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    let mut bad = s.clone();
    bad.routes
        .retain(|r| !r.stops.iter().any(|stop| p.jobs[stop.job].id == "farm-hub"));
    assert!(
        verify(&p, &bad)
            .unwrap_err()
            .iter()
            .any(|e| e.contains("custody endpoints"))
    );
    let mut bad = s.clone();
    bad.routes[1].vehicle_id = bad.routes[0].vehicle_id.clone();
    assert!(verify(&p, &bad).is_err());
    let mut bad = s.clone();
    let pickup = bad
        .routes
        .iter_mut()
        .flat_map(|r| r.visits.iter_mut())
        .find(|v| {
            v.job_id.as_deref() == Some("hub-shop") && v.activity_id.as_deref() == Some("pickup")
        })
        .unwrap();
    pickup.service_start_s += 1.;
    assert!(
        verify(&p, &bad)
            .unwrap_err()
            .iter()
            .any(|e| e.contains("custody endpoints"))
    );
}

#[test]
fn impossible_custody_component_is_explicitly_all_unassigned() {
    let mut p = problem();
    for j in &mut p.jobs {
        j.allowed_vehicle_ids = Some(vec!["first".into()]);
    }
    let s = solve(&p).unwrap();
    assert_eq!(s.unassigned.len(), 2);
    verify(&p, &s).unwrap();
}

#[test]
fn whole_chain_exposure_includes_ancestor_distance_and_clock() {
    let mut p = problem();
    exposure(&mut p, 30., 7.);
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    verify(&p, &s).unwrap();
    let mut tighter = p.clone();
    for j in &mut tighter.jobs {
        j.cargo_exposure.as_mut().unwrap().max_distance_m = Some(6.);
    }
    assert!(
        verify(&tighter, &s)
            .unwrap_err()
            .iter()
            .any(|e| e.contains("original cargo lifetime/distance"))
    );
    let rejected = solve(&tighter).unwrap();
    assert_eq!(rejected.unassigned.len(), 2);
    let mut tighter = p.clone();
    for j in &mut tighter.jobs {
        j.cargo_exposure.as_mut().unwrap().max_duration_s = Some(8.);
    }
    assert!(verify(&tighter, &s).is_err());
}

#[test]
fn completed_handoff_preserves_custody_origin_and_onboard_lifetime() {
    let mut p = problem();
    exposure(&mut p, 30., 10.);
    let request = event(p);
    let result = replan(&request).unwrap();
    verify_replan(&request, &result).unwrap();
    assert!(result.solution.unassigned.is_empty());
    assert!(result.residual_problem.transfers.is_empty());
    let carry = result.residual_problem.jobs[0]
        .cargo_exposure
        .as_ref()
        .unwrap()
        .carry
        .as_ref()
        .unwrap();
    assert_eq!(carry.vehicle_id, "second");
    assert_eq!(carry.cohorts[0].loaded_at_s, 1.);
    assert_eq!(carry.cohorts[0].distance_m, 3.);
    let mut bad = request.clone();
    bad.completed.pop();
    assert!(replan(&bad).is_err());
    let mut bad = request.clone();
    bad.completed[2].departure_s = 7.;
    assert!(replan(&bad).is_err());
    let mut bad = request.clone();
    for j in &mut bad.problem.jobs {
        j.cargo_exposure.as_mut().unwrap().max_distance_m = Some(2.);
    }
    assert!(replan(&bad).is_err());
}

#[test]
fn pending_handoff_survives_source_pickup_and_is_reoptimized() {
    let p = problem();
    let mut request = event(p);
    request.now_s = 2.;
    request.completed.truncate(1);
    let first = &mut request.vehicle_states[0];
    first.location = 1;
    first.available_from_s = 2.;
    first.distance_consumed_m = 1.;
    first.stops_consumed = 1;
    first.visited_locations = vec![1];
    first.onboard = serde_json::from_value(json!([{"job_id":"farm-hub","load":[1.]}])).unwrap();
    let second = &mut request.vehicle_states[1];
    second.location = 0;
    second.available_from_s = 2.;
    second.distance_consumed_m = 0.;
    second.stops_consumed = 0;
    second.visited_locations.clear();
    second.onboard.clear();
    second.route_started_at_s = None;
    let result = replan(&request).unwrap();
    verify_replan(&request, &result).unwrap();
    assert!(result.solution.unassigned.is_empty());
    assert_eq!(result.residual_problem.transfers.len(), 1);
}

#[test]
fn fully_delivered_history_still_checks_original_lifetime() {
    let mut p = problem();
    exposure(&mut p, 30., 6.);
    let mut request = event(p);
    request.now_s = 12.;
    request.vehicle_states[0].available_from_s = 12.;
    let receiver = &mut request.vehicle_states[1];
    receiver.available_from_s = 12.;
    receiver.location = 3;
    receiver.distance_consumed_m = 8.;
    receiver.stops_consumed = 2;
    receiver.visited_locations.push(3);
    receiver.onboard.clear();
    request.completed.push(serde_json::from_value(json!({"vehicle_id":"second","job_id":"hub-shop","activity_id":"drop","place_index":0,"departure_s":12.,"distance_consumed_m":8.})).unwrap());
    // Each vehicle carried only 3m or 4m. The physical cargo traveled 7m.
    let errors = replan(&request).unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("original exposure")),
        "{errors:?}"
    );
    for job in &mut request.problem.jobs {
        job.cargo_exposure.as_mut().unwrap().max_distance_m = Some(7.);
    }
    let result = replan(&request).unwrap();
    assert!(result.residual_problem.jobs.is_empty());
    verify_replan(&request, &result).unwrap();
}

#[test]
fn locked_source_prefix_does_not_abort_rendezvous_coordination() {
    let mut p = problem();
    p.required_job_ids = vec!["farm-hub".into()];
    p.vehicles[0].locked_prefix = vec![LockedActivity {
        job_id: "farm-hub".into(),
        activity_id: "pickup".into(),
        place_index: 0,
    }];
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
    verify(&p, &s).unwrap();
    let source = s.routes.iter().find(|r| r.vehicle_id == "first").unwrap();
    assert_eq!(p.jobs[source.stops[0].job].id, "farm-hub");
    assert_eq!(source.stops[0].activity, 0);
}

#[test]
fn live_committed_handoff_remains_synchronizable() {
    let mut request = event(problem());
    request.now_s = 2.;
    request.completed.truncate(1);
    let first = &mut request.vehicle_states[0];
    first.location = 1;
    first.available_from_s = 2.;
    first.distance_consumed_m = 1.;
    first.stops_consumed = 1;
    first.visited_locations = vec![1];
    first.onboard = serde_json::from_value(json!([{"job_id":"farm-hub","load":[1.]}])).unwrap();
    let second = &mut request.vehicle_states[1];
    second.location = 0;
    second.available_from_s = 2.;
    second.distance_consumed_m = 0.;
    second.stops_consumed = 0;
    second.visited_locations.clear();
    second.onboard.clear();
    second.route_started_at_s = None;
    request.committed_prefixes=serde_json::from_value(json!([{"vehicle_id":"first","activities":[{"job_id":"farm-hub","activity_id":"drop","place_index":0}]}])).unwrap();
    let result = replan(&request).unwrap();
    assert!(result.solution.unassigned.is_empty());
    verify_replan(&request, &result).unwrap();
    let source = result
        .solution
        .routes
        .iter()
        .find(|r| r.vehicle_id == "first")
        .unwrap();
    assert_eq!(
        result.residual_problem.jobs[source.stops[0].job].id,
        "farm-hub"
    );
}

#[test]
fn direct_suffix_descent_preserves_original_coupled_incumbent() {
    use std::time::{Duration, Instant};
    let p = problem();
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    let original = serde_json::to_value(&s.routes).unwrap();
    let mut routes = s.routes.clone();
    let stats = routeforge::suffix_descent::improve(
        &p,
        &mut routes,
        Instant::now() + Duration::from_secs(1),
    );
    assert_eq!(stats.evaluations, 0);
    assert_eq!(serde_json::to_value(&routes).unwrap(), original);
    verify(&p, &s).unwrap();
    // The same independent route kernel can still run in a coordinator-derived
    // inner world; the public original-world coupling guard is specific.
    let mut inner = p.clone();
    inner.transfers.clear();
    let stats = routeforge::suffix_descent::improve(
        &inner,
        &mut routes,
        Instant::now() + Duration::from_secs(1),
    );
    assert!(stats.evaluations > 0);
}

#[test]
fn verified_coupled_seed_is_a_floor_and_old_statistics_are_not_reused() {
    let mut p = problem();
    let mut seed = solve(&p).unwrap();
    assert!(seed.unassigned.is_empty());
    seed.statistics.iterations = 987654;
    seed.statistics.candidate_evaluations = 987654;
    p.config.time_limit_ms = 1;
    p.config.max_iterations = 1;
    let s = routeforge::solve_seeded(&p, Some(&seed)).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty());
    assert!(s.objective_cost <= seed.objective_cost + EPS);
    assert!(s.statistics.iterations <= 4);
    assert_ne!(s.statistics.candidate_evaluations, 987654);
}

/// The sender's shortest route makes a late visit before the handover, which
/// is then too late for the receiver. Only the other order serves everything.
#[test]
fn a_handover_is_also_tried_before_the_observed_service_times() {
    let mut p = problem();
    p.locations.push("late".into());
    p.travel = serde_json::from_value(json!({"kind":"synthetic_euclidean","speed_mps":1.,
        "coordinates_m":[[0.,0.],[1.,0.],[4.,3.],[4.,6.],[1.3,0.3]]}))
    .unwrap();
    p.jobs.push(
        serde_json::from_value(
            json!({"id":"late","allowed_vehicle_ids":["first"],"activities":[
            {"id":"visit","kind":"visit","load_change":[0.],"places":[{"location":4,
             "service_s":0.,"windows":[{"start_s":40.,"end_s":60.}]}]}]}),
        )
        .unwrap(),
    );
    p.jobs[0].allowed_vehicle_ids = Some(vec!["first".into()]);
    p.jobs[1].activities[1].places[0].windows[0].end_s = 30.;
    p.validate().unwrap();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
}
