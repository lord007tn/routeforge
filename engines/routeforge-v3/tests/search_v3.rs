use routeforge::{model::*, solve, solver::solve_seeded, verify};
use serde_json::json;

fn deliveries(vehicles: usize, count: usize, capacity: f64) -> Problem {
    serde_json::from_value(json!({
        "locations":(0..=count).map(|i|format!("loc-{i}")).collect::<Vec<_>>(),
        "resources":["load"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":(0..=count).map(|i|[i as f64,0.]).collect::<Vec<_>>(),"speed_mps":1.},
        "vehicles":(0..vehicles).map(|i|json!({"id":format!("v-{i}"),"start":0,"end":0,"capacity":[capacity],"shift":{"start_s":0.,"end_s":1000.}})).collect::<Vec<_>>(),
        "jobs":(0..count).map(|i|json!({"id":format!("job-{i}"),"initial_load":[1.],"activities":[{"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":i+1,"windows":[{"start_s":0.,"end_s":1000.}]}]}]})).collect::<Vec<_>>(),
        "config":{"time_limit_ms":1000,"max_iterations":0,"seed":42,"candidate_vehicles":4}
    })).unwrap()
}

#[test]
fn ejection_chain_relocates_two_blockers_to_serve_an_omitted_job() {
    let mut original = deliveries(3, 2, 1.);
    original.jobs[0].allowed_vehicle_ids = Some(vec!["v-0".into()]);
    original.jobs[1].allowed_vehicle_ids = Some(vec!["v-1".into()]);
    let seed = solve(&original).unwrap();
    let mut changed = deliveries(3, 3, 1.);
    changed.jobs[0].allowed_vehicle_ids = Some(vec!["v-0".into(), "v-1".into()]);
    changed.jobs[1].allowed_vehicle_ids = Some(vec!["v-1".into(), "v-2".into()]);
    changed.jobs[2].allowed_vehicle_ids = Some(vec!["v-0".into()]);
    let solution = solve_seeded(&changed, Some(&seed)).unwrap();
    assert!(solution.unassigned.is_empty(), "{:#?}", solution.unassigned);
    assert_eq!(solution.routes.len(), 3);
    verify(&changed, &solution).unwrap();
    for (vehicle, job) in [("v-0", "job-2"), ("v-1", "job-0"), ("v-2", "job-1")] {
        let route = solution
            .routes
            .iter()
            .find(|route| route.vehicle_id == vehicle)
            .unwrap();
        assert_eq!(changed.jobs[route.stops[0].job].id, job);
    }
}

#[test]
fn a_chain_cannot_trade_high_priority_existing_work_for_a_lower_priority_root() {
    let mut before = deliveries(2, 2, 1.);
    before.jobs[0].allowed_vehicle_ids = Some(vec!["v-0".into()]);
    before.jobs[0].priority = 100;
    before.jobs[1].allowed_vehicle_ids = Some(vec!["v-1".into()]);
    before.jobs[1].priority = 10;
    let seed = solve(&before).unwrap();
    let mut changed = deliveries(2, 3, 1.);
    changed.jobs[0].allowed_vehicle_ids = Some(vec!["v-0".into(), "v-1".into()]);
    changed.jobs[0].priority = 100;
    changed.jobs[1].allowed_vehicle_ids = Some(vec!["v-1".into()]);
    changed.jobs[1].priority = 10;
    changed.jobs[2].allowed_vehicle_ids = Some(vec!["v-0".into()]);
    let solution = solve_seeded(&changed, Some(&seed)).unwrap();
    assert_eq!(solution.unassigned.len(), 1);
    assert_eq!(solution.unassigned[0].job_id, "job-2");
    assert_eq!(solution.unassigned_priority, 1);
    verify(&changed, &solution).unwrap();
}

#[test]
fn warm_hint_maps_stable_job_ids_after_reordering_and_recomputes_travel() {
    let mut original = deliveries(1, 3, 3.);
    let seed = solve(&original).unwrap();
    original.jobs.reverse();
    if let TravelData::SyntheticEuclidean { speed_mps, .. } = &mut original.travel {
        *speed_mps = 0.5;
    }
    let solution = solve_seeded(&original, Some(&seed)).unwrap();
    assert!(solution.unassigned.is_empty());
    assert_eq!(solution.statistics.iterations, 0);
    assert!((solution.total_duration_s - 2. * seed.total_duration_s).abs() < 1e-6);
    let ids = |solution: &Solution| {
        solution.routes[0]
            .visits
            .iter()
            .filter_map(|visit| visit.job_id.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&solution), ids(&seed));
    verify(&original, &solution).unwrap();
}

#[test]
fn changed_bad_job_does_not_erase_other_jobs_on_a_seed_route() {
    let mut changed = deliveries(1, 3, 3.);
    let seed = solve(&changed).unwrap();
    changed.jobs[1].initial_load[0] = 4.;
    changed.jobs[1].activities[0].load_change[0] = -4.;
    let solution = solve_seeded(&changed, Some(&seed)).unwrap();
    assert_eq!(solution.unassigned.len(), 1);
    assert_eq!(solution.unassigned[0].job_id, "job-1");
    assert_eq!(solution.routes[0].stops.len(), 2);
    verify(&changed, &solution).unwrap();
}

#[test]
fn unchanged_seed_with_zero_iterations_retains_incumbent_and_returns_immediately() {
    let problem = deliveries(2, 8, 4.);
    let seed = solve(&problem).unwrap();
    let solution = solve_seeded(&problem, Some(&seed)).unwrap();
    assert!(solution.unassigned.is_empty());
    assert_eq!(solution.statistics.iterations, 0);
    assert_eq!(solution.statistics.candidate_evaluations, 0);
    assert!((solution.objective_cost - seed.objective_cost).abs() < 1e-6);
    verify(&problem, &solution).unwrap();
}

#[test]
fn required_job_precedes_optional_work_even_at_lower_priority() {
    let mut problem = deliveries(1, 2, 1.);
    problem.jobs[0].priority = 100;
    problem.required_job_ids = vec!["job-1".into()];
    // Use a seeded hint to exercise heuristic obligation handling, independently
    // of the optional tiny-instance exact backend.
    let mut before = problem.clone();
    before.jobs.truncate(1);
    before.required_job_ids.clear();
    let seed = solve(&before).unwrap();
    // The optional existing assignment is a useful hint, not a mandatory lock.
    let solution = solve_seeded(&problem, Some(&seed)).unwrap();
    assert!(solution.dispatchable);
    assert!(
        solution
            .routes
            .iter()
            .flat_map(|route| &route.stops)
            .any(|stop| problem.jobs[stop.job].id == "job-1")
    );
    assert_eq!(solution.unassigned[0].job_id, "job-0");
    verify(&problem, &solution).unwrap();
}

#[test]
fn temporal_block_insertion_finds_a_middle_gap_hidden_by_geometric_ties() {
    let mut problem = deliveries(1, 4, 6.);
    if let TravelData::SyntheticEuclidean { coordinates_m, .. } = &mut problem.travel {
        for point in coordinates_m.iter_mut().skip(1) {
            *point = [1., 0.];
        }
    }
    for (index, job) in problem.jobs.iter_mut().enumerate() {
        job.activities[0].places[0].windows = vec![Window {
            start_s: 10. * (index + 1) as f64,
            end_s: 10. * (index + 1) as f64,
        }];
    }
    let seed = solve(&problem).unwrap();
    assert!(seed.unassigned.is_empty());
    problem.config.insertion_positions = 1;
    problem.config.insertion_beam = 1;
    problem.jobs.push(serde_json::from_value(json!({
        "id":"middle-pair", "initial_load":[0.], "activities":[
            {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":1,"windows":[{"start_s":25.,"end_s":25.}]}]},
            {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":1,"windows":[{"start_s":26.,"end_s":26.}]}]}
        ]
    })).unwrap());
    let solution = solve_seeded(&problem, Some(&seed)).unwrap();
    assert!(solution.unassigned.is_empty(), "{:#?}", solution.unassigned);
    let pickup = solution.routes[0]
        .visits
        .iter()
        .find(|visit| visit.activity_id.as_deref() == Some("pickup"))
        .unwrap();
    assert!((pickup.service_start_s - 25.).abs() < 1e-6);
    verify(&problem, &solution).unwrap();
}

#[test]
fn fully_locked_required_work_skips_noop_ruin_and_full_budget() {
    let mut problem = deliveries(1, 128, 128.);
    problem.config.time_limit_ms = 5000;
    problem.config.max_iterations = 1_000_000;
    problem.required_job_ids = problem.jobs.iter().map(|job| job.id.clone()).collect();
    problem.vehicles[0].locked_prefix = problem
        .jobs
        .iter()
        .map(|job| LockedActivity {
            job_id: job.id.clone(),
            activity_id: "drop".into(),
            place_index: 0,
        })
        .collect();
    let solution = solve(&problem).unwrap();
    assert!(solution.unassigned.is_empty());
    assert_eq!(solution.statistics.iterations, 0);
    assert_eq!(solution.statistics.candidate_evaluations, 0);
    assert!(solution.statistics.elapsed_ms < 2500);
    verify(&problem, &solution).unwrap();
}

#[test]
fn required_unlocked_work_receives_descent_and_ruin_repair() {
    let mut problem = deliveries(1, 3, 3.);
    if let TravelData::SyntheticEuclidean { coordinates_m, .. } = &mut problem.travel {
        *coordinates_m = vec![[0., 0.], [1., 0.], [0., 1.], [1., 1.]];
    }
    let mut seed = solve(&problem).unwrap();
    let route = routeforge::schedule::schedule(
        &problem,
        &routeforge::travel::Network::new(&problem),
        0,
        &[
            StopRef {
                job: 0,
                activity: 0,
            },
            StopRef {
                job: 1,
                activity: 0,
            },
            StopRef {
                job: 2,
                activity: 0,
            },
        ],
        None,
    )
    .unwrap();
    seed.total_distance_m = route.distance_m;
    seed.total_duration_s = route.duration_s;
    seed.objective_cost = route.objective_cost;
    seed.routes = vec![route];
    problem.required_job_ids = problem.jobs.iter().map(|job| job.id.clone()).collect();
    problem.config.max_iterations = 1_000_000;
    let solution = solve_seeded(&problem, Some(&seed)).unwrap();
    assert!(solution.unassigned.is_empty());
    assert!(solution.statistics.iterations > 0);
    assert!(solution.objective_cost + 1e-6 < seed.objective_cost);
    verify(&problem, &solution).unwrap();
}

#[test]
fn empty_work_returns_without_running_noop_ruin_iterations() {
    let mut problem = deliveries(64, 0, 1.);
    problem.config.time_limit_ms = 5000;
    problem.config.max_iterations = 1_000_000;
    let solution = solve(&problem).unwrap();
    assert!(solution.routes.is_empty());
    assert_eq!(solution.statistics.iterations, 0);
    assert_eq!(solution.statistics.candidate_evaluations, 0);
    assert!(solution.statistics.elapsed_ms < 2500);
    verify(&problem, &solution).unwrap();
}
