//! Ride-time repair in the exact scheduler: a later window wait makes the
//! needed pickup delay one that the window-based pickup floors do not contain.
use routeforge::{
    model::*,
    schedule::{schedule, schedule_with_ride_repair},
    solve,
    travel::Network,
    verify,
};
use serde_json::json;

/// Depot, pickup P, a delivery X opening at 100 s, and the drop D, 10 s apart.
/// Picking up at 10 s leaves the passenger onboard while the vehicle waits at
/// X, so the 40 s ride limit needs the pickup delayed to 70 s.
fn fixture() -> Problem {
    serde_json::from_value(json!({
        "locations":["depot","p","x","d"],"resources":["seats","kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.],[20.,0.],[30.,0.]],"speed_mps":1.},
        "vehicles":[{"id":"v","start":0,"end":0,"shift":{"start_s":0.,"end_s":1000.},"capacity":[4.,10.]}],
        "jobs":[
            {"id":"trip","max_ride_time_s":40.,"activities":[
                {"id":"pickup","kind":"pickup","load_change":[1.,0.],
                 "places":[{"location":1,"windows":[{"start_s":0.,"end_s":500.}]}]},
                {"id":"drop","kind":"delivery","load_change":[-1.,0.],
                 "places":[{"location":3,"windows":[{"start_s":0.,"end_s":1000.}]}]}]},
            {"id":"x","initial_load":[0.,2.],"activities":[
                {"id":"drop","kind":"delivery","load_change":[0.,-2.],
                 "places":[{"location":2,"windows":[{"start_s":100.,"end_s":200.}]}]}]}],
        "config":{"time_limit_ms":1000,"seed":5}
    }))
    .unwrap()
}

#[test]
fn a_downstream_wait_needs_the_pickup_delayed() {
    let p = fixture();
    let stops = [
        StopRef {
            job: 0,
            activity: 0,
        },
        StopRef {
            job: 1,
            activity: 0,
        },
        StopRef {
            job: 0,
            activity: 1,
        },
    ];
    let net = Network::new(&p);
    assert_eq!(
        schedule(&p, &net, 0, &stops, None).unwrap_err().code,
        "ride_time"
    );
    let route = schedule_with_ride_repair(&p, &net, 0, &stops, None).unwrap();
    let pickup = route
        .visits
        .iter()
        .find(|v| v.activity_id.as_deref() == Some("pickup"))
        .unwrap();
    assert!(
        (pickup.service_start_s - 70.).abs() < 1e-6,
        "{}",
        pickup.service_start_s
    );
    let solution = solve(&p).unwrap();
    assert!(solution.unassigned.is_empty());
    verify(&p, &solution).unwrap();
}
