//! Strict decoder for saved Google Routes v2 computeRouteMatrix JSON arrays.
//! Field omissions/status errors/unsupported fallback are unknown, never unreachable.
use crate::{
    ArcState, DenseSnapshot, DirectedPair, Limits, Result, SnapshotMetadata, SourceDocument,
    TravelSemantics, bytes_hash, check_dense_size, check_document_sizes,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RoutingPreference {
    TrafficUnaware,
    TrafficAware,
    TrafficAwareOptimal,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum TravelMode {
    #[serde(rename = "DRIVE")]
    Drive,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedBatch {
    /// Local provider indices map through these ordered canonical location indices.
    pub origins: Vec<usize>,
    pub destinations: Vec<usize>,
    pub raw_response: String,
    pub raw_sha256: String,
    pub metadata: SnapshotMetadata,
    pub routing_preference: RoutingPreference,
    pub travel_mode: TravelMode,
    pub departure_time_unix_ms: u64,
    pub field_mask: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedGoogleMatrix {
    pub location_count: usize,
    pub metadata: SnapshotMetadata,
    pub batches: Vec<SavedBatch>,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Element {
    origin_index: Option<usize>,
    destination_index: Option<usize>,
    status: Option<Status>,
    condition: Option<Condition>,
    distance_meters: Option<u64>,
    duration: Option<String>,
    static_duration: Option<String>,
    fallback_info: Option<Value>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Status {
    code: Option<i32>,
    message: Option<String>,
    details: Option<Vec<Value>>,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Condition {
    RouteExists,
    RouteNotFound,
}

/// Protobuf nonnegative Duration: integral seconds and at most nine fractional digits.
pub fn duration_seconds(value: &str) -> Result<f64> {
    let body = value.strip_suffix('s').ok_or("duration must end in s")?;
    let mut parts = body.split('.');
    let integer = parts.next().unwrap_or_default();
    if integer.is_empty() || !integer.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid nonnegative protobuf duration".into());
    }
    let seconds: u64 = integer.parse().map_err(|_| "duration seconds overflow")?;
    // Google's protobuf Duration maximum: 315,576,000,000 seconds.
    if seconds > 315_576_000_000 {
        return Err("protobuf duration outside range".into());
    }
    let mut result = seconds as f64;
    if let Some(fraction) = parts.next() {
        if fraction.is_empty()
            || fraction.len() > 9
            || !fraction.bytes().all(|b| b.is_ascii_digit())
        {
            return Err("duration fraction must have 1..=9 digits".into());
        }
        let numerator: u32 = fraction.parse().map_err(|_| "invalid duration fraction")?;
        if seconds == 315_576_000_000 && numerator != 0 {
            return Err("protobuf duration outside range".into());
        }
        result += f64::from(numerator) / 10_u32.pow(fraction.len() as u32) as f64;
    }
    if parts.next().is_some() {
        return Err("invalid duration decimal".into());
    }
    Ok(result)
}

pub fn decode(saved: &SavedGoogleMatrix, limits: &Limits) -> Result<DenseSnapshot> {
    let count = check_dense_size(saved.location_count, limits)?;
    if saved.metadata.provider != "google_routes_v2_compute_route_matrix"
        || saved.batches.is_empty()
    {
        return Err("explicit Google Routes provider and nonempty batches required".into());
    }
    check_document_sizes(saved.batches.iter().map(|batch| batch.raw_response.len()))?;
    // Batches must describe one snapshot and departure instant, not mixed forecasts.
    let first = &saved.batches[0];
    let mut pairs = Vec::with_capacity(count);
    let mut covered = HashSet::with_capacity(count);
    let mut documents = Vec::with_capacity(saved.batches.len());
    for (batch_index, batch) in saved.batches.iter().enumerate() {
        if batch.metadata != saved.metadata
            || batch.departure_time_unix_ms != first.departure_time_unix_ms
            || batch.routing_preference != first.routing_preference
            || batch.travel_mode != first.travel_mode
            || batch.departure_time_unix_ms < saved.metadata.captured_at_unix_ms
            || batch.departure_time_unix_ms < saved.metadata.valid_from_unix_ms
            || batch.departure_time_unix_ms > saved.metadata.valid_until_unix_ms
        {
            return Err(
                "mixed snapshot, routing preference, departure time or uncovered departure".into(),
            );
        }
        let expected_semantics = match batch.routing_preference {
            RoutingPreference::TrafficUnaware => TravelSemantics::Baseline,
            _ => TravelSemantics::TrafficInclusive,
        };
        if saved.metadata.semantics != expected_semantics {
            return Err(
                "routing preference disagrees with baseline/traffic-inclusive semantics".into(),
            );
        }
        if bytes_hash(batch.raw_response.as_bytes()) != batch.raw_sha256 {
            return Err("saved Google response SHA256 mismatch".into());
        }
        let required_fields = [
            "originIndex",
            "destinationIndex",
            "status",
            "condition",
            "distanceMeters",
            "duration",
            "fallbackInfo",
        ];
        let fields: HashSet<_> = batch.field_mask.iter().map(String::as_str).collect();
        if fields.len() != batch.field_mask.len()
            || required_fields.iter().any(|f| !fields.contains(f))
            || fields
                .iter()
                .any(|f| !required_fields.contains(f) && *f != "staticDuration")
        {
            return Err(
                "explicit supported field mask must include status and directed indices".into(),
            );
        }
        let batch_count = batch
            .origins
            .len()
            .checked_mul(batch.destinations.len())
            .ok_or("provider batch size overflow")?;
        let provider_limit = if batch.routing_preference == RoutingPreference::TrafficAwareOptimal {
            100
        } else {
            625
        };
        let valid_indices = |indices: &[usize]| {
            indices.iter().all(|&i| i < saved.location_count)
                && indices.iter().copied().collect::<HashSet<_>>().len() == indices.len()
        };
        if batch_count == 0
            || batch_count > provider_limit
            || !valid_indices(&batch.origins)
            || !valid_indices(&batch.destinations)
        {
            return Err("invalid, duplicated or oversized provider batch indices".into());
        }
        let elements: Vec<Element> = serde_json::from_str(&batch.raw_response)
            .map_err(|e| format!("batch {batch_index}: invalid saved response: {e}"))?;
        if elements.len() != batch_count {
            return Err(format!(
                "batch {batch_index}: incomplete requested-pair coverage"
            ));
        }
        let mut local = HashSet::with_capacity(batch_count);
        for element in elements {
            // Strict saved contract: proto3-omitted zero indices are rejected, never guessed.
            let i = element.origin_index.ok_or("missing explicit originIndex")?;
            let j = element
                .destination_index
                .ok_or("missing explicit destinationIndex")?;
            let origin = *batch
                .origins
                .get(i)
                .ok_or("Google originIndex outside requested batch")?;
            let destination = *batch
                .destinations
                .get(j)
                .ok_or("Google destinationIndex outside requested batch")?;
            if !local.insert((i, j)) || !covered.insert((origin, destination)) {
                return Err("duplicate Google directed pair within or across batches".into());
            }
            if element.fallback_info.is_some() {
                return Err("Google fallback computation is unsupported, not a known route".into());
            }
            let status = element
                .status
                .ok_or("missing Google status; request field mask must include status")?;
            if status.code.unwrap_or(0) != 0
                || status.message.as_ref().is_some_and(|m| !m.is_empty())
                || status.details.as_ref().is_some_and(|d| !d.is_empty())
            {
                return Err(format!(
                    "Google batch {batch_index} pair ({origin},{destination}) has error status {:?}: {:?}; it is not unreachable",
                    status.code, status.message
                ));
            }
            let value = match element.condition.ok_or("missing Google route condition")? {
                Condition::RouteNotFound => {
                    if element.distance_meters.is_some()
                        || element.duration.is_some()
                        || element.static_duration.is_some()
                    {
                        return Err("ROUTE_NOT_FOUND must not carry route metrics".into());
                    }
                    ArcState::Unreachable
                }
                Condition::RouteExists => {
                    let distance = element
                        .distance_meters
                        .ok_or("ROUTE_EXISTS missing distanceMeters")?;
                    if distance > 9_007_199_254_740_991 {
                        return Err("distance loses exact integer representation".into());
                    }
                    let duration = duration_seconds(
                        element
                            .duration
                            .as_deref()
                            .ok_or("ROUTE_EXISTS missing duration")?,
                    )?;
                    if let Some(static_duration) = element.static_duration {
                        duration_seconds(&static_duration)?;
                    }
                    ArcState::Reachable {
                        distance_m: distance as f64,
                        duration_s: duration,
                    }
                }
            };
            pairs.push(DirectedPair {
                origin,
                destination,
                value,
            });
        }
        documents.push(SourceDocument {
            sha256: batch.raw_sha256.clone(),
            content: batch.raw_response.clone(),
        });
    }
    if covered.len() != count {
        return Err("saved batches do not cover the full canonical directed matrix".into());
    }
    pairs.sort_by_key(|pair| (pair.origin, pair.destination));
    Ok(DenseSnapshot {
        metadata: saved.metadata.clone(),
        location_count: saved.location_count,
        pairs,
        source_documents: documents,
    })
}
