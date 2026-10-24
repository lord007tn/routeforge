use routeforge::{model, schedule, static_search, travel};

use model::*;
use std::time::{Duration, Instant};

fn fixture() -> Problem {
    serde_json::from_value(serde_json::json!({
      "locations":["depot","a","b","c","d","e","f"],"resources":["kg"],
      "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0,0],[10,0],[11,0],[-10,0],[-11,0],[0,10],[0,11]],"speed_mps":1},
      "vehicles":[
        {"id":"a","start":0,"end":0,"shift":{"start_s":0,"end_s":1000},"capacity":[3]},
        {"id":"b","start":0,"end":0,"shift":{"start_s":0,"end_s":1000},"capacity":[3]}],
      "jobs":(1..=6).map(|i|serde_json::json!({"id":format!("j{i}"),"initial_load":[1],"activities":[{"id":"drop","kind":"delivery","load_change":[-1],"places":[{"location":i,"service_s":0,"windows":[{"start_s":0,"end_s":900}]}]}]})).collect::<Vec<_>>(),
      "objective":{"per_distance_m":1,"per_duration_s":0,"per_vehicle":0},"config":{"seed":42}
    })).unwrap()
}
fn routes(p: &Problem, seq: &[Vec<usize>]) -> Vec<Route> {
    let net = travel::Network::new(p);
    seq.iter()
        .enumerate()
        .map(|(v, seq)| {
            let stops: Vec<_> = seq
                .iter()
                .map(|&job| StopRef { job, activity: 0 })
                .collect();
            schedule::schedule(p, &net, v, &stops, None).unwrap()
        })
        .collect()
}

#[test]
fn inter_route_improvement_conserves_every_request_and_incumbent() {
    let p = fixture();
    let mut routes = routes(&p, &[vec![0, 2, 4], vec![1, 3, 5]]);
    let before: f64 = routes.iter().map(|r| r.objective_cost).sum();
    let stats = static_search::improve(&p, &mut routes, Instant::now() + Duration::from_millis(60));
    let after: f64 = routes.iter().map(|r| r.objective_cost).sum();
    assert!(stats.supported);
    assert!(stats.accepted_moves > 0);
    assert!(after < before - 1.);
    let mut jobs: Vec<_> = routes
        .iter()
        .flat_map(|r| r.stops.iter().map(|s| s.job))
        .collect();
    jobs.sort_unstable();
    assert_eq!(jobs, (0..6).collect::<Vec<_>>());
    let net = travel::Network::new(&p);
    for (v, r) in routes.iter().enumerate() {
        assert!(schedule::schedule(&p, &net, v, &r.stops, None).is_ok());
    }
}

#[test]
fn rich_or_disjoint_window_profiles_are_never_flattened() {
    let p = fixture();
    let original = routes(&p, &[vec![0, 2, 4], vec![1, 3, 5]]);
    let mut changed = p.clone();
    changed.jobs[0].activities[0].places[0]
        .windows
        .push(Window {
            start_s: 950.,
            end_s: 960.,
        });
    let mut incumbent = original.clone();
    let stats = static_search::improve(
        &changed,
        &mut incumbent,
        Instant::now() + Duration::from_millis(20),
    );
    assert!(!stats.supported);
    assert_eq!(
        serde_json::to_value(&incumbent).unwrap(),
        serde_json::to_value(&original).unwrap()
    );
    changed = p.clone();
    changed.vehicles[0].locked_prefix.push(LockedActivity {
        job_id: "j1".into(),
        activity_id: "drop".into(),
        place_index: 0,
    });
    assert!(
        !static_search::improve(
            &changed,
            &mut incumbent,
            Instant::now() + Duration::from_millis(20)
        )
        .supported
    );
}

#[test]
fn selected_job_set_floor_includes_required_work_and_omitted_jobs() {
    let mut p = fixture();
    p.required_job_ids = vec!["j1".into()];
    let original = routes(&p, &[vec![0, 2], vec![1, 3, 5]]);
    let before: f64 = original.iter().map(|r| r.objective_cost).sum();
    let net = travel::Network::new(&p);
    for seed in [0, 3, 42, 9999] {
        let mut incumbent = original.clone();
        let stats = static_search::improve_seeded(
            &p,
            &mut incumbent,
            Instant::now() + Duration::from_millis(20),
            seed,
        );
        assert!(stats.supported);
        assert!(incumbent.iter().map(|r| r.objective_cost).sum::<f64>() <= before + EPS);
        let mut ids: Vec<_> = incumbent
            .iter()
            .flat_map(|r| r.stops.iter().map(|s| s.job))
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, vec![0, 1, 2, 3, 5]);
        for (v, r) in incumbent.iter().enumerate() {
            let replay = schedule::schedule(&p, &net, v, &r.stops, None).unwrap();
            assert!((r.objective_cost - replay.objective_cost).abs() < EPS);
            assert!((r.distance_m - replay.distance_m).abs() < EPS);
        }
    }
}
