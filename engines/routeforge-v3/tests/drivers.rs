use routeforge::{
    dynamic::ReplanRequest,
    model::*,
    schedule::schedule,
    session::{Command, Session},
    solve,
    travel::Network,
    verify,
};
use serde_json::json;

fn fixture() -> Problem {
    serde_json::from_value(json!({
        "locations":["depot","rendezvous","customer"],"resources":["cargo"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[4.,0.],[8.,0.]],"speed_mps":1.},
        "vehicles":[{"id":"v","start":0,"end":0,"shift":{"start_s":0.,"end_s":100.},"capacity":[10.]}],
        "jobs":[{"id":"j","initial_load":[1.],"activities":[{"id":"deliver","kind":"delivery","load_change":[-1.],
            "places":[{"location":2,"service_s":2.,"windows":[{"start_s":0.,"end_s":90.}]}]}]}],
        "driver_policy":{"drivers":[{"id":"alice","working_windows":[{"start_s":0.,"end_s":100.}]}],
            "assignments":[{"vehicle_id":"v","initial_driver_id":"alice"}]},
        "config":{"time_limit_ms":3000,"max_iterations":0,"seed":7}
    })).unwrap()
}
fn buffered() -> Problem {
    let mut p = fixture();
    p.driver_policy = serde_json::from_value(json!({
        "drivers":[
            {"id":"alice","working_windows":[{"start_s":0.,"end_s":10.}]},
            {"id":"bob","working_windows":[{"start_s":5.,"end_s":100.}]}],
        "assignments":[{"vehicle_id":"v","initial_driver_id":"alice","handovers":[
            {"id":"swap","to_driver_id":"bob","location":1,"window":{"start_s":4.,"end_s":10.},
             "buffer_s":3.,"replacement_ready_at_s":5.}]}]
    }))
    .unwrap();
    p
}
fn fixed_route(p: &Problem) -> Result<Route, routeforge::schedule::Failure> {
    schedule(
        p,
        &Network::new(p),
        0,
        &[StopRef {
            job: 0,
            activity: 0,
        }],
        None,
    )
}

#[test]
fn driving_waits_parked_until_a_contiguous_work_window() {
    let mut p = fixture();
    p.driver_policy.drivers[0].forbidden_windows = vec![Window {
        start_s: 5.,
        end_s: 20.,
    }];
    let route = fixed_route(&p).unwrap();
    let wait = route
        .visits
        .iter()
        .find(|v| v.kind == "driver_wait")
        .unwrap();
    assert_eq!(wait.location, 0);
    assert_eq!(wait.departure_s, 20.);
    let activity = route.visits.iter().find(|v| v.kind == "activity").unwrap();
    assert_eq!(activity.arrival_s, 28.);
    let result = solve(&p).unwrap();
    assert!(result.unassigned.is_empty());
    verify(&p, &result).unwrap();
}

#[test]
fn service_cannot_straddle_forbidden_work_but_parked_wait_is_allowed() {
    let mut p = fixture();
    p.jobs[0].activities[0].places[0].location = 1;
    p.jobs[0].activities[0].places[0].service_s = 3.;
    p.driver_policy.drivers[0].forbidden_windows = vec![Window {
        start_s: 5.,
        end_s: 10.,
    }];
    p.vehicles[0].fuel = Some(
        serde_json::from_value(json!({"tank_l":100.,"initial_l":100.,"reserve_l":0.,
        "litres_per_km":0.,"idle_litres_per_hour":36.}))
        .unwrap(),
    );
    let route = fixed_route(&p).unwrap();
    let a = route.visits.iter().find(|v| v.kind == "activity").unwrap();
    assert_eq!(
        (a.arrival_s, a.service_start_s, a.departure_s),
        (4., 10., 13.)
    );
    assert!((route.fuel_used_l - 0.09).abs() < EPS);
    let mut result = solve(&p).unwrap();
    verify(&p, &result).unwrap();
    let bad = result.routes[0]
        .visits
        .iter_mut()
        .find(|v| v.kind == "activity")
        .unwrap();
    bad.service_start_s = 4.;
    bad.departure_s = 7.;
    assert!(
        verify(&p, &result)
            .unwrap_err()
            .iter()
            .any(|e| e.contains("driver unavailability"))
    );
}

#[test]
fn handover_is_an_actual_buffered_rendezvous_with_preserved_load() {
    let p = buffered();
    let mut result = solve(&p).unwrap();
    assert!(result.unassigned.is_empty());
    verify(&p, &result).unwrap();
    let route = &result.routes[0];
    let h = route
        .visits
        .iter()
        .find(|v| v.kind == "driver_handover")
        .unwrap();
    assert_eq!((h.location, h.service_start_s, h.departure_s), (1, 5., 8.));
    assert_eq!(h.driver_id.as_deref(), Some("bob"));
    assert_eq!(h.load_after, vec![1.]);
    assert_eq!(route.distance_m, 16.);
    let bad = result.routes[0]
        .visits
        .iter_mut()
        .find(|v| v.kind == "driver_handover")
        .unwrap();
    bad.location = 0;
    assert!(verify(&p, &result).is_err());
}

#[test]
fn missing_driver_insufficient_overlap_and_unreachable_meeting_are_rejected() {
    let mut p = buffered();
    p.driver_policy.drivers[1].working_windows[0].start_s = 9.;
    assert!(fixed_route(&p).is_err());
    p = buffered();
    p.driver_policy.assignments[0].handovers[0].location = 2;
    p.driver_policy.assignments[0].handovers[0].window.end_s = 9.;
    assert!(fixed_route(&p).is_err());
    p = buffered();
    p.driver_policy.drivers.pop();
    assert!(
        p.validate()
            .unwrap_err()
            .iter()
            .any(|e| e.contains("unknown or multiply assigned driver"))
    );
}

#[test]
fn one_driver_cannot_be_claimed_by_two_vehicles() {
    let mut p = fixture();
    let mut vehicle = p.vehicles[0].clone();
    vehicle.id = "other".into();
    p.vehicles.push(vehicle);
    let mut assignment = p.driver_policy.assignments[0].clone();
    assignment.vehicle_id = "other".into();
    p.driver_policy.assignments.push(assignment);
    assert!(
        p.validate()
            .unwrap_err()
            .iter()
            .any(|e| e.contains("multiply assigned"))
    );
}

#[test]
fn traffic_delay_cannot_turn_a_legal_distance_into_an_illegal_drive() {
    let mut p = fixture();
    p.driver_policy.drivers[0].working_windows = vec![
        Window {
            start_s: 0.,
            end_s: 10.,
        },
        Window {
            start_s: 30.,
            end_s: 100.,
        },
    ];
    p.conditions.push(Condition {
        kind: ConditionKind::Traffic,
        start_s: 0.,
        end_s: 20.,
        arc: None,
        duration_multiplier: 2.,
        fuel_multiplier: 1.,
        closed: false,
        source: Some("synthetic test traffic".into()),
    });
    let route = fixed_route(&p).unwrap();
    let a = route.visits.iter().find(|v| v.kind == "activity").unwrap();
    assert_eq!(a.arrival_s, 38.);
    assert!(
        route
            .visits
            .iter()
            .any(|v| v.kind == "driver_wait" && v.departure_s == 30.)
    );
    let result = solve(&p).unwrap();
    verify(&p, &result).unwrap();
}

#[test]
fn handover_wait_and_buffer_consume_idle_fuel_without_resetting_route_duration() {
    let mut p = buffered();
    p.vehicles[0].fuel = Some(
        serde_json::from_value(json!({"tank_l":100.,"initial_l":100.,"reserve_l":0.,
        "litres_per_km":0.,"idle_litres_per_hour":36.}))
        .unwrap(),
    );
    let result = solve(&p).unwrap();
    verify(&p, &result).unwrap();
    let route = &result.routes[0];
    assert_eq!(route.duration_s, 22.);
    assert!((route.fuel_used_l - 0.06).abs() < EPS);
}

fn observed(p: &Problem, revision: u64) -> ReplanRequest {
    serde_json::from_value(json!({"revision":revision,"previous_revision":revision-1,"now_s":8.,"problem":p,
        "vehicle_states":[{"vehicle_id":"v","current_driver_id":"bob","location":1,"available_from_s":8.,
            "distance_consumed_m":4.,"route_started_at_s":0.,"onboard":[{"job_id":"j","load":[1.]}]}],
        "completed_driver_handovers":[{"vehicle_id":"v","handover_id":"swap","from_driver_id":"alice",
            "to_driver_id":"bob","location":1,"service_start_s":5.,"departure_s":8.}]
    })).unwrap()
}

#[test]
fn live_current_driver_requires_explicit_handover_facts_and_continues_route_clock() {
    let p = buffered();
    let request = observed(&p, 2);
    let result = routeforge::replan(&request).unwrap();
    routeforge::verify_replan(&request, &result).unwrap();
    assert_eq!(
        result.residual_problem.driver_policy.assignments[0].initial_driver_id,
        "bob"
    );
    assert!(
        result.residual_problem.driver_policy.assignments[0]
            .handovers
            .is_empty()
    );
    assert_eq!(
        result.solution.routes[0].visits[0].driver_id.as_deref(),
        Some("bob")
    );
    assert_eq!(result.solution.routes[0].visits[0].departure_s, 8.);
    let mut missing = request.clone();
    missing.completed_driver_handovers.clear();
    assert!(
        routeforge::replan(&missing)
            .unwrap_err()
            .iter()
            .any(|e| e.contains("current driver"))
    );
}

#[test]
fn completed_handover_history_and_buffer_cannot_be_rewritten_in_a_session() {
    let p = buffered();
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(p.clone()),
        })
        .unwrap();
    session
        .apply(Command::Replan {
            event_id: "observe".into(),
            base_revision: 1,
            request: Box::new(observed(&p, 2)),
        })
        .unwrap();
    let mut request = observed(&p, 3);
    request.completed_driver_handovers.clear();
    request.vehicle_states[0].current_driver_id = Some("alice".into());
    let errors = session
        .apply(Command::Replan {
            event_id: "rewind".into(),
            base_revision: 2,
            request: Box::new(request),
        })
        .unwrap_err();
    assert!(errors.iter().any(|e| e.contains("history or semantics")));
    let mut rewritten = observed(&p, 3);
    rewritten.problem.driver_policy.assignments[0].handovers[0].buffer_s = 2.;
    let errors = session
        .apply(Command::Replan {
            event_id: "rewrite".into(),
            base_revision: 2,
            request: Box::new(rewritten),
        })
        .unwrap_err();
    assert!(errors.iter().any(|e| e.contains("history or semantics")));
}

#[test]
fn changing_the_initial_driver_is_not_a_substitute_for_observing_a_handover() {
    let p = buffered();
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(p.clone()),
        })
        .unwrap();
    let mut request = observed(&p, 2);
    request.problem.driver_policy.assignments[0].initial_driver_id = "bob".into();
    request.problem.driver_policy.assignments[0]
        .handovers
        .clear();
    request.completed_driver_handovers.clear();
    let errors = session
        .apply(Command::Replan {
            event_id: "identity-reset".into(),
            base_revision: 1,
            request: Box::new(request),
        })
        .unwrap_err();
    assert!(errors.iter().any(|e| e.contains("driver origin")));
}

#[test]
fn current_driver_unavailability_returns_a_non_dispatchable_required_work_result() {
    let p = buffered();
    let mut request = observed(&p, 2);
    request.problem.driver_policy.drivers[1].forbidden_windows = vec![Window {
        start_s: 8.,
        end_s: 100.,
    }];
    // Preserve the real completed overlap [5,8]; future work is unavailable.
    let result = routeforge::replan(&request).unwrap();
    assert!(!result.solution.dispatchable);
    assert_eq!(result.solution.unassigned.len(), 1);
}
