use routeforge_live_ingest::{google::*, *};
use serde_json::{Value, json};

fn saved() -> SavedGoogleMatrix {
    let metadata = SnapshotMetadata {
        provider: "google_routes_v2_compute_route_matrix".into(),
        snapshot_id: "saved-forecast".into(),
        captured_at_unix_ms: 9_000,
        valid_from_unix_ms: 0,
        valid_until_unix_ms: 200_000,
        location_registry_sha256: content_hash(&["depot", "gps-node"]).unwrap(),
        semantics: TravelSemantics::TrafficInclusive,
        units: MatrixUnits::MetresSeconds,
    };
    // Responses can arrive unordered. Local origin/destination order also differs from canonical order.
    let response=json!([
        {"originIndex":1,"destinationIndex":0,"status":{},"condition":"ROUTE_EXISTS","distanceMeters":123,"duration":"12.250s","staticDuration":"10s"},
        {"originIndex":0,"destinationIndex":1,"status":{},"condition":"ROUTE_EXISTS","distanceMeters":456,"duration":"45s"},
        {"originIndex":1,"destinationIndex":1,"status":{},"condition":"ROUTE_EXISTS","distanceMeters":0,"duration":"0s"},
        {"originIndex":0,"destinationIndex":0,"status":{},"condition":"ROUTE_EXISTS","distanceMeters":0,"duration":"0s"}
    ]).to_string();
    SavedGoogleMatrix {
        location_count: 2,
        metadata: metadata.clone(),
        batches: vec![SavedBatch {
            origins: vec![1, 0],
            destinations: vec![1, 0],
            raw_sha256: bytes_hash(response.as_bytes()),
            raw_response: response,
            metadata,
            routing_preference: RoutingPreference::TrafficAware,
            travel_mode: TravelMode::Drive,
            departure_time_unix_ms: 10_000,
            field_mask: vec![
                "originIndex",
                "destinationIndex",
                "status",
                "condition",
                "distanceMeters",
                "duration",
                "staticDuration",
                "fallbackInfo",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
        }],
    }
}
fn edit_response(saved: &mut SavedGoogleMatrix, edit: impl FnOnce(&mut Value)) {
    let mut value: Value = serde_json::from_str(&saved.batches[0].raw_response).unwrap();
    edit(&mut value);
    saved.batches[0].raw_response = value.to_string();
    saved.batches[0].raw_sha256 = bytes_hash(saved.batches[0].raw_response.as_bytes());
}
fn reject(saved: &SavedGoogleMatrix, part: &str) {
    let error = decode(saved, &Limits::default()).unwrap_err();
    assert!(error.contains(part), "expected {part:?}, got {error:?}");
}
#[test]
fn unordered_directed_mapping_preserves_provider_duration_units_and_raw_bytes() {
    let s = saved();
    let result = decode(&s, &Limits::default()).unwrap();
    assert_eq!(result.pairs.len(), 4);
    assert_eq!(
        (result.pairs[1].origin, result.pairs[1].destination),
        (0, 1)
    );
    match result.pairs[1].value {
        ArcState::Reachable {
            distance_m,
            duration_s,
        } => {
            assert_eq!(distance_m, 123.);
            assert_eq!(duration_s, 12.25);
        }
        _ => panic!("reachable"),
    }
    match result.pairs[2].value {
        ArcState::Reachable {
            distance_m,
            duration_s,
        } => {
            assert_eq!(distance_m, 456.);
            assert_eq!(duration_s, 45.);
        }
        _ => panic!("reachable"),
    }
    assert_eq!(
        result.source_documents[0].content,
        s.batches[0].raw_response
    );
    assert_eq!(result.metadata.captured_at_unix_ms, 9_000);
    let serialized = serde_json::to_string(&s).unwrap();
    let roundtrip: SavedGoogleMatrix = serde_json::from_str(&serialized).unwrap();
    assert_eq!(
        content_hash(&decode(&roundtrip, &Limits::default()).unwrap()).unwrap(),
        content_hash(&result).unwrap()
    );
}
#[test]
fn only_successful_route_not_found_means_unreachable() {
    let mut s = saved();
    edit_response(
        &mut s,
        |v| {
            v[0] = json!({"originIndex":1,"destinationIndex":0,"status":{},"condition":"ROUTE_NOT_FOUND"})
        },
    );
    assert!(matches!(
        decode(&s, &Limits::default()).unwrap().pairs[1].value,
        ArcState::Unreachable
    ));
    edit_response(&mut s, |v| {
        v[0]["status"] = json!({"code":7,"message":"PERMISSION_DENIED"})
    });
    reject(&s, "not unreachable");
}
#[test]
fn missing_status_or_indices_or_route_metrics_are_unknown_not_guessed() {
    let mut s = saved();
    edit_response(&mut s, |v| {
        v[0].as_object_mut().unwrap().remove("status");
    });
    reject(&s, "missing Google status");
    let mut s = saved();
    edit_response(&mut s, |v| {
        v[0].as_object_mut().unwrap().remove("originIndex");
    });
    reject(&s, "missing explicit originIndex");
    let mut s = saved();
    edit_response(&mut s, |v| {
        v[0].as_object_mut().unwrap().remove("duration");
    });
    reject(&s, "missing duration");
}
#[test]
fn invalid_or_duplicated_provider_indices_and_incomplete_pairs_reject() {
    let mut s = saved();
    edit_response(&mut s, |v| v[0]["originIndex"] = json!(5));
    reject(&s, "outside requested batch");
    let mut s = saved();
    edit_response(&mut s, |v| v[1] = v[0].clone());
    reject(&s, "duplicate Google");
    let mut s = saved();
    edit_response(&mut s, |v| {
        v.as_array_mut().unwrap().pop();
    });
    reject(&s, "incomplete requested-pair");
    let mut s = saved();
    s.batches[0].origins = vec![0, 0];
    reject(&s, "provider batch indices");
    let mut s = saved();
    s.batches.push(s.batches[0].clone());
    reject(&s, "duplicate Google");
}
#[test]
fn mixed_captures_departure_or_semantics_and_corrupt_bytes_reject() {
    let mut s = saved();
    s.batches[0].metadata.captured_at_unix_ms = 8_000;
    reject(&s, "mixed snapshot");
    let mut s = saved();
    s.batches[0].departure_time_unix_ms = 8_000;
    reject(&s, "uncovered departure");
    let mut s = saved();
    s.metadata.semantics = TravelSemantics::Baseline;
    s.batches[0].metadata = s.metadata.clone();
    reject(&s, "routing preference disagrees");
    let mut s = saved();
    s.batches[0].raw_response.push(' ');
    reject(&s, "SHA256 mismatch");
}
#[test]
fn masks_fallback_and_unspecified_condition_are_fail_closed() {
    let mut s = saved();
    s.batches[0].field_mask.retain(|f| f != "status");
    reject(&s, "field mask");
    let mut s = saved();
    s.batches[0].field_mask.retain(|f| f != "fallbackInfo");
    reject(&s, "field mask");
    let mut s = saved();
    edit_response(&mut s, |v| {
        v[0]["fallbackInfo"] = json!({"reason":"SERVER_ERROR"})
    });
    reject(&s, "fallback computation");
    let mut s = saved();
    edit_response(&mut s, |v| {
        v[0]["condition"] = json!("ROUTE_MATRIX_ELEMENT_CONDITION_UNSPECIFIED")
    });
    reject(&s, "invalid saved response");
    let mut s = saved();
    edit_response(&mut s, |v| v[0]["condition"] = json!("ROUTE_NOT_FOUND"));
    reject(&s, "must not carry route metrics");
}
#[test]
fn duration_parser_rejects_negative_exponent_wrong_units_and_overprecision() {
    assert_eq!(duration_seconds("1.000000001s").unwrap(), 1.000000001);
    assert_eq!(duration_seconds("45s").unwrap(), 45.);
    for invalid in [
        "-1s",
        "1e2s",
        "1ms",
        "NaNs",
        "1.0000000001s",
        ".2s",
        "1.s",
        "1.2.3s",
        "315576000001s",
        "315576000000.000000001s",
    ] {
        assert!(duration_seconds(invalid).is_err(), "accepted {invalid}");
    }
}
#[test]
fn strict_response_rejects_duplicate_fields_and_wrong_numeric_units() {
    let mut s = saved();
    s.batches[0].raw_response = s.batches[0].raw_response.replacen(
        "\"originIndex\":1",
        "\"originIndex\":1,\"originIndex\":1",
        1,
    );
    s.batches[0].raw_sha256 = bytes_hash(s.batches[0].raw_response.as_bytes());
    reject(&s, "invalid saved response");
    let mut s = saved();
    edit_response(&mut s, |v| v[0]["distanceMeters"] = json!(1.5));
    reject(&s, "invalid saved response");
}
