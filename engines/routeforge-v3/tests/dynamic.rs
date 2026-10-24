use routeforge::{
    dynamic::{ReplanRequest, replan, verify_replan},
    model::*,
    solve,
};
use serde_json::{Value, json};

fn place(location: usize, start: f64, end: f64) -> Value {
    json!({"location":location,"service_s":0.,"windows":[{"start_s":start,"end_s":end}]})
}
fn base() -> Problem {
    serde_json::from_value(json!({
        "locations":["depot","pickup","drop","alternate","far"],"resources":["seats"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.],[4.,0.],[6.,0.],[10.,0.]],"speed_mps":1.},
        "vehicles":[{"id":"bus","start":0,"end":0,"shift":{"start_s":0.,"end_s":100.},"capacity":[2.],"no_mixed_passengers":true}],
        "jobs":[{"id":"rider","passenger_group":"male","max_ride_time_s":10.,"activities":[
            {"id":"board","kind":"pickup","load_change":[1.],"places":[place(1,0.,100.)]},
            {"id":"alight","kind":"delivery","load_change":[-1.],"places":[place(2,0.,100.)]}]}],
        "config":{"time_limit_ms":300,"max_iterations":4,"parallelism":1,"allow_partial":true}
    })).unwrap()
}
fn request(p: Problem) -> ReplanRequest {
    serde_json::from_value(json!({
        "revision":2,"previous_revision":1,"now_s":1.,"problem":p,
        "vehicle_states":[{"vehicle_id":"bus","location":1,"available_from_s":1.,"fuel_l":null,
            "distance_consumed_m":1.,"stops_consumed":1,"route_started_at_s":0.,"visited_locations":[1],
            "onboard":[{"job_id":"rider","load":[1.],"pickup_departure_s":1.}]}],
        "completed":[{"vehicle_id":"bus","job_id":"rider","activity_id":"board","place_index":0,"departure_s":1.}]
    })).unwrap()
}

#[test]
fn onboard_pickup_is_not_repeated_and_actual_ride_clock_is_retained() {
    let mut p = base();
    p.problem_type = ProblemType::Darpmtw;
    let r = request(p);
    let result = replan(&r).unwrap();
    verify_replan(&r, &result).unwrap();
    assert!(result.solution.dispatchable);
    assert!(result.solution.unassigned.is_empty());
    assert_eq!(result.residual_problem.problem_type, ProblemType::Gvrpmtw);
    let job = &result.residual_problem.jobs[0];
    assert_eq!(job.initial_load, vec![1.]);
    assert_eq!(job.activities.len(), 1);
    assert_eq!(job.activities[0].id, "alight");
    assert_eq!(job.activities[0].places[0].windows[0].end_s, 11.);
    assert_eq!(
        job.allowed_vehicle_ids.as_ref().unwrap(),
        &vec!["bus".to_string()]
    );
    assert_eq!(result.residual_problem.required_job_ids, vec!["rider"]);
    assert_eq!(result.solution.routes[0].visits[0].load_after, vec![1.]);
    assert!(
        result.solution.routes[0]
            .visits
            .iter()
            .all(|v| v.activity_id.as_deref() != Some("board"))
    );
}

#[test]
fn snapshots_cannot_hide_onboard_cargo_or_cancel_its_drop() {
    let mut r = request(base());
    r.vehicle_states[0].onboard.clear();
    assert!(
        replan(&r)
            .unwrap_err()
            .join(" ")
            .contains("missing observed onboard")
    );
    let mut r = request(base());
    r.cancelled_job_ids.push("rider".into());
    assert!(
        replan(&r)
            .unwrap_err()
            .join(" ")
            .contains("cannot cancel active/onboard")
    );
    let mut r = request(base());
    r.vehicle_states[0].onboard[0].load = vec![2.];
    assert!(
        replan(&r)
            .unwrap_err()
            .join(" ")
            .contains("disagrees with history")
    );
}

#[test]
fn commitment_keeps_alternative_after_expired_alternative_is_removed() {
    let mut p = base();
    p.jobs[0].activities[1].places = vec![
        serde_json::from_value(place(2, 20., 100.)).unwrap(),
        serde_json::from_value(place(3, 0., 100.)).unwrap(),
    ];
    let mut r = request(p);
    r.committed_prefixes=serde_json::from_value(json!([{"vehicle_id":"bus","activities":[{"job_id":"rider","activity_id":"alight","place_index":1}]}])).unwrap();
    let result = replan(&r).unwrap();
    verify_replan(&r, &result).unwrap();
    assert!(result.solution.dispatchable);
    let visit = &result.solution.routes[0].visits[1];
    assert_eq!(visit.location, 3);
    assert_eq!(visit.place_index, Some(0));
    assert_eq!(
        result.residual_problem.vehicles[0].locked_prefix[0].place_index,
        0
    );
}

#[test]
fn consumed_limits_and_visited_place_union_survive_replanning() {
    let mut p = base();
    let v = &mut p.vehicles[0];
    v.max_stops = Some(2);
    v.max_places = Some(2);
    v.max_distance_m = Some(9.);
    v.max_route_duration_s = Some(9.);
    let r = request(p);
    let result = replan(&r).unwrap();
    verify_replan(&r, &result).unwrap();
    let v = &result.residual_problem.vehicles[0];
    assert_eq!(v.max_stops, Some(1));
    assert_eq!(v.max_distance_m, Some(8.));
    assert_eq!(v.max_route_duration_s, Some(8.));
    assert_eq!(v.visited_locations, vec![1]);
    assert!(v.fixed_start);
    assert!(result.solution.dispatchable);
}

#[test]
fn overdue_ride_is_not_made_feasible_by_resetting_the_clock() {
    let mut r = request(base());
    r.now_s = 20.;
    r.vehicle_states[0].available_from_s = 20.;
    let result = replan(&r).unwrap();
    verify_replan(&r, &result).unwrap();
    assert!(!result.solution.dispatchable);
    assert_eq!(result.solution.unassigned[0].job_id, "rider");
    assert_eq!(
        result.residual_problem.jobs[0].activities[0].places[0].windows[0].end_s,
        11.
    );
}

#[test]
fn breakdown_is_diagnostic_and_does_not_transfer_onboard_passengers() {
    let mut p = base();
    let mut second = p.vehicles[0].clone();
    second.id = "rescue".into();
    p.vehicles.push(second);
    let mut r = request(p);
    r.vehicle_states[0].available = false;
    r.vehicle_states.push(
        serde_json::from_value(
            json!({"vehicle_id":"rescue","location":0,"available_from_s":1.,"fuel_l":null}),
        )
        .unwrap(),
    );
    let result = replan(&r).unwrap();
    verify_replan(&r, &result).unwrap();
    assert!(!result.solution.dispatchable);
    assert!(result.solution.routes.is_empty());
    assert_eq!(result.solution.unassigned[0].job_id, "rider");
}

#[test]
fn warm_start_remaps_stable_ids_and_ignores_stale_traffic_times() {
    let p = base();
    let previous = solve(&p).unwrap();
    let mut r = request(p);
    r.previous_solution = Some(previous);
    r.problem.conditions.push(
        serde_json::from_value(
            json!({"kind":"traffic","start_s":1.,"end_s":100.,"duration_multiplier":2.}),
        )
        .unwrap(),
    );
    let result = replan(&r).unwrap();
    verify_replan(&r, &result).unwrap();
    assert!(result.solution.dispatchable);
    assert_eq!(result.audit.retained_assignments, 1);
    assert_eq!(
        result.solution.routes[0].stops,
        vec![StopRef {
            job: 0,
            activity: 0
        }]
    );
    let activity = &result.solution.routes[0].visits[1];
    assert_eq!(activity.arrival_s, 7.);
}

#[test]
fn independent_replan_verifier_rejects_changed_load_or_revision() {
    let r = request(base());
    let mut result = replan(&r).unwrap();
    result.residual_problem.jobs[0].initial_load[0] = 0.;
    assert!(verify_replan(&r, &result).is_err());
    let mut result = replan(&r).unwrap();
    result.revision += 1;
    assert!(verify_replan(&r, &result).is_err());
}

#[test]
fn loaded_waiting_uses_observed_fuel_and_cannot_shift_departure_for_free() {
    let mut p = base();
    p.jobs[0].max_ride_time_s = Some(100.);
    p.jobs[0].activities[1].places = vec![serde_json::from_value(place(2, 20., 30.)).unwrap()];
    p.vehicles[0].fuel=Some(serde_json::from_value(json!({"tank_l":10.,"initial_l":10.,"reserve_l":1.,"litres_per_km":0.,"idle_litres_per_hour":3600.})).unwrap());
    let mut r = request(p);
    r.vehicle_states[0].fuel_l = Some(5.);
    let result = replan(&r).unwrap();
    verify_replan(&r, &result).unwrap();
    assert!(!result.solution.dispatchable);
    assert_eq!(result.solution.unassigned[0].job_id, "rider");
}

#[test]
fn depot_cargo_does_not_appear_on_a_vehicle_already_on_the_road() {
    let mut r = request(base());
    r.problem.jobs.push(serde_json::from_value(json!({"id":"new-cargo","initial_load":[1.],"activities":[{"id":"deliver","kind":"delivery","load_change":[-1.],"places":[place(3,0.,100.)]}]})).unwrap());
    let result = replan(&r).unwrap();
    verify_replan(&r, &result).unwrap();
    assert!(result.solution.dispatchable);
    assert_eq!(result.solution.unassigned.len(), 1);
    assert_eq!(result.solution.unassigned[0].job_id, "new-cargo");
}

#[test]
fn future_availability_cannot_erase_onboard_waiting() {
    let mut r = request(base());
    r.vehicle_states[0].available_from_s = 2.;
    assert!(
        replan(&r)
            .unwrap_err()
            .join(" ")
            .contains("onboard availability must equal")
    );
}

#[test]
fn fractional_live_clocks_survive_json_roundtrip_without_changing_the_model() {
    let mut original = request(base());
    original.now_s = 24596.470588235294;
    original.vehicle_states[0].available_from_s = original.now_s;
    original.vehicle_states[0].route_started_at_s = Some(24000.);
    original.completed[0].departure_s = 24506.470588235294;
    original.vehicle_states[0].onboard[0].pickup_departure_s =
        Some(original.completed[0].departure_s);
    original.problem.vehicles[0].shift.end_s = 100000.;
    original.problem.jobs[0].max_ride_time_s = Some(1407.);
    for activity in &mut original.problem.jobs[0].activities {
        for place in &mut activity.places {
            place.windows = vec![Window {
                start_s: 0.,
                end_s: 100000.,
            }];
        }
    }
    let request: ReplanRequest =
        serde_json::from_slice(&serde_json::to_vec(&original).unwrap()).unwrap();
    assert_eq!(
        request.now_s.to_bits(),
        original.now_s.to_bits(),
        "JSON parsing must preserve the exact observed clock"
    );
    let result = replan(&request).unwrap();
    let decoded = serde_json::from_slice(&serde_json::to_vec(&result).unwrap()).unwrap();
    verify_replan(&request, &decoded).unwrap();
}
