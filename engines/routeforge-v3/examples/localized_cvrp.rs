//! Dedicated localized CVRP challenger, using the standard CLI benchmark shape.
use model::*;
use routeforge::{localized_cvrp, model, savings, schedule, travel};
use std::{
    fs,
    time::{Duration, Instant},
};
fn main() {
    let started = Instant::now();
    let a: Vec<_> = std::env::args().collect();
    let p: Problem = serde_json::from_slice(&fs::read(&a[2]).unwrap()).unwrap();
    if a[1] == "validate" {
        let s: Solution = serde_json::from_slice(&fs::read(&a[3]).unwrap()).unwrap();
        routeforge::verify(&p, &s).unwrap();
        return;
    }
    let deadline = started + Duration::from_millis(p.config.time_limit_ms);
    let mut c = p.clone();
    c.config.max_iterations = 0;
    let savings_seed = if std::env::var("LOCAL_CONSTRUCTOR").is_ok_and(|x| x == "savings") {
        savings::construct(
            &p,
            deadline.min(Instant::now() + Duration::from_millis(p.config.time_limit_ms / 4)),
        )
    } else {
        None
    };
    let mut out = if savings_seed.is_some() {
        let mut e = c.clone();
        e.jobs.clear();
        e.required_job_ids.clear();
        routeforge::solve(&e).unwrap()
    } else {
        routeforge::solve(&c).unwrap()
    };
    if let Some(r) = savings_seed {
        out.routes = r;
    }
    if !out.unassigned.is_empty() {
        fs::write(&a[3], serde_json::to_vec(&out).unwrap()).unwrap();
        return;
    }
    let net = travel::Network::new(&p);
    let mut routes: Vec<_> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(v, x)| {
            out.routes
                .iter()
                .find(|r| r.vehicle_id == x.id)
                .cloned()
                .unwrap_or_else(|| schedule::schedule(&p, &net, v, &[], None).unwrap())
        })
        .collect();
    let initial: f64 = routes.iter().map(|r| r.objective_cost).sum();
    let settings = localized_cvrp::Settings {
        neighbors: std::env::var("LOCAL_WIDTH")
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(12),
        temperature_factor: std::env::var("LOCAL_TEMP")
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(0.8),
        strings: std::env::var("LOCAL_STRINGS").is_ok_and(|x| x == "1"),
        repartition: std::env::var("LOCAL_SPLIT").is_ok_and(|x| x == "1"),
        stronger_strings: std::env::var("LOCAL_STRONG").is_ok_and(|x| x == "1"),
        cycles: std::env::var("LOCAL_CYCLES").is_ok_and(|x| x == "1"),
    };
    let stats = if std::env::var_os("LOCAL_WIDTH").is_none()
        && std::env::var_os("LOCAL_TEMP").is_none()
        && std::env::var_os("LOCAL_STRINGS").is_none()
        && std::env::var_os("LOCAL_SPLIT").is_none()
        && std::env::var_os("LOCAL_STRONG").is_none()
        && std::env::var_os("LOCAL_CYCLES").is_none()
    {
        localized_cvrp::improve(&p, &mut routes, deadline, p.config.seed)
    } else {
        localized_cvrp::improve_with_settings(&p, &mut routes, deadline, p.config.seed, settings)
    };
    assert!(stats.supported, "unsupported localized CVRP problem");
    out.routes = routes.into_iter().filter(|r| !r.stops.is_empty()).collect();
    out.total_distance_m = out.routes.iter().map(|r| r.distance_m).sum();
    out.total_duration_s = out.routes.iter().map(|r| r.duration_s).sum();
    out.total_fuel_used_l = out.routes.iter().map(|r| r.fuel_used_l).sum();
    out.objective_cost = out.routes.iter().map(|r| r.objective_cost).sum();
    out.statistics.elapsed_ms = started.elapsed().as_millis();
    out.statistics.search_elapsed_ms = out.statistics.elapsed_ms;
    out.statistics.workers = 1;
    out.statistics.iterations = stats.iterations;
    out.statistics.candidate_evaluations = stats.candidates;
    out.termination = "experimental_localized_cvrp".into();
    routeforge::verify(&p, &out).unwrap();
    fs::write(&a[3], serde_json::to_vec(&out).unwrap()).unwrap();
    eprintln!(
        "localized initial={initial} final={} settings={settings:?} stats={stats:?}",
        out.objective_cost
    );
}
