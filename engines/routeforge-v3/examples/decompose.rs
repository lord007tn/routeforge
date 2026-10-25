//! Isolated experiment: independently solve disconnected eligibility components.
//! The production solver and its frozen executable are intentionally unchanged.
use rayon::prelude::*;
use routeforge::{model::*, schedule::compatible, solve, verify};
use serde_json::json;
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    time::Instant,
};

struct Component {
    jobs: Vec<usize>,
    vehicles: Vec<usize>,
}

fn find(parents: &mut [usize], mut vertex: usize) -> usize {
    while parents[vertex] != vertex {
        parents[vertex] = parents[parents[vertex]];
        vertex = parents[vertex];
    }
    vertex
}

fn partition(p: &Problem) -> (Vec<Component>, Vec<usize>) {
    let mut parents: Vec<_> = (0..p.vehicles.len()).collect();
    let eligible: Vec<Vec<_>> = p
        .jobs
        .iter()
        .map(|job| {
            p.vehicles
                .iter()
                .enumerate()
                .filter(|(_, vehicle)| compatible(p, vehicle, job))
                .map(|(vehicle, _)| vehicle)
                .collect()
        })
        .collect();
    for vehicles in &eligible {
        if let Some(&first) = vehicles.first() {
            for &vehicle in vehicles.iter().skip(1) {
                let a = find(&mut parents, first);
                let b = find(&mut parents, vehicle);
                parents[b] = a;
            }
        }
    }
    let mut groups = HashMap::<usize, Component>::new();
    let mut impossible = Vec::new();
    for (job, vehicles) in eligible.iter().enumerate() {
        if let Some(&vehicle) = vehicles.first() {
            let root = find(&mut parents, vehicle);
            groups
                .entry(root)
                .or_insert_with(|| Component {
                    jobs: vec![],
                    vehicles: vec![],
                })
                .jobs
                .push(job);
        } else {
            impossible.push(job);
        }
    }
    for vehicle in 0..p.vehicles.len() {
        let root = find(&mut parents, vehicle);
        if let Some(group) = groups.get_mut(&root) {
            group.vehicles.push(vehicle);
        }
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    groups.sort_by_key(|group| group.vehicles[0]);
    (groups, impossible)
}

fn restrict(ids: &mut Option<Vec<String>>, allowed: &HashSet<&str>) {
    if let Some(ids) = ids {
        ids.retain(|id| allowed.contains(id.as_str()));
    }
}

fn subproblem(p: &Problem, component: &Component, budget_ms: u64) -> Problem {
    let vehicles: Vec<_> = component
        .vehicles
        .iter()
        .map(|&vehicle| p.vehicles[vehicle].clone())
        .collect();
    let ids: HashSet<_> = vehicles.iter().map(|vehicle| vehicle.id.as_str()).collect();
    let mut jobs: Vec<_> = component
        .jobs
        .iter()
        .map(|&job| p.jobs[job].clone())
        .collect();
    for job in &mut jobs {
        restrict(&mut job.allowed_vehicle_ids, &ids);
        job.forbidden_vehicle_ids
            .retain(|id| ids.contains(id.as_str()));
        for activity in &mut job.activities {
            for place in &mut activity.places {
                restrict(&mut place.allowed_vehicle_ids, &ids);
            }
        }
    }
    let job_ids: HashSet<_> = jobs.iter().map(|job| job.id.as_str()).collect();
    let required_job_ids = p
        .required_job_ids
        .iter()
        .filter(|id| job_ids.contains(id.as_str()))
        .cloned()
        .collect();
    let mut fuel_stations = p.fuel_stations.clone();
    for station in &mut fuel_stations {
        restrict(&mut station.allowed_vehicle_ids, &ids);
    }
    fuel_stations.retain(|station| {
        station
            .allowed_vehicle_ids
            .as_ref()
            .is_none_or(|ids| !ids.is_empty())
    });
    let mut config = p.config.clone();
    config.time_limit_ms = budget_ms.max(1);
    config.parallelism = 1;
    // Keep the global large-instance constructor's greedy batch behavior after
    // shrinking below its 2,000-job fast-construction threshold.
    config.regret_batch = 1;
    Problem {
        schema_version: p.schema_version,
        problem_type: p.problem_type,
        locations: p.locations.clone(),
        resources: p.resources.clone(),
        travel: p.travel.clone(),
        vehicles,
        jobs,
        required_job_ids,
        fuel_stations,
        rest_areas: p.rest_areas.clone(),
        conditions: p.conditions.clone(),
        cargo_policy: p.cargo_policy.clone(),
        driver_policy: p.driver_policy.clone(),
        transfers: p.transfers.clone(),
        objective: p.objective.clone(),
        config,
        provenance: p.provenance.clone(),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<_> = env::args().collect();
    if arguments.len() != 4 {
        return Err("usage: decompose problem.json solution.json metadata.json".into());
    }
    let started = Instant::now();
    let p: Problem = serde_json::from_slice(&fs::read(&arguments[1])?)?;
    p.validate().map_err(|errors| errors.join("; "))?;
    if !p.driver_policy.is_empty() || !p.transfers.is_empty() {
        return Err(
            "experimental decomposition does not support coupled drivers or transfers".into(),
        );
    }
    let (components, impossible) = partition(&p);
    if components.len() < 2
        || components.len() > 128
        || components.iter().any(|component| component.jobs.len() < 32)
    {
        return Err(
            "experimental guard requires 2..128 nonempty components, each with at least 32 jobs"
                .into(),
        );
    }
    if matches!(&p.travel, TravelData::Matrix { .. }) && p.locations.len() > 2000 {
        return Err("experimental guard rejects cloning large dense travel matrices".into());
    }
    let workers = p.config.parallelism.min(4);
    let remaining_ms = p
        .config
        .time_limit_ms
        .saturating_sub(started.elapsed().as_millis() as u64);
    let budget_ms = remaining_ms.saturating_mul(workers as u64) / components.len() as u64;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(workers)
        .build()?;
    let results = pool.install(|| components.par_iter().enumerate().map(|(index, component)| {
        let began = Instant::now();
        let derived = subproblem(&p, component, budget_ms);
        let mut solution = solve(&derived)?;
        verify(&derived, &solution)?;
        for route in &mut solution.routes {
            for stop in &mut route.stops { stop.job = component.jobs[stop.job]; }
        }
        let metadata = json!({"component":index,"jobs":component.jobs.len(),"fleet":component.vehicles.len(),
            "search_budget_ms":budget_ms,"wall_ms":began.elapsed().as_millis(),
            "served_jobs":component.jobs.len()-solution.unassigned.len(),"unassigned_priority":solution.unassigned_priority,
            "used_vehicles":solution.routes.len(),"objective_cost":solution.objective_cost,"statistics":solution.statistics});
        Ok::<_, Vec<String>>((solution, metadata))
    }).collect::<Result<Vec<_>, _>>()).map_err(|errors| errors.join("; "))?;
    let mut routes = Vec::new();
    let mut unassigned: Vec<_> = impossible
        .into_iter()
        .map(|job| Unassigned {
            job_id: p.jobs[job].id.clone(),
            code: "no_eligible_vehicle".into(),
            detail: "No compatible vehicle in the original problem.".into(),
        })
        .collect();
    let mut iterations = 0;
    let mut candidate_evaluations = 0;
    let mut metadata = Vec::new();
    for (solution, component_metadata) in results {
        routes.extend(solution.routes);
        unassigned.extend(solution.unassigned);
        iterations += solution.statistics.iterations;
        candidate_evaluations += solution.statistics.candidate_evaluations;
        metadata.push(component_metadata);
    }
    let vehicles: HashMap<_, _> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(index, vehicle)| (vehicle.id.as_str(), index))
        .collect();
    routes.sort_by_key(|route| vehicles[route.vehicle_id.as_str()]);
    let missing: HashSet<_> = unassigned
        .iter()
        .map(|entry| entry.job_id.as_str())
        .collect();
    let required_missing = p
        .required_job_ids
        .iter()
        .any(|id| missing.contains(id.as_str()))
        || p.vehicles
            .iter()
            .flat_map(|vehicle| &vehicle.locked_prefix)
            .any(|activity| missing.contains(activity.job_id.as_str()));
    let unassigned_priority = p
        .jobs
        .iter()
        .filter(|job| missing.contains(job.id.as_str()))
        .map(|job| job.priority)
        .sum();
    let full = unassigned.is_empty();
    let mut solution = Solution {
        schema_version:1,status:if full {"complete_feasible"} else {"partial_feasible"}.into(),
        dispatchable:!required_missing && (full || p.config.allow_partial),termination:"experimental_component_decomposition".into(),
        total_distance_m:routes.iter().map(|route| route.distance_m).sum(),
        total_duration_s:routes.iter().map(|route| route.duration_s).sum(),
        total_fuel_used_l:routes.iter().map(|route| route.fuel_used_l).sum(),
        objective_cost:routes.iter().map(|route| route.objective_cost).sum(),routes,unassigned,unassigned_priority,
        statistics:Statistics {elapsed_ms:0,search_elapsed_ms:started.elapsed().as_millis(),iterations,candidate_evaluations,workers,seed:p.config.seed},
        data:p.provenance.clone(),warnings:vec!["EXPERIMENTAL: disconnected eligibility components independently solved; no fleet-wide shared resources modeled.".into()],
    };
    verify(&p, &solution).map_err(|errors| errors.join("; "))?;
    solution.statistics.elapsed_ms = started.elapsed().as_millis();
    fs::write(&arguments[2], serde_json::to_vec_pretty(&solution)?)?;
    fs::write(
        &arguments[3],
        serde_json::to_vec_pretty(&json!({"workers":workers,"components":components.len(),
        "original_search_budget_ms":p.config.time_limit_ms,"per_component_search_budget_ms":budget_ms,
        "allocated_cpu_budget_ms":budget_ms*components.len() as u64,"component_regret_batch":1,
        "elapsed_ms":started.elapsed().as_millis(),"details":metadata}))?,
    )?;
    Ok(())
}
