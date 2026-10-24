//! Standalone shared-budget experiment; not wired into the default CLI.
use routeforge::{model::*, penalized_population, schedule, travel};
use std::{
    fs,
    time::{Duration, Instant},
};

fn main() {
    let started = Instant::now();
    let args: Vec<_> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("validate") => {
            let p: Problem = serde_json::from_slice(&fs::read(&args[2]).unwrap()).unwrap();
            let s: Solution = serde_json::from_slice(&fs::read(&args[3]).unwrap()).unwrap();
            routeforge::verify(&p, &s).unwrap();
            println!("{{\"valid\":true}}");
        }
        Some("improve") => {
            let p: Problem = serde_json::from_slice(&fs::read(&args[2]).unwrap()).unwrap();
            let hint: Solution = serde_json::from_slice(&fs::read(&args[3]).unwrap()).unwrap();
            let deadline = started + Duration::from_millis(p.config.time_limit_ms);
            let mut construction = p.clone();
            construction.config.parallelism = 1;
            construction.config.max_iterations = 0;
            construction.config.time_limit_ms = p.config.time_limit_ms.min(50);
            let mut solution = routeforge::solve_seeded(&construction, Some(&hint)).unwrap();
            routeforge::verify(&p, &solution).unwrap();
            let construction_ms = started.elapsed().as_millis();
            let net = travel::Network::new(&p);
            let mut routes: Vec<_> = p
                .vehicles
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    solution
                        .routes
                        .iter()
                        .find(|r| r.vehicle_id == v.id)
                        .cloned()
                        .unwrap_or_else(|| schedule::schedule(&p, &net, i, &[], None).unwrap())
                })
                .collect();
            let before = solution.objective_cost;
            let config = penalized_population::PopulationConfig {
                swap_star: true,
                education_ms: args.get(5).map(|s| s.parse().unwrap()).unwrap_or(12),
                bootstrap_ms: args.get(6).map(|s| s.parse().unwrap()).unwrap_or(80),
                ..penalized_population::PopulationConfig::default()
            };
            let stats =
                penalized_population::improve_with_config(&p, &mut routes, deadline, config);
            solution.routes = routes.into_iter().filter(|r| !r.stops.is_empty()).collect();
            solution.total_distance_m = solution.routes.iter().map(|r| r.distance_m).sum();
            solution.total_duration_s = solution.routes.iter().map(|r| r.duration_s).sum();
            solution.total_fuel_used_l = solution.routes.iter().map(|r| r.fuel_used_l).sum();
            solution.objective_cost = solution.routes.iter().map(|r| r.objective_cost).sum();
            solution.termination = "experimental_penalized_population".into();
            solution.statistics.elapsed_ms = started.elapsed().as_millis();
            routeforge::verify(&p, &solution).unwrap();
            fs::write(&args[4], serde_json::to_vec(&solution).unwrap()).unwrap();
            println!(
                "{}",
                serde_json::json!({"before":before,"after":solution.objective_cost,
                "total_ms":started.elapsed().as_millis(),"construction_ms":construction_ms,
                "statistics":stats})
            );
        }
        _ => panic!(
            "penalized_population improve problem.json hint.json result.json [education-ms] [bootstrap-ms]; or validate problem.json result.json"
        ),
    }
}
