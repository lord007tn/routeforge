use routeforge::{model::*, schedule::schedule, solve, travel::Network, verify};
use serde_json::{Value, json};

fn problem(points: &[[f64; 2]], capacity: f64) -> Problem {
    serde_json::from_value(json!({
        "locations":(0..points.len()).map(|i|format!("loc-{i}")).collect::<Vec<_>>(),
        "resources":["seats"],"travel":{"kind":"synthetic_euclidean","coordinates_m":points,"speed_mps":1.0},
        "vehicles":[{"id":"v0","start":0,"end":0,"shift":{"start_s":0.,"end_s":1000.},"capacity":[capacity]}],
        "jobs":[],"config":{"time_limit_ms":10000,"max_iterations":80,"seed":17}
    })).unwrap()
}
fn place(loc: usize, windows: &[[f64; 2]]) -> Value {
    json!({"location":loc,"service_s":1.,"windows":windows.iter().map(|w|json!({"start_s":w[0],"end_s":w[1]})).collect::<Vec<_>>()})
}
fn delivery(id: &str, loc: usize, q: f64) -> Job {
    serde_json::from_value(json!({"id":id,"initial_load":[q],"activities":[{"id":"deliver","kind":"delivery","load_change":[-q],"places":[place(loc,&[[0.,1000.]])]}]})).unwrap()
}
fn shipment(id: &str, pick: usize, drop: usize, group: &str) -> Job {
    serde_json::from_value(json!({"id":id,"passenger_group":group,"activities":[{"id":"pickup","kind":"pickup","load_change":[1.],"places":[place(pick,&[[0.,1000.]])]},{"id":"drop","kind":"delivery","load_change":[-1.],"places":[place(drop,&[[0.,1000.]])]}]})).unwrap()
}
fn refs(values: &[(usize, usize)]) -> Vec<StopRef> {
    values
        .iter()
        .map(|&(job, activity)| StopRef { job, activity })
        .collect()
}

#[test]
fn capacity_and_small_input_are_feasible() {
    let mut p = problem(&[[0., 0.], [1., 0.], [2., 0.], [3., 0.]], 4.);
    let mut v = p.vehicles[0].clone();
    v.id = "v1".into();
    p.vehicles.push(v);
    p.jobs = (1..4).map(|i| delivery(&format!("j{i}"), i, 2.)).collect();
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert!((s.total_distance_m - 8.).abs() < 1e-6);
    verify(&p, &s).unwrap();
}
#[test]
fn impossible_capacity_is_explicit_and_never_overloaded() {
    let mut p = problem(&[[0., 0.], [1., 0.], [2., 0.]], 100.);
    p.jobs = vec![delivery("too-large", 1, 101.), delivery("fits", 2, 1.)];
    let s = solve(&p).unwrap();
    assert_eq!(s.status, "partial_feasible");
    assert_eq!(s.unassigned.len(), 1);
    assert_eq!(s.unassigned[0].job_id, "too-large");
    assert_eq!(s.unassigned[0].code, "no_eligible_vehicle");
    assert_eq!(s.total_distance_m, 4.);
    verify(&p, &s).unwrap();
}
#[test]
fn later_time_window_is_selected() {
    let mut p = problem(&[[0., 0.], [10., 0.]], 10.);
    let mut j = delivery("later", 1, 1.);
    j.activities[0].places =
        vec![serde_json::from_value(place(1, &[[0., 5.], [20., 30.]])).unwrap()];
    p.jobs.push(j);
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    let visit = &s.routes[0].visits[1];
    assert!((20.0..=30.0).contains(&visit.service_start_s));
}
#[test]
fn impossible_window_returns_partial_without_crashing() {
    let mut p = problem(&[[0., 0.], [10., 0.]], 10.);
    let mut j = delivery("late", 1, 1.);
    j.activities[0].places[0].windows = vec![Window {
        start_s: 0.,
        end_s: 5.,
    }];
    p.jobs.push(j);
    let s = solve(&p).unwrap();
    assert_eq!(s.unassigned.len(), 1);
    assert!(s.routes.is_empty());
    verify(&p, &s).unwrap();
}
#[test]
fn pickup_must_precede_drop_and_same_job_is_atomic() {
    let mut p = problem(&[[0., 0.], [1., 0.], [2., 0.]], 2.);
    p.jobs.push(shipment("x", 1, 2, "male"));
    let net = Network::new(&p);
    assert!(schedule(&p, &net, 0, &refs(&[(0, 1), (0, 0)]), None).is_err());
    assert!(schedule(&p, &net, 0, &refs(&[(0, 0)]), None).is_err());
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert_eq!(s.routes[0].stops, refs(&[(0, 0), (0, 1)]));
}
#[test]
fn no_mixed_passengers_is_an_onboard_rule() {
    let mut p = problem(&[[0., 0.], [1., 0.], [2., 0.], [3., 0.], [4., 0.]], 4.);
    p.vehicles[0].no_mixed_passengers = true;
    p.jobs = vec![shipment("m", 1, 2, "male"), shipment("f", 3, 4, "female")];
    let net = Network::new(&p);
    assert!(schedule(&p, &net, 0, &refs(&[(0, 0), (1, 0), (0, 1), (1, 1)]), None).is_err());
    assert!(schedule(&p, &net, 0, &refs(&[(0, 0), (0, 1), (1, 0), (1, 1)]), None).is_ok());
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    verify(&p, &s).unwrap();
}
#[test]
fn fixed_female_only_vehicle_rejects_males_and_unlabelled_passengers() {
    let mut p = problem(&[[0., 0.], [1., 0.], [2., 0.]], 3.);
    p.vehicles[0].allowed_passenger_groups = vec![PassengerGroup::Female];
    let mut anonymous = shipment("unknown", 1, 2, "female");
    anonymous.passenger_group = None;
    p.jobs = vec![
        shipment("male", 1, 2, "male"),
        shipment("female", 1, 2, "female"),
        anonymous,
    ];
    let s = solve(&p).unwrap();
    assert_eq!(s.unassigned.len(), 2);
    assert_eq!(s.routes[0].stops.len(), 2);
    verify(&p, &s).unwrap();
}

#[test]
fn passenger_zero_tolerance_matches_complete_female_only_route_admission() {
    for (quantity, group, allowed) in [
        (0., None, true),
        (1e-7, None, true),
        (EPS, None, true),
        (1., None, false),
        (1., Some(PassengerGroup::Female), true),
    ] {
        let mut p = problem(&[[0., 0.], [1., 0.]], 2.);
        p.vehicles[0].allowed_passenger_groups = vec![PassengerGroup::Female];
        let mut job = delivery("seat-boundary", 1, quantity);
        job.passenger_group = group;
        p.jobs = vec![job];
        p.config.max_iterations = 0;
        p.validate().unwrap();
        let net = Network::new(&p);
        assert_eq!(
            schedule(&p, &net, 0, &refs(&[(0, 0)]), None).is_ok(),
            allowed
        );
        let solution = solve(&p).unwrap();
        assert_eq!(solution.unassigned.is_empty(), allowed);
        if !allowed {
            assert_eq!(solution.unassigned[0].code, "no_eligible_vehicle");
        }
        verify(&p, &solution).unwrap();
    }
}
#[test]
fn aggregated_passenger_residues_are_checked_at_departure() {
    let mut p = problem(&[[0., 0.], [1., 0.]], 4.);
    p.vehicles[0].no_mixed_passengers = true;
    let mut male = delivery("male", 1, 1.);
    male.passenger_group = Some(PassengerGroup::Male);
    p.jobs.push(male);
    let mut stops = refs(&[(0, 0)]);
    for index in 1..=3 {
        let mut female = shipment(&format!("female-{index}"), 1, 1, "female");
        female.initial_load = vec![5e-7];
        female.activities[1].load_change[0] -= 5e-7;
        p.jobs.push(female);
        stops.extend(refs(&[(index, 0), (index, 1)]));
    }
    // Each near-integral load is admitted, but their positive onboard sum is
    // above EPS. Delivering the male first does not repair mixed departure.
    p.validate().unwrap();
    let failure = routeforge::schedule::sequence_loads(&p, &p.vehicles[0], &stops).unwrap_err();
    assert_eq!(failure.code, "passenger_mixing");
    p.vehicles[0].no_mixed_passengers = false;
    routeforge::schedule::sequence_loads(&p, &p.vehicles[0], &stops).unwrap();
}

#[test]
fn multiple_pickups_and_drops_respect_explicit_partial_order() {
    let mut p = problem(&[[0., 0.], [1., 0.], [2., 0.], [3., 0.], [4., 0.]], 1.);
    p.jobs.push(serde_json::from_value(json!({"id":"multi","passenger_group":"female","precedence":[[0,1],[1,2],[2,3]],"activities":[
        {"id":"p1","kind":"pickup","load_change":[1.],"places":[place(1,&[[0.,1000.]])]},
        {"id":"d1","kind":"delivery","load_change":[-1.],"places":[place(2,&[[0.,1000.]])]},
        {"id":"p2","kind":"pickup","load_change":[1.],"places":[place(3,&[[0.,1000.]])]},
        {"id":"d2","kind":"delivery","load_change":[-1.],"places":[place(4,&[[0.,1000.]])]}
    ]})).unwrap());
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert_eq!(s.routes[0].stops.len(), 4);
    verify(&p, &s).unwrap();
}
#[test]
fn alternative_pickup_place_is_actually_chosen() {
    let mut p = problem(&[[0., 0.], [10., 0.], [1., 0.]], 2.);
    let mut j = delivery("alternative", 1, 1.);
    j.activities[0].places = vec![
        serde_json::from_value(place(1, &[[0., 5.]])).unwrap(),
        serde_json::from_value(place(2, &[[0., 5.]])).unwrap(),
    ];
    p.jobs.push(j);
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert_eq!(s.routes[0].visits[1].location, 2);
    assert_eq!(s.routes[0].visits[1].place_index, Some(1));
}
#[test]
fn each_capacity_dimension_is_hard() {
    let mut p = problem(&[[0., 0.], [1., 0.]], 2.);
    p.resources.push("weight_kg".into());
    p.vehicles[0].capacity.push(50.);
    let mut j = delivery("heavy", 1, 1.);
    j.initial_load.push(60.);
    j.activities[0].load_change.push(-60.);
    p.jobs.push(j);
    let s = solve(&p).unwrap();
    assert_eq!(s.unassigned.len(), 1);
    assert!(s.routes.is_empty());
}
#[test]
fn max_stops_and_distinct_places_are_enforced() {
    let mut p = problem(&[[0., 0.], [1., 0.], [2., 0.]], 3.);
    p.vehicles[0].max_stops = Some(1);
    p.jobs = vec![delivery("a", 1, 1.), delivery("b", 2, 1.)];
    let s = solve(&p).unwrap();
    assert_eq!(s.unassigned.len(), 1);
    p.vehicles[0].max_stops = Some(2);
    p.vehicles[0].max_places = Some(1);
    let s = solve(&p).unwrap();
    assert_eq!(s.unassigned.len(), 1);
    p.jobs[1].activities[0].places[0].location = 1;
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
}
#[test]
fn end_depot_is_preserved() {
    let mut p = problem(&[[0., 0.], [1., 0.], [5., 0.]], 3.);
    p.vehicles[0].end = 2;
    p.jobs.push(delivery("a", 1, 1.));
    let s = solve(&p).unwrap();
    assert_eq!(s.routes[0].visits.last().unwrap().location, 2);
    assert_eq!(s.total_distance_m, 5.);
}
#[test]
fn refuelling_requires_a_reachable_station_and_conserves_fuel() {
    let mut p = problem(&[[0., 0.], [2000., 0.], [4000., 0.]], 2.);
    p.vehicles[0].shift.end_s = 20000.;
    p.vehicles[0].fuel = Some(Fuel {
        tank_l: 2.,
        initial_l: 1.2,
        reserve_l: 0.2,
        litres_per_km: 0.2,
        idle_litres_per_hour: 0.,
        load_litres_per_km_per_unit: vec![],
    });
    p.jobs.push(shipment("ride", 0, 2, "female"));
    for a in &mut p.jobs[0].activities {
        a.places[0].windows[0].end_s = 20000.;
    }
    let without = solve(&p).unwrap();
    assert_eq!(without.unassigned.len(), 1);
    p.fuel_stations.push(FuelStation {
        id: "gas".into(),
        location: 1,
        windows: vec![Window {
            start_s: 0.,
            end_s: 20000.,
        }],
        setup_s: 1.,
        litres_per_second: 1.,
        allowed_vehicle_ids: None,
    });
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert!(s.routes[0].visits.iter().any(|v| v.kind == "refuel"));
    verify(&p, &s).unwrap();
    let r = &s.routes[0];
    assert!(
        (1.2 + r.fuel_added_l - r.fuel_used_l - r.visits.last().unwrap().fuel_after_l.unwrap())
            .abs()
            < 1e-6
    );
}
#[test]
fn traffic_is_integrated_across_boundaries_and_fifo() {
    let mut p = problem(&[[0., 0.], [100., 0.]], 2.);
    p.conditions.push(Condition {
        kind: ConditionKind::Traffic,
        start_s: 50.,
        end_s: 150.,
        arc: None,
        duration_multiplier: 2.,
        fuel_multiplier: 1.,
        closed: false,
        source: Some("test".into()),
    });
    let n = Network::new(&p);
    let v = &p.vehicles[0];
    assert!((n.leg(0, 1, 0., v, &[0.]).unwrap().arrival_s - 150.).abs() < 1e-6);
    let mut previous = 0.;
    for dep in 0..200 {
        let arrival = n.leg(0, 1, dep as f64, v, &[0.]).unwrap().arrival_s;
        assert!(arrival + EPS >= previous);
        previous = arrival;
    }
}
#[test]
fn weather_closure_is_waited_out_at_origin() {
    let mut p = problem(&[[0., 0.], [100., 0.]], 2.);
    p.conditions.push(Condition {
        kind: ConditionKind::Weather,
        start_s: 20.,
        end_s: 40.,
        arc: Some([0, 1]),
        duration_multiplier: 1.,
        fuel_multiplier: 1.,
        closed: true,
        source: Some("synthetic storm".into()),
    });
    let n = Network::new(&p);
    let leg = n.leg(0, 1, 0., &p.vehicles[0], &[0.]).unwrap();
    assert_eq!(leg.departure_s, 40.);
    assert_eq!(leg.arrival_s, 140.);
    assert_eq!(leg.closure_wait_s, 40.);
}
#[test]
fn invalid_inputs_and_cycles_return_errors() {
    let mut p = problem(&[[0., 0.], [1., 0.], [2., 0.]], 2.);
    p.jobs.push(shipment("a", 1, 2, "male"));
    p.jobs[0].precedence = Some(vec![[0, 1], [1, 0]]);
    assert!(solve(&p).is_err());
    p.jobs[0].precedence = None;
    p.vehicles[0].capacity[0] = -1.;
    assert!(solve(&p).is_err());
    assert!(
        serde_json::from_value::<Problem>(json!({"some_unsupported_constraint":true})).is_err()
    );
}
#[test]
fn verifier_rejects_tampered_schedule_metrics_and_membership() {
    let mut p = problem(&[[0., 0.], [1., 0.], [2., 0.]], 2.);
    p.jobs = vec![shipment("a", 1, 2, "female")];
    let s = solve(&p).unwrap();
    let mut bad = s.clone();
    bad.routes[0].visits[1].load_after[0] = 100.;
    assert!(verify(&p, &bad).is_err());
    let mut bad = s.clone();
    bad.total_distance_m += 100.;
    assert!(verify(&p, &bad).is_err());
    let mut bad = s.clone();
    bad.routes[0].visits[1].departure_s = 2000.;
    assert!(verify(&p, &bad).is_err());
    let mut bad = s.clone();
    bad.unassigned.push(Unassigned {
        job_id: "a".into(),
        code: "fake".into(),
        detail: "".into(),
    });
    assert!(verify(&p, &bad).is_err());
    let mut bad = s;
    bad.routes[0].visits.pop();
    assert!(verify(&p, &bad).is_err());
}
#[test]
fn strict_dispatch_policy_never_hides_missing_jobs() {
    let mut p = problem(&[[0., 0.], [1., 0.]], 1.);
    p.jobs = vec![delivery("oversize", 1, 2.)];
    p.config.allow_partial = false;
    let s = solve(&p).unwrap();
    assert!(!s.dispatchable);
    assert_eq!(s.status, "partial_feasible");
}
#[test]
fn parallel_workers_produce_valid_output() {
    let mut p = problem(&[[0., 0.], [1., 0.], [2., 0.], [3., 0.]], 4.);
    p.jobs = (1..4).map(|i| delivery(&format!("j{i}"), i, 1.)).collect();
    p.config.parallelism = 2;
    // Exercise the parallel heuristic, rather than the certified small DP.
    p.conditions.push(Condition {
        kind: ConditionKind::Traffic,
        arc: None,
        start_s: 0.,
        end_s: 1000.,
        duration_multiplier: 1.,
        fuel_multiplier: 1.,
        closed: false,
        source: Some("neutral-test-profile".into()),
    });
    p.config.max_iterations = 10;
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert_eq!(s.statistics.workers, 2);
    verify(&p, &s).unwrap();
}
#[test]
fn forecast_horizon_is_not_silently_extended() {
    let mut p = problem(&[[0., 0.], [1., 0.]], 2.);
    p.provenance.require_horizon_coverage = true;
    p.provenance.valid_until_s = Some(10.);
    assert!(solve(&p).is_err());
}

#[test]
fn idle_waiting_consumes_fuel_and_respects_the_reserve() {
    let mut p = problem(&[[0., 0.], [1000., 0.]], 1.);
    p.vehicles[0].shift.end_s = 12000.;
    p.vehicles[0].fuel = Some(Fuel {
        tank_l: 1.,
        initial_l: 0.7,
        reserve_l: 0.2,
        litres_per_km: 0.2,
        idle_litres_per_hour: 0.1,
        load_litres_per_km_per_unit: vec![],
    });
    let mut j = shipment("wait-onboard", 1, 1, "female");
    j.activities[0].places[0].windows = vec![Window {
        start_s: 1000.,
        end_s: 1000.,
    }];
    j.activities[1].places[0].windows = vec![Window {
        start_s: 9000.,
        end_s: 9000.,
    }];
    p.jobs.push(j);
    assert_eq!(solve(&p).unwrap().unassigned.len(), 1);
    p.vehicles[0].fuel.as_mut().unwrap().initial_l = 0.9;
    let s = solve(&p).unwrap();
    assert!(s.unassigned.is_empty());
    assert!(s.total_fuel_used_l > 0.62);
    verify(&p, &s).unwrap();
}

#[test]
fn unreachable_directed_matrix_arc_never_becomes_zero_travel() {
    let mut p = problem(&[[0., 0.], [1., 0.]], 1.);
    p.travel = TravelData::Matrix {
        distances_m: vec![vec![Some(0.), None], vec![Some(1.), Some(0.)]],
        durations_s: vec![vec![Some(0.), None], vec![Some(1.), Some(0.)]],
    };
    p.jobs.push(delivery("unreachable", 1, 1.));
    let s = solve(&p).unwrap();
    assert_eq!(s.unassigned.len(), 1);
    assert!(s.routes.is_empty());
}

#[test]
fn weighted_objective_keeps_raw_distance_separate() {
    let mut p = problem(&[[0., 0.], [1., 0.]], 1.);
    p.jobs.push(delivery("a", 1, 1.));
    p.objective.per_distance_m = 3.;
    p.objective.per_duration_s = 2.;
    p.objective.per_vehicle = 7.;
    let s = solve(&p).unwrap();
    assert_eq!(s.total_distance_m, 2.);
    assert_eq!(s.total_duration_s, 3.);
    assert_eq!(s.objective_cost, 19.);
    verify(&p, &s).unwrap();
}

#[test]
fn route_duration_and_distance_limits_apply_to_the_return_leg() {
    let mut p = problem(&[[0., 0.], [10., 0.]], 1.);
    p.jobs.push(delivery("a", 1, 1.));
    p.vehicles[0].max_distance_m = Some(19.);
    assert_eq!(solve(&p).unwrap().unassigned.len(), 1);
    p.vehicles[0].max_distance_m = Some(20.);
    p.vehicles[0].max_route_duration_s = Some(20.);
    assert_eq!(solve(&p).unwrap().unassigned.len(), 1);
    p.vehicles[0].max_route_duration_s = Some(21.);
    assert!(solve(&p).unwrap().unassigned.is_empty());
}
