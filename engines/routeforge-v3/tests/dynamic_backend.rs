use routeforge::{
    Problem, Solution,
    dynamic::{ReplanRequest, replan_with, verify_replan},
    model::{Statistics, StopRef},
    schedule::schedule,
    travel::Network,
    verify,
};
use serde_json::json;
use std::cell::Cell;

// Explicit orders are scheduled without invoking any constructive/search solver.
fn scheduled(p: &Problem, stops: &[StopRef]) -> Solution {
    let route = schedule(p, &Network::new(p), 0, stops, None).unwrap();
    let result = Solution {
        schema_version: 1,
        status: "complete_feasible".into(),
        dispatchable: true,
        termination: "external_backend_fixture".into(),
        total_distance_m: route.distance_m,
        total_duration_s: route.duration_s,
        total_fuel_used_l: route.fuel_used_l,
        objective_cost: route.objective_cost,
        routes: vec![route],
        unassigned: vec![],
        unassigned_priority: 0,
        statistics: Statistics::default(),
        data: p.provenance.clone(),
        warnings: vec![],
    };
    verify(p, &result).unwrap();
    result
}

fn observed_request() -> ReplanRequest {
    let current: Problem = serde_json::from_value(json!({
        "locations":["depot","pickup","observed-gps","drop","alternate-drop"],
        "resources":["seats"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.],[2.,0.],[5.,0.],[6.,0.]],"speed_mps":1.},
        "vehicles":[
            {"id":"bus","start":0,"end":0,"capacity":[2.],"shift":{"start_s":0.,"end_s":100.},
             "allowed_passenger_groups":["male"],"no_mixed_passengers":true,
             "max_stops":3,"max_distance_m":100.,"max_route_duration_s":100.,
             "fuel":{"tank_l":10.,"initial_l":10.,"reserve_l":1.,"litres_per_km":1.}},
            {"id":"rescue","start":0,"end":0,"capacity":[2.],"shift":{"start_s":0.,"end_s":100.}}
        ],
        "jobs":[{"id":"rider","passenger_group":"male","max_ride_time_s":20.,"activities":[
            {"id":"board","kind":"pickup","load_change":[1.],
             "places":[{"location":1,"windows":[{"start_s":0.,"end_s":100.}]}]},
            {"id":"alight","kind":"delivery","load_change":[-1.],
             "places":[{"location":3,"windows":[{"start_s":0.,"end_s":100.}]},
                       {"location":4,"windows":[{"start_s":0.,"end_s":100.}]}]}
        ]}],
        "conditions":[{"kind":"traffic","start_s":2.,"end_s":100.,"duration_multiplier":2.}],
        "config":{"time_limit_ms":50,"max_iterations":4,"parallelism":1,"allow_partial":false}
    })).unwrap();
    let mut old = current.clone();
    old.conditions.clear();
    let previous = scheduled(
        &old,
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
    );
    serde_json::from_value(json!({
        "revision":2,"previous_revision":1,"now_s":2.,"problem":current,"previous_solution":previous,
        "vehicle_states":[
            {"vehicle_id":"bus","location":2,"available_from_s":2.,"fuel_l":6.,
             "distance_consumed_m":2.,"stops_consumed":1,"route_started_at_s":0.,"visited_locations":[1],
             "onboard":[{"job_id":"rider","load":[1.],"pickup_departure_s":1.}]},
            {"vehicle_id":"rescue","location":0,"available_from_s":2.,"fuel_l":null}
        ],
        "completed":[{"vehicle_id":"bus","job_id":"rider","activity_id":"board","place_index":0,"departure_s":1.}],
        "committed_prefixes":[{"vehicle_id":"bus","activities":[{"job_id":"rider","activity_id":"alight","place_index":0}]}]
    })).unwrap()
}

fn residual_solution(p: &Problem) -> Solution {
    scheduled(
        p,
        &[StopRef {
            job: 0,
            activity: 0,
        }],
    )
}

#[test]
fn backend_receives_observed_state_and_unverified_remapped_hint() {
    let request = observed_request();
    let calls = Cell::new(0);
    let result = replan_with(&request, |p, warm_hint| {
        calls.set(calls.get() + 1);
        assert_eq!(p.vehicles[0].start, 2);
        assert_eq!(p.vehicles[0].shift.start_s, 2.);
        assert!(p.vehicles[0].fixed_start);
        assert!(!p.vehicles[0].depot_loading_allowed);
        assert_eq!(p.vehicles[0].fuel.as_ref().unwrap().initial_l, 6.);
        assert_eq!(p.vehicles[0].max_stops, Some(2));
        assert_eq!(p.vehicles[0].max_distance_m, Some(98.));
        assert_eq!(p.vehicles[0].max_route_duration_s, Some(98.));
        assert_eq!(p.jobs[0].initial_load, vec![1.]);
        assert!(p.jobs[0].already_onboard);
        assert_eq!(p.jobs[0].activities.len(), 1);
        assert_eq!(p.jobs[0].activities[0].id, "alight");
        assert_eq!(p.jobs[0].activities[0].places[0].windows[0].end_s, 21.);
        assert_eq!(
            p.jobs[0].allowed_vehicle_ids.as_ref().unwrap(),
            &vec!["bus".to_string()]
        );
        assert_eq!(p.required_job_ids, vec!["rider"]);
        assert_eq!(p.vehicles[0].locked_prefix[0].activity_id, "alight");
        let hint = warm_hint.expect("the old plan is supplied as an order hint");
        assert_eq!(
            hint.routes[0].stops,
            vec![StopRef {
                job: 0,
                activity: 0
            }]
        );
        assert_eq!(hint.routes[0].visits[0].location, 0);
        assert_eq!(hint.total_distance_m, 10.);
        assert!(
            hint.routes[0]
                .visits
                .iter()
                .any(|visit| visit.activity_id.as_deref() == Some("board"))
        );
        let current = residual_solution(p);
        let alight = current.routes[0]
            .visits
            .iter()
            .find(|visit| visit.activity_id.as_deref() == Some("alight"))
            .unwrap();
        assert_eq!(alight.arrival_s, 8.);
        assert_eq!(current.total_distance_m, 8.);
        Ok(current)
    })
    .unwrap();
    assert_eq!(calls.get(), 1);
    assert_eq!(result.solution.termination, "external_backend_fixture");
    assert_eq!(result.audit.retained_assignments, 1);
    verify_replan(&request, &result).unwrap();
}

#[test]
fn backend_error_is_returned_without_a_fallback_solve() {
    let request = observed_request();
    let calls = Cell::new(0);
    let errors = replan_with(&request, |_, _| {
        calls.set(calls.get() + 1);
        Err(vec!["external backend declined this snapshot".into()])
    })
    .unwrap_err();
    assert_eq!(calls.get(), 1);
    assert_eq!(errors, vec!["external backend declined this snapshot"]);
}

#[test]
fn invalid_observations_are_rejected_before_backend_invocation() {
    let mut request = observed_request();
    request.vehicle_states[0].onboard.clear();
    let calls = Cell::new(0);
    let errors = replan_with(&request, |_, _| {
        calls.set(calls.get() + 1);
        Err(vec!["backend must not see invalid observations".into()])
    })
    .unwrap_err();
    assert_eq!(calls.get(), 0);
    assert!(errors.join(" ").contains("missing observed onboard"));
}

#[test]
fn backend_cannot_publish_stale_metrics() {
    let request = observed_request();
    let errors = replan_with(&request, |p, _| {
        let mut solution = residual_solution(p);
        solution.total_duration_s += 1.;
        Ok(solution)
    })
    .unwrap_err();
    assert!(errors.join(" ").contains("solution totals mismatch"));
}

#[test]
fn backend_cannot_transfer_observed_onboard_work() {
    let request = observed_request();
    let errors = replan_with(&request, |p, _| {
        let mut solution = residual_solution(p);
        solution.routes[0].vehicle_id = "rescue".into();
        Ok(solution)
    })
    .unwrap_err();
    assert!(errors.join(" ").contains("vehicle compatibility rider"));
}

#[test]
fn backend_cannot_change_a_committed_place() {
    let request = observed_request();
    let errors = replan_with(&request, |p, _| {
        let mut solution = residual_solution(p);
        let alight = solution.routes[0]
            .visits
            .iter_mut()
            .find(|visit| visit.activity_id.as_deref() == Some("alight"))
            .unwrap();
        alight.place_index = Some(1);
        Ok(solution)
    })
    .unwrap_err();
    assert!(errors.join(" ").contains("locked place changed"));
}
