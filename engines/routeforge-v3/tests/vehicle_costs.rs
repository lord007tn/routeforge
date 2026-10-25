//! Per-vehicle cost rates: each vehicle's route is priced at its own rates,
//! the search prefers the cheaper vehicle and the verifier checks the price.
use routeforge::{model::*, solve, verify};
use serde_json::{Value, json};

/// A depot and four stops on a line, 1 km apart (10 m/s); the tour through
/// all four is 8 km. Both vehicles can carry everything.
fn fixture(costs: [Value; 2]) -> Problem {
    let x = |i: usize| 1000. * i as f64;
    let d: Vec<Vec<f64>> = (0..5)
        .map(|i| (0..5).map(|j| (x(i) - x(j)).abs()).collect())
        .collect();
    let t: Vec<Vec<f64>> = d
        .iter()
        .map(|r| r.iter().map(|m| m / 10.).collect())
        .collect();
    let job = |k: usize| {
        json!({"id":format!("drop-{k}"),"initial_load":[1.],"activities":[{"id":"drop","kind":"delivery",
            "load_change":[-1.],"places":[{"location":k,"service_s":10.,"windows":[{"start_s":0.,"end_s":10000.}]}]}]})
    };
    let vehicle = |id: &str, costs: &Value| {
        let mut v = json!({"id":id,"start":0,"end":0,"shift":{"start_s":0.,"end_s":10000.},"capacity":[10.]});
        if !costs.is_null() {
            v["costs"] = costs.clone();
        }
        v
    };
    serde_json::from_value(json!({
        "locations":["depot","a","b","c","d"],"resources":["load"],
        "travel":{"kind":"matrix","distances_m":d,"durations_s":t},
        "vehicles":[vehicle("first", &costs[0]), vehicle("second", &costs[1])],
        "jobs":(1..=4).map(job).collect::<Vec<_>>(),
        "objective":{"per_distance_m":2.,"per_vehicle":100.},
        "config":{"time_limit_ms":2000,"seed":5}
    }))
    .unwrap()
}

fn used(s: &Solution) -> Vec<&str> {
    s.routes
        .iter()
        .filter(|r| !r.stops.is_empty())
        .map(|r| r.vehicle_id.as_str())
        .collect()
}

#[test]
fn the_vehicle_with_the_lower_distance_rate_serves_the_work() {
    // The second vehicle pays three times the first's rate per metre.
    let p = fixture([json!({"per_distance_m":1.}), json!({"per_distance_m":3.})]);
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty());
    assert_eq!(used(&s), ["first"]);
    // 8 km at the vehicle's own rate plus the objective's fixed cost.
    assert!(
        (s.objective_cost - (8000. + 100.)).abs() < 1e-6,
        "{}",
        s.objective_cost
    );
    let p = fixture([json!({"per_distance_m":3.}), json!({"per_distance_m":1.})]);
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert_eq!(used(&s), ["second"]);
}

#[test]
fn a_fixed_cost_replaces_the_objective_per_vehicle_cost() {
    let p = fixture([json!({"fixed":900.}), json!({"fixed":0.})]);
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert_eq!(used(&s), ["second"]);
    // The objective's distance rate still applies: 8 km at 2 per metre.
    assert!(
        (s.objective_cost - 16000.).abs() < 1e-6,
        "{}",
        s.objective_cost
    );
}

#[test]
fn unset_rates_fall_back_to_the_objective() {
    let p = fixture([json!({"per_duration_s":0.5}), Value::Null]);
    let first = p.vehicles[0].rates(&p.objective);
    assert_eq!(
        (
            first.per_distance_m,
            first.per_duration_s,
            first.per_vehicle
        ),
        (2., 0.5, 100.)
    );
    let second = p.vehicles[1].rates(&p.objective);
    assert_eq!(
        (
            second.per_distance_m,
            second.per_duration_s,
            second.per_vehicle
        ),
        (2., 0., 100.)
    );
    assert!(p.has_vehicle_costs() && p.has_advanced_constraints());
}

#[test]
fn the_verifier_prices_each_route_at_its_vehicle_rates() {
    let p = fixture([json!({"per_distance_m":1.}), json!({"per_distance_m":3.})]);
    let mut s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    // Re-price the served route at the objective's rate: no longer valid.
    let r = s.routes.iter_mut().find(|r| !r.stops.is_empty()).unwrap();
    let wrong = r.distance_m * p.objective.per_distance_m + p.objective.per_vehicle;
    s.objective_cost += wrong - r.objective_cost;
    r.objective_cost = wrong;
    assert!(
        verify(&p, &s)
            .unwrap_err()
            .iter()
            .any(|e| e.contains("route totals mismatch"))
    );
}

#[test]
fn invalid_rates_are_rejected() {
    let p = fixture([json!({"per_distance_m":-1.}), Value::Null]);
    assert!(
        p.validate()
            .unwrap_err()
            .iter()
            .any(|e| e == "invalid cost rates first")
    );
    let vehicle = |costs: Value| {
        serde_json::from_value::<Vehicle>(json!({"id":"v","start":0,"end":0,
            "shift":{"start_s":0.,"end_s":1.},"capacity":[1.],"costs":costs}))
    };
    assert!(vehicle(json!({"per_distance_m":1.})).is_ok());
    assert!(vehicle(json!({"per_km":1.})).is_err());
}
