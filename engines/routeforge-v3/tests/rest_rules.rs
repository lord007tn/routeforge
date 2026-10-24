//! Statutory driving and rest rules: breaks, daily rests, waiting credit,
//! driver overrides, live clocks and independent verification.
use routeforge::{model::*, schedule::schedule, solve, travel::Network, verify};
use serde_json::{Value, json};

/// Depot and three stops on a cycle of 60 s legs (600 m at 10 m/s); every
/// other arc takes 90 s, so depot, a, b, c is the shortest tour and every
/// single leg stays within the 100 s driving limit of the tests.
fn fixture(rest: Value) -> Problem {
    let near = |i: usize, j: usize| (i + 1) % 4 == j;
    let mut d = vec![vec![0.; 4]; 4];
    let mut t = vec![vec![0.; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            if i != j {
                d[i][j] = if near(i, j) { 600. } else { 900. };
                t[i][j] = d[i][j] / 10.;
            }
        }
    }
    let job = |id: &str, location: usize| {
        json!({"id":id,"initial_load":[1.],"activities":[{"id":"drop","kind":"delivery","load_change":[-1.],
            "places":[{"location":location,"service_s":5.,"windows":[{"start_s":0.,"end_s":100000.}]}]}]})
    };
    serde_json::from_value(json!({
        "locations":["depot","a","b","c"],"resources":["load"],
        "travel":{"kind":"matrix","distances_m":d,"durations_s":t},
        "vehicles":[{"id":"v","start":0,"end":0,"shift":{"start_s":0.,"end_s":100000.},"capacity":[10.],"rest":rest}],
        "jobs":[job("ja",1),job("jb",2),job("jc",3)],
        "config":{"time_limit_ms":2000,"seed":3}
    }))
    .unwrap()
}

fn breaks() -> Value {
    json!({"max_continuous_driving_s":100.,"break_s":30.})
}

fn route(p: &Problem) -> Route {
    let stops: Vec<StopRef> = (0..3).map(|job| StopRef { job, activity: 0 }).collect();
    schedule(p, &Network::new(p), 0, &stops, None).unwrap()
}

fn rests(r: &Route) -> Vec<(usize, f64)> {
    r.visits
        .iter()
        .filter(|v| v.kind == "rest")
        .map(|v| (v.location, v.departure_s - v.arrival_s))
        .collect()
}

#[test]
fn breaks_are_taken_where_the_next_leg_would_exceed_the_limit() {
    let p = fixture(breaks());
    let r = route(&p);
    // 60 s legs against a 100 s limit: a break before every leg after the first.
    assert_eq!(rests(&r), vec![(1, 30.), (2, 30.), (3, 30.)]);
    // 4 legs, 3 services and 3 breaks.
    assert_eq!(r.duration_s, 240. + 15. + 90.);
    let solution = solve(&p).unwrap();
    assert!(solution.unassigned.is_empty());
    verify(&p, &solution).unwrap();
    assert!(
        solution
            .routes
            .iter()
            .any(|r| r.visits.iter().any(|v| v.kind == "rest"))
    );
}

#[test]
fn a_daily_rest_replaces_the_break_when_the_daily_limit_binds() {
    let p = fixture(json!({"max_continuous_driving_s":100.,"break_s":30.,
        "max_daily_driving_s":150.,"daily_rest_s":120.}));
    let r = route(&p);
    // a: break (cont 120 > 100); b: daily rest (day 180 > 150); c: break.
    assert_eq!(rests(&r), vec![(1, 30.), (2, 120.), (3, 30.)]);
    let solution = solve(&p).unwrap();
    assert!(solution.unassigned.is_empty());
    verify(&p, &solution).unwrap();
}

#[test]
fn waiting_for_a_window_counts_as_a_break_unless_disabled() {
    let mut p = fixture(breaks());
    // Arrive at a at 60 s, wait until 100 s: a 40 s wait covers the break.
    p.jobs[0].activities[0].places[0].windows[0].start_s = 100.;
    let r = route(&p);
    assert_eq!(rests(&r), vec![(2, 30.), (3, 30.)]);
    let strict = {
        let mut q = p.clone();
        q.vehicles[0].rest.as_mut().unwrap().waiting_counts_as_rest = false;
        q
    };
    assert_eq!(rests(&route(&strict)), vec![(1, 30.), (2, 30.), (3, 30.)]);
    for q in [&p, &strict] {
        let solution = solve(q).unwrap();
        assert!(solution.unassigned.is_empty());
        verify(q, &solution).unwrap();
    }
}

#[test]
fn driving_already_done_is_carried_into_the_plan() {
    // A tachograph reports 90 s since the last break: rest before departing.
    let p =
        fixture(json!({"max_continuous_driving_s":100.,"break_s":30.,"driven_since_break_s":90.}));
    let r = route(&p);
    assert_eq!(rests(&r)[0], (0, 30.));
    verify(&p, &solve(&p).unwrap()).unwrap();
}

#[test]
fn a_leg_longer_than_the_limit_cannot_be_served() {
    let mut p = fixture(breaks());
    // Every leg into c takes 150 s, longer than the 100 s limit.
    if let TravelData::Matrix {
        distances_m,
        durations_s,
    } = &mut p.travel
    {
        for i in 0..3 {
            distances_m[i][3] = Some(1500.);
            durations_s[i][3] = Some(150.);
        }
    }
    let solution = solve(&p).unwrap();
    let missing: Vec<&str> = solution
        .unassigned
        .iter()
        .map(|u| u.job_id.as_str())
        .collect();
    assert_eq!(missing, vec!["jc"]);
    verify(&p, &solution).unwrap();
}

#[test]
fn the_verifier_rejects_a_plan_without_its_breaks() {
    let p = fixture(breaks());
    let mut solution = solve(&p).unwrap();
    let route = solution
        .routes
        .iter_mut()
        .find(|r| r.visits.iter().any(|v| v.kind == "rest"))
        .unwrap();
    // Drop every break and pull the later visits forward by its length.
    let mut shift = 0.;
    let mut kept = Vec::new();
    for mut v in route.visits.drain(..) {
        if v.kind == "rest" {
            shift += v.departure_s - v.arrival_s;
            continue;
        }
        v.arrival_s -= shift;
        v.service_start_s -= shift;
        v.departure_s -= shift;
        kept.push(v);
    }
    route.visits = kept;
    route.duration_s -= shift;
    let errors = verify(&p, &solution).unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("rest rules")),
        "{errors:?}"
    );
}

#[test]
fn driver_rules_override_the_vehicle_and_reset_at_a_handover() {
    let mut p = fixture(json!({"max_continuous_driving_s":1000.,"break_s":30.}));
    p.driver_policy = serde_json::from_value(json!({
        "drivers":[
            {"id":"ann","working_windows":[{"start_s":0.,"end_s":100000.}],
             "rest":{"max_continuous_driving_s":100.,"break_s":30.,"driven_since_break_s":90.}},
            {"id":"bo","working_windows":[{"start_s":0.,"end_s":100000.}]}],
        "assignments":[{"vehicle_id":"v","initial_driver_id":"ann","handovers":[
            {"id":"swap","to_driver_id":"bo","location":0,"window":{"start_s":0.,"end_s":100000.},
             "buffer_s":10.,"replacement_ready_at_s":0.}]}]
    }))
    .unwrap();
    let r = route(&p);
    // Ann (90 s already driven) either rests or hands over at the depot first;
    // Bo then drives under the vehicle's 1000 s limit with no further breaks.
    let after_handover = r
        .visits
        .iter()
        .skip_while(|v| v.kind != "driver_handover")
        .filter(|v| v.kind == "rest")
        .count();
    let first_leg_driver = r.visits.iter().find(|v| v.kind == "activity").unwrap();
    if first_leg_driver.driver_id.as_deref() == Some("ann") {
        assert_eq!(rests(&r)[0], (0, 30.));
    }
    assert_eq!(after_handover, 0);
    verify(&p, &solve(&p).unwrap()).unwrap();
}

#[test]
fn breaks_and_refuelling_share_one_route() {
    let mut p = fixture(breaks());
    // 0.24 L per 600 m leg: the 0.96 L tour needs one refill at b's station.
    p.vehicles[0].fuel = serde_json::from_value(json!({"tank_l":1.,"initial_l":1.,"reserve_l":0.1,
        "litres_per_km":0.4}))
    .unwrap();
    p.fuel_stations =
        serde_json::from_value(json!([{"id":"s","location":2,"litres_per_second":0.1,
        "windows":[{"start_s":0.,"end_s":100000.}]}]))
        .unwrap();
    let solution = solve(&p).unwrap();
    assert!(solution.unassigned.is_empty());
    verify(&p, &solution).unwrap();
    let kinds: Vec<&str> = solution
        .routes
        .iter()
        .flat_map(|r| &r.visits)
        .map(|v| v.kind.as_str())
        .collect();
    assert!(
        kinds.contains(&"rest") && kinds.contains(&"refuel"),
        "{kinds:?}"
    );
}

#[test]
fn invalid_rules_are_rejected() {
    for rest in [
        json!({"max_continuous_driving_s":100.,"break_s":0.}),
        json!({"max_continuous_driving_s":100.,"break_s":30.,"daily_rest_s":60.}),
        json!({"max_continuous_driving_s":100.,"break_s":30.,"driven_since_break_s":120.}),
    ] {
        let errors = fixture(rest).validate().unwrap_err();
        assert!(
            errors.iter().any(|e| e.contains("rest rules")),
            "{errors:?}"
        );
    }
}
