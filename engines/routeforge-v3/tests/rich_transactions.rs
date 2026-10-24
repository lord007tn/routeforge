use routeforge::{
    Problem, Solution,
    model::{Route, Statistics, StopRef},
    rich_descent,
    schedule::schedule,
    travel::Network,
    verify,
};
use serde_json::json;
use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug)]
enum BindingLimit {
    Eligibility,
    Capacity,
    TimeWindow,
}

fn fixture(limit: BindingLimit) -> (Problem, Vec<Route>) {
    // The two depots are distinct. Vehicle 0 visits its nearby customer C,
    // then three colocated A customers; vehicle 1 visits thirteen B customers.
    // Moving all three A customers removes a distant excursion: 203 -> 5.
    // Moving fewer A customers retains that excursion and increases distance.
    let distance = vec![
        vec![0, 100, 100, 100, 1],
        vec![100, 0, 1, 1, 100],
        vec![100, 1, 0, 1, 100],
        vec![100, 1, 1, 0, 100],
        vec![1, 100, 100, 100, 0],
    ];
    let mut duration = distance.clone();
    if matches!(limit, BindingLimit::TimeWindow) {
        // A is reachable from depot 0 at time 101, but neither depot 1 nor B
        // can reach A before its window closes. Distances remain attractive.
        duration[1][2] = 102;
        duration[3][2] = 102;
    }
    let jobs: Vec<_> = (0..17)
        .map(|j| {
            let mut job = json!({
                "id":format!("j{j}"), "initial_load":[1.],
                "activities":[{"id":"drop", "kind":"delivery", "load_change":[-1.],
                    "places":[{"location":if j == 0 {4} else if j < 4 {2} else {3},
                        "windows":[{"start_s":0.,"end_s":if j > 0 && j < 4 && matches!(limit, BindingLimit::TimeWindow) {101.} else {10000.}}]}]}]
            });
            if j == 0 || (j < 4 && matches!(limit, BindingLimit::Eligibility)) {
                job["allowed_vehicle_ids"] = json!(["v0"]);
            } else if j >= 4 {
                job["allowed_vehicle_ids"] = json!(["v1"]);
            }
            job
        })
        .collect();
    let p: Problem = serde_json::from_value(json!({
        "locations":["depot-0","depot-1","A","B","C"],"resources":["units"],
        "travel":{"kind":"matrix","distances_m":distance,"durations_s":duration},
        "vehicles":[
            {"id":"v0","start":0,"end":0,"fixed_start":true,"capacity":[4.],
                "shift":{"start_s":0.,"end_s":10000.}},
            {"id":"v1","start":1,"end":1,"fixed_start":true,
                "capacity":[if matches!(limit, BindingLimit::Capacity) {13.} else {17.}],
                "shift":{"start_s":0.,"end_s":10000.}}
        ],
        "jobs":jobs,"required_job_ids":(0..17).map(|j|format!("j{j}")).collect::<Vec<_>>(),
        "config":{"parallelism":1,"max_iterations":0,"time_limit_ms":150}
    }))
    .unwrap();
    p.validate().unwrap();
    assert!(!routeforge::static_search::supports(&p));
    let net = Network::new(&p);
    let routes = [(0, 0..4), (1, 4..17)]
        .into_iter()
        .map(|(vehicle, jobs)| {
            schedule(
                &p,
                &net,
                vehicle,
                &jobs
                    .map(|job| StopRef { job, activity: 0 })
                    .collect::<Vec<_>>(),
                None,
            )
            .unwrap()
        })
        .collect();
    (p, routes)
}

fn solution(p: &Problem, routes: Vec<Route>) -> Solution {
    Solution {
        schema_version: 1,
        status: "complete_feasible".into(),
        dispatchable: true,
        termination: "transaction_regression".into(),
        total_distance_m: routes.iter().map(|r| r.distance_m).sum(),
        total_duration_s: routes.iter().map(|r| r.duration_s).sum(),
        total_fuel_used_l: routes.iter().map(|r| r.fuel_used_l).sum(),
        objective_cost: routes.iter().map(|r| r.objective_cost).sum(),
        routes,
        unassigned: vec![],
        unassigned_priority: 0,
        statistics: Statistics::default(),
        data: p.provenance.clone(),
        warnings: vec![],
    }
}

fn selected(routes: &[Route]) -> BTreeSet<(usize, usize)> {
    routes
        .iter()
        .flat_map(|r| r.stops.iter().map(|s| (s.job, s.activity)))
        .collect()
}

#[test]
fn rejected_second_route_rolls_back_block_transaction_for_each_binding_limit() {
    for limit in [
        BindingLimit::Eligibility,
        BindingLimit::Capacity,
        BindingLimit::TimeWindow,
    ] {
        let (p, mut routes) = fixture(limit);
        verify(&p, &solution(&p, routes.clone())).unwrap();
        assert_eq!(routes.iter().map(|r| r.objective_cost).sum::<f64>(), 203.);

        // Explicitly establish the transaction's asymmetric outcome: the
        // source still contains C and passes a real, nonempty route schedule;
        // the destination fails only after receiving the promising A block.
        let net = Network::new(&p);
        let left = schedule(&p, &net, 0, &routes[0].stops[..1], None).unwrap();
        assert_eq!(left.objective_cost, 2.);
        assert!(!left.visits.is_empty());
        let proposed_right: Vec<_> = routes[0].stops[1..]
            .iter()
            .chain(&routes[1].stops)
            .copied()
            .collect();
        let failure = schedule(&p, &net, 1, &proposed_right, None).unwrap_err();
        assert_eq!(
            failure.code,
            match limit {
                BindingLimit::Eligibility => "vehicle_compatibility",
                BindingLimit::Capacity => "capacity",
                BindingLimit::TimeWindow => "time_window_or_fuel",
            }
        );
        // Relax only the tested binding limit to prove the very same
        // distance-attractive transaction is schedulable at objective 5.
        let mut relaxed = p.clone();
        match limit {
            BindingLimit::Eligibility => {
                for job in &mut relaxed.jobs[1..4] {
                    job.allowed_vehicle_ids = None;
                }
            }
            BindingLimit::Capacity => relaxed.vehicles[1].capacity[0] = 17.,
            BindingLimit::TimeWindow => {
                for job in &mut relaxed.jobs[1..4] {
                    job.activities[0].places[0].windows[0].end_s = 10000.;
                }
            }
        }
        let right = schedule(&relaxed, &Network::new(&relaxed), 1, &proposed_right, None).unwrap();
        assert_eq!(left.objective_cost + right.objective_cost, 5.);

        let original = serde_json::to_vec(&routes).unwrap();
        let original_jobs = selected(&routes);
        let mut cheap_only = routes.clone();
        let cheap_stats = rich_descent::improve(
            &p,
            &mut cheap_only,
            Instant::now() + Duration::from_millis(150),
        );
        assert_eq!(cheap_stats.scheduled, 0, "{limit:?}");
        let stats = rich_descent::improve_with_blocks(
            &p,
            &mut routes,
            Instant::now() + Duration::from_millis(150),
        );
        assert!(stats.passes >= 2, "block phase was not reached: {limit:?}");
        assert!(
            stats.scheduled >= 2,
            "no full block transaction tried: {limit:?}"
        );
        assert_eq!(stats.accepted, 0, "{limit:?}");
        assert_eq!(serde_json::to_vec(&routes).unwrap(), original, "{limit:?}");
        assert_eq!(selected(&routes), original_jobs, "{limit:?}");
        assert_eq!(original_jobs.len(), 17);
        // verify replays emitted visits without using the search scheduler.
        verify(&p, &solution(&p, routes)).unwrap();
    }
}
