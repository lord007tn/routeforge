use routeforge::dynamic::{ReplanRequest, replan, verify_replan};
use serde_json::json;

fn observed() -> ReplanRequest {
    serde_json::from_value(json!({
        "revision":2,"previous_revision":1,"now_s":1.,
        "problem":{
            "locations":["depot","pickup","drop","alternative"],"resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.],[4.,0.],[6.,0.]],"speed_mps":1.},
            "vehicles":[{"id":"truck","start":0,"end":0,"capacity":[10.],"shift":{"start_s":0.,"end_s":100.}}],
            "jobs":[{"id":"cargo","activities":[
                {"id":"load","kind":"pickup","load_change":[8.],"places":[{"location":1,"windows":[{"start_s":0.,"end_s":100.}]}]},
                {"id":"partial-drop","kind":"delivery","load_change":[-5.],"places":[{"location":1,"windows":[{"start_s":0.,"end_s":100.}]}]},
                {"id":"final-drop","kind":"delivery","load_change":[-3.],"places":[
                    {"location":2,"windows":[{"start_s":0.,"end_s":90.}]},
                    {"location":3,"windows":[{"start_s":0.,"end_s":90.}]}]}],"precedence":[[0,1],[1,2]]}],
            "config":{"time_limit_ms":1000,"max_iterations":0,"seed":5}
        },
        "vehicle_states":[{"vehicle_id":"truck","location":1,"available_from_s":1.,
            "distance_consumed_m":1.,"stops_consumed":2,"visited_locations":[1],"route_started_at_s":0.,
            "onboard":[{"job_id":"cargo","load":[3.]}]}],
        "completed":[
            {"vehicle_id":"truck","job_id":"cargo","activity_id":"load","place_index":0,"departure_s":1.},
            {"vehicle_id":"truck","job_id":"cargo","activity_id":"partial-drop","place_index":0,"departure_s":1.}]
    })).unwrap()
}

#[test]
fn capacity_change_after_partial_unloading_preserves_the_remaining_quantity() {
    let mut r = observed();
    r.problem.vehicles[0].capacity[0] = 4.;
    let result = replan(&r).unwrap();
    verify_replan(&r, &result).unwrap();
    assert!(result.solution.dispatchable);
    assert_eq!(result.residual_problem.jobs[0].initial_load, vec![3.]);
    assert_eq!(result.residual_problem.jobs[0].activities.len(), 1);
    assert_eq!(result.solution.routes[0].visits[0].load_after, vec![3.]);
    r.problem.vehicles[0].capacity[0] = 2.;
    assert!(replan(&r).unwrap_err().join(" ").contains("capacity"));
}

#[test]
fn road_closure_redirects_onboard_delivery_and_reopening_retimes_it() {
    let mut r = observed();
    r.problem.conditions = serde_json::from_value(json!([
        {"kind":"traffic","start_s":0.,"end_s":100.,"arc":[1,2],"closed":true}
    ]))
    .unwrap();
    let closed = replan(&r).unwrap();
    verify_replan(&r, &closed).unwrap();
    assert!(closed.solution.dispatchable, "{:?}", closed.solution);
    let drop = closed.solution.routes[0]
        .visits
        .iter()
        .find(|v| v.activity_id.as_deref() == Some("final-drop"))
        .unwrap();
    assert_eq!(drop.location, 3);

    r.revision = 3;
    r.previous_revision = Some(2);
    r.now_s = 2.;
    r.vehicle_states[0].available_from_s = 2.;
    r.previous_solution = Some(closed.solution);
    r.problem.conditions.clear();
    // A changed stop is explicit, even if the previous plan chose another place.
    r.problem.jobs[0].activities[2].places.truncate(1);
    let open = replan(&r).unwrap();
    verify_replan(&r, &open).unwrap();
    assert!(open.solution.dispatchable);
    let drop = open.solution.routes[0]
        .visits
        .iter()
        .find(|v| v.activity_id.as_deref() == Some("final-drop"))
        .unwrap();
    assert_eq!(drop.location, 2);
    assert_eq!(drop.arrival_s, 5.);
    assert_eq!(open.audit.completed_activities, 2);
}

#[test]
fn driver_absence_cannot_reassign_onboard_cargo_and_return_restores_service() {
    let mut r = observed();
    r.problem.driver_policy = serde_json::from_value(json!({
        "drivers":[{"id":"driver","working_windows":[{"start_s":0.,"end_s":100.}],
            "forbidden_windows":[{"start_s":0.,"end_s":100.}]}],
        "assignments":[{"vehicle_id":"truck","initial_driver_id":"driver"}]
    }))
    .unwrap();
    r.vehicle_states[0].current_driver_id = Some("driver".into());
    let absent = replan(&r).unwrap();
    verify_replan(&r, &absent).unwrap();
    assert!(!absent.solution.dispatchable);
    assert_eq!(absent.solution.unassigned[0].job_id, "cargo");
    r.problem.driver_policy.drivers[0].forbidden_windows.clear();
    let present = replan(&r).unwrap();
    verify_replan(&r, &present).unwrap();
    assert!(present.solution.dispatchable);
    assert!(present.solution.unassigned.is_empty());
}
