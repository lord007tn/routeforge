//! Refuelling along a long route (60 deliveries, beyond the exact solver).
//! Run the suite with `ROUTEFORGE_KERNEL=1` to exercise the fleet kernel's
//! native refuelling, which must serve the whole line.
use routeforge::{model::*, solve, verify};
use serde_json::json;

/// The default path's bounded station search (at most two stops per leg in an
/// eight-label beam) serves only part of the line within the 4 s budget: about
/// 37 of the 60 deliveries on a full core, 27 to 29 on a shared CI runner. It
/// must still publish a valid plan with at least a third of the line; the
/// kernel must serve everything.
fn expect_served(s: &Solution) {
    if std::env::var("ROUTEFORGE_KERNEL").is_ok_and(|m| m == "1") {
        assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
    } else {
        assert!(
            s.unassigned.len() <= 40,
            "{} unassigned",
            s.unassigned.len()
        );
    }
}

/// Deliveries every kilometre on a 60 km line from the depot. Stations sit at
/// 15, 30 and 45 km. A full tank covers 36 km above the reserve, so reaching the
/// far end and coming back needs several station stops.
fn problem(initial_l: f64) -> Problem {
    let mut points: Vec<[f64; 2]> = vec![[0., 0.]];
    points.extend((1..=60).map(|k| [1000. * k as f64, 0.]));
    points.extend([15_000., 30_000., 45_000.].map(|x| [x, 50.]));
    serde_json::from_value(json!({
        "locations":(0..points.len()).map(|i| format!("loc-{i}")).collect::<Vec<_>>(),
        "resources":["parcels"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":points,"speed_mps":10.},
        "vehicles":[{"id":"van","start":0,"end":0,"shift":{"start_s":0.,"end_s":40000.},"capacity":[60.],
            "fuel":{"tank_l":10.,"initial_l":initial_l,"reserve_l":1.,"litres_per_km":0.25,
                    "idle_litres_per_hour":0.5,"load_litres_per_km_per_unit":[0.001]}}],
        "fuel_stations":(0..3).map(|s| json!({"id":format!("station-{s}"),"location":61 + s,"setup_s":60.,
            "litres_per_second":0.2,"windows":[{"start_s":0.,"end_s":40000.}]})).collect::<Vec<_>>(),
        "jobs":(1..=60).map(|k| json!({"id":format!("drop-{k}"),"initial_load":[1.],"activities":[
            {"id":"deliver","kind":"delivery","load_change":[-1.],"places":[{"location":k,"service_s":30.,
                "windows":[{"start_s":0.,"end_s":40000.}]}]}]})).collect::<Vec<_>>(),
        "config":{"time_limit_ms":4000,"max_iterations":3000,"seed":11}
    }))
    .unwrap()
}

fn refuels(s: &Solution) -> usize {
    s.routes
        .iter()
        .flat_map(|r| &r.visits)
        .filter(|v| v.kind == "refuel")
        .count()
}

#[test]
fn a_long_route_refuels_on_the_way_and_back() {
    let p = problem(10.);
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    expect_served(&s);
    let route = &s.routes[0];
    assert!(
        route
            .visits
            .iter()
            .all(|v| v.fuel_after_l.is_some_and(|f| f >= 1. - 1e-6))
    );
    if s.unassigned.is_empty() {
        // 120 km at 0.25 L/km plus load and idle burn from a 10 L tank.
        assert!(refuels(&s) >= 3, "{} refuels", refuels(&s));
        assert!(route.fuel_added_l > 20.);
    }
}

#[test]
fn a_nearly_empty_tank_refuels_before_the_far_work() {
    let p = problem(6.);
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    expect_served(&s);
    let route = &s.routes[0];
    let first_refuel = route
        .visits
        .iter()
        .position(|v| v.kind == "refuel")
        .unwrap();
    // 6 L leaves 20 km above the reserve: the van must refuel before 20 km out.
    let before: f64 = route.visits[..first_refuel]
        .iter()
        .map(|v| v.distance_from_previous_m)
        .sum();
    assert!(
        before <= 20_000. + 1e-6,
        "{before} m before the first refuel"
    );
}
