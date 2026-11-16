//! Replans prefer each job's previous vehicle at the price a request names.
//! The scheduler path (`ROUTEFORGE_KERNEL=0`) does not price reassignments.
use routeforge::dynamic::{ReplanRequest, replan, verify_replan};
use routeforge::{Problem, solve};
use serde_json::{Value, json};

/// Paired pickups and deliveries scattered around one depot, with more
/// vehicles than the work needs so that many assignments are near-ties.
fn fleet() -> Value {
    let mut rng = 20261115u64;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut points = vec![[0., 0.]];
    let mut jobs = Vec::new();
    for j in 0..60 {
        let (x, y) = (8000. * next() - 4000., 8000. * next() - 4000.);
        points.push([x, y]);
        points.push([x + 300. * next(), y + 300. * next()]);
        let place = |location: usize| {
            json!([{"location":location,"service_s":30.,
            "windows":[{"start_s":0.,"end_s":40000.}]}])
        };
        jobs.push(json!({"id":format!("job-{j}"),"activities":[
            {"id":"pickup","kind":"pickup","load_change":[1.],"places":place(points.len() - 2)},
            {"id":"drop","kind":"delivery","load_change":[-1.],"places":place(points.len() - 1)}]}));
    }
    let vehicles: Vec<_> = (0..12)
        .map(|v| {
            json!({"id":format!("truck-{v}"),"start":0,"end":0,"capacity":[4.],
            "shift":{"start_s":0.,"end_s":43200.},"max_stops":16})
        })
        .collect();
    json!({
        "locations":(0..points.len()).map(|i| format!("p{i}")).collect::<Vec<_>>(),
        "resources":["units"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":points,"speed_mps":10.},
        "required_job_ids":jobs.iter().map(|j| j["id"].clone()).collect::<Vec<_>>(),
        "jobs":jobs,"vehicles":vehicles,
        "objective":{"per_distance_m":0.001,"per_duration_s":0.002,"per_vehicle":5.},
        "config":{"time_limit_ms":400,"max_iterations":1500,"seed":3}
    })
}

/// A second revision before anything departed: slower roads, same work.
fn revision(problem: &Value, previous: &Value, price: Option<f64>) -> ReplanRequest {
    let mut problem = problem.clone();
    problem["conditions"] = json!([{"kind":"traffic","start_s":0.,"end_s":43200.,
        "duration_multiplier":1.3}]);
    if let Some(price) = price {
        problem["config"]["reassignment_cost"] = json!(price);
    }
    let states: Vec<_> = (0..12)
        .map(|v| {
            json!({"vehicle_id":format!("truck-{v}"),"location":0,"available_from_s":0.,
            "onboard":[]})
        })
        .collect();
    serde_json::from_value(json!({"revision":2,"previous_revision":1,"now_s":0.,
        "problem":problem,"previous_solution":previous,"vehicle_states":states}))
    .unwrap()
}

#[test]
fn a_priced_replan_keeps_every_job_on_its_vehicle_and_reports_unpriced_costs() {
    let problem = fleet();
    let cold: Problem = serde_json::from_value(problem.clone()).unwrap();
    let first = solve(&cold).unwrap();
    assert!(first.unassigned.is_empty());
    let previous = serde_json::to_value(&first).unwrap();

    // A price no saving on this fleet can pay.
    let dear = revision(&problem, &previous, Some(1e7));
    let held = replan(&dear).unwrap();
    verify_replan(&dear, &held).unwrap();
    assert!(held.solution.unassigned.is_empty());
    assert_eq!(
        held.audit.retained_assignments + held.audit.reassigned_jobs,
        60
    );
    // Reported costs are route costs alone, whatever the search paid.
    let routes: f64 = held.solution.routes.iter().map(|r| r.objective_cost).sum();
    assert!((held.solution.objective_cost - routes).abs() <= 1e-6 * (1. + routes));
    assert!(held.solution.objective_cost < 1e5);
    if std::env::var("ROUTEFORGE_KERNEL").is_ok_and(|mode| mode == "0") {
        return;
    }
    assert_eq!(held.audit.reassigned_jobs, 0);

    // The default price and no price both replay; neither loses work.
    for price in [None, Some(0.)] {
        let request = revision(&problem, &previous, price);
        let result = replan(&request).unwrap();
        verify_replan(&request, &result).unwrap();
        assert!(result.solution.unassigned.is_empty());
    }
}

#[test]
fn a_reassignment_price_must_be_finite_and_nonnegative() {
    let problem = fleet();
    let mut bad = problem.clone();
    bad["config"]["reassignment_cost"] = json!(-1.);
    let parsed: Problem = serde_json::from_value(bad).unwrap();
    assert!(parsed.validate().is_err());
    let mut unbounded = serde_json::from_value::<Problem>(problem.clone()).unwrap();
    unbounded.config.reassignment_cost = Some(f64::INFINITY);
    assert!(unbounded.validate().is_err());
    let mut zero = problem.clone();
    zero["config"]["reassignment_cost"] = json!(0.);
    let parsed: Problem = serde_json::from_value(zero).unwrap();
    parsed.validate().unwrap();
    // An absent price is not written back into a compiled residual problem.
    let plain: Problem = serde_json::from_value(problem).unwrap();
    assert!(
        serde_json::to_value(&plain.config)
            .unwrap()
            .get("reassignment_cost")
            .is_none()
    );
}
