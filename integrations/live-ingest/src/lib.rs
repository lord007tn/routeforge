//! Saved observations to the existing transactional session protocol; no solver or HTTP client.
pub mod google;

use routeforge::{
    ReplanRequest,
    dynamic::VehicleState,
    model::{ConditionKind, TravelData},
    session::Command,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::{self, Write};

pub type Result<T> = std::result::Result<T, String>;
pub const HARD_MAX_DENSE_PAIRS: usize = 1_000_000;
pub const HARD_MAX_INPUT_BYTES: usize = 64 * 1024 * 1024;

struct HashWriter(Sha256);
impl Write for HashWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.update(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Hashes this crate's serialized typed value. This is content integrity, not authentication.
pub fn content_hash<T: Serialize + ?Sized>(value: &T) -> Result<String> {
    let mut writer = HashWriter(Sha256::new());
    serde_json::to_writer(&mut writer, value).map_err(|e| e.to_string())?;
    Ok(format!("{:x}", writer.0.finalize()))
}
pub fn bytes_hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn valid_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}
pub(crate) fn check_document_sizes(lengths: impl IntoIterator<Item = usize>) -> Result<()> {
    let total = lengths
        .into_iter()
        .try_fold(0_usize, |total, len| total.checked_add(len))
        .ok_or("source document size overflow")?;
    if total > HARD_MAX_INPUT_BYTES {
        return Err("source documents exceed aggregate 64 MiB byte ceiling".into());
    }
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub max_dense_pairs: usize,
    pub max_snapshot_age_ms: u64,
    pub max_observation_age_ms: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            max_dense_pairs: HARD_MAX_DENSE_PAIRS,
            max_snapshot_age_ms: 300_000,
            max_observation_age_ms: 30_000,
        }
    }
}
pub fn check_dense_size(n: usize, limits: &Limits) -> Result<usize> {
    if limits.max_dense_pairs == 0 || limits.max_dense_pairs > HARD_MAX_DENSE_PAIRS {
        return Err("dense pair limit must be in 1..=1000000".into());
    }
    let count = n.checked_mul(n).ok_or("dense pair count overflow")?;
    if n == 0 || count > limits.max_dense_pairs {
        return Err("dense matrix exceeds explicit pair ceiling; use a sparse travel oracle outside this boundary".into());
    }
    Ok(count)
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TravelSemantics {
    Baseline,
    TrafficInclusive,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SnapshotMetadata {
    pub provider: String,
    pub snapshot_id: String,
    pub captured_at_unix_ms: u64,
    pub valid_from_unix_ms: u64,
    pub valid_until_unix_ms: u64,
    /// SHA256 of serialized ordered `Problem.locations`, not a set.
    pub location_registry_sha256: String,
    pub semantics: TravelSemantics,
    pub units: MatrixUnits,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum MatrixUnits {
    #[serde(rename = "metres_seconds")]
    MetresSeconds,
}

/// Unknown has an explicit representation so that it cannot be silently mapped to unreachable.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum ArcState {
    Reachable { distance_m: f64, duration_s: f64 },
    Unreachable,
    Unknown { reason: String },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectedPair {
    pub origin: usize,
    pub destination: usize,
    pub value: ArcState,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceDocument {
    pub sha256: String,
    pub content: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DenseSnapshot {
    pub metadata: SnapshotMetadata,
    pub location_count: usize,
    pub pairs: Vec<DirectedPair>,
    /// Exact saved provider bytes when present. Host canonical snapshots may have no documents.
    pub source_documents: Vec<SourceDocument>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VehicleEvidence {
    pub vehicle_id: String,
    pub revision: u64,
    pub observed_at_unix_ms: u64,
    pub source_system: String,
    pub source_snapshot_sha256: String,
    /// Full VehicleState hash. A GPS position is only its explicit oracle node.
    pub state_sha256: String,
    /// Capacity vector at this revision; the boundary does not infer available capacity.
    pub capacity_sha256: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConditionEvidence {
    pub condition_index: usize,
    pub condition_sha256: String,
    pub source_snapshot_sha256: String,
    pub captured_at_unix_ms: u64,
    pub valid_from_unix_ms: u64,
    pub valid_until_unix_ms: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObservationEnvelope {
    pub schema_version: u32,
    pub event_id: String,
    pub revision: u64,
    pub base_revision: u64,
    /// Milliseconds since Unix epoch corresponding to route time 0 seconds.
    pub time_origin_unix_ms: u64,
    pub observed_at_unix_ms: u64,
    pub location_registry_sha256: String,
    pub snapshot_sha256: String,
    pub vehicles: Vec<VehicleEvidence>,
    pub conditions: Vec<ConditionEvidence>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompilePolicy {
    /// Supplied from the owning host's trusted clock, never copied from provider metadata.
    pub now_unix_ms: u64,
    pub limits: Limits,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestBody {
    pub schema_version: u32,
    pub event_id: String,
    pub base_revision: u64,
    pub revision: u64,
    pub checked_at_unix_ms: u64,
    pub request_sha256: String,
    pub envelope_sha256: String,
    pub snapshot_sha256: String,
    pub command_sha256: String,
    pub ordered_location_registry_sha256: String,
    pub matrix_semantics: TravelSemantics,
    pub directed_pairs: usize,
    pub unreachable_pairs: usize,
    pub source_document_sha256: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub body: ManifestBody,
    pub content_sha256: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompiledObservation {
    pub command: Command,
    pub manifest: Manifest,
}

fn route_time_ms(origin: u64, seconds: f64) -> Result<u64> {
    let millis = seconds * 1000.;
    // Integers above 2^53 lose exact representation. Inputs are millisecond-aligned by contract.
    if !millis.is_finite()
        || !(0. ..=9_007_199_254_740_991.).contains(&millis)
        || (millis - millis.round()).abs() > 0.000_001
    {
        return Err("route times must be finite nonnegative millisecond-aligned seconds".into());
    }
    origin
        .checked_add(millis.round() as u64)
        .ok_or_else(|| "time origin overflow".into())
}
fn freshness(
    captured: u64,
    from: u64,
    until: u64,
    now: u64,
    observed: u64,
    age: u64,
) -> Result<()> {
    if captured > observed
        || captured > now
        || from > observed
        || until < now
        || from >= until
        || now - captured > age
    {
        return Err("stale, future, or uncovered source snapshot".into());
    }
    Ok(())
}
pub fn state_hash(state: &VehicleState) -> Result<String> {
    content_hash(state)
}

/// Validates snapshot facts, then wraps the unchanged request in the existing Command::Replan.
/// Session::apply/replan remain responsible for history, onboard, commitments and feasibility.
pub fn compile(
    request: &ReplanRequest,
    envelope: &ObservationEnvelope,
    snapshot: &DenseSnapshot,
    policy: &CompilePolicy,
) -> Result<CompiledObservation> {
    let n = request.problem.locations.len();
    let pair_count = check_dense_size(n, &policy.limits)?;
    if envelope.schema_version != 1
        || request.schema_version != 1
        || !nonempty(&envelope.event_id)
        || envelope.revision != request.revision
        || request.previous_revision != Some(envelope.base_revision)
        || envelope.revision <= envelope.base_revision
        || snapshot.location_count != n
    {
        return Err("schema, event, location count or revision/base mismatch".into());
    }
    if snapshot.pairs.len() != pair_count {
        return Err("incomplete directed pair coverage".into());
    }
    check_document_sizes(
        snapshot
            .source_documents
            .iter()
            .map(|doc| doc.content.len()),
    )?;
    for doc in &snapshot.source_documents {
        if bytes_hash(doc.content.as_bytes()) != doc.sha256 {
            return Err("corrupt source document".into());
        }
    }
    let observed = route_time_ms(envelope.time_origin_unix_ms, request.now_s)?;
    if observed != envelope.observed_at_unix_ms
        || policy.now_unix_ms < observed
        || policy.now_unix_ms - observed > policy.limits.max_observation_age_ms
    {
        return Err("stale or inconsistent observation/time origin".into());
    }
    let registry = content_hash(&request.problem.locations)?;
    let meta = &snapshot.metadata;
    if registry != envelope.location_registry_sha256
        || registry != meta.location_registry_sha256
        || !nonempty(&meta.provider)
        || !nonempty(&meta.snapshot_id)
        || !valid_hash(&envelope.snapshot_sha256)
        || content_hash(snapshot)? != envelope.snapshot_sha256
    {
        return Err("location registry or snapshot content hash mismatch".into());
    }
    freshness(
        meta.captured_at_unix_ms,
        meta.valid_from_unix_ms,
        meta.valid_until_unix_ms,
        policy.now_unix_ms,
        observed,
        policy.limits.max_snapshot_age_ms,
    )?;
    for vehicle in &request.problem.vehicles {
        if route_time_ms(envelope.time_origin_unix_ms, vehicle.shift.end_s)?
            > meta.valid_until_unix_ms
        {
            return Err("matrix validity does not cover every vehicle shift".into());
        }
    }
    // The size ceiling and total pair count are checked before any N² allocation.
    let mut seen = vec![false; pair_count];
    let (distances_m, durations_s) = match &request.problem.travel {
        TravelData::Matrix {
            distances_m,
            durations_s,
        } => (distances_m, durations_s),
        _ => return Err("live ingestion requires an explicit supplied road matrix".into()),
    };
    if distances_m.len() != n
        || durations_s.len() != n
        || distances_m.iter().any(|r| r.len() != n)
        || durations_s.iter().any(|r| r.len() != n)
    {
        return Err("paired matrix dimensions are incomplete".into());
    }
    let mut unreachable = 0;
    for pair in &snapshot.pairs {
        if pair.origin >= n || pair.destination >= n {
            return Err("unknown matrix location index".into());
        }
        let slot = pair.origin * n + pair.destination;
        if std::mem::replace(&mut seen[slot], true) {
            return Err("duplicate directed matrix pair".into());
        }
        let (d, t) = match pair.value {
            ArcState::Reachable {
                distance_m,
                duration_s,
            } if distance_m.is_finite()
                && duration_s.is_finite()
                && distance_m >= 0.
                && duration_s >= 0. =>
            {
                (Some(distance_m), Some(duration_s))
            }
            ArcState::Unreachable => {
                unreachable += 1;
                (None, None)
            }
            ArcState::Unknown { .. } => {
                return Err("unknown travel is not explicit unreachable".into());
            }
            _ => return Err("invalid distance/duration units or value".into()),
        };
        if pair.origin == pair.destination && (d != Some(0.) || t != Some(0.)) {
            return Err("diagonal must be explicitly reachable with zero distance and time".into());
        }
        if distances_m[pair.origin][pair.destination] != d
            || durations_s[pair.origin][pair.destination] != t
        {
            return Err("request matrix disagrees with paired provider snapshot".into());
        }
    }
    if meta.semantics == TravelSemantics::TrafficInclusive
        && request
            .problem
            .conditions
            .iter()
            .any(|c| c.kind == ConditionKind::Traffic)
    {
        return Err(
            "traffic-inclusive matrix cannot receive traffic overlays (double congestion)".into(),
        );
    }
    let mut vehicles = HashSet::new();
    if envelope.vehicles.len() != request.problem.vehicles.len()
        || request.vehicle_states.len() != request.problem.vehicles.len()
    {
        return Err("one explicit state/capacity source is required per vehicle".into());
    }
    let mut states = HashMap::new();
    for state in &request.vehicle_states {
        if states.insert(state.vehicle_id.as_str(), state).is_some() || state.location >= n {
            return Err("duplicate vehicle state or unknown GPS oracle node".into());
        }
    }
    let definitions: HashMap<_, _> = request
        .problem
        .vehicles
        .iter()
        .map(|v| (v.id.as_str(), v))
        .collect();
    for evidence in &envelope.vehicles {
        let vehicle = definitions
            .get(evidence.vehicle_id.as_str())
            .ok_or("unknown capacity source vehicle")?;
        let state = states
            .get(evidence.vehicle_id.as_str())
            .ok_or("missing observed vehicle state")?;
        if !vehicles.insert(&evidence.vehicle_id)
            || evidence.revision != envelope.revision
            || evidence.observed_at_unix_ms != observed
            || !nonempty(&evidence.source_system)
            || !valid_hash(&evidence.source_snapshot_sha256)
            || evidence.state_sha256 != state_hash(state)?
            || evidence.capacity_sha256 != content_hash(&vehicle.capacity)?
        {
            return Err(
                "vehicle state/capacity source revision, timestamp or hash mismatch".into(),
            );
        }
    }
    if envelope.conditions.len() != request.problem.conditions.len() {
        return Err("missing weather/traffic condition evidence".into());
    }
    let mut conditions = HashSet::new();
    for evidence in &envelope.conditions {
        let condition = request
            .problem
            .conditions
            .get(evidence.condition_index)
            .ok_or("unknown condition evidence index")?;
        if !conditions.insert(evidence.condition_index)
            || evidence.condition_sha256 != content_hash(condition)?
            || !valid_hash(&evidence.source_snapshot_sha256)
            || condition.source.as_ref().is_none_or(|s| !nonempty(s))
            || route_time_ms(envelope.time_origin_unix_ms, condition.start_s)?
                < evidence.valid_from_unix_ms
            || route_time_ms(envelope.time_origin_unix_ms, condition.end_s)?
                > evidence.valid_until_unix_ms
        {
            return Err("condition source, interval or content mismatch".into());
        }
        freshness(
            evidence.captured_at_unix_ms,
            evidence.valid_from_unix_ms,
            evidence.valid_until_unix_ms,
            policy.now_unix_ms,
            observed,
            policy.limits.max_snapshot_age_ms,
        )?;
    }
    request
        .problem
        .validate()
        .map_err(|errors| errors.join("; "))?;
    let command = Command::Replan {
        event_id: envelope.event_id.clone(),
        base_revision: envelope.base_revision,
        request: Box::new(request.clone()),
    };
    let body = ManifestBody {
        schema_version: 1,
        event_id: envelope.event_id.clone(),
        base_revision: envelope.base_revision,
        revision: envelope.revision,
        checked_at_unix_ms: policy.now_unix_ms,
        request_sha256: content_hash(request)?,
        envelope_sha256: content_hash(envelope)?,
        snapshot_sha256: envelope.snapshot_sha256.clone(),
        command_sha256: content_hash(&command)?,
        ordered_location_registry_sha256: registry,
        matrix_semantics: meta.semantics,
        directed_pairs: pair_count,
        unreachable_pairs: unreachable,
        source_document_sha256: snapshot
            .source_documents
            .iter()
            .map(|d| d.sha256.clone())
            .collect(),
    };
    let manifest = Manifest {
        content_sha256: content_hash(&body)?,
        body,
    };
    Ok(CompiledObservation { command, manifest })
}

#[cfg(test)]
mod size_tests {
    use super::*;
    #[test]
    fn aggregate_documents_fail_before_content_hashing_or_allocation() {
        assert!(
            check_document_sizes([HARD_MAX_INPUT_BYTES / 2 + 1, HARD_MAX_INPUT_BYTES / 2]).is_err()
        );
        assert!(check_document_sizes([usize::MAX, 1]).is_err());
        check_document_sizes([HARD_MAX_INPUT_BYTES / 2, HARD_MAX_INPUT_BYTES / 2]).unwrap();
    }
}
