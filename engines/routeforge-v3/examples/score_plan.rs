//! Score another solver's routes against the full RouteForge problem.
//!
//! usage: score_plan PROBLEM.json PLAN.json
//!
//! PLAN.json lists stop sequences per vehicle:
//! `{"routes": [{"vehicle_id": "van-0", "stops": [{"job": 3, "activity": 0}, ...]}]}`.
//! Each route is checked for vehicle eligibility, then timed by both of
//! RouteForge's timers: the exact scheduler with its widest beam and
//! pickup-delay repair for ride limits, and the fleet kernel's replay (waiting
//! allowed, so a sequence is never failed for the other solver's clock). A
//! timing counts only if the independent verifier accepts the route alone. Prints a JSON report: per route, feasible or the first failure;
//! and totals. A failed timing is a bounded search result, not a proof.
use routeforge::{
    model::*,
    schedule::{compatible, schedule_with_ride_repair},
    solver::{RouteTimer, vehicle_eligibility},
    travel::Network,
    verify,
};
use serde::Deserialize;
use serde_json::json;
use std::collections::{BTreeMap, HashSet};

#[derive(Deserialize)]
struct Plan {
    routes: Vec<PlanRoute>,
}
#[derive(Deserialize)]
struct PlanRoute {
    vehicle_id: String,
    stops: Vec<StopRef>,
    /// Multi-trip plans: reload before these stop indices.
    #[serde(default)]
    reload_before: Vec<usize>,
}

/// Jobs kept when an infeasible route drops its violating work: walk the jobs
/// in visiting order and keep each one only if the kept sequence still times
/// and verifies. Greedy, so a lower bound on what the route could serve.
fn salvage(
    p: &Problem,
    net: &Network<'_>,
    timer: &mut Option<RouteTimer<'_>>,
    v: usize,
    stops: &[StopRef],
    jobs: &[usize],
) -> (usize, f64) {
    let mut kept: Vec<usize> = Vec::new();
    let mut km = 0.;
    for &j in jobs {
        if !compatible(p, &p.vehicles[v], &p.jobs[j]) {
            continue;
        }
        kept.push(j);
        let seq: Vec<StopRef> = stops
            .iter()
            .copied()
            .filter(|s| kept.contains(&s.job))
            .collect();
        match timed(p, net, timer, v, &seq, &[]) {
            Ok(route) => km = route.distance_m / 1000.,
            Err(_) => {
                kept.pop();
            }
        }
    }
    (kept.len(), km)
}

/// A verified timing of `stops` by either timer, or the first failure.
fn timed(
    p: &Problem,
    net: &Network<'_>,
    timer: &mut Option<RouteTimer<'_>>,
    v: usize,
    stops: &[StopRef],
    reload_before: &[usize],
) -> Result<Route, String> {
    let failure = match schedule_with_ride_repair(p, net, v, stops, None) {
        Ok(route) => match verify(p, &alone(p, &route)) {
            Ok(()) => return Ok(route),
            Err(errors) => format!("verify: {}", errors[0]),
        },
        Err(f) => f.code.to_string(),
    };
    // The plan's own reload points when it has them, else the kernel's split.
    let kernel = |t: &mut RouteTimer<'_>| {
        if reload_before.is_empty() {
            t.time(v, stops)
        } else {
            t.time_trips(v, stops, reload_before)
        }
    };
    if let Some(route) = timer.as_mut().and_then(kernel) {
        if verify(p, &alone(p, &route)).is_ok() {
            return Ok(route);
        }
    }
    // The exact scheduler cannot model reloads or rest areas: report the
    // kernel replay's cause for such routes.
    if p.vehicles[v].reload.is_some() || !p.rest_areas.is_empty() {
        if let Some(code) = timer
            .as_mut()
            .and_then(|t| t.failure(v, stops, reload_before))
        {
            return Err(code.to_string());
        }
    }
    Err(failure)
}

fn alone(p: &Problem, route: &Route) -> Solution {
    let served: HashSet<usize> = route.stops.iter().map(|s| s.job).collect();
    let unassigned: Vec<Unassigned> = (0..p.jobs.len())
        .filter(|j| !served.contains(j))
        .map(|j| Unassigned {
            job_id: p.jobs[j].id.clone(),
            code: "scored_elsewhere".into(),
            detail: String::new(),
        })
        .collect();
    let priority: u64 = (0..p.jobs.len())
        .filter(|j| !served.contains(j))
        .map(|j| p.jobs[j].priority)
        .sum();
    let full = unassigned.is_empty();
    let required = p.required_job_ids.iter().all(|id| {
        p.jobs
            .iter()
            .position(|j| &j.id == id)
            .is_some_and(|j| served.contains(&j))
    });
    serde_json::from_value(json!({
        "schema_version": 1,
        "status": if full { "complete_feasible" } else { "partial_feasible" },
        "dispatchable": (full || p.config.allow_partial) && required,
        "termination": "scored",
        "routes": [route],
        "unassigned": unassigned,
        "total_distance_m": route.distance_m,
        "total_duration_s": route.duration_s,
        "total_fuel_used_l": route.fuel_used_l,
        "objective_cost": route.objective_cost,
        "unassigned_priority": priority,
        "statistics": {"elapsed_ms": 0, "search_elapsed_ms": 0, "iterations": 0,
                       "candidate_evaluations": 0, "workers": 0, "seed": 0},
        "data": {},
        "warnings": [],
    }))
    .expect("solution shape")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut p: Problem =
        serde_json::from_str(&std::fs::read_to_string(&args[1]).expect("problem")).expect("parse");
    // The widest timing search the model allows, so that a sequence is failed
    // only when no schedule is found, not because a narrow beam missed one.
    p.config.schedule_beam = 128;
    p.config.fuel_station_candidates = p.fuel_stations.len().max(1);
    p.config.max_refuel_hops = 4;
    let plan: Plan =
        serde_json::from_str(&std::fs::read_to_string(&args[2]).expect("plan")).expect("plan json");
    let net = Network::new(&p);
    let eligible = vehicle_eligibility(&p);
    let mut timer = RouteTimer::new(&p, &eligible);
    let mut reports = Vec::new();
    let mut causes: BTreeMap<String, usize> = BTreeMap::new();
    let mut seen = HashSet::new();
    let (mut served, mut feasible_jobs, mut feasible_routes, mut km) = (0, 0, 0, 0.);
    // Executable routes priced by the problem's objective at each vehicle's rates.
    let mut cost = 0.;
    let (mut salvaged, mut salvaged_km) = (0, 0.);
    for r in plan.routes.iter().filter(|r| !r.stops.is_empty()) {
        let Some(v) = p.vehicles.iter().position(|x| x.id == r.vehicle_id) else {
            *causes.entry("unknown_vehicle".into()).or_default() += 1;
            continue;
        };
        let jobs: Vec<usize> = {
            let mut out = Vec::new();
            for s in &r.stops {
                if !out.contains(&s.job) {
                    out.push(s.job);
                }
            }
            out
        };
        served += jobs.len();
        let duplicate = jobs.iter().any(|j| !seen.insert(*j));
        let failure = if duplicate {
            Some("duplicate_job".to_string())
        } else if let Some(j) = jobs
            .iter()
            .find(|&&j| !compatible(&p, &p.vehicles[v], &p.jobs[j]))
        {
            Some(format!(
                "eligibility ({})",
                p.jobs[*j].id.split('-').next().unwrap_or("")
            ))
        } else {
            match timed(&p, &net, &mut timer, v, &r.stops, &r.reload_before) {
                Ok(route) => {
                    km += route.distance_m / 1000.;
                    cost += route.objective_cost;
                    None
                }
                Err(failure) => Some(failure),
            }
        };
        match &failure {
            None => {
                feasible_routes += 1;
                feasible_jobs += jobs.len();
                salvaged += jobs.len();
            }
            Some(code) => {
                *causes.entry(code.clone()).or_default() += 1;
                if !duplicate {
                    let (n, k) = salvage(&p, &net, &mut timer, v, &r.stops, &jobs);
                    salvaged += n;
                    salvaged_km += k;
                }
            }
        }
        reports.push(json!({"vehicle_id": r.vehicle_id, "jobs": jobs.len(), "failure": failure}));
    }
    let routes = reports.len();
    println!(
        "{}",
        json!({
            "jobs": p.jobs.len(),
            "assigned_jobs": served,
            "routes": routes,
            "feasible_routes": feasible_routes,
            "infeasible_routes": routes - feasible_routes,
            "jobs_on_feasible_routes": feasible_jobs,
            "feasible_km": (km * 10.).round() / 10.,
            "feasible_cost": (cost * 10.).round() / 10.,
            "jobs_after_dropping_violations": salvaged,
            "km_after_dropping_violations": ((km + salvaged_km) * 10.).round() / 10.,
            "failures": causes,
            "per_route": reports,
        })
    );
}
