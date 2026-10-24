use model::*;
use routeforge::{localized_cvrp, model, schedule, travel};
use std::time::{Duration, Instant};

fn fixture() -> Problem {
    serde_json::from_value(serde_json::json!({
        "locations":["depot","a","b","c","d","e","f"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0,0],[10,0],[11,0],[-10,0],[-11,0],[0,10],[0,11]],"speed_mps":1},
        "vehicles":[{"id":"v0","start":0,"end":0,"shift":{"start_s":0,"end_s":1000},"capacity":[3]},{"id":"v1","start":0,"end":0,"shift":{"start_s":0,"end_s":1000},"capacity":[3]}],
        "jobs":(1..=6).map(|i|serde_json::json!({"id":format!("j{i}"),"initial_load":[1],"activities":[{"id":"d","kind":"delivery","load_change":[-1],"places":[{"location":i,"service_s":0,"windows":[{"start_s":0,"end_s":1000}]}]}]})).collect::<Vec<_>>(),
        "objective":{"per_distance_m":1,"per_duration_s":0,"per_vehicle":5},"config":{"seed":42}
    })).unwrap()
}
fn routes(p: &Problem) -> Vec<Route> {
    let net = travel::Network::new(p);
    [vec![0, 2, 4], vec![1, 3, 5]]
        .into_iter()
        .enumerate()
        .map(|(v, jobs)| {
            schedule::schedule(
                p,
                &net,
                v,
                &jobs
                    .into_iter()
                    .map(|job| StopRef { job, activity: 0 })
                    .collect::<Vec<_>>(),
                None,
            )
            .unwrap()
        })
        .collect()
}
fn assert_complete(p: &Problem, r: &[Route]) {
    let mut seen: Vec<_> = r
        .iter()
        .flat_map(|r| r.stops.iter().map(|s| s.job))
        .collect();
    seen.sort_unstable();
    assert_eq!(seen, (0..p.jobs.len()).collect::<Vec<_>>());
    let net = travel::Network::new(p);
    for (v, route) in r.iter().enumerate() {
        let replay = schedule::schedule(p, &net, v, &route.stops, None).unwrap();
        assert!((replay.objective_cost - route.objective_cost).abs() < EPS);
        assert_eq!(replay.vehicle_id, route.vehicle_id);
    }
}
#[test]
fn localized_feasible_moves_cross_a_full_capacity_partition_barrier() {
    let p = fixture();
    let initial = routes(&p);
    let before: f64 = initial.iter().map(|r| r.objective_cost).sum();
    for seed in [1, 3, 42, 43, 9999] {
        let mut r = initial.clone();
        let stats =
            localized_cvrp::improve(&p, &mut r, Instant::now() + Duration::from_millis(35), seed);
        assert!(stats.supported);
        assert!(stats.iterations > 0);
        assert!(r.iter().map(|r| r.objective_cost).sum::<f64>() < before - 1.);
        assert_complete(&p, &r);
    }
}
#[test]
fn unsupported_rich_or_temporal_profiles_and_incomplete_floor_are_unchanged() {
    let p = fixture();
    let original = routes(&p);
    let mut bad = p.clone();
    bad.vehicles[0].capacity[0] = 4.;
    assert!(!localized_cvrp::supports(&bad));
    bad = p.clone();
    bad.vehicles[0].shift.end_s = 20.;
    assert!(!localized_cvrp::supports(&bad));
    bad = p.clone();
    bad.jobs[0].activities[0].places[0].windows[0].end_s = 100.;
    assert!(!localized_cvrp::supports(&bad));
    bad = p.clone();
    bad.objective.per_duration_s = 1.;
    assert!(!localized_cvrp::supports(&bad));
    bad = p.clone();
    bad.jobs[0].passenger_group = Some(PassengerGroup::Male);
    assert!(!localized_cvrp::supports(&bad));
    bad = p.clone();
    bad.config.max_iterations = 0;
    let mut disabled = original.clone();
    assert!(
        !localized_cvrp::improve(
            &bad,
            &mut disabled,
            Instant::now() + Duration::from_millis(10),
            42
        )
        .supported
    );
    assert_eq!(
        serde_json::to_vec(&disabled).unwrap(),
        serde_json::to_vec(&original).unwrap()
    );
    let mut incomplete = original.clone();
    incomplete[0].stops.pop();
    let bytes = serde_json::to_vec(&incomplete).unwrap();
    assert!(
        !localized_cvrp::improve(
            &p,
            &mut incomplete,
            Instant::now() + Duration::from_millis(10),
            42
        )
        .supported
    );
    assert_eq!(bytes, serde_json::to_vec(&incomplete).unwrap());
    let mut expired = original.clone();
    assert!(!localized_cvrp::improve(&p, &mut expired, Instant::now(), 42).supported);
    assert_eq!(
        serde_json::to_vec(&original).unwrap(),
        serde_json::to_vec(&expired).unwrap()
    );
}
#[test]
fn fractional_multi_resource_guard_retains_load_and_fixed_cost_exactly() {
    let mut p = fixture();
    p.resources.push("volume".into());
    for v in &mut p.vehicles {
        v.capacity = vec![3.25, 2.1];
    }
    for (i, j) in p.jobs.iter_mut().enumerate() {
        j.initial_load = vec![1., if i % 2 == 0 { 0.7 } else { 0.6 }];
        j.activities[0].load_change = j.initial_load.iter().map(|x| -x).collect();
    }
    p.objective.per_distance_m = 2.3;
    p.objective.per_vehicle = 37.;
    let mut r = routes(&p);
    let before: f64 = r.iter().map(|r| r.objective_cost).sum();
    let stats = localized_cvrp::improve(&p, &mut r, Instant::now() + Duration::from_millis(60), 73);
    assert!(stats.supported);
    assert!(r.iter().map(|r| r.objective_cost).sum::<f64>() <= before + EPS);
    assert_complete(&p, &r);
}
