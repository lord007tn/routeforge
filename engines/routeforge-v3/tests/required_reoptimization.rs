use routeforge::{model::*, schedule::schedule, solve_seeded, travel::Network, verify};
use serde_json::json;

#[test]
fn future_required_work_remains_movable_while_coverage_is_protected() {
    let p:Problem=serde_json::from_value(json!({
        "locations":["depot","east1","west1","east2","west2","east3","west3"],
        "resources":["boxes"],"travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.],[-1.,0.],[2.,0.],[-2.,0.],[3.,0.],[-3.,0.]],"speed_mps":1.},
        "vehicles":(0..2).map(|v|json!({"id":format!("v{v}"),"start":0,"end":0,"capacity":[3.],"shift":{"start_s":0.,"end_s":100.}})).collect::<Vec<_>>(),
        "jobs":(0..6).map(|j|json!({"id":format!("j{j}"),"initial_load":[1.],"activities":[{"id":"deliver","kind":"delivery","load_change":[-1.],"places":[{"location":j+1,"windows":[{"start_s":0.,"end_s":100.}]}]}]})).collect::<Vec<_>>(),
        "required_job_ids":(0..6).map(|j|format!("j{j}")).collect::<Vec<_>>(),
        "config":{"time_limit_ms":1000,"max_iterations":20,"seed":31,"parallelism":1}
    })).unwrap();
    let net = Network::new(&p);
    let routes: Vec<_> = [vec![0, 1, 2], vec![3, 4, 5]]
        .iter()
        .enumerate()
        .map(|(v, jobs)| {
            schedule(
                &p,
                &net,
                v,
                &jobs
                    .iter()
                    .map(|&job| StopRef { job, activity: 0 })
                    .collect::<Vec<_>>(),
                None,
            )
            .unwrap()
        })
        .collect();
    let seed = Solution {
        schema_version: 1,
        status: "complete_feasible".into(),
        dispatchable: true,
        termination: "poor_fixture".into(),
        total_distance_m: routes.iter().map(|r| r.distance_m).sum(),
        total_duration_s: routes.iter().map(|r| r.duration_s).sum(),
        total_fuel_used_l: 0.,
        objective_cost: routes.iter().map(|r| r.objective_cost).sum(),
        routes,
        unassigned: vec![],
        unassigned_priority: 0,
        statistics: Statistics::default(),
        data: p.provenance.clone(),
        warnings: vec![],
    };
    verify(&p, &seed).unwrap();
    let improved = solve_seeded(&p, Some(&seed)).unwrap();
    verify(&p, &improved).unwrap();
    assert!(improved.dispatchable && improved.unassigned.is_empty());
    assert!(
        improved.statistics.iterations > 0,
        "mandatory service must remain eligible for optimization"
    );
    assert!(improved.objective_cost < seed.objective_cost);
}
