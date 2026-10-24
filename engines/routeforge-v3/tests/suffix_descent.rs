use routeforge::{
    Problem, Solution,
    model::{LockedActivity, StopRef},
    verify,
};
use routeforge::{schedule, suffix_descent, travel};
use serde_json::json;
use std::time::{Duration, Instant};

fn fixture() -> (Problem, Solution) {
    let matrix = vec![
        vec![0, 29, 38, 76, 34, 1, 23],
        vec![17, 0, 9, 76, 34, 18, 40],
        vec![8, 37, 0, 69, 42, 9, 31],
        vec![9, 38, 47, 0, 43, 10, 32],
        vec![51, 80, 43, 42, 0, 52, 6],
        vec![45, 28, 37, 85, 62, 0, 22],
        vec![45, 74, 37, 78, 46, 46, 0],
    ];
    let jobs: Vec<_> = (1..=6).map(|i| json!({"id":format!("j{i}"),"initial_load":[1.],"already_onboard":true,
        "allowed_vehicle_ids":["v"],"activities":[{"id":"drop","kind":"delivery","load_change":[-1.],
        "places":[{"location":i,"windows":[{"start_s":0.,"end_s":10000.}]}]}]})).collect();
    let mut p: Problem = serde_json::from_value(
        json!({"resources":["units"],"locations":["depot","a","b","c","d","e","f"],
        "travel":{"kind":"matrix","distances_m":matrix,"durations_s":matrix},
        "vehicles":[{"id":"v","start":0,"end":0,"fixed_start":true,"depot_loading_allowed":false,
        "capacity":[6.],"shift":{"start_s":0.,"end_s":10000.}}],
        "required_job_ids":["j1","j2","j3","j4","j5","j6"],"jobs":jobs,
        "config":{"parallelism":1,"time_limit_ms":100,"max_iterations":0}}),
    )
    .unwrap();
    p.vehicles[0].locked_prefix = [1, 4, 3, 2, 5, 6]
        .iter()
        .map(|i| LockedActivity {
            job_id: format!("j{i}"),
            activity_id: "drop".into(),
            place_index: 0,
        })
        .collect();
    let solution = routeforge::solve(&p).unwrap();
    p.vehicles[0].locked_prefix.truncate(1);
    verify(&p, &solution).unwrap();
    (p, solution)
}
fn refresh(solution: &mut Solution) {
    solution.objective_cost = solution.routes.iter().map(|r| r.objective_cost).sum();
    solution.total_distance_m = solution.routes.iter().map(|r| r.distance_m).sum();
    solution.total_duration_s = solution.routes.iter().map(|r| r.duration_s).sum();
    solution.total_fuel_used_l = solution.routes.iter().map(|r| r.fuel_used_l).sum();
}
#[test]
fn relocation_improves_a_directed_reversal_local_optimum_with_onboard_load() {
    let (p, mut solution) = fixture();
    assert_eq!(solution.objective_cost, 228.);
    let net = travel::Network::new(&p);
    for i in 1..6 {
        for j in i + 1..6 {
            let mut stops = solution.routes[0].stops.clone();
            stops[i..=j].reverse();
            assert!(
                schedule::schedule(&p, &net, 0, &stops, None)
                    .unwrap()
                    .objective_cost
                    >= 228.
            );
        }
    }
    let stats = suffix_descent::improve(
        &p,
        &mut solution.routes,
        Instant::now() + Duration::from_millis(100),
    );
    refresh(&mut solution);
    verify(&p, &solution).unwrap();
    assert!(solution.objective_cost <= 182.);
    assert_eq!(
        solution.routes[0].stops[0],
        StopRef {
            job: 0,
            activity: 0
        }
    );
    assert_eq!(stats.routes_changed, 1);
    assert!(stats.evaluations <= 96);
}
#[test]
fn localization_and_expired_deadline_keep_the_incumbent() {
    let (p, mut solution) = fixture();
    let before = solution.routes[0].stops.clone();
    let stats = suffix_descent::improve(&p, &mut solution.routes, Instant::now());
    assert_eq!(stats.evaluations, 0);
    let stats = suffix_descent::improve_affected(
        &p,
        &mut solution.routes,
        Instant::now() + Duration::from_millis(100),
        &["other-vehicle".into()],
    );
    assert_eq!(stats.evaluations, 0);
    assert_eq!(solution.routes[0].stops, before);
}

#[test]
fn multi_activity_moves_keep_pickup_precedence_ride_clock_and_fuel_feasible() {
    let (base, _) = fixture();
    let mut value = serde_json::to_value(base).unwrap();
    value["resources"] = json!(["seats"]);
    value["jobs"] = json!([
        {"id":"cargo","initial_load":[1.],"already_onboard":true,"passenger_group":"male","allowed_vehicle_ids":["v"],
         "activities":[{"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":1,"windows":[{"start_s":0.,"end_s":10000.}]}]}]},
        {"id":"rider","passenger_group":"male","allowed_vehicle_ids":["v"],"max_ride_time_s":200.,
         "activities":[{"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":1,"windows":[{"start_s":0.,"end_s":10000.}]}]},
          {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":2,"windows":[{"start_s":0.,"end_s":10000.}]}]}],"precedence":[[0,1]]},
        {"id":"visit","activities":[{"id":"visit","kind":"visit","load_change":[0.],"places":[{"location":6,"windows":[{"start_s":0.,"end_s":10000.}]}]}]}
    ]);
    value["required_job_ids"] = json!(["cargo", "rider", "visit"]);
    value["vehicles"][0]["capacity"] = json!([1.]);
    value["vehicles"][0]["fuel"] =
        json!({"tank_l":10.,"initial_l":10.,"reserve_l":1.,"litres_per_km":0.1});
    value["vehicles"][0]["locked_prefix"] = json!([
        {"job_id":"cargo","activity_id":"drop","place_index":0},
        {"job_id":"rider","activity_id":"pickup","place_index":0},
        {"job_id":"visit","activity_id":"visit","place_index":0},
        {"job_id":"rider","activity_id":"drop","place_index":0}
    ]);
    value["conditions"] = json!([{"kind":"weather","start_s":0.,"end_s":10000.,"duration_multiplier":2.,"fuel_multiplier":1.1}]);
    let mut p: Problem = serde_json::from_value(value).unwrap();
    let mut solution = routeforge::solve(&p).unwrap();
    p.vehicles[0].locked_prefix.truncate(1);
    let before: std::collections::HashSet<_> = solution.routes[0].stops.iter().copied().collect();
    suffix_descent::improve(
        &p,
        &mut solution.routes,
        Instant::now() + Duration::from_millis(100),
    );
    refresh(&mut solution);
    verify(&p, &solution).unwrap();
    assert_eq!(
        solution.routes[0]
            .stops
            .iter()
            .copied()
            .collect::<std::collections::HashSet<_>>(),
        before
    );
    assert_eq!(
        solution.routes[0].stops[0],
        StopRef {
            job: 0,
            activity: 0
        }
    );
    let activities: Vec<_> = solution.routes[0]
        .visits
        .iter()
        .filter(|visit| visit.job_id.as_deref() == Some("rider"))
        .collect();
    assert_eq!(activities[0].activity_id.as_deref(), Some("pickup"));
    assert!(activities[1].service_start_s - activities[0].departure_s <= 200.);
}
