use routeforge::{
    Problem,
    session::{Command, Session},
};
use serde_json::json;
fn problem() -> Problem {
    serde_json::from_value(json!({"locations":["depot","customer"],"resources":["units"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.]],"speed_mps":1.},
        "vehicles":[{"id":"v","start":0,"end":0,"capacity":[1.],"shift":{"start_s":0.,"end_s":100.}}],
        "jobs":[{"id":"j","activities":[{"id":"visit","kind":"visit","load_change":[0.],"places":[{"location":1,"windows":[{"start_s":0.,"end_s":100.}]}]}]}],
        "config":{"time_limit_ms":200,"max_iterations":0}})).unwrap()
}
fn initialize() -> Command {
    Command::Initialize {
        event_id: "init".into(),
        revision: 1,
        problem: Box::new(problem()),
    }
}
fn update(base: u64, revision: u64, event: &str, include_history: bool) -> Command {
    serde_json::from_value(json!({"command":"replan","event_id":event,"base_revision":base,"request":{
        "revision":revision,"now_s":1.,"problem":problem(),
        "vehicle_states":[{"vehicle_id":"v","location":1,"available_from_s":1.,"fuel_l":null,
            "distance_consumed_m":1.,"stops_consumed":1,"visited_locations":[1],"route_started_at_s":0.}],
        "completed":if include_history {vec![json!({"vehicle_id":"v","job_id":"j","activity_id":"visit","place_index":0,"departure_s":1.})]} else {vec![]}
    }})).unwrap()
}
#[test]
fn session_rejects_stale_updates_and_deduplicates_without_reoptimizing() {
    let mut s = Session::default();
    let initial = initialize();
    s.apply(initial.clone()).unwrap();
    assert_eq!(s.apply(initial).unwrap()["kind"], "duplicate");
    assert!(s.apply(update(0, 2, "stale", true)).is_err());
    assert_eq!(s.revision(), Some(1));
    let result = s.apply(update(1, 2, "live", true)).unwrap();
    assert_eq!(result["result"]["audit"]["completed_activities"], 1);
    assert!(s.solution().unwrap().routes.is_empty());
    assert_eq!(
        s.apply(update(1, 2, "live", true)).unwrap()["kind"],
        "duplicate"
    );
    assert!(s.apply(update(1, 3, "live", true)).is_err());
    assert_eq!(s.revision(), Some(2));
}
#[test]
fn session_history_is_append_only_and_failure_preserves_incumbent() {
    let mut s = Session::default();
    s.apply(initialize()).unwrap();
    s.apply(update(1, 2, "done", true)).unwrap();
    assert!(
        s.apply(update(2, 3, "rewind", false))
            .unwrap_err()
            .join(" ")
            .contains("history")
    );
    assert_eq!(s.revision(), Some(2));
    assert!(s.solution().unwrap().unassigned.is_empty());
    assert_eq!(s.apply(Command::Snapshot).unwrap()["revision"], 2);
}

#[test]
fn completed_load_and_place_semantics_cannot_be_rewritten() {
    let mut session = Session::default();
    session.apply(initialize()).unwrap();
    session.apply(update(1, 2, "observed", true)).unwrap();
    let mut rewritten = update(2, 3, "rewrite-cargo", true);
    if let Command::Replan { request, .. } = &mut rewritten {
        request.problem.jobs[0].initial_load = vec![1.];
        request.problem.jobs[0].activities[0].kind = routeforge::model::ActivityKind::Delivery;
        request.problem.jobs[0].activities[0].load_change = vec![-1.];
    }
    assert!(
        session
            .apply(rewritten)
            .unwrap_err()
            .join(" ")
            .contains("semantics")
    );
    assert_eq!(session.revision(), Some(2));
    let mut moved = update(2, 3, "rewrite-place", true);
    if let Command::Replan { request, .. } = &mut moved {
        request.problem.locations[1] = "different-customer".into();
    }
    assert!(
        session
            .apply(moved)
            .unwrap_err()
            .join(" ")
            .contains("semantics")
    );
    assert_eq!(session.revision(), Some(2));
}

#[test]
fn new_forecasts_do_not_rewrite_completed_facts() {
    let mut session = Session::default();
    session.apply(initialize()).unwrap();
    session.apply(update(1, 2, "observed", true)).unwrap();
    let mut forecast = update(2, 3, "forecast", true);
    if let Command::Replan { request, .. } = &mut forecast {
        request.problem.jobs[0].activities[0].places[0].windows[0].start_s = 2.;
        request.problem.conditions.push(
            serde_json::from_value(
                json!({"kind":"traffic","start_s":2.,"end_s":10.,"duration_multiplier":1.5}),
            )
            .unwrap(),
        );
    }
    session.apply(forecast).unwrap();
    assert_eq!(session.revision(), Some(3));
}

fn committed_problem() -> Problem {
    let mut p = problem();
    let mut second = p.jobs[0].clone();
    second.id = "j2".into();
    p.jobs.push(second);
    p
}
fn committed_update(base: u64, revision: u64, event: &str, order: &[&str]) -> Command {
    let activities: Vec<_> = order
        .iter()
        .map(|id| json!({"job_id":id,"activity_id":"visit","place_index":0}))
        .collect();
    serde_json::from_value(json!({"command":"replan","event_id":event,"base_revision":base,"request":{
        "revision":revision,"now_s":0.,"problem":committed_problem(),
        "vehicle_states":[{"vehicle_id":"v","location":0,"available_from_s":0.,"fuel_l":null}],
        "committed_prefixes":if order.is_empty(){vec![]}else{vec![json!({"vehicle_id":"v","activities":activities})]}
    }})).unwrap()
}
#[test]
fn accepted_commitments_survive_events_until_their_activities_complete() {
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(committed_problem()),
        })
        .unwrap();
    session
        .apply(committed_update(1, 2, "accept", &["j", "j2"]))
        .unwrap();
    assert!(
        session
            .apply(committed_update(2, 3, "unlock", &[]))
            .unwrap_err()
            .join(" ")
            .contains("commitments")
    );
    assert!(
        session
            .apply(committed_update(2, 3, "reorder", &["j2", "j"]))
            .unwrap_err()
            .join(" ")
            .contains("commitments")
    );
    let mut changed_place = committed_update(2, 3, "move-place", &["j", "j2"]);
    if let Command::Replan { request, .. } = &mut changed_place {
        request.committed_prefixes[0].activities[0].place_index = 1;
    }
    assert!(
        session
            .apply(changed_place)
            .unwrap_err()
            .join(" ")
            .contains("commitments")
    );
    assert_eq!(session.revision(), Some(2));
    let mut completed = committed_update(2, 3, "complete-first", &["j2"]);
    if let Command::Replan { request, .. } = &mut completed {
        request.now_s = 1.;
        request.vehicle_states[0].location = 1;
        request.vehicle_states[0].available_from_s = 1.;
        request.vehicle_states[0].distance_consumed_m = 1.;
        request.vehicle_states[0].stops_consumed = 1;
        request.vehicle_states[0].route_started_at_s = Some(0.);
        request.vehicle_states[0].visited_locations = vec![1];
        request.completed=serde_json::from_value(json!([{"vehicle_id":"v","job_id":"j","activity_id":"visit","place_index":0,"departure_s":1.}])).unwrap();
    }
    session.apply(completed).unwrap();
    assert_eq!(session.revision(), Some(3));
}

#[test]
fn accepted_commitments_freeze_selected_location_names_across_problem_updates() {
    for initialized_with_lock in [false, true] {
        let mut session = Session::default();
        let mut initial = committed_problem();
        if initialized_with_lock {
            initial.vehicles[0].locked_prefix = serde_json::from_value(json!([
                {"job_id":"j","activity_id":"visit","place_index":0}
            ]))
            .unwrap();
            initial.required_job_ids = vec!["j".into()];
        }
        session
            .apply(Command::Initialize {
                event_id: "init".into(),
                revision: 1,
                problem: Box::new(initial),
            })
            .unwrap();
        session
            .apply(committed_update(1, 2, "accept", &["j", "j2"]))
            .unwrap();
        let mut moved = committed_update(2, 3, "move-indexed-location", &["j", "j2"]);
        if let Command::Replan { request, .. } = &mut moved {
            assert_eq!(request.committed_prefixes[0].activities[0].place_index, 0);
            request.problem.jobs[0].activities[0].places[0].location = 0;
        }
        assert!(
            session
                .apply(moved)
                .unwrap_err()
                .join(" ")
                .contains("commitment location")
        );
        assert_eq!(session.revision(), Some(2));
        let mut forecast = committed_update(2, 3, "same-stop-new-forecast", &["j", "j2"]);
        if let Command::Replan { request, .. } = &mut forecast {
            request.problem.jobs[0].activities[0].places[0].windows[0].start_s = 2.;
            request.problem.conditions.push(
                serde_json::from_value(
                    json!({"kind":"traffic","start_s":0.,"end_s":10.,"duration_multiplier":1.5}),
                )
                .unwrap(),
            );
        }
        session.apply(forecast).unwrap();
        assert_eq!(session.revision(), Some(3));
    }
}

#[test]
fn completing_a_locked_activity_cannot_replace_its_selected_location() {
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(committed_problem()),
        })
        .unwrap();
    session
        .apply(committed_update(1, 2, "accept", &["j", "j2"]))
        .unwrap();
    let mut completed = committed_update(2, 3, "complete-at-replaced-location", &["j2"]);
    if let Command::Replan { request, .. } = &mut completed {
        request.now_s = 1.;
        request.vehicle_states[0].available_from_s = 1.;
        request.vehicle_states[0].stops_consumed = 1;
        request.vehicle_states[0].route_started_at_s = Some(0.);
        request.completed = serde_json::from_value(json!([
            {"vehicle_id":"v","job_id":"j","activity_id":"visit","place_index":0,"departure_s":1.}
        ]))
        .unwrap();
        request.problem.jobs[0].activities[0].places[0].location = 0;
    }
    assert!(
        session
            .apply(completed)
            .unwrap_err()
            .join(" ")
            .contains("commitment location")
    );
    assert_eq!(session.revision(), Some(2));
}

#[test]
fn failed_world_update_retains_history_but_marks_old_plan_stale() {
    let mut session = Session::default();
    session.apply(initialize()).unwrap();
    let mut command = serde_json::to_value(update(1, 2, "blocked", false)).unwrap();
    command["request"]["committed_prefixes"] = json!([{"vehicle_id":"v","activities":[{"job_id":"j","activity_id":"visit","place_index":0}]}]);
    command["request"]["problem"]["conditions"] = json!([{"kind":"traffic","start_s":0.,"end_s":1000.,"duration_multiplier":1.,"fuel_multiplier":1.,"closed":true}]);
    let command = serde_json::from_value(command).unwrap();
    assert!(session.apply(command).is_err());
    assert_eq!(session.revision(), Some(1));
    assert!(!session.plan_current());
    let snapshot = session.apply(Command::Snapshot).unwrap();
    assert_eq!(snapshot["unapplied_revision"], 2);
    assert_eq!(snapshot["dispatchable"], false);
    assert!(session.solution().is_some());
    session.apply(update(1, 3, "recovered", false)).unwrap();
    assert!(session.plan_current());
}

#[test]
fn failed_newer_world_cannot_be_cleared_by_an_older_snapshot() {
    let mut session = Session::default();
    session.apply(initialize()).unwrap();
    let mut blocked = serde_json::to_value(update(1, 5, "new-world", false)).unwrap();
    blocked["request"]["now_s"] = json!(10.);
    blocked["request"]["vehicle_states"][0]["available_from_s"] = json!(10.);
    blocked["request"]["committed_prefixes"] = json!([{"vehicle_id":"v","activities":[{"job_id":"j","activity_id":"visit","place_index":0}]}]);
    blocked["request"]["problem"]["conditions"] =
        json!([{"kind":"traffic","start_s":0.,"end_s":1000.,"closed":true}]);
    assert!(
        session
            .apply(serde_json::from_value(blocked).unwrap())
            .is_err()
    );
    assert!(!session.plan_current());
    let mut older_revision = update(1, 4, "old-revision", false);
    if let Command::Replan { request, .. } = &mut older_revision {
        request.now_s = 10.;
        request.vehicle_states[0].available_from_s = 10.;
    }
    assert!(session.apply(older_revision).is_err());
    assert!(
        session
            .apply(update(1, 6, "old-observation", false))
            .is_err()
    );
    assert!(!session.plan_current());
    let mut retry = update(1, 5, "retry-current-world", false);
    if let Command::Replan { request, .. } = &mut retry {
        request.now_s = 10.;
        request.vehicle_states[0].available_from_s = 10.;
    }
    session.apply(retry).unwrap();
    assert_eq!(session.revision(), Some(5));
    assert!(session.plan_current());
}

#[test]
fn nonfinite_library_observation_does_not_corrupt_the_time_fence() {
    let mut session = Session::default();
    session.apply(initialize()).unwrap();
    let mut invalid = update(1, 2, "not-json-nan", false);
    if let Command::Replan { request, .. } = &mut invalid {
        request.now_s = f64::NAN;
    }
    assert!(session.apply(invalid).is_err());
    assert!(session.plan_current());
    session.apply(update(1, 2, "valid-clock", false)).unwrap();
    assert_eq!(session.revision(), Some(2));
}

#[test]
fn physical_completion_survives_a_subsequent_planning_failure() {
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(committed_problem()),
        })
        .unwrap();
    let mut blocked = committed_update(1, 2, "completed-but-blocked", &["j2"]);
    if let Command::Replan { request, .. } = &mut blocked {
        request.now_s = 1.;
        let state = &mut request.vehicle_states[0];
        state.location = 1;
        state.available_from_s = 1.;
        state.distance_consumed_m = 1.;
        state.stops_consumed = 1;
        state.visited_locations = vec![1];
        state.route_started_at_s = Some(0.);
        request.completed=serde_json::from_value(json!([{"vehicle_id":"v","job_id":"j","activity_id":"visit","place_index":0,"departure_s":1.}])).unwrap();
        // A distinct pending destination needs an actual road traversal, which
        // is unavailable during the remaining shift. The observation is valid.
        request.problem.locations.push("blocked-customer".into());
        if let routeforge::model::TravelData::SyntheticEuclidean { coordinates_m, .. } =
            &mut request.problem.travel
        {
            coordinates_m.push([2., 0.]);
        }
        request.problem.jobs[1].activities[0].places[0].location = 2;
        request.problem.conditions = serde_json::from_value(
            json!([{"kind":"traffic","start_s":0.,"end_s":1000.,"closed":true}]),
        )
        .unwrap();
    }
    assert!(session.apply(blocked.clone()).is_err());
    assert_eq!(session.revision(), Some(1));
    assert!(!session.plan_current());
    let mut erased = blocked.clone();
    if let Command::Replan {
        event_id, request, ..
    } = &mut erased
    {
        *event_id = "erase-after-failure".into();
        request.completed.clear();
        request.problem.conditions.clear();
    }
    assert!(
        session
            .apply(erased)
            .unwrap_err()
            .join(" ")
            .contains("history")
    );
    if let Command::Replan {
        event_id, request, ..
    } = &mut blocked
    {
        *event_id = "retry-preserving-facts".into();
        request.problem.conditions.clear();
    }
    let result = session.apply(blocked).unwrap();
    assert_eq!(result["result"]["audit"]["completed_activities"], 1);
    assert!(session.plan_current());
}

#[test]
fn invalid_physical_world_does_not_freeze_its_claimed_completion() {
    let mut session = Session::default();
    session.apply(initialize()).unwrap();
    let mut invalid = update(1, 2, "invalid-observation", true);
    if let Command::Replan { request, .. } = &mut invalid {
        request.vehicle_states[0].distance_consumed_m = -1.;
    }
    assert!(session.apply(invalid).is_err());
    assert!(session.plan_current());
    session
        .apply(update(1, 2, "retry-without-invalid-facts", false))
        .unwrap();
    assert_eq!(session.revision(), Some(2));
}

#[test]
fn physical_driver_handover_survives_a_subsequent_planning_failure() {
    let mut p = problem();
    p.driver_policy=serde_json::from_value(json!({"drivers":[
        {"id":"old","working_windows":[{"start_s":0.,"end_s":100.}]},
        {"id":"new","working_windows":[{"start_s":0.,"end_s":100.}]}
    ],"assignments":[{"vehicle_id":"v","initial_driver_id":"old","handovers":[{"id":"change","to_driver_id":"new","location":0,"window":{"start_s":0.,"end_s":100.},"buffer_s":1.,"replacement_ready_at_s":0.}]}]})).unwrap();
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(p.clone()),
        })
        .unwrap();
    let mut blocked:Command=serde_json::from_value(json!({"command":"replan","event_id":"handover-blocked","base_revision":1,"request":{
        "revision":2,"now_s":1.,"problem":p,"vehicle_states":[{"vehicle_id":"v","location":0,"available_from_s":1.,"fuel_l":null,"current_driver_id":"new","route_started_at_s":0.}],
        "completed_driver_handovers":[{"vehicle_id":"v","handover_id":"change","from_driver_id":"old","to_driver_id":"new","location":0,"service_start_s":0.,"departure_s":1.}],
        "committed_prefixes":[{"vehicle_id":"v","activities":[{"job_id":"j","activity_id":"visit","place_index":0}]}]
    }})).unwrap();
    if let Command::Replan { request, .. } = &mut blocked {
        request.problem.conditions = serde_json::from_value(
            json!([{"kind":"traffic","start_s":0.,"end_s":1000.,"closed":true}]),
        )
        .unwrap();
    }
    assert!(session.apply(blocked.clone()).is_err());
    assert!(!session.plan_current());
    let mut erased = blocked.clone();
    if let Command::Replan {
        event_id, request, ..
    } = &mut erased
    {
        *event_id = "erase-handover".into();
        request.completed_driver_handovers.clear();
        request.vehicle_states[0].current_driver_id = Some("old".into());
        request.problem.conditions.clear();
    }
    assert!(
        session
            .apply(erased)
            .unwrap_err()
            .join(" ")
            .contains("handover history")
    );
    if let Command::Replan {
        event_id, request, ..
    } = &mut blocked
    {
        *event_id = "retry-handover".into();
        request.problem.conditions.clear();
    }
    session.apply(blocked).unwrap();
    assert!(session.plan_current());
    assert_eq!(session.revision(), Some(2));
}

fn unbounded_onboard_problem() -> Problem {
    serde_json::from_value(json!({"locations":["depot","drop"],"resources":["units"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.]],"speed_mps":1.},
        "vehicles":[
            {"id":"a","start":0,"end":0,"fixed_start":true,"capacity":[2.],"shift":{"start_s":0.,"end_s":100.}},
            {"id":"b","start":0,"end":0,"fixed_start":true,"capacity":[2.],"shift":{"start_s":0.,"end_s":100.}}],
        "required_job_ids":["cargo"],"jobs":[{"id":"cargo","already_onboard":true,
            "allowed_vehicle_ids":["a"],"initial_load":[1.],"activities":[{"id":"drop","kind":"delivery",
            "load_change":[-1.],"places":[{"location":1,"windows":[{"start_s":0.,"end_s":100.}]}]}]}],
        "config":{"time_limit_ms":200,"max_iterations":0}})).unwrap()
}

fn unbounded_onboard_update(base: u64, revision: u64, event: &str) -> Command {
    serde_json::from_value(json!({"command":"replan","event_id":event,"base_revision":base,"request":{
        "revision":revision,"now_s":0.,"problem":unbounded_onboard_problem(),"vehicle_states":[
            {"vehicle_id":"a","location":0,"available_from_s":0.,"fuel_l":null,"onboard":[{"job_id":"cargo","load":[1.]}]},
            {"vehicle_id":"b","location":0,"available_from_s":0.,"fuel_l":null}]
    }})).unwrap()
}

#[test]
fn initial_onboard_custody_is_preserved_without_exposure_or_completed_history() {
    for mutation in 0..4 {
        let mut session = Session::default();
        session
            .apply(Command::Initialize {
                event_id: "init".into(),
                revision: 1,
                problem: Box::new(unbounded_onboard_problem()),
            })
            .unwrap();
        session
            .apply(unbounded_onboard_update(1, 2, "observed"))
            .unwrap();
        let mut changed = unbounded_onboard_update(2, 3, "rewrite");
        if let Command::Replan { request, .. } = &mut changed {
            match mutation {
                0 => {
                    request.problem.jobs[0].allowed_vehicle_ids = Some(vec!["b".into()]);
                    request.vehicle_states[1].onboard = request.vehicle_states[0].onboard.clone();
                    request.vehicle_states[0].onboard.clear();
                }
                1 => {
                    request.problem.jobs.clear();
                    request.problem.required_job_ids.clear();
                    request.vehicle_states[0].onboard.clear();
                }
                2 => {
                    request.problem.jobs[0].initial_load = vec![0.5];
                    request.problem.jobs[0].activities[0].load_change = vec![-0.5];
                    request.vehicle_states[0].onboard[0].load = vec![0.5];
                }
                _ => request.problem.resources = vec!["different-unit".into()],
            }
        }
        let errors = session.apply(changed).unwrap_err().join(" ");
        assert!(
            errors.contains("custody") || errors.contains("resource names/order"),
            "mutation {mutation}: {errors}"
        );
        assert_eq!(session.revision(), Some(2));
    }
}

#[test]
fn initial_onboard_custody_requires_facts_before_the_first_observation_too() {
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(unbounded_onboard_problem()),
        })
        .unwrap();
    let mut changed = unbounded_onboard_update(1, 2, "moved-before-observe");
    if let Command::Replan { request, .. } = &mut changed {
        request.problem.jobs[0].allowed_vehicle_ids = Some(vec!["b".into()]);
        request.vehicle_states[1].onboard = request.vehicle_states[0].onboard.clone();
        request.vehicle_states[0].onboard.clear();
    }
    assert!(
        session
            .apply(changed)
            .unwrap_err()
            .join(" ")
            .contains("custody")
    );
    assert_eq!(session.revision(), Some(1));
}

#[test]
fn explicit_unloading_removes_unbounded_onboard_custody() {
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(unbounded_onboard_problem()),
        })
        .unwrap();
    session
        .apply(unbounded_onboard_update(1, 2, "observed"))
        .unwrap();
    let mut delivered = unbounded_onboard_update(2, 3, "delivered");
    if let Command::Replan { request, .. } = &mut delivered {
        request.now_s = 1.;
        request.vehicle_states[1].available_from_s = 1.;
        let state = &mut request.vehicle_states[0];
        state.location = 1;
        state.available_from_s = 1.;
        state.onboard.clear();
        state.distance_consumed_m = 1.;
        state.stops_consumed = 1;
        state.visited_locations = vec![1];
        state.route_started_at_s = Some(0.);
        request.completed = serde_json::from_value(
            json!([{"vehicle_id":"a","job_id":"cargo","activity_id":"drop",
            "place_index":0,"departure_s":1.}]),
        )
        .unwrap();
    }
    let reply = session.apply(delivered).unwrap();
    assert!(
        reply["result"]["residual_problem"]["jobs"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(session.plan_current());
    assert_eq!(session.revision(), Some(3));
}

fn identity_update(p: Problem, base: u64, revision: u64, event: &str) -> Command {
    let mut command = unbounded_onboard_update(base, revision, event);
    if let Command::Replan { request, .. } = &mut command {
        request.problem = p;
    }
    command
}

#[test]
fn initial_onboard_passenger_group_cannot_change_without_unloading() {
    let mut p = unbounded_onboard_problem();
    p.resources = vec!["seats".into()];
    p.jobs[0].passenger_group = Some(routeforge::model::PassengerGroup::Male);
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(p.clone()),
        })
        .unwrap();
    session
        .apply(identity_update(p.clone(), 1, 2, "observed"))
        .unwrap();
    p.jobs[0].passenger_group = Some(routeforge::model::PassengerGroup::Female);
    assert!(
        session
            .apply(identity_update(p, 2, 3, "rewrite-group"))
            .unwrap_err()
            .join(" ")
            .contains("identity")
    );
    assert_eq!(session.revision(), Some(2));
}

fn identified_onboard_cargo() -> Problem {
    let mut p = unbounded_onboard_problem();
    p.cargo_policy.classes = vec!["chemical".into(), "food".into()];
    p.jobs[0].cargo = Some(routeforge::model::CargoRequirements {
        class_id: "chemical".into(),
        resource: "units".into(),
        required_equipment: vec!["sealed".into(), "fridge".into()],
        temperature_c: Some(routeforge::model::TemperatureRange {
            min_c: 2.,
            max_c: 8.,
        }),
    });
    for vehicle in &mut p.vehicles {
        vehicle.cargo = Some(routeforge::model::CargoCapability {
            equipment: vec!["sealed".into(), "fridge".into()],
            temperature_c: Some(routeforge::model::TemperatureRange {
                min_c: 3.,
                max_c: 6.,
            }),
            no_mixed_classes: false,
        });
    }
    p
}

#[test]
fn initial_onboard_cargo_identity_preserves_class_temperature_and_equipment() {
    for mutation in 0..4 {
        let mut p = identified_onboard_cargo();
        let mut session = Session::default();
        session
            .apply(Command::Initialize {
                event_id: "init".into(),
                revision: 1,
                problem: Box::new(p.clone()),
            })
            .unwrap();
        session
            .apply(identity_update(p.clone(), 1, 2, "observed"))
            .unwrap();
        match mutation {
            0 => p.jobs[0].cargo.as_mut().unwrap().class_id = "food".into(),
            1 => {
                p.jobs[0]
                    .cargo
                    .as_mut()
                    .unwrap()
                    .temperature_c
                    .as_mut()
                    .unwrap()
                    .max_c = 9.
            }
            2 => p.jobs[0].cargo.as_mut().unwrap().required_equipment = vec!["fridge".into()],
            _ => p.jobs[0].cargo = None,
        }
        let errors = session
            .apply(identity_update(p, 2, 3, "rewrite-cargo"))
            .unwrap_err();
        assert!(
            errors.join(" ").contains("identity"),
            "mutation {mutation}: {errors:?}"
        );
        assert_eq!(session.revision(), Some(2));
    }
}

#[test]
fn onboard_identity_guard_preserves_future_window_and_equipment_order_updates() {
    let mut p = identified_onboard_cargo();
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "init".into(),
            revision: 1,
            problem: Box::new(p.clone()),
        })
        .unwrap();
    session
        .apply(identity_update(p.clone(), 1, 2, "observed"))
        .unwrap();
    p.jobs[0].activities[0].places[0].windows[0].start_s = 10.;
    p.jobs[0]
        .cargo
        .as_mut()
        .unwrap()
        .required_equipment
        .reverse();
    let reply = session
        .apply(identity_update(p, 2, 3, "future-window"))
        .unwrap();
    assert_eq!(session.revision(), Some(3));
    assert_eq!(reply["result"]["solution"]["dispatchable"], true);
}
