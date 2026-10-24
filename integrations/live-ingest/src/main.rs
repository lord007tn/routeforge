use routeforge::ReplanRequest;
use routeforge_live_ingest::{
    CompilePolicy, DenseSnapshot, HARD_MAX_INPUT_BYTES, Limits, ObservationEnvelope, compile,
    google,
};
use serde::Deserialize;
use std::io::{self, Read, Write};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IngestInput {
    request: ReplanRequest,
    envelope: ObservationEnvelope,
    snapshot: DenseSnapshot,
    policy: CompilePolicy,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GoogleInput {
    saved: google::SavedGoogleMatrix,
    limits: Limits,
}
fn run() -> Result<(), String> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    if arguments.len() != 1 || !["ingest", "decode-google"].contains(&arguments[0].as_str()) {
        return Err(
            "usage: routeforge-live-ingest <ingest|decode-google> < saved-input.json".into(),
        );
    }
    let mut bytes = Vec::new();
    io::stdin()
        .take((HARD_MAX_INPUT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > HARD_MAX_INPUT_BYTES {
        return Err("input exceeds 64 MiB byte ceiling".into());
    }
    let output = if arguments[0] == "ingest" {
        let input: IngestInput = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        serde_json::to_vec(&compile(
            &input.request,
            &input.envelope,
            &input.snapshot,
            &input.policy,
        )?)
        .map_err(|e| e.to_string())?
    } else {
        let input: GoogleInput = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        serde_json::to_vec(&google::decode(&input.saved, &input.limits)?)
            .map_err(|e| e.to_string())?
    };
    let mut out = io::stdout().lock();
    out.write_all(&output)
        .and_then(|_| out.write_all(b"\n"))
        .map_err(|e| e.to_string())
}
fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(2);
    }
}
