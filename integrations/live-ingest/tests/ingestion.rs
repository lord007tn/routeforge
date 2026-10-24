use routeforge::{
    ReplanRequest,
    model::{Condition, ConditionKind},
};
use routeforge_live_ingest::*;
use serde_json::json;

fn fixture() -> (
    ReplanRequest,
    ObservationEnvelope,
    DenseSnapshot,
    CompilePolicy,
) {
    let request: ReplanRequest = serde_json::from_value(json!({
        "revision":2,"previous_revision":1,"now_s":10.,
        "problem":{
            "locations":["depot","explicit-gps-node"],"resources":["kg"],
            "travel":{"kind":"matrix","distances_m":[[0.,123.],[456.,0.]],"durations_s":[[0.,12.25],[45.,0.]]},
            "vehicles":[{"id":"truck","start":0,"end":0,"shift":{"start_s":0.,"end_s":100.},"capacity":[10.]}],"jobs":[],
            "config":{"time_limit_ms":1,"max_iterations":1}
        },
        "vehicle_states":[{"vehicle_id":"truck","location":1,"available_from_s":10.,"fuel_l":null,"onboard":[]}]
    })).unwrap();
    let registry = content_hash(&request.problem.locations).unwrap();
    let snapshot = DenseSnapshot {
        metadata: SnapshotMetadata {
            provider: "host_canonical".into(),
            snapshot_id: "forecast-2".into(),
            captured_at_unix_ms: 9_000,
            valid_from_unix_ms: 0,
            valid_until_unix_ms: 200_000,
            location_registry_sha256: registry.clone(),
            semantics: TravelSemantics::Baseline,
            units: MatrixUnits::MetresSeconds,
        },
        location_count: 2,
        pairs: vec![
            DirectedPair {
                origin: 0,
                destination: 0,
                value: ArcState::Reachable {
                    distance_m: 0.,
                    duration_s: 0.,
                },
            },
            DirectedPair {
                origin: 0,
                destination: 1,
                value: ArcState::Reachable {
                    distance_m: 123.,
                    duration_s: 12.25,
                },
            },
            DirectedPair {
                origin: 1,
                destination: 0,
                value: ArcState::Reachable {
                    distance_m: 456.,
                    duration_s: 45.,
                },
            },
            DirectedPair {
                origin: 1,
                destination: 1,
                value: ArcState::Reachable {
                    distance_m: 0.,
                    duration_s: 0.,
                },
            },
        ],
        source_documents: vec![],
    };
    let envelope = ObservationEnvelope {
        schema_version: 1,
        event_id: "event-2".into(),
        revision: 2,
        base_revision: 1,
        time_origin_unix_ms: 0,
        observed_at_unix_ms: 10_000,
        location_registry_sha256: registry,
        snapshot_sha256: content_hash(&snapshot).unwrap(),
        vehicles: vec![VehicleEvidence {
            vehicle_id: "truck".into(),
            revision: 2,
            observed_at_unix_ms: 10_000,
            source_system: "telematics-and-capacity-owner".into(),
            source_snapshot_sha256: bytes_hash(b"explicit host facts"),
            state_sha256: state_hash(&request.vehicle_states[0]).unwrap(),
            capacity_sha256: content_hash(&request.problem.vehicles[0].capacity).unwrap(),
        }],
        conditions: vec![],
    };
    let policy = CompilePolicy {
        now_unix_ms: 10_100,
        limits: Limits::default(),
    };
    (request, envelope, snapshot, policy)
}
fn rehash(snapshot: &DenseSnapshot, envelope: &mut ObservationEnvelope) {
    envelope.snapshot_sha256 = content_hash(snapshot).unwrap();
}
fn rejects(
    request: &ReplanRequest,
    envelope: &ObservationEnvelope,
    snapshot: &DenseSnapshot,
    policy: &CompilePolicy,
    part: &str,
) {
    let error = compile(request, envelope, snapshot, policy).unwrap_err();
    assert!(error.contains(part), "expected {part:?}, got {error:?}");
}

#[test]
fn full_public_roundtrip_outputs_real_command_and_content_manifest() {
    let (request, envelope, snapshot, policy) = fixture();
    let before = content_hash(&request).unwrap();
    let result = compile(&request, &envelope, &snapshot, &policy).unwrap();
    assert_eq!(
        result.manifest.content_sha256,
        content_hash(&result.manifest.body).unwrap()
    );
    assert_eq!(
        result.manifest.body.command_sha256,
        content_hash(&result.command).unwrap()
    );
    let roundtrip: CompiledObservation =
        serde_json::from_slice(&serde_json::to_vec(&result).unwrap()).unwrap();
    match roundtrip.command {
        routeforge::session::Command::Replan {
            event_id,
            base_revision,
            request: r,
        } => {
            assert_eq!(event_id, "event-2");
            assert_eq!(base_revision, 1);
            assert_eq!(content_hash(&*r).unwrap(), before);
            assert_eq!(r.vehicle_states[0].location, 1);
            assert!(r.completed.is_empty());
            assert!(r.vehicle_states[0].onboard.is_empty());
        }
        _ => panic!("must use existing core replan command"),
    }
    assert_eq!(content_hash(&request).unwrap(), before);
    let envelope2: ObservationEnvelope =
        serde_json::from_value(serde_json::to_value(envelope).unwrap()).unwrap();
    let snapshot2: DenseSnapshot =
        serde_json::from_value(serde_json::to_value(snapshot).unwrap()).unwrap();
    compile(&request, &envelope2, &snapshot2, &policy).unwrap();
}
#[test]
fn stale_future_revision_and_time_origin_are_rejected() {
    let (r, mut e, s, mut p) = fixture();
    p.now_unix_ms = 100_000;
    rejects(&r, &e, &s, &p, "stale");
    p.now_unix_ms = 9_999;
    rejects(&r, &e, &s, &p, "stale");
    p.now_unix_ms = 10_100;
    e.revision = 3;
    rejects(&r, &e, &s, &p, "revision");
    e.revision = 2;
    e.base_revision = 0;
    rejects(&r, &e, &s, &p, "revision");
    e.base_revision = 1;
    e.time_origin_unix_ms = 1;
    rejects(&r, &e, &s, &p, "time origin");
}
#[test]
fn registry_order_and_snapshot_corruption_are_detected() {
    let (mut r, mut e, mut s, p) = fixture();
    r.problem.locations.swap(0, 1);
    rejects(&r, &e, &s, &p, "registry");
    r.problem.locations.swap(0, 1);
    s.pairs[1].value = ArcState::Reachable {
        distance_m: 124.,
        duration_s: 12.25,
    };
    rejects(&r, &e, &s, &p, "hash");
    rehash(&s, &mut e);
    rejects(&r, &e, &s, &p, "disagrees");
}
#[test]
fn missing_duplicate_unknown_and_out_of_range_are_distinct_errors() {
    let (r, mut e, mut s, p) = fixture();
    let removed = s.pairs.pop().unwrap();
    rehash(&s, &mut e);
    rejects(&r, &e, &s, &p, "incomplete");
    s.pairs.push(removed);
    s.pairs[1] = s.pairs[0].clone();
    rehash(&s, &mut e);
    rejects(&r, &e, &s, &p, "duplicate");
    let (r, mut e, mut s, p) = fixture();
    s.pairs[1].value = ArcState::Unknown {
        reason: "GPS oracle not yet queried".into(),
    };
    rehash(&s, &mut e);
    rejects(&r, &e, &s, &p, "unknown travel");
    s.pairs[1].origin = 2;
    rehash(&s, &mut e);
    rejects(&r, &e, &s, &p, "unknown matrix location");
}
#[test]
fn paired_none_is_explicit_unreachable_but_half_missing_is_invalid() {
    let (mut r, mut e, mut s, p) = fixture();
    s.pairs[1].value = ArcState::Unreachable;
    rehash(&s, &mut e);
    if let routeforge::model::TravelData::Matrix {
        distances_m,
        durations_s,
    } = &mut r.problem.travel
    {
        distances_m[0][1] = None;
        durations_s[0][1] = None;
    }
    assert_eq!(
        compile(&r, &e, &s, &p)
            .unwrap()
            .manifest
            .body
            .unreachable_pairs,
        1
    );
    if let routeforge::model::TravelData::Matrix { durations_s, .. } = &mut r.problem.travel {
        durations_s[0][1] = Some(12.25);
    }
    rejects(&r, &e, &s, &p, "disagrees");
}
#[test]
fn size_overflow_and_million_location_dense_requests_fail_before_allocation() {
    assert!(check_dense_size(1_000_000, &Limits::default()).is_err());
    assert!(check_dense_size(usize::MAX, &Limits::default()).is_err());
    assert_eq!(
        check_dense_size(1_000, &Limits::default()).unwrap(),
        1_000_000
    );
    let mut limits = Limits {
        max_dense_pairs: 4,
        ..Limits::default()
    };
    assert!(check_dense_size(3, &limits).is_err());
    limits.max_dense_pairs = HARD_MAX_DENSE_PAIRS + 1;
    assert!(check_dense_size(1, &limits).is_err());
}
#[test]
fn state_capacity_and_revision_need_fresh_exact_source_bindings() {
    let (mut r, mut e, s, p) = fixture();
    r.problem.vehicles[0].capacity[0] = 5.;
    rejects(&r, &e, &s, &p, "state/capacity");
    e.vehicles[0].capacity_sha256 = content_hash(&r.problem.vehicles[0].capacity).unwrap();
    compile(&r, &e, &s, &p).unwrap();
    e.vehicles[0].revision = 1;
    rejects(&r, &e, &s, &p, "revision");
    e.vehicles[0].revision = 2;
    r.vehicle_states[0].location = 0;
    rejects(&r, &e, &s, &p, "state/capacity");
    r.vehicle_states[0].location = 2;
    e.vehicles[0].state_sha256 = state_hash(&r.vehicle_states[0]).unwrap();
    rejects(&r, &e, &s, &p, "GPS oracle");
}
#[test]
fn source_document_corruption_and_matrix_horizon_are_rejected() {
    let (r, mut e, mut s, p) = fixture();
    s.source_documents.push(SourceDocument {
        sha256: bytes_hash(b"original"),
        content: "changed".into(),
    });
    rehash(&s, &mut e);
    rejects(&r, &e, &s, &p, "corrupt source");
    s.source_documents.clear();
    s.metadata.valid_until_unix_ms = 20_000;
    rehash(&s, &mut e);
    rejects(&r, &e, &s, &p, "every vehicle shift");
}
#[test]
fn traffic_inclusive_matrix_cannot_double_apply_congestion() {
    let (mut r, mut e, mut s, p) = fixture();
    s.metadata.semantics = TravelSemantics::TrafficInclusive;
    rehash(&s, &mut e);
    r.problem.conditions.push(Condition {
        kind: ConditionKind::Traffic,
        start_s: 0.,
        end_s: 100.,
        arc: None,
        duration_multiplier: 1.5,
        fuel_multiplier: 1.,
        closed: false,
        source: Some("traffic-snapshot".into()),
    });
    rejects(&r, &e, &s, &p, "double congestion");
}
#[test]
fn weather_forecast_must_cover_its_explicit_condition() {
    let (mut r, mut e, s, p) = fixture();
    r.problem.conditions.push(Condition {
        kind: ConditionKind::Weather,
        start_s: 10.,
        end_s: 20.,
        arc: Some([0, 1]),
        duration_multiplier: 1.2,
        fuel_multiplier: 1.1,
        closed: false,
        source: Some("weather-provider".into()),
    });
    rejects(&r, &e, &s, &p, "condition evidence");
    e.conditions.push(ConditionEvidence {
        condition_index: 0,
        condition_sha256: content_hash(&r.problem.conditions[0]).unwrap(),
        source_snapshot_sha256: bytes_hash(b"weather"),
        captured_at_unix_ms: 9_000,
        valid_from_unix_ms: 0,
        valid_until_unix_ms: 30_000,
    });
    compile(&r, &e, &s, &p).unwrap();
    e.conditions[0].valid_until_unix_ms = 15_000;
    rejects(&r, &e, &s, &p, "condition source");
}
#[test]
fn strict_unknown_fields_and_wrong_units_do_not_silently_decode() {
    let (_, e, _, _) = fixture();
    let mut value = serde_json::to_value(e).unwrap();
    value["inferred_onboard"] = json!(true);
    assert!(serde_json::from_value::<ObservationEnvelope>(value).is_err());
    assert!(serde_json::from_value::<MatrixUnits>(json!("miles_minutes")).is_err());
}
