use routeforge::{
    Problem, Solution, model::*, schedule::schedule, solve, solve_seeded, travel::Network, verify,
};
use serde_json::json;

fn instance() -> Problem {
    serde_json::from_value(json!({
        "locations":(0..65).map(|i|format!("loc-{i}")).collect::<Vec<_>>(),"resources":["load"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":std::iter::once([0.,0.]).chain((0..64).map(|i| {
            [(i/2+1) as f64 * if i%2==0 {1.} else {-1.},0.]
        })).collect::<Vec<_>>(),"speed_mps":1.},
        "vehicles":[
            {"id":"a","start":0,"end":0,"capacity":[40.],"skills":["A"],"shift":{"start_s":0.,"end_s":10000.}},
            {"id":"b","start":0,"end":0,"capacity":[40.],"skills":["B"],"shift":{"start_s":0.,"end_s":10000.}}
        ],
        "jobs":(0..64).map(|i| json!({"id":format!("j-{i}"),"initial_load":[1.],
            "required_skills":[if i%2==0 {"A"} else {"B"}],"allowed_vehicle_ids":["a","b"],
            "forbidden_vehicle_ids":[if i%2==0 {"b"} else {"a"}],
            "activities":[{"id":"drop","kind":"delivery","load_change":[-1.],"places":[{
                "location":i+1,"allowed_vehicle_ids":["a","b"],"windows":[{"start_s":0.,"end_s":10000.}]
            }]}]
        })).collect::<Vec<_>>(),
        "fuel_stations":[{"id":"shared-unlimited-station","location":0,"allowed_vehicle_ids":["a","b"],
            "litres_per_second":1.,"windows":[{"start_s":0.,"end_s":10000.}]}],
        "config":{"time_limit_ms":1000,"max_iterations":0,"parallelism":2,"allow_partial":false,"regret_batch":4}
    })).unwrap()
}

fn seed(p: &Problem) -> Solution {
    let net = Network::new(p);
    let routes: Vec<_> = (0..2)
        .map(|vehicle| {
            let stops: Vec<_> = (vehicle..64)
                .step_by(2)
                .map(|job| StopRef { job, activity: 0 })
                .collect();
            schedule(p, &net, vehicle, &stops, None).unwrap()
        })
        .collect();
    let solution = Solution {
        schema_version: 1,
        status: "complete_feasible".into(),
        dispatchable: true,
        termination: "fixture".into(),
        total_distance_m: routes.iter().map(|route| route.distance_m).sum(),
        total_duration_s: routes.iter().map(|route| route.duration_s).sum(),
        total_fuel_used_l: 0.,
        objective_cost: routes.iter().map(|route| route.objective_cost).sum(),
        routes,
        unassigned: vec![],
        unassigned_priority: 0,
        statistics: Statistics::default(),
        data: p.provenance.clone(),
        warnings: vec![],
    };
    verify(p, &solution).unwrap();
    solution
}

#[test]
fn true_components_filter_foreign_ids_and_remap_interleaved_job_indices() {
    let p = instance();
    let solution = solve(&p).unwrap();
    assert_eq!(solution.termination, "independent_components");
    assert!(solution.unassigned.is_empty());
    assert_eq!(solution.routes.len(), 2);
    for route in &solution.routes {
        let parity = usize::from(route.vehicle_id == "b");
        assert_eq!(route.stops.len(), 32);
        assert!(route.stops.iter().all(|stop| stop.job % 2 == parity));
    }
    verify(&p, &solution).unwrap();
}

#[test]
fn partitioned_warm_seed_preserves_locks_ids_and_a_valid_incumbent_floor() {
    let mut p = instance();
    let before = seed(&p);
    p.required_job_ids = p.jobs.iter().map(|job| job.id.clone()).collect();
    p.vehicles[0].locked_prefix = vec![LockedActivity {
        job_id: "j-0".into(),
        activity_id: "drop".into(),
        place_index: 0,
    }];
    p.vehicles[1].locked_prefix = vec![LockedActivity {
        job_id: "j-1".into(),
        activity_id: "drop".into(),
        place_index: 0,
    }];
    p.jobs.reverse();
    p.vehicles.reverse();
    if let TravelData::SyntheticEuclidean { speed_mps, .. } = &mut p.travel {
        *speed_mps = 2.;
    }
    let solution = solve_seeded(&p, Some(&before)).unwrap();
    assert_eq!(solution.termination, "independent_components");
    assert!(solution.unassigned.is_empty());
    assert!(solution.objective_cost <= before.objective_cost + 1e-6);
    assert!((solution.total_duration_s * 2. - before.total_duration_s).abs() < 1e-6);
    for route in &solution.routes {
        let expected = if route.vehicle_id == "a" {
            "j-0"
        } else {
            "j-1"
        };
        assert_eq!(p.jobs[route.stops[0].job].id, expected);
    }
    verify(&p, &solution).unwrap();
}

#[test]
fn ineligible_jobs_remain_explicit_outside_valid_components() {
    let mut p = instance();
    let mut impossible = p.jobs[0].clone();
    impossible.id = "too-large".into();
    impossible.priority = 3;
    impossible.initial_load[0] = 41.;
    impossible.activities[0].load_change[0] = -41.;
    p.jobs.push(impossible);
    let solution = solve(&p).unwrap();
    assert_eq!(solution.termination, "independent_components");
    assert_eq!(solution.unassigned.len(), 1);
    assert_eq!(solution.unassigned[0].job_id, "too-large");
    assert_eq!(solution.unassigned_priority, 3);
    assert!(!solution.dispatchable);
    verify(&p, &solution).unwrap();
}

#[test]
fn a_shared_eligible_job_prevents_an_invalid_component_split() {
    let mut p = instance();
    let mut bridge = p.jobs[0].clone();
    bridge.id = "bridge".into();
    bridge.required_skills.clear();
    bridge.forbidden_vehicle_ids.clear();
    p.jobs.push(bridge);
    let solution = solve(&p).unwrap();
    assert_ne!(solution.termination, "independent_components");
    verify(&p, &solution).unwrap();
}
