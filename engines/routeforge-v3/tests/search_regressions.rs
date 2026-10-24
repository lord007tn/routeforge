use routeforge::{model::*, solve, travel::Network, verify};
use serde_json::json;

fn deliveries(points: Vec<[f64; 2]>, demands: &[f64], vehicles: usize, capacity: f64) -> Problem {
    serde_json::from_value(json!({
        "locations":(0..points.len()).map(|i|format!("p-{i}")).collect::<Vec<_>>(),
        "resources":["load"],"travel":{"kind":"synthetic_euclidean","coordinates_m":points,"speed_mps":1.},
        "vehicles":(0..vehicles).map(|i|json!({"id":format!("v-{i}"),"start":0,"end":0,"capacity":[capacity],"shift":{"start_s":0.,"end_s":10000.}})).collect::<Vec<_>>(),
        "jobs":demands.iter().enumerate().map(|(i,q)|json!({"id":format!("j-{i}"),"initial_load":[q],"activities":[{"id":"drop","kind":"delivery","load_change":[-q],"places":[{"location":i+1,"windows":[{"start_s":0.,"end_s":10000.}]}]}]})).collect::<Vec<_>>(),
        "config":{"time_limit_ms":1000,"max_iterations":30,"seed":42}
    })).unwrap()
}

#[test]
fn tight_capacity_cvrp_construction_returns_all_jobs_and_verified_cost() {
    let p = deliveries(
        vec![
            [0., 0.],
            [1., 0.],
            [2., 0.],
            [3., 0.],
            [4., 0.],
            [5., 0.],
            [6., 0.],
        ],
        &[6., 4., 6., 4., 6., 4.],
        3,
        10.,
    );
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert_eq!(s.routes.len(), 3);
    verify(&p, &s).unwrap();
}

#[test]
fn eligibility_cache_keeps_site_rules_and_forbidden_ids_distinct() {
    let mut p = deliveries(vec![[0., 0.], [1., 0.], [2., 0.]], &[1., 1.], 2, 1.);
    p.jobs[0].allowed_vehicle_ids = Some(vec!["v-0".into()]);
    p.jobs[1].forbidden_vehicle_ids = vec!["v-0".into()];
    p.jobs[1].activities[0].places[0].allowed_vehicle_ids = Some(vec!["v-1".into()]);
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert_eq!(
        s.routes
            .iter()
            .find(|r| r.vehicle_id == "v-0")
            .unwrap()
            .stops[0]
            .job,
        0
    );
    assert_eq!(
        s.routes
            .iter()
            .find(|r| r.vehicle_id == "v-1")
            .unwrap()
            .stops[0]
            .job,
        1
    );
}

#[test]
fn nearest_integer_benchmark_edges_are_used_in_travel_and_cost() {
    let mut p = deliveries(vec![[0., 0.], [1.5, 0.]], &[1.], 1, 1.);
    if let TravelData::SyntheticEuclidean {
        distance_rounding_m,
        ..
    } = &mut p.travel
    {
        *distance_rounding_m = Some(1.);
    }
    assert_eq!(Network::new(&p).base(0, 1).unwrap(), (2., 2.));
    let s = solve(&p).unwrap();
    assert_eq!(s.total_distance_m, 4.);
    verify(&p, &s).unwrap();
}

#[test]
fn construction_never_bypasses_a_tighter_route_duration_limit() {
    let mut p = deliveries(vec![[0., 0.], [50., 0.], [60., 0.]], &[1., 1.], 2, 2.);
    for v in &mut p.vehicles {
        v.max_route_duration_s = Some(90.);
    }
    let s = solve(&p).unwrap();
    assert_eq!(s.unassigned.len(), 2);
    assert!(s.routes.is_empty());
    verify(&p, &s).unwrap();
}

#[test]
fn cached_departures_respect_traffic_target_and_each_shift() {
    let mut p = deliveries(vec![[0., 0.], [100., 0.]], &[1.], 2, 1.);
    p.conditions.push(Condition {
        kind: ConditionKind::Traffic,
        start_s: 50.,
        end_s: 150.,
        arc: None,
        duration_multiplier: 2.,
        fuel_multiplier: 1.,
        closed: false,
        source: None,
    });
    p.vehicles[1].shift.start_s = 160.;
    let net = Network::new(&p);
    for (vehicle, target) in [(0, 175.), (0, 250.), (1, 300.), (0, 175.)] {
        let v = &p.vehicles[vehicle];
        let departure = net.latest_departure(0, 1, target, v, &[1.]).unwrap();
        assert!(departure >= v.shift.start_s);
        let arrival = net.leg(0, 1, departure, v, &[1.]).unwrap().arrival_s;
        assert!((arrival - target).abs() < 0.0001);
    }
    assert!(
        net.latest_departure(0, 1, 200., &p.vehicles[1], &[1.])
            .is_none()
    );
}

#[test]
fn indexed_station_access_keeps_private_and_public_access_distinct() {
    let mut p = deliveries(vec![[0., 0.], [1., 0.]], &[1.], 3, 1.);
    let station = |id: &str, allowed| FuelStation {
        id: id.into(),
        location: 0,
        windows: vec![Window {
            start_s: 0.,
            end_s: 10000.,
        }],
        setup_s: 1.,
        litres_per_second: 1.,
        allowed_vehicle_ids: allowed,
    };
    p.fuel_stations = vec![
        station("private", Some(vec!["v-1".into()])),
        station("public", None),
        station("closed", Some(vec![])),
    ];
    let net = Network::new(&p);
    assert_eq!(net.stations(0), &[1]);
    assert_eq!(net.stations(1), &[0, 1]);
    assert_eq!(net.stations(2), &[1]);
}

#[test]
fn fuel_rich_later_window_survives_cheaper_unfinishable_prefixes() {
    let mut p = deliveries(vec![[0., 0.], [1., 0.], [2., 0.]], &[2.], 1, 2.);
    p.travel = TravelData::Matrix {
        distances_m: vec![
            vec![Some(0.), Some(1000.), Some(1000.)],
            vec![None, Some(0.), Some(1000.)],
            vec![Some(1000.), Some(1000.), Some(0.)],
        ],
        durations_s: vec![
            vec![Some(0.), Some(1.), Some(1.)],
            vec![None, Some(0.), Some(1.)],
            vec![Some(1.), Some(1.), Some(0.)],
        ],
    };
    let first = &mut p.jobs[0].activities[0];
    first.load_change = vec![-1.];
    first.places[0].windows = [1., 10., 20., 30., 50.]
        .into_iter()
        .map(|t| Window {
            start_s: t,
            end_s: t,
        })
        .collect();
    let mut second = first.clone();
    second.id = "second-drop".into();
    second.places[0].location = 2;
    second.places[0].windows = vec![Window {
        start_s: 100.,
        end_s: 100.,
    }];
    p.jobs[0].activities.push(second);
    p.jobs[0].precedence = Some(vec![[0, 1]]);
    p.vehicles[0].fuel = Some(Fuel {
        tank_l: 2.,
        initial_l: 0.6,
        reserve_l: 0.1,
        litres_per_km: 0.4,
        idle_litres_per_hour: 0.,
        load_litres_per_km_per_unit: vec![],
    });
    p.fuel_stations.push(FuelStation {
        id: "hub".into(),
        location: 0,
        windows: vec![Window {
            start_s: 0.,
            end_s: 10000.,
        }],
        setup_s: 40.,
        litres_per_second: 1000.,
        allowed_vehicle_ids: None,
    });
    p.config.schedule_beam = 4;
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert!(s.routes[0].visits.iter().any(|v| v.kind == "refuel"));
    let first = s.routes[0]
        .visits
        .iter()
        .find(|v| v.kind == "activity")
        .unwrap();
    assert_eq!(first.service_start_s, 50.);
    verify(&p, &s).unwrap();
}

#[test]
fn wrong_shift_does_not_hide_a_feasible_vehicle_outside_the_shortlist() {
    let mut p = deliveries(vec![[0., 0.], [1., 0.], [10., 0.]], &[1.], 2, 1.);
    p.vehicles[0].shift.end_s = 50.;
    p.vehicles[1].start = 2;
    p.vehicles[1].end = 2;
    p.jobs[0].activities[0].places[0].windows = vec![Window {
        start_s: 100.,
        end_s: 110.,
    }];
    p.config.candidate_vehicles = 1;
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert_eq!(s.routes[0].vehicle_id, "v-1");
    verify(&p, &s).unwrap();
}

#[test]
fn whole_request_fallback_preserves_nonmixed_passengers_with_a_narrow_beam() {
    let mut p = deliveries(
        vec![[0., 0.], [500., 0.], [1000., 0.], [1500., 0.]],
        &[1.],
        1,
        2.,
    );
    p.resources = vec!["seats".into()];
    p.vehicles[0].no_mixed_passengers = true;
    let pair = |id: &str, group, priority, pickup, drop| Job {
        id: id.into(),
        already_onboard: false,
        priority,
        initial_load: vec![],
        passenger_group: Some(group),
        cargo: None,
        cargo_exposure: None,
        required_skills: vec![],
        allowed_vehicle_ids: None,
        forbidden_vehicle_ids: vec![],
        max_ride_time_s: None,
        precedence: Some(vec![[0, 1]]),
        activities: vec![
            ("pickup", ActivityKind::Pickup, 1., pickup),
            ("drop", ActivityKind::Delivery, -1., drop),
        ]
        .into_iter()
        .map(|(id, kind, delta, location)| Activity {
            id: id.into(),
            kind,
            load_change: vec![delta],
            places: vec![Place {
                location,
                service_s: 0.,
                windows: vec![Window {
                    start_s: 0.,
                    end_s: 10000.,
                }],
                allowed_vehicle_ids: None,
            }],
        })
        .collect(),
    };
    p.jobs = vec![
        pair("male", PassengerGroup::Male, 2, 0, 2),
        pair("female", PassengerGroup::Female, 1, 1, 3),
    ];
    p.config.insertion_beam = 1;
    p.config.insertion_positions = 1;
    p.config.regret_batch = 1;
    p.config.max_iterations = 0;
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert_eq!(s.routes.len(), 1);
    verify(&p, &s).unwrap();
}
