//! Compare independently built engines on the exact same saved request bytes.
//! This executable never generates or changes a timed request's observed world.
use routeforge::{
    dynamic::{ReplanRequest, ReplanResult},
    model::*,
    schedule::schedule,
    travel::Network,
    verify, verify_replan,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    time::Instant,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const BACKEND_MS: u64 = 20_000;
const FULL_MS: f64 = 30_000.;

fn fail<T>(message: impl Into<String>) -> Result<T> {
    Err(message.into().into())
}
fn checked<T>(value: std::result::Result<T, Vec<String>>) -> Result<T> {
    value.map_err(|e| e.join("; ").into())
}
fn read<T: DeserializeOwned>(path: impl AsRef<Path>) -> Result<T> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
fn write(path: impl AsRef<Path>, value: &impl Serialize) -> Result<()> {
    let mut writer = BufWriter::with_capacity(1024 * 1024, fs::File::create(path)?);
    serde_json::to_writer(&mut writer, value)?;
    writer.flush()?;
    Ok(())
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn file_hash(path: impl AsRef<Path>) -> Result<String> {
    Ok(hash(&fs::read(path)?))
}

fn canonical_hashes(request: &ReplanRequest) -> Result<(String, String)> {
    let mut value = serde_json::to_value(request)?;
    let full = hash(&serde_json::to_vec(&value)?);
    value
        .as_object_mut()
        .ok_or("request must serialize as an object")?
        .remove("previous_solution");
    Ok((full, hash(&serde_json::to_vec(&value)?)))
}
fn world(request: &ReplanRequest) -> Result<Value> {
    let mut value = serde_json::to_value(request)?;
    value.as_object_mut().unwrap().remove("previous_solution");
    Ok(value)
}
fn check_budget(request: &ReplanRequest) -> Result<()> {
    if request.problem.config.time_limit_ms != BACKEND_MS || request.problem.config.parallelism != 1
    {
        return fail(
            "frozen benchmark requires exact 20000ms backend and one worker; request is never edited",
        );
    }
    Ok(())
}
fn affinity() -> Option<String> {
    fs::read_to_string("/proc/self/status")
        .ok()?
        .lines()
        .find_map(|l| {
            l.strip_prefix("Cpus_allowed_list:")
                .map(|s| s.trim().to_string())
        })
}
fn cpu(hz: f64) -> Option<f64> {
    let stat = fs::read_to_string("/proc/self/stat").ok()?;
    let fields: Vec<_> = stat.rsplit_once(") ")?.1.split_whitespace().collect();
    Some((fields.get(11)?.parse::<f64>().ok()? + fields.get(12)?.parse::<f64>().ok()?) / hz)
}
fn hwm() -> Option<u64> {
    fs::read_to_string("/proc/self/status")
        .ok()?
        .lines()
        .find_map(|l| {
            l.strip_prefix("VmHWM:")
                .and_then(|x| x.split_whitespace().next())
                .and_then(|n| n.parse().ok())
        })
}

fn inventory(p: &Problem) -> Value {
    json!({"jobs":p.jobs.len(),"activity_stops":p.jobs.iter().map(|j|j.activities.len()).sum::<usize>(),
        "vehicles":p.vehicles.len(),"road_or_travel_nodes":p.locations.len(),"resources":p.resources,
        "matrix_travel":matches!(p.travel,TravelData::Matrix{..}),"provenance":p.provenance,
        "required_jobs":p.required_job_ids.len(),"cargo_classes":p.cargo_policy.classes,
        "cargo_incompatibility_pairs":p.cargo_policy.incompatible_pairs.len(),
        "cargo_jobs":p.jobs.iter().filter(|j|j.cargo.is_some()).count(),
        "cargo_time_bounded_jobs":p.jobs.iter().filter(|j|j.cargo_exposure.as_ref().is_some_and(|e|e.max_duration_s.is_some())).count(),
        "cargo_distance_bounded_jobs":p.jobs.iter().filter(|j|j.cargo_exposure.as_ref().is_some_and(|e|e.max_distance_m.is_some())).count(),
        "refrigerated_vehicles":p.vehicles.iter().filter(|v|v.cargo.as_ref().is_some_and(|c|c.temperature_c.is_some())).count(),
        "cargo_nonmix_vehicles":p.vehicles.iter().filter(|v|v.cargo.as_ref().is_some_and(|c|c.no_mixed_classes)).count(),
        "passenger_jobs":p.jobs.iter().filter(|j|j.passenger_group.is_some()).count(),
        "passenger_nonmix_vehicles":p.vehicles.iter().filter(|v|v.no_mixed_passengers).count(),
        "fuel_vehicles":p.vehicles.iter().filter(|v|v.fuel.is_some()).count(),
        "drivers":p.driver_policy.drivers.len(),"driver_assignments":p.driver_policy.assignments.len(),
        "driver_handovers":p.driver_policy.assignments.iter().map(|a|a.handovers.len()).sum::<usize>(),
        "forbidden_driver_periods":p.driver_policy.drivers.iter().map(|d|d.forbidden_windows.len()).sum::<usize>(),
        "synchronized_transfers":p.transfers.len(),
        "jobs_with_owner_allowlist":p.jobs.iter().filter(|j|j.allowed_vehicle_ids.is_some()).count(),
        "jobs_with_owner_forbidlist":p.jobs.iter().filter(|j|!j.forbidden_vehicle_ids.is_empty()).count(),
        "places_with_owner_allowlist":p.jobs.iter().flat_map(|j|&j.activities).flat_map(|a|&a.places).filter(|p|p.allowed_vehicle_ids.is_some()).count(),
        "places_with_service_time":p.jobs.iter().flat_map(|j|&j.activities).flat_map(|a|&a.places).filter(|p|p.service_s>EPS).count(),
        "places_with_multiple_windows":p.jobs.iter().flat_map(|j|&j.activities).flat_map(|a|&a.places).filter(|p|p.windows.len()>1).count(),
        "traffic_bands":p.conditions.iter().filter(|c|c.kind==ConditionKind::Traffic).count(),
        "weather_bands":p.conditions.iter().filter(|c|c.kind==ConditionKind::Weather).count()})
}

fn solution_summary(result: &ReplanResult) -> Value {
    let p = &result.residual_problem;
    let s = &result.solution;
    let unassigned: HashSet<_> = s.unassigned.iter().map(|u| u.job_id.as_str()).collect();
    let missing = p
        .required_job_ids
        .iter()
        .filter(|id| unassigned.contains(id.as_str()))
        .count();
    json!({"status":s.status,"dispatchable":s.dispatchable,"required_jobs":p.required_job_ids.len(),
        "missing_required_jobs":missing,"residual_jobs":p.jobs.len(),
        "assigned_jobs":p.jobs.len().saturating_sub(s.unassigned.len()),"unassigned_jobs":s.unassigned.len(),
        "assigned_activity_stops":s.routes.iter().map(|r|r.stops.len()).sum::<usize>(),
        "residual_activity_stops":p.jobs.iter().map(|j|j.activities.len()).sum::<usize>(),"routes":s.routes.len(),
        "distance_m":s.total_distance_m,"duration_s":s.total_duration_s,"objective_cost":s.objective_cost,
        "fuel_used_l":s.total_fuel_used_l,"iterations":s.statistics.iterations,
        "candidate_evaluations":s.statistics.candidate_evaluations,"search_elapsed_ms":s.statistics.search_elapsed_ms,
        "engine_elapsed_ms":s.statistics.elapsed_ms,"termination":s.termination,
        "driver_handover_visits":s.routes.iter().flat_map(|r|&r.visits).filter(|v|v.kind=="driver_handover").count(),
        "warnings":s.warnings})
}

fn run(input: &Path, output: &Path) -> Result<()> {
    if output.exists() {
        return fail("output already exists; preserve all prior evidence");
    }
    if affinity().as_deref() != Some("4") {
        return fail("timed run must be pinned to exactly Linux CPU4");
    }
    let hz = std::env::var("BENCH_CLK_TCK")
        .map_err(|_| "set BENCH_CLK_TCK=$(getconf CLK_TCK)")?
        .parse::<f64>()?;
    if !hz.is_finite() || hz <= 0. {
        return fail("invalid BENCH_CLK_TCK");
    }
    let executable_sha256 = file_hash("/proc/self/exe")?;
    fs::create_dir_all(output)?;
    let start = Instant::now();
    let cpu_start = cpu(hz).ok_or("Linux process CPU counters unavailable")?;
    let raw = fs::read(input.join("request.json"))?;
    let original_hash = hash(&raw);
    // Copy the exact input bytes; neither hints nor configuration are edited.
    fs::write(output.join("request.json"), &raw)?;
    let request: ReplanRequest = serde_json::from_slice(&raw)?;
    check_budget(&request)?;
    let (canonical_request_sha256, canonical_world_sha256) = canonical_hashes(&request)?;
    let result = checked(routeforge::replan(&request))?;
    write(output.join("result.json"), &result)?;
    let saved_raw = fs::read(output.join("request.json"))?;
    if hash(&saved_raw) != original_hash || file_hash(input.join("request.json"))? != original_hash
    {
        return fail("source or copied request changed during the measured run");
    }
    let saved_request: ReplanRequest = serde_json::from_slice(&saved_raw)?;
    let saved_result: ReplanResult = read(output.join("result.json"))?;
    checked(verify_replan(&saved_request, &saved_result))?;
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.;
    let cpu_seconds = cpu(hz).ok_or("final CPU counters unavailable")? - cpu_start;
    let solution = solution_summary(&result);
    let full_coverage = result.solution.unassigned.is_empty() && result.solution.dispatchable;
    let metrics = json!({"schema_version":1,"source_request_directory":input.display().to_string(),
        "input_original_byte_sha256":original_hash,"request_sha256":file_hash(output.join("request.json"))?,
        "canonical_request_sha256":canonical_request_sha256,"canonical_world_sha256":canonical_world_sha256,
        "result_sha256":file_hash(output.join("result.json"))?,"executable_sha256":executable_sha256,
        "build_revision_label":option_env!("BENCH_BUILD_REVISION").unwrap_or("unrecorded"),
        "build_source_sha256":option_env!("BENCH_BUILD_SOURCE_SHA256").unwrap_or("unrecorded"),
        "hint_present":request.previous_solution.is_some(),"revision":request.revision,"observed_at_s":request.now_s,
        "backend_budget_ms":BACKEND_MS,"full_budget_ms":FULL_MS,"full_elapsed_ms":elapsed_ms,
        "cpu_seconds":cpu_seconds,"linux_clock_ticks_per_second":hz,"cpu_affinity":affinity(),
        "workers":request.problem.config.parallelism,"peak_rss_kib_this_process":hwm(),
        "within_full_budget":elapsed_ms<=FULL_MS,"full_coverage":full_coverage,
        "quality_comparison_qualified":elapsed_ms<=FULL_MS&&full_coverage,
        "independent_saved_pair_replay":true,"physical_replay_violations":0,
        "input_constraints":inventory(&request.problem),"residual_constraints":inventory(&result.residual_problem),
        "observations":{"completed_activities":request.completed.len(),"completed_handovers":request.completed_driver_handovers.len(),
            "onboard_jobs":request.vehicle_states.iter().map(|s|s.onboard.len()).sum::<usize>(),
            "accepted_prefix_activities":request.committed_prefixes.iter().map(|p|p.activities.len()).sum::<usize>()},
        "solution":solution,"timings":result.timings,"audit":result.audit});
    write(output.join("metrics.json"), &metrics)?;
    println!(
        "{}",
        json!({"output":output.display().to_string(),"request_sha256":original_hash,
        "full_elapsed_ms":elapsed_ms,"cpu_seconds":cpu_seconds,"quality_comparison_qualified":elapsed_ms<=FULL_MS&&full_coverage,
        "solution":solution_summary(&result)})
    );
    Ok(())
}

fn replay(output: &Path) -> Result<(ReplanRequest, ReplanResult, Value)> {
    let request: ReplanRequest = read(output.join("request.json"))?;
    let result: ReplanResult = read(output.join("result.json"))?;
    let metrics: Value = read(output.join("metrics.json"))?;
    check_budget(&request)?;
    let (full, common) = canonical_hashes(&request)?;
    if metrics["schema_version"] != 1
        || metrics["backend_budget_ms"] != BACKEND_MS
        || metrics["full_budget_ms"] != FULL_MS
        || metrics["workers"] != 1
        || metrics["cpu_affinity"] != "4"
        || metrics["request_sha256"] != file_hash(output.join("request.json"))?
        || metrics["input_original_byte_sha256"] != metrics["request_sha256"]
        || metrics["result_sha256"] != file_hash(output.join("result.json"))?
        || metrics["canonical_request_sha256"] != full
        || metrics["canonical_world_sha256"] != common
    {
        return fail(
            "saved run hashes, canonical world or registered budgets do not match raw artifacts",
        );
    }
    checked(verify_replan(&request, &result))?;
    if metrics["solution"] != solution_summary(&result)
        || metrics["input_constraints"] != inventory(&request.problem)
        || metrics["residual_constraints"] != inventory(&result.residual_problem)
    {
        return fail("saved solution/constraint metrics do not match independent saved replay");
    }
    let elapsed = metrics["full_elapsed_ms"]
        .as_f64()
        .ok_or("missing full time")?;
    if !elapsed.is_finite()
        || elapsed < 0.
        || metrics["within_full_budget"] != (elapsed <= FULL_MS)
        || metrics["full_coverage"]
            != (result.solution.unassigned.is_empty() && result.solution.dispatchable)
        || metrics["quality_comparison_qualified"]
            != (elapsed <= FULL_MS
                && result.solution.unassigned.is_empty()
                && result.solution.dispatchable)
    {
        return fail("saved qualification flags do not match elapsed time and replayed coverage");
    }
    Ok((request, result, metrics))
}

fn compare(left: &Path, right: &Path) -> Result<()> {
    let (a, ar, am) = replay(left)?;
    let (b, br, bm) = replay(right)?;
    if am["input_original_byte_sha256"] != bm["input_original_byte_sha256"]
        || world(&a)? != world(&b)?
        || serde_json::to_value(&a.previous_solution)?
            != serde_json::to_value(&b.previous_solution)?
    {
        return fail("versions did not receive exact same request bytes, world and hint");
    }
    let qualified =
        am["quality_comparison_qualified"] == true && bm["quality_comparison_qualified"] == true;
    let improvement = (ar.solution.total_distance_m - br.solution.total_distance_m)
        / ar.solution.total_distance_m
        * 100.;
    println!(
        "{}",
        json!({"same_original_request_bytes":true,"same_canonical_world_and_hint":true,
        "qualified_complete_coverage_comparison":qualified,"baseline":left.display().to_string(),"candidate":right.display().to_string(),
        "baseline_binary_sha256":am["executable_sha256"],"candidate_binary_sha256":bm["executable_sha256"],
        "baseline_solution":solution_summary(&ar),"candidate_solution":solution_summary(&br),
        "baseline_full_elapsed_ms":am["full_elapsed_ms"],"candidate_full_elapsed_ms":bm["full_elapsed_ms"],
        "distance_improvement_percent":if qualified&&improvement.is_finite(){Some(improvement)}else{None},
        "independent_timing_validation_required":"root supervisor receipts must bind saved process counters"})
    );
    Ok(())
}

/// Construct a saved rich witness without optimization. This command is outside
/// timed comparisons; Python scenario builders may simulate its emitted visits.
fn witness(fixture: &Path, output: &Path) -> Result<()> {
    if output.exists() {
        return fail("witness output already exists");
    }
    let p: Problem = read(fixture.join("problem.json"))?;
    checked(p.validate())?;
    let verification_path = fixture.join("verification-problem.json");
    let verification_problem: Option<Problem> = if verification_path.exists() {
        let original: Problem = read(&verification_path)?;
        checked(original.validate())?;
        Some(original)
    } else {
        None
    };
    let seed: Value = read(fixture.join("seed-order.json"))?;
    let jobs: HashMap<_, _> = p
        .jobs
        .iter()
        .enumerate()
        .map(|(j, x)| (x.id.as_str(), j))
        .collect();
    let vehicles: HashMap<_, _> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(v, x)| (x.id.as_str(), v))
        .collect();
    let net = Network::new(&p);
    let mut routes = vec![];
    for row in seed["routes"]
        .as_array()
        .ok_or("seed-order.routes array required")?
    {
        let id = row["vehicle_id"]
            .as_str()
            .ok_or("seed vehicle ID required")?;
        let v = *vehicles.get(id).ok_or("unknown seed vehicle")?;
        let mut stops = vec![];
        for item in row["stops"].as_array().ok_or("seed stops required")? {
            let id = item["job_id"].as_str().ok_or("seed job ID required")?;
            let job = *jobs.get(id).ok_or("unknown seed job")?;
            let activity = p.jobs[job]
                .activities
                .iter()
                .position(|a| Some(a.id.as_str()) == item["activity_id"].as_str())
                .ok_or("unknown seed activity")?;
            stops.push(StopRef { job, activity });
        }
        if !stops.is_empty() {
            routes.push(
                schedule(&p, &net, v, &stops, None)
                    .map_err(|f| format!("seed vehicle {id}: {} {}", f.code, f.detail))?,
            );
        }
    }
    let solution = Solution {
        schema_version: 1,
        status: "complete_feasible".into(),
        dispatchable: true,
        termination: "constructed_scenario_witness_no_optimization".into(),
        total_distance_m: routes.iter().map(|r| r.distance_m).sum(),
        total_duration_s: routes.iter().map(|r| r.duration_s).sum(),
        total_fuel_used_l: routes.iter().map(|r| r.fuel_used_l).sum(),
        objective_cost: routes.iter().map(|r| r.objective_cost).sum(),
        routes,
        unassigned: vec![],
        unassigned_priority: 0,
        statistics: Statistics::default(),
        data: p.provenance.clone(),
        warnings: vec![
            "Constructed feasibility witness; no optimization or external execution evidence."
                .into(),
        ],
    };
    checked(verify(&p, &solution))?;
    if let Some(original) = &verification_problem {
        checked(verify(original, &solution))?;
    }
    if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    write(output, &solution)?;
    let saved: Solution = read(output)?;
    checked(verify(&p, &saved))?;
    if let Some(original) = &verification_problem {
        checked(verify(original, &saved))?;
    }
    println!(
        "{}",
        json!({"witness_saved_and_replayed":true,"output":output.display().to_string(),
        "solution_sha256":file_hash(output)?,"problem_sha256":file_hash(fixture.join("problem.json"))?,
        "seed_order_sha256":file_hash(fixture.join("seed-order.json"))?,"optimization":false,
        "original_verification_problem_sha256":if verification_problem.is_some(){Some(file_hash(&verification_path)?)}else{None},
        "activity_stops":solution.routes.iter().map(|r|r.stops.len()).sum::<usize>()})
    );
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("identity") {
        println!(
            "{}",
            json!({
                "executable_sha256":file_hash("/proc/self/exe")?,
                "build_source_sha256":option_env!("BENCH_BUILD_SOURCE_SHA256").unwrap_or("unrecorded"),
                "build_revision_label":option_env!("BENCH_BUILD_REVISION").unwrap_or("unrecorded"),
                "optimizer_executed":false
            })
        );
        return Ok(());
    }
    if args.len() < 3 {
        return fail(
            "usage: frozen-request-benchmark identity | run REQUESTDIR OUTPUT | replay OUTPUT | compare BASELINE CANDIDATE | witness FIXTURE OUTPUT.json",
        );
    }
    let first = PathBuf::from(&args[2]);
    if args[1] == "replay" {
        let (_, _, m) = replay(&first)?;
        println!(
            "{}",
            json!({"fresh_process_saved_replay":true,"request_sha256":m["request_sha256"],"quality_comparison_qualified":m["quality_comparison_qualified"]})
        );
        return Ok(());
    }
    let second = PathBuf::from(args.get(3).ok_or("second path required")?);
    match args[1].as_str() {
        "compare" => compare(&first, &second),
        "witness" => witness(&first, &second),
        "run" => {
            let output_preexisted = second.exists();
            let result = run(&first, &second);
            if let Err(error) = &result
                && !output_preexisted
                && second.exists()
            {
                let _ = write(
                    second.join("failure.json"),
                    &json!({"error":error.to_string(),"partial_artifacts_preserved":true}),
                );
            }
            result
        }
        _ => fail("unknown command"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn request() -> ReplanRequest {
        serde_json::from_value(json!({"revision":2,"previous_revision":1,"now_s":0.,"problem":{
            "locations":["depot"],"resources":["kg"],"travel":{"kind":"matrix","distances_m":[[0.]],"durations_s":[[0.]]},
            "vehicles":[{"id":"v","start":0,"end":0,"capacity":[1.],"shift":{"start_s":0.,"end_s":100.}}],"jobs":[],
            "config":{"time_limit_ms":20000,"parallelism":1}},"vehicle_states":[{"vehicle_id":"v","location":0,"available_from_s":0.,"fuel_l":null,"route_started_at_s":null}]
        })).unwrap()
    }
    #[test]
    fn canonical_world_binds_observed_capacity_clock_and_conditions() {
        let a = request();
        let base = canonical_hashes(&a).unwrap().1;
        let mut b = a.clone();
        b.now_s = 1.;
        assert_ne!(base, canonical_hashes(&b).unwrap().1);
        b = a.clone();
        b.problem.vehicles[0].capacity[0] = 2.;
        assert_ne!(base, canonical_hashes(&b).unwrap().1);
        b = a.clone();
        b.problem.conditions.push(Condition {
            kind: ConditionKind::Traffic,
            start_s: 0.,
            end_s: 50.,
            arc: None,
            duration_multiplier: 2.,
            fuel_multiplier: 1.,
            closed: false,
            source: Some("test".into()),
        });
        assert_ne!(base, canonical_hashes(&b).unwrap().1);
    }
    #[test]
    fn changing_hint_preserves_only_common_world_hash() {
        let mut a = request();
        let original = canonical_hashes(&a).unwrap();
        a.previous_solution = Some(Solution {
            schema_version: 1,
            status: "complete_feasible".into(),
            dispatchable: true,
            termination: "test".into(),
            routes: vec![],
            unassigned: vec![],
            total_distance_m: 0.,
            total_duration_s: 0.,
            total_fuel_used_l: 0.,
            objective_cost: 0.,
            unassigned_priority: 0,
            statistics: Statistics::default(),
            data: Provenance::default(),
            warnings: vec![],
        });
        let changed = canonical_hashes(&a).unwrap();
        assert_ne!(original.0, changed.0);
        assert_eq!(original.1, changed.1);
    }
    #[test]
    fn altered_budget_or_worker_count_is_rejected_without_normalization() {
        let mut a = request();
        check_budget(&a).unwrap();
        a.problem.config.time_limit_ms = 19999;
        assert!(check_budget(&a).is_err());
        a = request();
        a.problem.config.parallelism = 2;
        assert!(check_budget(&a).is_err());
    }
}
