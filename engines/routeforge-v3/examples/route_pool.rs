//! Isolated exact-route/column-pool experiment; all phases share one budget.
use routeforge::{model::*, schedule::schedule, travel::Network};
use std::{
    fs,
    time::{Duration, Instant},
};

fn main() {
    let started = Instant::now();
    let args: Vec<_> = std::env::args().collect();
    assert!(
        args.len() == 4 || args.len() == 5,
        "route_pool solve|improve input.json [hint.json] output.json"
    );
    let p: Problem = serde_json::from_slice(&fs::read(&args[2]).unwrap()).unwrap();
    if args[1] == "validate" {
        let s: Solution = serde_json::from_slice(&fs::read(&args[3]).unwrap()).unwrap();
        routeforge::verify(&p, &s).unwrap();
        println!("{{\"valid\":true}}");
        return;
    }
    let until = started + Duration::from_millis(p.config.time_limit_ms);
    let mut constructor = p.clone();
    constructor.config.max_iterations = 0;
    constructor.config.time_limit_ms = constructor.config.time_limit_ms.min(500);
    let mut solution = if args[1] == "improve" {
        let hint: Solution = serde_json::from_slice(&fs::read(&args[3]).unwrap()).unwrap();
        routeforge::solve_seeded(&constructor, Some(&hint)).unwrap()
    } else {
        routeforge::solve(&constructor).unwrap()
    };
    let net = Network::new(&p);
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
                .unwrap_or_else(|| schedule(&p, &net, v, &[], None).unwrap())
        })
        .collect();
    let before = solution.objective_cost;
    let stats = routeforge::route_pool::improve(&p, &mut routes, until);
    solution.routes = routes.into_iter().filter(|r| !r.stops.is_empty()).collect();
    solution.total_distance_m = solution.routes.iter().map(|r| r.distance_m).sum();
    solution.total_duration_s = solution.routes.iter().map(|r| r.duration_s).sum();
    solution.total_fuel_used_l = solution.routes.iter().map(|r| r.fuel_used_l).sum();
    solution.objective_cost = solution.routes.iter().map(|r| r.objective_cost).sum();
    solution.termination = "experimental_route_pool".into();
    routeforge::verify(&p, &solution).unwrap();
    fs::write(args.last().unwrap(), serde_json::to_vec(&solution).unwrap()).unwrap();
    println!(
        "{}",
        serde_json::json!({"before":before,"after":solution.objective_cost,"wall_s":started.elapsed().as_secs_f64(),
        "supported":stats.supported,"dp_calls":stats.dp_calls,"labels":stats.dp_labels,"cache_hits":stats.cache_hits,
        "exact_routes":stats.exact_routes,"aborted_routes":stats.aborted_routes,"accepted":stats.accepted_moves,
        "perturbations":stats.perturbations,"pool_nodes":stats.pool_nodes,"pool_improvements":stats.pool_improvements,
        "assignment_improvements":stats.assignment_improvements,"diverse_restarts":stats.diverse_restarts,
        "cyclic_improvements":stats.cyclic_improvements})
    );
}
