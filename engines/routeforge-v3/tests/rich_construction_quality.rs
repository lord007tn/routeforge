use routeforge::{model::*, solve, verify};
use serde_json::{Value, json};

fn pair(id: &str, drop: usize, owner: Option<&str>, priority: u64, class: &str) -> Value {
    json!({"id":id,"priority":priority,"allowed_vehicle_ids":owner.map(|id|vec![id]),
    "cargo":{"class_id":class,"resource":"kg"},"activities":[
        {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":0,"windows":[{"start_s":0.,"end_s":1000.}]}]},
        {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":drop,"windows":[{"start_s":0.,"end_s":1000.}]}]}
    ]})
}
fn problem() -> Problem {
    serde_json::from_value(json!({"locations":["depot","near","far","new-near"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.],[100.,0.],[11.,0.]],"speed_mps":1.},
        "cargo_policy":{"classes":["food","chemical"],"incompatible_pairs":[["food","chemical"]]},
        "vehicles":[
            {"id":"near-truck","start":0,"end":0,"capacity":[1.],"shift":{"start_s":0.,"end_s":1000.}},
            {"id":"far-truck","start":0,"end":0,"capacity":[2.],"shift":{"start_s":0.,"end_s":1000.}}
        ],
        "jobs":[pair("near",1,Some("near-truck"),2,"food"),pair("far",2,Some("far-truck"),2,"food"),pair("new",3,None,1,"food")],
        "config":{"time_limit_ms":1000,"max_iterations":0,"candidate_vehicles":4,"insertion_beam":16,"schedule_beam":8}
    })).unwrap()
}
fn owner<'a>(p: &Problem, s: &'a Solution, id: &str) -> &'a str {
    &s.routes
        .iter()
        .find(|r| r.stops.iter().any(|stop| p.jobs[stop.job].id == id))
        .unwrap()
        .vehicle_id
}

fn warehouse_pairs() -> Problem {
    let mut p = problem();
    p.jobs.remove(1);
    p.vehicles[0].capacity[0] = 2.;
    if let TravelData::SyntheticEuclidean { coordinates_m, .. } = &mut p.travel {
        coordinates_m[3] = [110., 0.];
    }
    p.jobs[0].activities[1].places[0].location = 2;
    for job in &mut p.jobs {
        let pickup = &mut job.activities[0].places[0];
        pickup.location = 1;
        pickup.windows[0].end_s = 20.;
        pickup.service_s = 5.;
    }
    p
}

#[test]
fn shared_non_depot_pickups_precede_both_far_deliveries() {
    let mut p = warehouse_pairs();
    p.vehicles.truncate(1);
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
    assert!((s.total_distance_m - 220.).abs() < EPS);
    let visits: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|visit| visit.kind == "activity")
        .collect();
    assert_eq!(visits.len(), 4);
    assert!(visits[..2].iter().all(|visit| {
        visit.location == 1
            && visit.activity_id.as_deref() == Some("pickup")
            && visit.service_start_s <= 20. + EPS
            && (visit.departure_s - visit.service_start_s - 5.).abs() < EPS
    }));
    assert!(
        visits[2..]
            .iter()
            .all(|visit| visit.activity_id.as_deref() == Some("drop"))
    );
}

#[test]
fn shared_non_depot_pickups_keep_capacity_and_cargo_separation() {
    for incompatible_cargo in [false, true] {
        let mut p = warehouse_pairs();
        if incompatible_cargo {
            p.jobs[1].cargo.as_mut().unwrap().class_id = "chemical".into();
        } else {
            p.vehicles[0].capacity[0] = 1.;
        }
        let s = solve(&p).unwrap();
        verify(&p, &s).unwrap();
        assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
        assert_eq!(owner(&p, &s, "near"), "near-truck");
        assert_eq!(owner(&p, &s, "new"), "far-truck");
        assert!((s.total_distance_m - 420.).abs() < EPS);
    }
}

fn interior_pair(refill: bool) -> Problem {
    let mut activities = vec![
        json!({"id":"pickup-depot","kind":"pickup","load_change":[2.],"places":[{"location":0,"windows":[{"start_s":0.,"end_s":0.}]}]}),
        json!({"id":"first-drop","kind":"delivery","load_change":[-1.],"places":[{"location":1,"service_s":5.,"windows":[{"start_s":10.,"end_s":10.}]}]}),
    ];
    if refill {
        activities.push(json!({"id":"refill","kind":"pickup","load_change":[1.],"places":[{"location":4,"windows":[{"start_s":60.,"end_s":60.}]}]}));
    }
    activities.push(json!({"id":"last-drop","kind":"delivery","load_change":[if refill {-2.}else{-1.}],"places":[{"location":2,"windows":[{"start_s":120.,"end_s":120.}]}]}));
    let precedence: Vec<_> = (0..activities.len() - 1).map(|i| [i, i + 1]).collect();
    serde_json::from_value(json!({
        "locations":["depot","unload-and-pickup","late-drop","short-delivery","later-refill"],
        "resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[10.,0.],[100.,0.],[11.,0.],[50.,0.]],"speed_mps":1.},
        "cargo_policy":{"classes":["food"]},
        "vehicles":[{"id":"truck","start":0,"end":0,"capacity":[2.],"shift":{"start_s":0.,"end_s":1000.}}],
        "jobs":[
            {"id":"existing","priority":2,"cargo":{"class_id":"food","resource":"kg"},"precedence":precedence,"activities":activities},
            {"id":"new","priority":1,"cargo":{"class_id":"food","resource":"kg"},"activities":[
                {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":1,"service_s":1.,"windows":[{"start_s":15.,"end_s":15.}]}]},
                {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":3,"windows":[{"start_s":17.,"end_s":17.}]}]}
            ]}
        ],
        "required_job_ids":["existing","new"],
        "config":{"time_limit_ms":1000,"max_iterations":0,"candidate_vehicles":4,"insertion_beam":8,"schedule_beam":8}
    })).unwrap()
}

#[test]
fn pickup_after_an_unload_can_deliver_before_a_later_appointment() {
    let p = interior_pair(false);
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(
        s.dispatchable && s.unassigned.is_empty(),
        "{:?}",
        s.unassigned
    );
    assert!((s.total_distance_m - 200.).abs() < EPS);
    let visits: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|v| v.kind == "activity")
        .collect();
    assert_eq!(visits[1].activity_id.as_deref(), Some("first-drop"));
    assert_eq!(visits[2].job_id.as_deref(), Some("new"));
    assert_eq!(
        (visits[2].service_start_s, visits[2].departure_s),
        (15., 16.)
    );
    assert_eq!(visits[3].job_id.as_deref(), Some("new"));
    assert_eq!(visits[3].service_start_s, 17.);
    assert_eq!(visits[4].activity_id.as_deref(), Some("last-drop"));
}

#[test]
fn interior_unload_does_not_reserve_capacity_for_unrelated_later_pickups() {
    let p = interior_pair(true);
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(
        s.dispatchable && s.unassigned.is_empty(),
        "{:?}",
        s.unassigned
    );
    assert!((s.total_distance_m - 200.).abs() < EPS);
    let visits: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|v| v.kind == "activity")
        .collect();
    assert_eq!(visits[3].job_id.as_deref(), Some("new"));
    assert_eq!(visits[3].load_after[0], 1.);
    assert_eq!(visits[4].activity_id.as_deref(), Some("refill"));
    assert_eq!(visits[4].load_after[0], 2.);
}

#[test]
fn directed_nonmetric_append_can_be_cheaper_than_feasible_coalescing() {
    let mut p = problem();
    p.vehicles.truncate(1);
    p.vehicles[0].capacity[0] = 2.;
    p.jobs.remove(1);
    p.jobs[1].allowed_vehicle_ids = Some(vec!["near-truck".into()]);
    let mut distances = vec![vec![Some(50.); 4]; 4];
    for (i, row) in distances.iter_mut().enumerate() {
        row[i] = Some(0.);
    }
    for (from, to, distance) in [(0, 1, 1.), (1, 0, 1.), (1, 3, 100.), (0, 3, 1.), (3, 0, 1.)] {
        distances[from][to] = Some(distance);
    }
    p.travel = TravelData::Matrix {
        durations_s: distances.clone(),
        distances_m: distances,
    };
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty());
    // Coalescing creates 0->1->3->0, cost102. Returning for the second
    // pickup creates 0->1->0->3->0, cost4, without any metric assumption.
    assert!((s.total_distance_m - 4.).abs() < EPS);
    let activities: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|v| v.kind == "activity")
        .collect();
    assert_eq!(activities[1].activity_id.as_deref(), Some("drop"));
    assert_eq!(activities[2].activity_id.as_deref(), Some("pickup"));
}

#[test]
fn full_nearby_truck_does_not_force_an_extra_depot_round_trip() {
    let p = problem();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty());
    // The far truck already returns through x=11. Its extra delivery costs 0m.
    // The capacity-one near truck needs another depot round trip costing 22m.
    assert_eq!(owner(&p, &s, "new"), "far-truck");
    assert!((s.total_distance_m - 220.).abs() < EPS);
}

#[test]
fn costlier_append_does_not_beat_another_owners_compatible_coalescing() {
    let mut p = problem();
    p.vehicles[0].capacity[0] = 2.;
    p.jobs[1].cargo.as_mut().unwrap().class_id = "chemical".into();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty());
    // Coalescing into the far truck would cost 0m but mix food and chemical.
    // Its feasible append costs 22m; coalescing into the near truck costs 2m.
    assert_eq!(owner(&p, &s, "new"), "near-truck");
    assert!((s.total_distance_m - 222.).abs() < EPS);
}

#[test]
fn cheap_geometric_return_must_still_satisfy_the_delivery_window() {
    for far_prefix_accepted in [false, true] {
        let mut p = problem();
        p.vehicles[0].capacity[0] = 2.;
        p.jobs[2].activities[1].places[0].windows[0].end_s = 15.;
        if far_prefix_accepted {
            p.required_job_ids.push("far".into());
            p.vehicles[1].locked_prefix = ["pickup", "drop"]
                .into_iter()
                .map(|activity_id| LockedActivity {
                    job_id: "far".into(),
                    activity_id: activity_id.into(),
                    place_index: 0,
                })
                .collect();
        }
        let s = solve(&p).unwrap();
        verify(&p, &s).unwrap();
        assert!(s.unassigned.is_empty());
        let expected_owner = if far_prefix_accepted {
            "near-truck"
        } else {
            "far-truck"
        };
        let expected_distance = if far_prefix_accepted { 222. } else { 220. };
        assert_eq!(owner(&p, &s, "new"), expected_owner);
        assert!((s.total_distance_m - expected_distance).abs() < EPS);
        let delivered = s
            .routes
            .iter()
            .flat_map(|r| &r.visits)
            .find(|v| {
                v.job_id.as_deref() == Some("new") && v.activity_id.as_deref() == Some("drop")
            })
            .unwrap();
        assert!(delivered.service_start_s <= 15. + EPS);
        let far = s
            .routes
            .iter()
            .find(|r| r.vehicle_id == "far-truck")
            .unwrap();
        if far_prefix_accepted {
            assert!(
                far.stops[..2]
                    .iter()
                    .all(|stop| p.jobs[stop.job].id == "far")
            );
            assert_eq!((far.stops[0].activity, far.stops[1].activity), (0, 1));
        } else {
            // Deliver at x=11 on the outward trip, before the far appointment.
            let far_drop = far
                .visits
                .iter()
                .find(|v| {
                    v.job_id.as_deref() == Some("far") && v.activity_id.as_deref() == Some("drop")
                })
                .unwrap();
            assert!(delivered.departure_s <= far_drop.service_start_s + EPS);
            let new_position = far
                .stops
                .iter()
                .position(|stop| p.jobs[stop.job].id == "new" && stop.activity == 1)
                .unwrap();
            let far_position = far
                .stops
                .iter()
                .position(|stop| p.jobs[stop.job].id == "far" && stop.activity == 1)
                .unwrap();
            assert!(new_position < far_position);
        }
    }
}

#[test]
fn cheap_owner_estimate_cannot_skip_a_required_routed_driver_handover() {
    let mut p = problem();
    p.locations.push("relief-hub".into());
    if let TravelData::SyntheticEuclidean { coordinates_m, .. } = &mut p.travel {
        // The far truck serves the opposite side of the depot. Its extra
        // round-trip distance for x=11 is22m; the near truck's estimate is2m.
        coordinates_m[2] = [-100., 0.];
        coordinates_m.push([100., 0.]);
    }
    p.vehicles[0].capacity[0] = 2.;
    // This delivery must be worked after the initial driver's calendar ends,
    // making the100m-away replacement rendezvous operationally necessary.
    p.jobs[0].activities[1].places[0].windows = vec![Window {
        start_s: 200.,
        end_s: 1000.,
    }];
    // The near truck cannot physically return from the swap hub to the depot
    // before t=210. Its cheap geometric insertion must therefore be rejected.
    p.jobs[2].activities[0].places[0].windows = vec![Window {
        start_s: 120.,
        end_s: 130.,
    }];
    p.driver_policy = serde_json::from_value(json!({
        "drivers":[
            {"id":"near-initial","working_windows":[{"start_s":0.,"end_s":110.}]},
            {"id":"near-relief","working_windows":[{"start_s":100.,"end_s":1000.}]},
            {"id":"far-driver","working_windows":[{"start_s":0.,"end_s":1000.}]}
        ],
        "assignments":[
            {"vehicle_id":"near-truck","initial_driver_id":"near-initial","handovers":[
                {"id":"routed-relief","to_driver_id":"near-relief","location":4,
                 "window":{"start_s":100.,"end_s":110.},"buffer_s":10.,"replacement_ready_at_s":100.}
            ]},
            {"vehicle_id":"far-truck","initial_driver_id":"far-driver"}
        ]
    })).unwrap();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
    assert_eq!(owner(&p, &s, "new"), "far-truck");
    assert!((s.total_distance_m - 422.).abs() < EPS);
    let h = s
        .routes
        .iter()
        .flat_map(|r| &r.visits)
        .find(|v| v.handover_id.as_deref() == Some("routed-relief"))
        .unwrap();
    assert_eq!(h.location, 4);
    assert_eq!((h.service_start_s, h.departure_s), (100., 110.));
    assert_eq!(h.driver_id.as_deref(), Some("near-relief"));
    let pickup = s
        .routes
        .iter()
        .flat_map(|r| &r.visits)
        .find(|v| v.job_id.as_deref() == Some("new") && v.activity_id.as_deref() == Some("pickup"))
        .unwrap();
    assert!((120. - EPS..=130. + EPS).contains(&pickup.service_start_s));
}

#[test]
fn alternative_place_ranking_honors_time_objective_instead_of_metres() {
    let mut p = problem();
    p.locations = (0..7).map(|i| format!("node-{i}")).collect();
    let mut distances = vec![vec![Some(50.); 7]; 7];
    let mut durations = distances.clone();
    for i in 0..7 {
        distances[i][i] = Some(0.);
        durations[i][i] = Some(0.);
    }
    for (from, to, d, t) in [
        (0, 1, 1., 1.),
        (1, 0, 1., 1.),
        (0, 2, 1., 1.),
        (2, 0, 1., 1.),
        (1, 5, 1., 1.),
        (2, 6, 1., 1.),
        (5, 3, 1., 100.),
        (5, 4, 10., 1.),
        (6, 3, 2., 10.),
        (3, 0, 1., 1.),
        (4, 0, 1., 1.),
    ] {
        distances[from][to] = Some(d);
        durations[from][to] = Some(t);
    }
    p.travel = TravelData::Matrix {
        distances_m: distances,
        durations_s: durations,
    };
    p.objective.per_distance_m = 0.;
    p.objective.per_duration_s = 1.;
    p.jobs[2].activities[0].places=serde_json::from_value(json!([
        {"location":5,"allowed_vehicle_ids":["near-truck"],"windows":[{"start_s":0.,"end_s":1000.}]},
        {"location":6,"allowed_vehicle_ids":["far-truck"],"windows":[{"start_s":0.,"end_s":1000.}]}
    ])).unwrap();
    p.jobs[2].activities[1].places = serde_json::from_value(json!([
        {"location":3,"windows":[{"start_s":0.,"end_s":1000.}]},
        {"location":4,"allowed_vehicle_ids":["near-truck"],"windows":[{"start_s":0.,"end_s":1000.}]}
    ]))
    .unwrap();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty());
    assert_eq!(owner(&p, &s, "new"), "near-truck");
    assert!((s.objective_cost - 6.).abs() < EPS);
    let delivered = s
        .routes
        .iter()
        .flat_map(|r| &r.visits)
        .find(|v| v.job_id.as_deref() == Some("new") && v.activity_id.as_deref() == Some("drop"))
        .unwrap();
    assert_eq!(delivered.location, 4);
}
