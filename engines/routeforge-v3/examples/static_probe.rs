//! Development-only benchmark for the unintegrated segment backend.
pub use routeforge::{model, schedule, spatial, travel};
#[path = "../src/static_search.rs"]
mod static_search;
use model::*;
use std::{
    fs,
    time::{Duration, Instant},
};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(
        args.len(),
        5,
        "static_probe input.json seed.json output.json milliseconds"
    );
    let p: Problem = serde_json::from_slice(&fs::read(&args[1]).unwrap()).unwrap();
    let mut solution: Solution = serde_json::from_slice(&fs::read(&args[2]).unwrap()).unwrap();
    routeforge::verify(&p, &solution).expect("verified seed");
    let net = travel::Network::new(&p);
    let mut routes: Vec<_> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(v, vehicle)| {
            solution
                .routes
                .iter()
                .find(|r| r.vehicle_id == vehicle.id)
                .cloned()
                .unwrap_or_else(|| schedule::schedule(&p, &net, v, &[], None).unwrap())
        })
        .collect();
    let before: f64 = routes.iter().map(|r| r.objective_cost).sum();
    let started = Instant::now();
    let stats = static_search::improve(
        &p,
        &mut routes,
        started + Duration::from_millis(args[4].parse().unwrap()),
    );
    solution.routes = routes.into_iter().filter(|r| !r.stops.is_empty()).collect();
    solution.total_distance_m = solution.routes.iter().map(|r| r.distance_m).sum();
    solution.total_duration_s = solution.routes.iter().map(|r| r.duration_s).sum();
    solution.total_fuel_used_l = solution.routes.iter().map(|r| r.fuel_used_l).sum();
    solution.objective_cost = solution.routes.iter().map(|r| r.objective_cost).sum();
    solution.termination = "experimental_static_segments".into();
    routeforge::verify(&p, &solution).expect("verified result");
    fs::write(&args[3], serde_json::to_vec(&solution).unwrap()).unwrap();
    println!(
        "{}",
        serde_json::json!({"before":before,"after":solution.objective_cost,"distance":solution.total_distance_m,"elapsed_s":started.elapsed().as_secs_f64(),"supported":stats.supported,"evaluations":stats.candidate_evaluations,"accepted":stats.accepted_moves,"perturbations":stats.perturbations,"restarts":stats.restarts,"replay_rejections":stats.replay_rejections,"ruin_attempts":stats.ruin_attempts,"ruin_successes":stats.ruin_successes})
    );
}
