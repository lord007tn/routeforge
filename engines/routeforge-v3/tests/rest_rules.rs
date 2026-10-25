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

fn solve_all(p: &Problem) {
    let solution = solve(p).unwrap();
    assert!(solution.unassigned.is_empty(), "{:?}", solution.unassigned);
    verify(p, &solution).unwrap();
}

#[test]
fn a_split_break_completes_with_its_second_part() {
    let mut p =
        fixture(json!({"max_continuous_driving_s":100.,"break_s":30.,"split_break_s":[10.,20.]}));
    // Arrive at a at 60 s and wait until 75 s: 15 s, the first part.
    p.jobs[0].activities[0].places[0].windows[0].start_s = 75.;
    // The break before a to b only needs its 20 s second part; later ones are whole.
    assert_eq!(rests(&route(&p)), vec![(1, 20.), (2, 30.), (3, 30.)]);
    solve_all(&p);
}

#[test]
fn a_reduced_daily_rest_is_taken_while_any_is_left() {
    let p = fixture(
        json!({"max_continuous_driving_s":1000.,"break_s":30.,"max_daily_driving_s":100.,
        "daily_rest_s":300.,"reduced_daily_rest_s":200.,"reduced_daily_rests_left":1}),
    );
    assert_eq!(rests(&route(&p)), vec![(1, 200.), (2, 300.), (3, 300.)]);
    solve_all(&p);
}

#[test]
fn a_split_daily_rest_completes_with_its_second_part() {
    let mut p = fixture(
        json!({"max_continuous_driving_s":1000.,"break_s":30.,"max_daily_driving_s":100.,
        "daily_rest_s":300.,"split_daily_rest_s":[100.,200.]}),
    );
    // Arrive at a at 60 s and wait until 170 s: 110 s, the first part.
    p.jobs[0].activities[0].places[0].windows[0].start_s = 170.;
    assert_eq!(rests(&route(&p)), vec![(1, 200.), (2, 300.), (3, 300.)]);
    solve_all(&p);
}

#[test]
fn an_extended_day_postpones_the_daily_rest() {
    let rules = |left: u32| {
        json!({"max_continuous_driving_s":1000.,"break_s":30.,"max_daily_driving_s":100.,
            "extended_daily_driving_s":130.,"daily_rest_s":300.,"daily_extensions_left":left})
    };
    // One extension: 120 s of driving on the first day, then daily rests.
    let p = fixture(rules(1));
    assert_eq!(rests(&route(&p)), vec![(2, 300.), (3, 300.)]);
    solve_all(&p);
    // Without one, every day ends at 100 s.
    let p = fixture(rules(0));
    assert_eq!(rests(&route(&p)), vec![(1, 300.), (2, 300.), (3, 300.)]);
    solve_all(&p);
}

#[test]
fn weekly_and_fortnight_caps_bound_the_plan() {
    // One job takes 150 s of driving, any two 210 s and all three 240 s.
    for (rest, served) in [
        (
            json!({"max_continuous_driving_s":1000.,"break_s":30.,"max_weekly_driving_s":250.}),
            3,
        ),
        (
            json!({"max_continuous_driving_s":1000.,"break_s":30.,"max_weekly_driving_s":300.,
            "driven_this_week_s":100.}),
            1,
        ),
        (
            json!({"max_continuous_driving_s":1000.,"break_s":30.,"max_fortnight_driving_s":420.,
            "driven_last_week_s":200.}),
            2,
        ),
    ] {
        let p = fixture(rest);
        let solution = solve(&p).unwrap();
        verify(&p, &solution).unwrap();
        assert_eq!(3 - solution.unassigned.len(), served);
    }
}

#[test]
fn invalid_extended_rules_are_rejected() {
    let base = |extra: Value| {
        let mut rest =
            json!({"max_continuous_driving_s":100.,"break_s":30.,"max_daily_driving_s":200.});
        for (k, v) in extra.as_object().unwrap() {
            rest[k] = v.clone();
        }
        rest
    };
    for extra in [
        // A second part as long as the whole break, or parts that fall short of it.
        json!({"split_break_s":[10.,30.]}),
        json!({"split_break_s":[5.,20.]}),
        // A split or reduced daily rest without a daily rest, or longer than it.
        json!({"split_daily_rest_s":[100.,200.]}),
        json!({"daily_rest_s":300.,"reduced_daily_rest_s":400.}),
        // An extended day shorter than a normal one.
        json!({"extended_daily_driving_s":150.}),
        // More driving already done than the week or the day allows.
        json!({"max_weekly_driving_s":100.,"driven_this_week_s":150.}),
        json!({"extended_daily_driving_s":300.,"driven_today_s":250.}),
    ] {
        let errors = fixture(base(extra.clone())).validate().unwrap_err();
        assert!(
            errors.iter().any(|e| e.contains("rest rules")),
            "{extra}: {errors:?}"
        );
    }
    // The same day is valid once it is marked as extended.
    let ok =
        base(json!({"extended_daily_driving_s":300.,"driven_today_s":250.,"extended_today":true}));
    fixture(ok).validate().unwrap();
}

/// A depot, one stop 150 s away and a rest area halfway, under a 100 s
/// continuous-driving limit: the stop is out of reach without the area.
fn far_stop(areas: Value) -> Problem {
    let d = vec![
        vec![0., 1500., 750.],
        vec![1500., 0., 750.],
        vec![750., 750., 0.],
    ];
    let t: Vec<Vec<f64>> = d
        .iter()
        .map(|r| r.iter().map(|m| m / 10.).collect())
        .collect();
    serde_json::from_value(json!({
        "locations":["depot","far","park"],"resources":["load"],
        "travel":{"kind":"matrix","distances_m":d,"durations_s":t},
        "vehicles":[{"id":"v","start":0,"end":0,"shift":{"start_s":0.,"end_s":100000.},"capacity":[10.],
            "rest":{"max_continuous_driving_s":100.,"break_s":30.}}],
        "jobs":[{"id":"j","initial_load":[1.],"activities":[{"id":"drop","kind":"delivery","load_change":[-1.],
            "places":[{"location":1,"service_s":5.,"windows":[{"start_s":0.,"end_s":100000.}]}]}]}],
        "rest_areas":areas,
        "config":{"time_limit_ms":1000,"seed":3}
    }))
    .unwrap()
}

#[test]
fn a_rest_area_splits_a_leg_longer_than_the_driving_limit() {
    let p = far_stop(json!([]));
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert_eq!(s.unassigned.len(), 1);
    let p = far_stop(json!([{"id":"park","location":2}]));
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
    let at_park: Vec<&Visit> = s
        .routes
        .iter()
        .flat_map(|r| &r.visits)
        .filter(|v| v.kind == "rest" && v.rest_area_id.as_deref() == Some("park"))
        .collect();
    // Out and back each cross the park once, resting there.
    assert_eq!(at_park.len(), 2);
    assert!(
        at_park
            .iter()
            .all(|v| v.location == 2 && v.departure_s - v.arrival_s >= 30. - 1e-9)
    );
    // A rest claimed at an undeclared area is rejected.
    let mut forged = s.clone();
    for v in forged.routes.iter_mut().flat_map(|r| &mut r.visits) {
        if v.rest_area_id.is_some() {
            v.rest_area_id = Some("nowhere".into());
        }
    }
    let errors = verify(&p, &forged).unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("invalid rest visit")),
        "{errors:?}"
    );
}

#[test]
fn rest_areas_must_be_valid() {
    for areas in [
        json!([{"id":"park","location":9}]),
        json!([{"id":"park","location":2},{"id":"park","location":1}]),
    ] {
        let errors = far_stop(areas).validate().unwrap_err();
        assert!(errors.iter().any(|e| e.contains("rest area")), "{errors:?}");
    }
}
