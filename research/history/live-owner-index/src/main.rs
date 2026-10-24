//! Offline verified-state extraction and fixed ranking work. Never calls solve.
use live_owner_index::{OwnerIndex, complete_rows, eligible, full_scan};
use routeforge::{ReplanRequest, ReplanResult, model::*, travel::Network, verify_replan};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    time::{Duration, Instant},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    schema: String,
    request_sha256: String,
    result_sha256: String,
    problem: Problem,
    routes: Vec<Route>,
    queries: Vec<usize>,
    query_job_ids: Vec<String>,
    original_jobs: usize,
    residual_jobs: usize,
    residual_activities: usize,
    vehicles: usize,
    scope: String,
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn save(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let bytes = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    file.write_all(&bytes).map_err(|e| e.to_string())?;
    file.write_all(b"\n").map_err(|e| e.to_string())
}
fn extract(request_path: &Path, result_path: &Path, out: &Path) -> Result<(), String> {
    let request_bytes = fs::read(request_path).map_err(|e| e.to_string())?;
    let result_bytes = fs::read(result_path).map_err(|e| e.to_string())?;
    let request: ReplanRequest =
        serde_json::from_slice(&request_bytes).map_err(|e| e.to_string())?;
    let result: ReplanResult = serde_json::from_slice(&result_bytes).map_err(|e| e.to_string())?;
    verify_replan(&request, &result)
        .map_err(|e| format!("original replan verification refused: {e:?}"))?;
    let p = &result.residual_problem;
    let routes =
        complete_rows(p, &result.solution).map_err(|e| format!("route identities: {e:?}"))?;
    let mut ids = std::collections::HashSet::new();
    for missing in &result.solution.unassigned {
        if !ids.insert(missing.job_id.as_str()) {
            return Err("repeated unassigned ID".into());
        }
    }
    let queries: Vec<_> = p
        .jobs
        .iter()
        .enumerate()
        .filter(|(_, j)| ids.contains(j.id.as_str()))
        .map(|(i, _)| i)
        .collect();
    if queries.len() != ids.len() {
        return Err("unknown pending ID".into());
    }
    let fixture=Fixture {schema:"live-owner-ranking-fixture-v1".into(),request_sha256:hash(&request_bytes),result_sha256:hash(&result_bytes),
        problem:p.clone(),routes,query_job_ids:queries.iter().map(|&i|p.jobs[i].id.clone()).collect(),queries,
        original_jobs:request.problem.jobs.len(),residual_jobs:p.jobs.len(),residual_activities:p.jobs.iter().map(|j|j.activities.len()).sum(),vehicles:p.vehicles.len(),
        scope:"All actually unassigned jobs in one independently verified published residual; no actual Search proposal trace or full replan performance claim".into()};
    save(out, &fixture)?;
    println!(
        "{}",
        serde_json::json!({"extracted":true,"queries":fixture.queries.len(),"residual_jobs":fixture.residual_jobs,
        "residual_activities":fixture.residual_activities,"vehicles":fixture.vehicles,"zero_queries":fixture.queries.is_empty()})
    );
    Ok(())
}
fn run(path: &Path, out: &Path) -> Result<(), String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let f: Fixture = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if f.schema != "live-owner-ranking-fixture-v1"
        || f.queries.len() != f.query_job_ids.len()
        || f.routes.len() != f.problem.vehicles.len()
        || f.queries.windows(2).any(|x| x[0] >= x[1])
        || f.queries
            .iter()
            .zip(&f.query_job_ids)
            .any(|(&j, id)| f.problem.jobs.get(j).is_none_or(|job| job.id != *id))
    {
        return Err("fixture binding differs".into());
    }
    f.problem
        .validate()
        .map_err(|e| format!("invalid component problem: {e:?}"))?;
    let start = Instant::now();
    let net = Network::new(&f.problem);
    let eligibility: Vec<_> = f.queries.iter().map(|&j| eligible(&f.problem, j)).collect();
    let common_setup_ns = start.elapsed().as_nanos();
    let guard = Instant::now() + Duration::from_secs(30);
    let start = Instant::now();
    let built = OwnerIndex::new(&f.problem, &f.routes, guard);
    let index_setup_ns = start.elapsed().as_nanos();
    let mut records: Vec<serde_json::Value> = Vec::new();
    let mut all_equal = true;
    match built {
        Err(error) => {
            for (ordinal, (&job, e)) in f.queries.iter().zip(&eligibility).enumerate() {
                let start = Instant::now();
                let full = full_scan(&f.problem, &net, &f.routes, job, e, guard);
                let elapsed = start.elapsed().as_nanos();
                records.push(serde_json::json!({"ordinal":ordinal,"job":job,"job_id":f.query_job_ids[ordinal],"eligible_owners":e.len(),
                    "equal":false,"full_scan_ns":elapsed,"full_scan":full.as_ref().ok(),"full_scan_error":full.as_ref().err().map(|e|format!("{e:?}")),
                    "index":null,"index_error":format!("setup: {error:?}")}));
            }
            save(
                out,
                &serde_json::json!({"schema":"live-owner-ranking-result-v1","fixture_sha256":hash(&bytes),"status":"index_refused",
            "error":format!("{error:?}"),"common_setup_ns":common_setup_ns,"index_setup_ns":index_setup_ns,"records":records}),
            )?;
            return Err("index refused; evidence retained".into());
        }
        Ok(index) => {
            for (ordinal, (&job, e)) in f.queries.iter().zip(&eligibility).enumerate() {
                let run_full = || {
                    let t = Instant::now();
                    let result = full_scan(&f.problem, &net, &f.routes, job, e, guard);
                    (result, t.elapsed().as_nanos())
                };
                let run_index = || {
                    let t = Instant::now();
                    let result = index.rank(job, e, guard);
                    (result, t.elapsed().as_nanos())
                };
                let ((full, full_ns), (indexed, index_ns)) = if ordinal % 2 == 0 {
                    (run_full(), run_index())
                } else {
                    let indexed = run_index();
                    let full = run_full();
                    (full, indexed)
                };
                let equal = match (&full, &indexed) {
                    (Ok(a), Ok(b)) => a.owners == b.owners,
                    _ => false,
                };
                all_equal &= equal;
                records.push(serde_json::json!({"ordinal":ordinal,"job":job,"job_id":f.query_job_ids[ordinal],"eligible_owners":e.len(),
                    "arm_order":if ordinal%2==0{["full_scan","index"]}else{["index","full_scan"]},"equal":equal,
                    "full_scan_ns":full_ns,"index_ns":index_ns,
                    "full_scan":full.as_ref().ok(),"index":indexed.as_ref().ok(),
                    "full_scan_error":full.as_ref().err().map(|e|format!("{e:?}")),"index_error":indexed.as_ref().err().map(|e|format!("{e:?}"))}));
            }
        }
    }
    let status = if f.queries.is_empty() {
        "not_exercised_zero_pending"
    } else if all_equal {
        "equivalent_component_only"
    } else {
        "failed_equivalence"
    };
    let full_scan_total_ns: u128 = records
        .iter()
        .map(|r| u128::from(r["full_scan_ns"].as_u64().unwrap()))
        .sum();
    let index_query_ns: u128 = records
        .iter()
        .map(|r| u128::from(r["index_ns"].as_u64().unwrap()))
        .sum();
    save(
        out,
        &serde_json::json!({"schema":"live-owner-ranking-result-v1","fixture_sha256":hash(&bytes),"status":status,
        "common_setup_ns":common_setup_ns,"index_setup_ns":index_setup_ns,"full_scan_total_ns":full_scan_total_ns,
        "index_total_ns":index_setup_ns+index_query_ns,"queries":f.queries.len(),"records":records,
        "timing_scope":"single calls; cold index setup explicit, no speed/quality/HGS/full-planner claim"}),
    )?;
    if all_equal && !f.queries.is_empty() {
        Ok(())
    } else {
        Err(status.into())
    }
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let result=match args.get(1).map(String::as_str){
        Some("extract") if args.len()==5=>extract(Path::new(&args[2]),Path::new(&args[3]),Path::new(&args[4])),
        Some("run") if args.len()==4=>run(Path::new(&args[2]),Path::new(&args[3])),
        _=>Err("usage: live-owner-index extract REQUEST RESULT FRESH_FIXTURE | run FIXTURE FRESH_RESULT".into()),
    };
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
