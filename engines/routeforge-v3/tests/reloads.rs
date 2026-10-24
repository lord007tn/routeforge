//! Multi-trip routes: a vehicle returns to a depot to load the goods of its
//! next trip; the verifier replays every trip's load.
use routeforge::{model::*, solve, verify};
use serde_json::{Value, json};

/// Eight deliveries of one unit on a ring around the depot, one vehicle that
/// carries four: serving everything takes two trips.
fn fixture(reload: Value) -> Problem {
    let mut points = vec![[0., 0.]];
    points.extend((0..8).map(|k| {
        let a = std::f64::consts::TAU * k as f64 / 8.;
        [2000. * a.cos(), 2000. * a.sin()]
    }));
    let mut vehicle =
        json!({"id":"van","start":0,"end":0,"shift":{"start_s":0.,"end_s":20000.},"capacity":[4.]});
    if !reload.is_null() {
        vehicle["reload"] = reload;
    }
    serde_json::from_value(json!({
        "locations":(0..9).map(|i| format!("l{i}")).collect::<Vec<_>>(),
        "resources":["parcels"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":points,"speed_mps":10.},
        "vehicles":[vehicle],
        "jobs":(1..=8).map(|k| json!({"id":format!("drop-{k}"),"initial_load":[1.],"activities":[
            {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":k,"service_s":30.,
                "windows":[{"start_s":0.,"end_s":20000.}]}]}]})).collect::<Vec<_>>(),
        "config":{"time_limit_ms":2000,"seed":3}
    }))
    .unwrap()
}

fn reloads(s: &Solution) -> Vec<&Visit> {
    s.routes
        .iter()
        .flat_map(|r| &r.visits)
        .filter(|v| v.kind == "reload")
        .collect()
}

#[test]
fn a_second_trip_serves_what_one_load_cannot() {
    let p = fixture(json!({"service_s":120.}));
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
    let r = reloads(&s);
    assert_eq!(r.len(), 1);
    // Back at the depot, empty, loading the four parcels of the second trip.
    assert_eq!(r[0].location, 0);
    assert!((r[0].departure_s - r[0].service_start_s - 120.).abs() < 1e-6);
    assert_eq!(r[0].load_after, vec![4.]);
    let route = s.routes.iter().find(|r| !r.stops.is_empty()).unwrap();
    assert_eq!(route.visits[0].load_after, vec![4.]);
    assert!(route.visits.iter().all(|v| v.load_after[0] <= 4. + 1e-9));
}

#[test]
fn without_reloads_or_with_one_trip_only_one_load_is_served() {
    for reload in [Value::Null, json!({"service_s":120.,"max_trips":1})] {
        let p = fixture(reload);
        let s = solve(&p).unwrap();
        verify(&p, &s).unwrap();
        assert_eq!(s.unassigned.len(), 4);
        assert!(reloads(&s).is_empty());
    }
}

#[test]
fn a_vehicle_on_the_road_loads_depot_goods_at_its_next_reload() {
    // A live vehicle that cannot load where it starts: every parcel comes
    // from a reload, the first one before any delivery.
    let mut p = fixture(json!({"service_s":60.}));
    p.vehicles[0].depot_loading_allowed = false;
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
    let route = s.routes.iter().find(|r| !r.stops.is_empty()).unwrap();
    assert_eq!(route.visits[0].load_after, vec![0.]);
    assert_eq!(route.visits[1].kind, "reload");
    assert_eq!(reloads(&s).len(), 2);
    // Without reloads it cannot take depot goods at all.
    p.vehicles[0].reload = None;
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert_eq!(s.unassigned.len(), 8);
}

#[test]
fn the_verifier_replays_each_trip_load() {
    let p = fixture(json!({"service_s":120.}));
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    // Without the reload, all eight parcels would ride from the start.
    let mut broken = s.clone();
    let route = broken
        .routes
        .iter_mut()
        .find(|r| !r.stops.is_empty())
        .unwrap();
    route.visits.retain(|v| v.kind != "reload");
    assert!(verify(&p, &broken).is_err());
    // A reload elsewhere than the declared location is rejected.
    let mut q = p.clone();
    q.vehicles[0].reload.as_mut().unwrap().location = Some(1);
    let errors = verify(&q, &s).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("reload")), "{errors:?}");
}

#[test]
fn invalid_reloads_are_rejected() {
    for reload in [
        json!({"location":99}),
        json!({"service_s":-1.}),
        json!({"max_trips":0}),
    ] {
        let errors = fixture(reload.clone()).validate().unwrap_err();
        assert!(
            errors.iter().any(|e| e.starts_with("invalid reload")),
            "{reload}: {errors:?}"
        );
    }
}
