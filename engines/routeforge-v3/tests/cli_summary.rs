use serde_json::json;
use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn summary_is_emitted_only_after_physical_replay_and_counts_activities() {
    let directory = std::env::temp_dir().join(format!(
        "routeforge-summary-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&directory).unwrap();
    let input = directory.join("input.json");
    let output = directory.join("plan.json");
    fs::write(&input,serde_json::to_vec(&json!({"locations":["depot","one","two"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.],[2.,0.]],"speed_mps":1.},
        "vehicles":[{"id":"truck","start":0,"end":0,"capacity":[2.],"shift":{"start_s":0.,"end_s":100.}}],
        "required_job_ids":["a","b"],
        "jobs":[{"id":"a","initial_load":[1.],"activities":[{"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":1,"service_s":1.,"windows":[{"start_s":0.,"end_s":100.}]}]}]},
            {"id":"b","initial_load":[1.],"activities":[{"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":2,"service_s":1.,"windows":[{"start_s":0.,"end_s":100.}]}]}]}]
    })).unwrap()).unwrap();
    let binary = env!("CARGO_BIN_EXE_routeforge");
    let solve = Command::new(binary)
        .args(["solve"])
        .arg(&input)
        .arg(&output)
        .output()
        .unwrap();
    assert!(
        solve.status.success(),
        "{}",
        String::from_utf8_lossy(&solve.stderr)
    );
    let replay = Command::new(binary)
        .arg("validate-summary")
        .arg(&input)
        .arg(&output)
        .output()
        .unwrap();
    assert!(
        replay.status.success(),
        "{}",
        String::from_utf8_lossy(&replay.stderr)
    );
    let summary: serde_json::Value = serde_json::from_slice(&replay.stdout).unwrap();
    assert_eq!(summary["valid"], true);
    assert_eq!(summary["served_jobs"], 2);
    assert_eq!(summary["served_activities"], 2);
    assert_eq!(summary["unassigned"], 0);
    assert_eq!(summary["used_trucks"], 1);
    assert_eq!(summary["distance_m"], 4.);
    assert_eq!(summary["duration_s"], 6.);
    let mut plan: serde_json::Value = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
    plan["routes"][0]["visits"][1]["load_after"] = json!([100.]);
    fs::write(&output, serde_json::to_vec(&plan).unwrap()).unwrap();
    let invalid = Command::new(binary)
        .arg("validate-summary")
        .arg(&input)
        .arg(&output)
        .output()
        .unwrap();
    assert!(!invalid.status.success());
    assert!(invalid.stdout.is_empty());
    let root = std::env::temp_dir().canonicalize().unwrap();
    assert!(directory.canonicalize().unwrap().starts_with(root));
    fs::remove_dir_all(directory).unwrap();
}
