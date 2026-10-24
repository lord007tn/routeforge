use routeforge::{model::*, schedule::schedule, solve, travel::Network, verify};
use serde_json::json;

fn problem(cargo: bool) -> Problem {
    let mut p: Problem = serde_json::from_value(json!({
        "locations":["depot","delivery"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[3.,0.]],"speed_mps":1.},
        "vehicles":[{"id":"truck","start":0,"end":0,"capacity":[1.],
            "shift":{"start_s":0.,"end_s":100.},"fixed_start":true}],
        "jobs":[{"id":"pair","max_ride_time_s":5.,"activities":[
            {"id":"pickup","kind":"pickup","load_change":[1.],
                "places":[{"location":0,"windows":[{"start_s":0.,"end_s":20.}]}]},
            {"id":"drop","kind":"delivery","load_change":[-1.],
                "places":[{"location":1,"windows":[{"start_s":4.,"end_s":6.},{"start_s":20.,"end_s":22.}]}]}
        ]}],
        "driver_policy":{
            "drivers":[{"id":"driver","working_windows":[{"start_s":0.,"end_s":100.}],
                "forbidden_windows":[{"start_s":2.,"end_s":15.}]}],
            "assignments":[{"vehicle_id":"truck","initial_driver_id":"driver"}]
        },
        "objective":{"per_distance_m":1.,"per_duration_s":1.},
        "config":{"time_limit_ms":1000,"max_iterations":0,"parallelism":1,"schedule_beam":8}
    })).unwrap();
    if cargo {
        p.jobs[0].max_ride_time_s = None;
        p.jobs[0].cargo_exposure =
            Some(serde_json::from_value(json!({"resource":"kg","max_duration_s":6.})).unwrap());
        for activity in &mut p.jobs[0].activities {
            activity.places[0].service_s = 1.;
        }
    }
    p.validate().unwrap();
    p
}

fn complete(p: &Problem) -> Solution {
    let s = solve(p).unwrap();
    verify(p, &s).unwrap();
    assert!(
        s.dispatchable && s.unassigned.is_empty(),
        "{:?}",
        s.unassigned
    );
    assert_eq!(s.routes[0].visits[0].departure_s, 0.);
    s
}

#[test]
fn later_delivery_window_can_require_waiting_before_pickup() {
    let p = problem(false);
    let s = complete(&p);
    let visits: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|v| v.kind == "activity")
        .collect();
    // Loading at zero reaches the second window only after twenty onboard
    // seconds. Waiting until fifteen before loading keeps the five-second ride.
    assert_eq!(visits[0].service_start_s, 15.);
    assert_eq!(visits[1].service_start_s, 20.);
    assert_eq!(visits[1].service_start_s - visits[0].departure_s, 5.);
}

#[test]
fn later_delivery_window_wait_includes_both_cargo_services() {
    let p = problem(true);
    let s = complete(&p);
    let visits: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|v| v.kind == "activity")
        .collect();
    assert_eq!(
        (visits[0].service_start_s, visits[0].departure_s),
        (15., 16.)
    );
    assert_eq!(
        (visits[1].service_start_s, visits[1].departure_s),
        (20., 21.)
    );
    assert_eq!(visits[1].departure_s - visits[0].service_start_s, 6.);
}

#[test]
fn waiting_candidates_cannot_extend_the_pickup_window() {
    for cargo in [false, true] {
        let mut p = problem(cargo);
        p.jobs[0].activities[0].places[0].windows[0].end_s = 14.;
        let stops = [
            StopRef {
                job: 0,
                activity: 0,
            },
            StopRef {
                job: 0,
                activity: 1,
            },
        ];
        assert!(schedule(&p, &Network::new(&p), 0, &stops, None).is_err());
    }
}

#[test]
fn a_driver_break_inside_one_delivery_window_can_require_preloading_wait() {
    for cargo in [false, true] {
        let mut p = problem(cargo);
        p.jobs[0].activities[1].places[0].windows = vec![Window {
            start_s: 0.,
            end_s: 30.,
        }];
        let s = complete(&p);
        let visits: Vec<_> = s.routes[0]
            .visits
            .iter()
            .filter(|v| v.kind == "activity")
            .collect();
        // The driver cannot drive three seconds before the break at t=2.
        // Loading at t=15 avoids carrying the request throughout that break.
        assert_eq!(visits[0].service_start_s, 15.);
        assert_eq!(visits[1].service_start_s, if cargo { 19. } else { 18. });
        if cargo {
            assert_eq!(visits[1].departure_s - visits[0].service_start_s, 5.);
        } else {
            assert_eq!(visits[1].service_start_s - visits[0].departure_s, 3.);
        }
    }
}

#[test]
fn a_driver_boundary_candidate_cannot_extend_the_pickup_window() {
    for cargo in [false, true] {
        let mut p = problem(cargo);
        p.jobs[0].activities[0].places[0].windows[0].end_s = 14.;
        p.jobs[0].activities[1].places[0].windows = vec![Window {
            start_s: 0.,
            end_s: 30.,
        }];
        let stops = [
            StopRef {
                job: 0,
                activity: 0,
            },
            StopRef {
                job: 0,
                activity: 1,
            },
        ];
        assert!(schedule(&p, &Network::new(&p), 0, &stops, None).is_err());
    }
}

#[test]
fn a_small_beam_retains_a_later_pickup_when_cheap_places_fill_it() {
    let mut p = problem(false);
    p.config.schedule_beam = 2;
    let pickup = p.jobs[0].activities[0].places[0].clone();
    p.jobs[0].activities[0].places.push(pickup);
    let s = complete(&p);
    let visits: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|v| v.kind == "activity")
        .collect();
    // Both counters offer cheap t=0 boarding. Keeping those two equivalent
    // prefixes would discard every t=15 pickup that can meet the ride limit.
    assert_eq!(visits[0].service_start_s, 15.);
    assert_eq!(visits[1].service_start_s, 20.);
}

#[test]
fn ride_diversity_does_not_replace_the_cheapest_complete_schedule() {
    let mut p = problem(false);
    p.config.schedule_beam = 2;
    p.driver_policy.drivers[0].forbidden_windows.clear();
    let pickup = p.jobs[0].activities[0].places[0].clone();
    p.jobs[0].activities[0].places.push(pickup);
    let s = complete(&p);
    let visits: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|v| v.kind == "activity")
        .collect();
    assert_eq!(visits[0].service_start_s, 0.);
    assert_eq!(visits[1].service_start_s, 4.);
    assert!((s.objective_cost - 13.).abs() < EPS);
}

#[test]
fn a_small_beam_retains_late_cargo_loading_when_cheap_places_fill_it() {
    let mut p = problem(true);
    p.config.schedule_beam = 2;
    let pickup = p.jobs[0].activities[0].places[0].clone();
    p.jobs[0].activities[0].places.push(pickup);
    let s = complete(&p);
    let visits: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|v| v.kind == "activity")
        .collect();
    // Both cheap t=0 loads expire before the driver can reach the drop. The
    // retained t=15 load survives through unloading at t=21, including service.
    assert_eq!(
        (visits[0].service_start_s, visits[0].departure_s),
        (15., 16.)
    );
    assert_eq!(
        (visits[1].service_start_s, visits[1].departure_s),
        (20., 21.)
    );
    assert_eq!(visits[1].departure_s - visits[0].service_start_s, 6.);
}

#[test]
fn cargo_diversity_does_not_replace_the_cheapest_complete_schedule() {
    let mut p = problem(true);
    p.config.schedule_beam = 2;
    p.driver_policy.drivers[0].forbidden_windows.clear();
    let pickup = p.jobs[0].activities[0].places[0].clone();
    p.jobs[0].activities[0].places.push(pickup);
    let s = complete(&p);
    let visits: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|v| v.kind == "activity")
        .collect();
    assert_eq!((visits[0].service_start_s, visits[0].departure_s), (0., 1.));
    assert_eq!((visits[1].service_start_s, visits[1].departure_s), (4., 5.));
    assert!((s.objective_cost - 14.).abs() < EPS);
}
