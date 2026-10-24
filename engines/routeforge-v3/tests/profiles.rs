use routeforge::{model::*, schedule::schedule, solve, travel::Network, verify};
use serde_json::{Value, json};

const PROFILES: [&str; 10] = [
    "GVRPMTW", "GVRPTW", "VRPTW", "VRPMTW", "MDVRPTW", "MDVRPMTW", "SDVRPTW", "SDVRPMTW", "DARPTW",
    "DARPMTW",
];

fn place(location: usize) -> Value {
    json!({"location": location, "service_s": 5., "windows": [{"start_s": 0., "end_s": 1000.}]})
}

fn input(profile: &str) -> Value {
    let job = if profile.starts_with("DARP") {
        json!({"id": "request", "max_ride_time_s": 30., "activities": [
            {"id": "board", "kind": "pickup", "load_change": [1.], "places": [place(1)]},
            {"id": "alight", "kind": "delivery", "load_change": [-1.], "places": [place(2)]}
        ]})
    } else {
        json!({"id": "delivery", "initial_load": [1.], "activities": [
            {"id": "deliver", "kind": "delivery", "load_change": [-1.], "places": [place(1)]}
        ]})
    };
    json!({
        "problem_type": profile,
        "locations": ["depot", "pickup", "drop", "other-depot"],
        "resources": ["seats"],
        "travel": {"kind": "synthetic_euclidean", "coordinates_m": [[0.,0.],[10.,0.],[20.,0.],[100.,0.]], "speed_mps": 1.},
        "vehicles": [
            {"id": "v0", "start": 0, "end": 0, "capacity": [4.], "shift": {"start_s": 0., "end_s": 1000.}},
            {"id": "v1", "start": 0, "end": 0, "capacity": [4.], "shift": {"start_s": 0., "end_s": 1000.}, "skills": ["accessible"]}
        ],
        "jobs": [job],
        "config": {"time_limit_ms": 2000, "max_iterations": 0, "seed": 17}
    })
}

fn parse(value: Value) -> Problem {
    serde_json::from_value(value).unwrap()
}

fn pair() -> Vec<StopRef> {
    vec![
        StopRef {
            job: 0,
            activity: 0,
        },
        StopRef {
            job: 0,
            activity: 1,
        },
    ]
}

#[test]
fn every_catalogue_profile_roundtrips_and_emits_verified_routes() {
    for profile in PROFILES {
        let p = parse(input(profile));
        p.validate().unwrap_or_else(|e| panic!("{profile}: {e:?}"));
        assert_eq!(serde_json::to_value(p.problem_type).unwrap(), profile);
        let s = solve(&p).unwrap_or_else(|e| panic!("{profile}: {e:?}"));
        assert!(s.unassigned.is_empty(), "{profile}: {:?}", s.unassigned);
        assert!(s.dispatchable);
        verify(&p, &s).unwrap();
    }
    let mut value = input("GVRPMTW");
    value.as_object_mut().unwrap().remove("problem_type");
    assert_eq!(parse(value).problem_type, ProblemType::Gvrpmtw);
    let mut invalid = input("GVRPMTW");
    invalid["problem_type"] = json!("E_VRPTW");
    assert!(serde_json::from_value::<Problem>(invalid).is_err());
}

#[test]
fn single_window_profiles_check_every_alternative_place() {
    for profile in PROFILES {
        let mut value = input(profile);
        let mut alternative = place(2);
        alternative["windows"] = json!([
            {"start_s": 0., "end_s": 10.}, {"start_s": 30., "end_s": 1000.}
        ]);
        value["jobs"][0]["activities"][0]["places"] = json!([place(1), alternative]);
        let p = parse(value);
        if profile.ends_with("MTW") || profile == "GVRPTW" {
            p.validate().unwrap();
            let s = solve(&p).unwrap();
            assert!(s.unassigned.is_empty());
            verify(&p, &s).unwrap();
        } else {
            let errors = p.validate().unwrap_err();
            assert!(
                errors.iter().any(|e| e.contains("one window per place")),
                "{profile}: {errors:?}"
            );
        }
    }
}

#[test]
fn vrp_aliases_require_one_common_closed_depot_and_multi_depot_profiles_allow_others() {
    for profile in ["VRPTW", "VRPMTW"] {
        let mut p = parse(input(profile));
        p.vehicles[1].start = 3;
        p.vehicles[1].end = 3;
        assert!(
            p.validate()
                .unwrap_err()
                .iter()
                .any(|e| e.contains("common start/end depot"))
        );
        p.vehicles[1].start = 0;
        p.vehicles[1].end = 0;
        p.vehicles[0].end = 1;
        assert!(p.validate().is_err());
    }
    for profile in ["GVRPTW", "GVRPMTW", "MDVRPTW", "MDVRPMTW"] {
        let mut p = parse(input(profile));
        p.vehicles[1].start = 3;
        p.vehicles[1].end = 3;
        p.validate().unwrap();
        verify(&p, &solve(&p).unwrap()).unwrap();
    }
}

#[test]
fn all_profiles_enforce_job_skills_allowed_and_forbidden_vehicles() {
    for profile in PROFILES {
        let mut value = input(profile);
        value["jobs"][0]["allowed_vehicle_ids"] = json!(["v0", "v1"]);
        value["jobs"][0]["forbidden_vehicle_ids"] = json!(["v0"]);
        value["jobs"][0]["required_skills"] = json!(["accessible"]);
        let p = parse(value);
        let s = solve(&p).unwrap();
        assert!(s.unassigned.is_empty(), "{profile}");
        assert_eq!(s.routes.len(), 1);
        assert_eq!(s.routes[0].vehicle_id, "v1");
        verify(&p, &s).unwrap();
        let mut forbidden = p.clone();
        forbidden.jobs[0].forbidden_vehicle_ids.push("v1".into());
        assert!(
            verify(&forbidden, &s)
                .unwrap_err()
                .iter()
                .any(|e| e.contains("vehicle compatibility"))
        );
        assert_eq!(solve(&forbidden).unwrap().unassigned.len(), 1);
    }
}

#[test]
fn site_and_general_profiles_skip_incompatible_alternative_places() {
    for profile in ["GVRPMTW", "SDVRPTW", "SDVRPMTW"] {
        let mut value = input(profile);
        value["jobs"][0]["allowed_vehicle_ids"] = json!(["v0"]);
        let mut near = place(1);
        near["allowed_vehicle_ids"] = json!(["v1"]);
        let mut far = place(2);
        far["allowed_vehicle_ids"] = json!(["v0"]);
        value["jobs"][0]["activities"][0]["places"] = json!([near, far]);
        let p = parse(value);
        let s = solve(&p).unwrap();
        assert!(s.unassigned.is_empty(), "{profile}");
        let activity = s.routes[0]
            .visits
            .iter()
            .find(|v| v.kind == "activity")
            .unwrap();
        assert_eq!(activity.location, 2);
        assert_eq!(activity.place_index, Some(1));
        verify(&p, &s).unwrap();
        let mut disallowed = p.clone();
        disallowed.jobs[0].activities[0].places[1].allowed_vehicle_ids = Some(vec!["v1".into()]);
        assert!(
            verify(&disallowed, &s)
                .unwrap_err()
                .iter()
                .any(|e| e.contains("place vehicle compatibility"))
        );
        assert_eq!(solve(&disallowed).unwrap().unassigned.len(), 1);
    }
}

#[test]
fn unknown_compatibility_vehicle_ids_are_rejected() {
    for field in ["allowed_vehicle_ids", "forbidden_vehicle_ids"] {
        let mut value = input("SDVRPTW");
        value["jobs"][0][field] = json!(["missing-vehicle"]);
        assert!(
            parse(value)
                .validate()
                .unwrap_err()
                .iter()
                .any(|e| e.contains("unknown") && e.contains("vehicle"))
        );
    }
    let mut value = input("SDVRPMTW");
    value["jobs"][0]["activities"][0]["places"][0]["allowed_vehicle_ids"] =
        json!(["missing-vehicle"]);
    assert!(
        parse(value)
            .validate()
            .unwrap_err()
            .iter()
            .any(|e| e.contains("unknown allowed vehicle in place"))
    );
}

#[test]
fn darp_requires_seats_a_pair_positive_matching_load_and_a_finite_ride_limit() {
    for profile in ["DARPTW", "DARPMTW"] {
        let baseline = input(profile);
        let mut missing = baseline.clone();
        missing["jobs"][0]
            .as_object_mut()
            .unwrap()
            .remove("max_ride_time_s");
        assert!(
            parse(missing)
                .validate()
                .unwrap_err()
                .iter()
                .any(|e| e.contains("requires max_ride_time_s"))
        );
        let mut no_seats = baseline.clone();
        no_seats["resources"] = json!(["kg"]);
        assert!(
            parse(no_seats)
                .validate()
                .unwrap_err()
                .iter()
                .any(|e| e.contains("seats resource"))
        );
        let mut one_activity = parse(baseline.clone());
        one_activity.jobs[0].activities.pop();
        assert!(one_activity.validate().is_err());
        let mut preloaded = parse(baseline.clone());
        preloaded.jobs[0].initial_load = vec![1.];
        assert!(preloaded.validate().is_err());
        for quantity in [0., 2.] {
            let mut mismatch = parse(baseline.clone());
            mismatch.jobs[0].activities[0].load_change[0] = quantity;
            assert!(mismatch.validate().is_err());
        }
        let mut empty_pair = parse(baseline.clone());
        empty_pair.jobs[0]
            .activities
            .iter_mut()
            .for_each(|a| a.load_change[0] = 0.);
        assert!(empty_pair.validate().is_err());
        for limit in [-1., f64::NAN, f64::INFINITY] {
            let mut invalid = parse(baseline.clone());
            invalid.jobs[0].max_ride_time_s = Some(limit);
            assert!(invalid.validate().is_err());
        }
    }
}

#[test]
fn ride_clock_excludes_pickup_and_delivery_service_but_includes_onboard_waiting() {
    for profile in ["DARPTW", "DARPMTW"] {
        let mut p = parse(input(profile));
        p.jobs[0].activities[0].places[0].service_s = 20.;
        p.jobs[0].activities[1].places[0].service_s = 50.;
        p.jobs[0].max_ride_time_s = Some(10.);
        let s = solve(&p).unwrap();
        assert!(s.unassigned.is_empty());
        let visits: Vec<_> = s.routes[0]
            .visits
            .iter()
            .filter(|v| v.kind == "activity")
            .collect();
        assert!((visits[1].service_start_s - visits[0].departure_s - 10.).abs() < EPS);
        verify(&p, &s).unwrap();
        let mut stricter = p.clone();
        stricter.jobs[0].max_ride_time_s = Some(9.);
        assert!(
            verify(&stricter, &s)
                .unwrap_err()
                .iter()
                .any(|e| e.contains("maximum ride time"))
        );
        let failure = schedule(&stricter, &Network::new(&stricter), 0, &pair(), None).unwrap_err();
        assert_eq!(failure.code, "ride_time");

        let mut waiting = parse(input(profile));
        waiting.jobs[0].activities[0].places[0].windows = vec![Window {
            start_s: 0.,
            end_s: 20.,
        }];
        waiting.jobs[0].activities[1].places[0].windows = vec![Window {
            start_s: 100.,
            end_s: 200.,
        }];
        waiting.jobs[0].max_ride_time_s = Some(200.);
        let slow = solve(&waiting).unwrap();
        assert!(slow.unassigned.is_empty());
        waiting.jobs[0].max_ride_time_s = Some(30.);
        assert!(
            verify(&waiting, &slow)
                .unwrap_err()
                .iter()
                .any(|e| e.contains("maximum ride time"))
        );
        assert_eq!(solve(&waiting).unwrap().unassigned.len(), 1);
    }
}

#[test]
fn preboarding_waiting_can_preserve_a_feasible_ride_limit() {
    let mut p = parse(input("DARPTW"));
    p.jobs[0].activities[0].places[0].windows[0].end_s = 200.;
    p.jobs[0].activities[1].places[0].windows = vec![Window {
        start_s: 100.,
        end_s: 200.,
    }];
    p.jobs[0].max_ride_time_s = Some(10.);
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    let visits: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|v| v.kind == "activity")
        .collect();
    assert!(visits[0].departure_s >= 90. - EPS);
    assert!((visits[1].service_start_s - visits[0].departure_s - 10.).abs() < EPS);
    verify(&p, &s).unwrap();
}

#[test]
fn ride_pairs_stay_atomic_and_precedence_cannot_be_disabled_or_reversed() {
    let mut p = parse(input("DARPMTW"));
    p.jobs[0].precedence = Some(vec![]);
    p.validate().unwrap();
    assert!(
        schedule(
            &p,
            &Network::new(&p),
            0,
            &[StopRef {
                job: 0,
                activity: 0
            }],
            None
        )
        .is_err()
    );
    assert!(schedule(&p, &Network::new(&p), 0, &[pair()[1], pair()[0]], None).is_err());
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert_eq!(s.routes.len(), 1);
    assert_eq!(s.routes[0].stops, pair());
    verify(&p, &s).unwrap();
    p.jobs[0].precedence = Some(vec![[1, 0]]);
    assert!(
        p.validate()
            .unwrap_err()
            .iter()
            .any(|e| e.contains("precedence cycle"))
    );
}

#[test]
fn generic_paired_ride_limits_work_without_seats_and_multiactivity_remains_supported() {
    let mut p = parse(input("DARPMTW"));
    p.problem_type = ProblemType::Gvrpmtw;
    p.resources = vec!["kg".into()];
    p.jobs[0].max_ride_time_s = Some(10.);
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    verify(&p, &s).unwrap();
    p.jobs[0].activities.push(
        serde_json::from_value(json!({
            "id": "inspect", "kind": "visit", "load_change": [0.], "places": [place(1)]
        }))
        .unwrap(),
    );
    assert!(p.validate().is_err());
    p.jobs[0].max_ride_time_s = None;
    p.validate().unwrap();
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert_eq!(s.routes[0].stops.len(), 3);
    verify(&p, &s).unwrap();
}

#[test]
fn paired_requests_require_a_vehicle_eligible_for_both_places() {
    for profile in ["GVRPMTW", "SDVRPTW", "SDVRPMTW", "DARPTW", "DARPMTW"] {
        let mut p = parse(input("DARPTW"));
        p.problem_type = serde_json::from_value(json!(profile)).unwrap();
        p.jobs[0].activities[0].places[0].allowed_vehicle_ids = Some(vec!["v0".into()]);
        p.jobs[0].activities[1].places[0].allowed_vehicle_ids = Some(vec!["v1".into()]);
        p.validate().unwrap();
        let s = solve(&p).unwrap();
        assert!(s.routes.is_empty(), "{profile}");
        assert_eq!(s.unassigned.len(), 1);
        assert_eq!(s.unassigned[0].code, "no_eligible_vehicle");
        verify(&p, &s).unwrap();
    }
}

#[test]
fn optional_benchmark_rounding_requires_a_finite_positive_increment() {
    let mut p = parse(input("GVRPMTW"));
    for bad in [0., -1., f64::NAN, f64::INFINITY] {
        if let TravelData::SyntheticEuclidean {
            distance_rounding_m,
            ..
        } = &mut p.travel
        {
            *distance_rounding_m = Some(bad);
        }
        assert!(p.validate().is_err());
    }
    if let TravelData::SyntheticEuclidean {
        distance_rounding_m,
        ..
    } = &mut p.travel
    {
        *distance_rounding_m = Some(1.);
    }
    p.validate().unwrap();
    verify(&p, &solve(&p).unwrap()).unwrap();
}
