//! Isolated sparse savings seed + default static backend; one total budget.
use routeforge::{model::*, savings};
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
    let seed = savings::construct(
        &p,
        until.min(Instant::now() + Duration::from_millis(p.config.time_limit_ms / 4)),
    );
    let mut construction = p.clone();
    construction.config.max_iterations = 0;
    let used_savings = seed.is_some();
    let mut solution = if let Some(routes) = &seed {
        let mut empty = construction.clone();
        empty.jobs.clear();
        empty.required_job_ids.clear();
        let mut s = routeforge::solve(&empty).unwrap();
        s.routes = routes.clone();
        s
    } else {
        construction.config.time_limit_ms = until
            .saturating_duration_since(Instant::now())
            .as_millis()
            .max(1) as u64;
        routeforge::solve(&construction).unwrap()
    };
    let mut routes = if let Some(routes) = seed {
        routes
    } else {
        let net = routeforge::travel::Network::new(&p);
        p.vehicles
            .iter()
            .enumerate()
            .map(|(v, x)| {
                solution
                    .routes
                    .iter()
                    .find(|r| r.vehicle_id == x.id)
                    .cloned()
                    .unwrap_or_else(|| {
                        routeforge::schedule::schedule(&p, &net, v, &[], None).unwrap()
                    })
            })
            .collect()
    };
    let initial: f64 = routes.iter().map(|r| r.objective_cost).sum();
    let construction_ms = started.elapsed().as_millis();
    let stats = routeforge::static_search::improve(&p, &mut routes, until);
    solution.routes = routes.into_iter().filter(|r| !r.stops.is_empty()).collect();
    solution.total_distance_m = solution.routes.iter().map(|r| r.distance_m).sum();
    solution.total_duration_s = solution.routes.iter().map(|r| r.duration_s).sum();
    solution.total_fuel_used_l = solution.routes.iter().map(|r| r.fuel_used_l).sum();
    solution.objective_cost = solution.routes.iter().map(|r| r.objective_cost).sum();
    solution.statistics.elapsed_ms = started.elapsed().as_millis();
    solution.statistics.search_elapsed_ms = solution.statistics.elapsed_ms;
    solution.statistics.iterations = stats.perturbations + stats.ruin_attempts;
    solution.statistics.candidate_evaluations = stats.candidate_evaluations;
    solution.statistics.workers = 1;
    solution.termination = "experimental_sparse_savings".into();
    routeforge::verify(&p, &solution).unwrap();
    fs::write(&args[3], serde_json::to_vec(&solution).unwrap()).unwrap();
    println!(
        "{}",
        serde_json::json!({"used_savings":used_savings,"initial":initial,"cost":solution.objective_cost,"construction_ms":construction_ms,
        "elapsed_ms":started.elapsed().as_millis(),"candidates":stats.candidate_evaluations,"perturbations":stats.perturbations,"ruin":stats.ruin_attempts})
    );
}
