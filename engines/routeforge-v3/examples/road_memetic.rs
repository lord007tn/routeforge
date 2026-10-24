//! Isolated directed road-CVRP backend, one inclusive wall budget.
use routeforge::{model::*, road_memetic, schedule, travel};
use std::{
    fs,
    time::{Duration, Instant},
};
fn main() {
    let started = Instant::now();
    let args: Vec<_> = std::env::args().collect();
    let p: Problem = serde_json::from_slice(&fs::read(&args[2]).unwrap()).unwrap();
    if args[1] == "validate" {
        let s: Solution = serde_json::from_slice(&fs::read(&args[3]).unwrap()).unwrap();
        routeforge::verify(&p, &s).unwrap();
        return;
    }
    let until = started + Duration::from_millis(p.config.time_limit_ms);
    let mut construction = p.clone();
    construction.config.max_iterations = 0;
    construction.config.time_limit_ms = until
        .saturating_duration_since(Instant::now())
        .as_millis()
        .max(1) as u64;
    let mut solution = routeforge::solve(&construction).unwrap();
    let net = travel::Network::new(&p);
    let mut routes: Vec<_> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(v, x)| {
            solution
                .routes
                .iter()
                .find(|r| r.vehicle_id == x.id)
                .cloned()
                .unwrap_or_else(|| schedule::schedule(&p, &net, v, &[], None).unwrap())
        })
        .collect();
    let mut cfg = road_memetic::Config::default();
    if let Ok(x) = std::env::var("ROAD_NEIGHBOURS") {
        cfg.neighbours = x.parse().unwrap();
    }
    if let Ok(x) = std::env::var("ROAD_PENALTY") {
        cfg.penalty_scale = x.parse().unwrap();
    }
    if std::env::var("ROAD_STAR").as_deref() == Ok("0") {
        cfg.swap_star = false;
    }
    if std::env::var("ROAD_CROSSOVER").as_deref() == Ok("0") {
        cfg.crossover = false;
    }
    if std::env::var("ROAD_LATE").as_deref() == Ok("1") {
        cfg.late_acceptance = true;
    }
    let stats = road_memetic::improve(&p, &mut routes, until, p.config.seed, cfg);
    solution.routes = routes.into_iter().filter(|r| !r.stops.is_empty()).collect();
    solution.total_distance_m = solution.routes.iter().map(|r| r.distance_m).sum();
    solution.total_duration_s = solution.routes.iter().map(|r| r.duration_s).sum();
    solution.total_fuel_used_l = solution.routes.iter().map(|r| r.fuel_used_l).sum();
    solution.objective_cost = solution.routes.iter().map(|r| r.objective_cost).sum();
    solution.statistics.elapsed_ms = started.elapsed().as_millis();
    solution.statistics.search_elapsed_ms = solution.statistics.elapsed_ms;
    solution.statistics.iterations = stats.offspring;
    solution.statistics.candidate_evaluations = stats.evaluations;
    solution.statistics.workers = 1;
    solution.termination = "experimental_directed_road_memetic".into();
    routeforge::verify(&p, &solution).unwrap();
    fs::write(&args[3], serde_json::to_vec(&solution).unwrap()).unwrap();
    eprintln!(
        "{}",
        serde_json::json!({"road_config":cfg,"road_statistics":stats})
    );
}
