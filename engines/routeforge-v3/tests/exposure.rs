use routeforge::{
    dynamic::{ReplanRequest, replan, verify_replan},
    model::*,
    schedule::schedule,
    session::{Command, Session},
    solve,
    travel::Network,
    verify,
};
use serde_json::json;

fn problem() -> Problem {
    serde_json::from_value(json!({
        "locations":["depot","load","unload","detour"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.],[5.,0.],[20.,0.]],"speed_mps":1.},
        "vehicles":[{"id":"truck","start":0,"end":0,"capacity":[10.],"shift":{"start_s":0.,"end_s":100.},"fixed_start":true}],
        "jobs":[{"id":"food","cargo_exposure":{"resource":"kg","max_duration_s":20.,"max_distance_m":10.},"activities":[
            {"id":"load","kind":"pickup","load_change":[2.],"places":[{"location":1,"service_s":1.,"windows":[{"start_s":0.,"end_s":100.}]}]},
            {"id":"unload","kind":"delivery","load_change":[-2.],"places":[{"location":2,"service_s":1.,"windows":[{"start_s":0.,"end_s":100.}]}]}
        ]}],"config":{"time_limit_ms":1000,"max_iterations":0}
    })).unwrap()
}
fn order(p: &Problem) -> Vec<StopRef> {
    (0..p.jobs[0].activities.len())
        .map(|activity| StopRef { job: 0, activity })
        .collect()
}
fn request(p: Problem) -> ReplanRequest {
    serde_json::from_value(json!({"revision":2,"previous_revision":1,"now_s":8.,"problem":p,
        "vehicle_states":[{"vehicle_id":"truck","location":1,"available_from_s":8.,"fuel_l":null,
            "distance_consumed_m":53.,"stops_consumed":1,"visited_locations":[1],"route_started_at_s":0.,
            "onboard":[{"job_id":"food","load":[2.]}]}],
        "completed":[{"vehicle_id":"truck","job_id":"food","activity_id":"load","place_index":0,
            "departure_s":2.,"distance_consumed_m":50.}]})).unwrap()
}

#[test]
fn lifetime_includes_loading_and_unloading_service() {
    let mut p = problem();
    // Start loading at 1, load finishes 2, drive 4, unloading finishes 7.
    p.jobs[0].cargo_exposure.as_mut().unwrap().max_duration_s = Some(6.);
    schedule(&p, &Network::new(&p), 0, &order(&p), None).unwrap();
    p.jobs[0].cargo_exposure.as_mut().unwrap().max_duration_s = Some(5.9);
    assert!(schedule(&p, &Network::new(&p), 0, &order(&p), None).is_err());
}

#[test]
fn waiting_and_actual_travel_are_both_bounded() {
    let mut p = problem();
    p.jobs[0].activities[0].places[0].windows[0].end_s = 1.;
    p.jobs[0].activities[1].places[0].windows[0].start_s = 30.;
    assert!(schedule(&p, &Network::new(&p), 0, &order(&p), None).is_err());
    let mut p = problem();
    p.jobs[0].cargo_exposure.as_mut().unwrap().max_distance_m = Some(3.9);
    assert_eq!(
        schedule(&p, &Network::new(&p), 0, &order(&p), None)
            .unwrap_err()
            .code,
        "cargo_exposure"
    );
}

#[test]
fn fifo_partial_deliveries_keep_the_oldest_remaining_clock() {
    let mut p = problem();
    let mut load = p.jobs[0].activities[0].clone();
    load.id = "load-two".into();
    load.load_change = vec![1.];
    load.places[0].service_s = 0.;
    load.places[0].location = 1;
    load.places[0].windows = vec![Window {
        start_s: 3.,
        end_s: 3.,
    }];
    let mut first = p.jobs[0].activities[1].clone();
    first.id = "partial".into();
    first.load_change = vec![-2.];
    first.places[0].location = 1;
    first.places[0].service_s = 0.;
    first.places[0].windows = vec![Window {
        start_s: 4.,
        end_s: 4.,
    }];
    let mut last = first.clone();
    last.id = "final".into();
    last.load_change = vec![-1.];
    last.places[0].windows = vec![Window {
        start_s: 8.,
        end_s: 8.,
    }];
    p.jobs[0].activities = vec![p.jobs[0].activities[0].clone(), load, first, last];
    p.jobs[0].cargo_exposure.as_mut().unwrap().max_duration_s = Some(5.);
    schedule(&p, &Network::new(&p), 0, &order(&p), None).unwrap();
    // Leave one unit of the original batch onboard until 8, age seven.
    p.jobs[0].activities[2].load_change = vec![-1.];
    p.jobs[0].activities[3].load_change = vec![-2.];
    assert_eq!(
        schedule(&p, &Network::new(&p), 0, &order(&p), None)
            .unwrap_err()
            .code,
        "cargo_exposure"
    );
}

#[test]
fn independent_replay_rejects_a_previously_valid_over_limit_route() {
    let mut p = problem();
    let s = solve(&p).unwrap();
    assert!(s.dispatchable);
    verify(&p, &s).unwrap();
    p.jobs[0].cargo_exposure.as_mut().unwrap().max_distance_m = Some(3.9);
    assert!(
        verify(&p, &s)
            .unwrap_err()
            .join(" ")
            .contains("cargo exposure")
    );
    p.jobs[0].cargo_exposure.as_mut().unwrap().max_distance_m = Some(10.);
    p.jobs[0].cargo_exposure.as_mut().unwrap().max_duration_s = Some(5.9);
    assert!(
        verify(&p, &s)
            .unwrap_err()
            .join(" ")
            .contains("cargo exposure")
    );
}

#[test]
fn replan_preserves_actual_pickup_clock_and_observed_distance() {
    let r = request(problem());
    let result = replan(&r).unwrap();
    verify_replan(&r, &result).unwrap();
    assert!(result.solution.dispatchable);
    let carry = result.residual_problem.jobs[0]
        .cargo_exposure
        .as_ref()
        .unwrap()
        .carry
        .as_ref()
        .unwrap();
    assert_eq!(carry.observed_at_s, 8.);
    assert_eq!(carry.vehicle_distance_m, 53.);
    assert_eq!(carry.cohorts.len(), 1);
    assert_eq!(carry.cohorts[0].loaded_at_s, 1.);
    assert_eq!(carry.cohorts[0].distance_m, 3.);
    let mut bad = r.clone();
    bad.problem.jobs[0]
        .cargo_exposure
        .as_mut()
        .unwrap()
        .max_distance_m = Some(6.);
    let result = replan(&bad).unwrap();
    verify_replan(&bad, &result).unwrap();
    assert!(
        !result.solution.dispatchable,
        "actual carried 3 plus remaining 4 exceeds 6"
    );
    let mut bad = r.clone();
    bad.problem.jobs[0]
        .cargo_exposure
        .as_mut()
        .unwrap()
        .max_duration_s = Some(11.);
    let result = replan(&bad).unwrap();
    verify_replan(&bad, &result).unwrap();
    assert!(
        !result.solution.dispatchable,
        "clock remains at 1, unloading finishes 13"
    );
}

#[test]
fn missing_or_inconsistent_observed_odometer_is_rejected() {
    let mut r = request(problem());
    r.completed[0].distance_consumed_m = None;
    assert!(
        replan(&r)
            .unwrap_err()
            .join(" ")
            .contains("observed odometer")
    );
    let mut r = request(problem());
    r.completed[0].distance_consumed_m = Some(54.);
    assert!(replan(&r).unwrap_err().join(" ").contains("odometer"));
    let mut r = request(problem());
    r.completed[0].distance_consumed_m = Some(-1.);
    assert!(replan(&r).unwrap_err().join(" ").contains("odometer"));
}

#[test]
fn repeated_residual_boundary_does_not_reset_cargo_distance() {
    let first = request(problem());
    let solved = replan(&first).unwrap();
    let mut next = request(solved.residual_problem);
    next.completed.clear();
    next.now_s = 9.;
    next.vehicle_states[0].available_from_s = 9.;
    next.vehicle_states[0].distance_consumed_m = 54.;
    let result = replan(&next).unwrap();
    verify_replan(&next, &result).unwrap();
    let c = &result.residual_problem.jobs[0]
        .cargo_exposure
        .as_ref()
        .unwrap()
        .carry
        .as_ref()
        .unwrap()
        .cohorts[0];
    assert_eq!(c.loaded_at_s, 1.);
    assert_eq!(c.distance_m, 4.);
}

#[test]
fn session_cannot_rewrite_completed_pickup_odometer_or_exposure_semantics() {
    let p = problem();
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(p.clone()),
        })
        .unwrap();
    let r = request(p);
    session
        .apply(Command::Replan {
            event_id: "observe".into(),
            base_revision: 1,
            request: Box::new(r.clone()),
        })
        .unwrap();
    let mut changed = r.clone();
    changed.revision = 3;
    changed.previous_revision = Some(2);
    changed.completed[0].distance_consumed_m = Some(50.5);
    assert!(
        session
            .apply(Command::Replan {
                event_id: "rewrite".into(),
                base_revision: 2,
                request: Box::new(changed)
            })
            .unwrap_err()
            .join(" ")
            .contains("history")
    );
    let mut changed = r;
    changed.revision = 3;
    changed.previous_revision = Some(2);
    changed.problem.jobs[0]
        .cargo_exposure
        .as_mut()
        .unwrap()
        .max_distance_m = Some(100.);
    assert!(
        session
            .apply(Command::Replan {
                event_id: "relax".into(),
                base_revision: 2,
                request: Box::new(changed)
            })
            .unwrap_err()
            .join(" ")
            .contains("semantics")
    );
}

#[test]
fn invalid_exposure_contracts_and_unproven_onboard_carry_fail_validation() {
    for mutation in 0..6 {
        let mut p = problem();
        let e = p.jobs[0].cargo_exposure.as_mut().unwrap();
        match mutation {
            0 => e.resource = "missing".into(),
            1 => {
                e.max_distance_m = None;
                e.max_duration_s = None;
            }
            2 => e.max_duration_s = Some(f64::NAN),
            3 => e.max_distance_m = Some(-1.),
            4 => {
                p.jobs[0].already_onboard = true;
                p.jobs[0].initial_load = vec![2.];
                p.jobs[0].activities.remove(0);
            }
            _ => p.jobs[0].activities[0].kind = ActivityKind::Visit,
        }
        assert!(p.validate().is_err(), "mutation {mutation}");
    }
}

#[test]
fn session_retains_current_odometer_between_revisions() {
    let p = problem();
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(p.clone()),
        })
        .unwrap();
    let r = request(p);
    session
        .apply(Command::Replan {
            event_id: "observe".into(),
            base_revision: 1,
            request: Box::new(r.clone()),
        })
        .unwrap();
    let mut changed = r;
    changed.revision = 3;
    changed.previous_revision = Some(2);
    changed.vehicle_states[0].distance_consumed_m = 52.;
    assert!(
        session
            .apply(Command::Replan {
                event_id: "rewind".into(),
                base_revision: 2,
                request: Box::new(changed)
            })
            .unwrap_err()
            .join(" ")
            .contains("odometer cannot move backward")
    );
}

#[test]
fn loading_can_wait_to_preserve_lifetime_for_a_later_delivery_window() {
    let mut p = problem();
    p.jobs[0].activities[1].places[0].windows[0].start_s = 30.;
    let route = schedule(&p, &Network::new(&p), 0, &order(&p), None).unwrap();
    let pickup = route
        .visits
        .iter()
        .find(|v| v.activity_id.as_deref() == Some("load"))
        .unwrap();
    let drop = route
        .visits
        .iter()
        .find(|v| v.activity_id.as_deref() == Some("unload"))
        .unwrap();
    assert!(pickup.service_start_s >= 11.);
    assert!(drop.departure_s - pickup.service_start_s <= 20. + EPS);
}

fn onboard_without_history() -> Problem {
    let mut p = problem();
    p.jobs[0].already_onboard = true;
    p.jobs[0].initial_load = vec![2.];
    p.jobs[0].allowed_vehicle_ids = Some(vec!["truck".into()]);
    p.required_job_ids = vec!["food".into()];
    p.jobs[0].activities.remove(0);
    p.vehicles[0].start = 1;
    p.vehicles[0].shift.start_s = 8.;
    p.jobs[0].cargo_exposure.as_mut().unwrap().carry = Some(CargoCarry {
        observed_at_s: 8.,
        vehicle_id: "truck".into(),
        vehicle_distance_m: 53.,
        cohorts: vec![CargoCohort {
            quantity: 2.,
            loaded_at_s: 1.,
            distance_m: 3.,
        }],
    });
    p
}

fn onboard_request(p: Problem) -> ReplanRequest {
    let mut r = request(p);
    r.completed.clear();
    r.vehicle_states[0].stops_consumed = 0;
    r
}

#[test]
fn session_freezes_initial_onboard_origins_without_completed_pickup_history() {
    for mutation in 0..4 {
        let p = onboard_without_history();
        let mut session = Session::default();
        session
            .apply(Command::Initialize {
                event_id: "init".into(),
                revision: 1,
                problem: Box::new(p.clone()),
            })
            .unwrap();
        let r = onboard_request(p);
        session
            .apply(Command::Replan {
                event_id: "observe".into(),
                base_revision: 1,
                request: Box::new(r.clone()),
            })
            .unwrap();
        let mut changed = r;
        changed.revision = 3;
        changed.previous_revision = Some(2);
        changed.now_s = 9.;
        changed.vehicle_states[0].available_from_s = 9.;
        changed.vehicle_states[0].distance_consumed_m = 54.;
        match mutation {
            0 => {
                changed.problem.jobs[0]
                    .cargo_exposure
                    .as_mut()
                    .unwrap()
                    .carry
                    .as_mut()
                    .unwrap()
                    .cohorts[0]
                    .loaded_at_s = 8.
            }
            1 => {
                changed.problem.jobs[0]
                    .cargo_exposure
                    .as_mut()
                    .unwrap()
                    .carry
                    .as_mut()
                    .unwrap()
                    .cohorts[0]
                    .distance_m = 0.
            }
            2 => {
                let carry = changed.problem.jobs[0]
                    .cargo_exposure
                    .as_mut()
                    .unwrap()
                    .carry
                    .as_mut()
                    .unwrap();
                carry.observed_at_s = 9.;
                carry.vehicle_distance_m = 54.;
                changed.problem.vehicles[0].shift.start_s = 9.;
            }
            _ => {
                changed.problem.jobs.clear();
                changed.vehicle_states[0].onboard.clear();
            }
        }
        let errors = session
            .apply(Command::Replan {
                event_id: "reset".into(),
                base_revision: 2,
                request: Box::new(changed),
            })
            .unwrap_err();
        assert!(
            errors
                .join(" ")
                .contains("initial onboard cargo cohort origins"),
            "mutation {mutation}: {errors:?}"
        );
        assert_eq!(session.revision(), Some(2));
    }
}

#[test]
fn session_accepts_advanced_carry_only_with_preserved_origin_and_odometer_delta() {
    let p = onboard_without_history();
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(p.clone()),
        })
        .unwrap();
    let r = onboard_request(p);
    session
        .apply(Command::Replan {
            event_id: "observe".into(),
            base_revision: 1,
            request: Box::new(r.clone()),
        })
        .unwrap();
    let mut advanced = r;
    advanced.revision = 3;
    advanced.previous_revision = Some(2);
    advanced.now_s = 9.;
    advanced.vehicle_states[0].available_from_s = 9.;
    advanced.vehicle_states[0].distance_consumed_m = 54.;
    advanced.problem.vehicles[0].shift.start_s = 9.;
    let carry = advanced.problem.jobs[0]
        .cargo_exposure
        .as_mut()
        .unwrap()
        .carry
        .as_mut()
        .unwrap();
    carry.observed_at_s = 9.;
    carry.vehicle_distance_m = 54.;
    carry.cohorts[0].distance_m = 4.;
    let reply = session
        .apply(Command::Replan {
            event_id: "advance".into(),
            base_revision: 2,
            request: Box::new(advanced),
        })
        .unwrap();
    let carry = &reply["result"]["residual_problem"]["jobs"][0]["cargo_exposure"]["carry"];
    assert_eq!(carry["cohorts"][0]["loaded_at_s"], 1.);
    assert_eq!(carry["cohorts"][0]["distance_m"], 4.);
}

#[test]
fn session_uses_explicit_unload_facts_to_remove_initial_onboard_cohorts() {
    let p = onboard_without_history();
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(p.clone()),
        })
        .unwrap();
    let r = onboard_request(p);
    session
        .apply(Command::Replan {
            event_id: "observe".into(),
            base_revision: 1,
            request: Box::new(r.clone()),
        })
        .unwrap();
    let mut delivered = r;
    delivered.revision = 3;
    delivered.previous_revision = Some(2);
    delivered.now_s = 13.;
    let state = &mut delivered.vehicle_states[0];
    state.available_from_s = 13.;
    state.location = 2;
    state.distance_consumed_m = 57.;
    state.stops_consumed = 1;
    state.visited_locations = vec![1, 2];
    state.onboard.clear();
    delivered.completed = vec![routeforge::dynamic::CompletedActivity {
        vehicle_id: "truck".into(),
        job_id: "food".into(),
        activity_id: "unload".into(),
        place_index: 0,
        departure_s: 13.,
        distance_consumed_m: Some(57.),
    }];
    let reply = session
        .apply(Command::Replan {
            event_id: "delivered".into(),
            base_revision: 2,
            request: Box::new(delivered),
        })
        .unwrap();
    assert!(
        reply["result"]["residual_problem"]["jobs"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}
