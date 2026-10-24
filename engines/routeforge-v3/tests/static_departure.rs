use routeforge::{model::*, schedule::schedule, travel::Network};

fn fixture() -> Problem {
    serde_json::from_str(include_str!("fixtures/static_departure.json")).unwrap()
}
fn stops(n: usize) -> Vec<StopRef> {
    (0..n).map(|job| StopRef { job, activity: 0 }).collect()
}
#[test]
fn static_delivery_can_depart_after_later_window_wait_to_minimize_duration() {
    for beam in [1, 8] {
        let mut p = fixture();
        p.config.schedule_beam = beam;
        p.validate().unwrap();
        let r = schedule(&p, &Network::new(&p), 0, &stops(2), None).unwrap();
        assert_eq!(r.objective_cost, 69.);
        assert_eq!(r.duration_s, 23.);
        assert_eq!(r.distance_m, 18.);
        assert_eq!(r.visits[0].departure_s, 23.);
    }
}
#[test]
fn tight_route_duration_keeps_feasible_static_departure() {
    for beam in [1, 8] {
        let mut p = fixture();
        p.config.schedule_beam = beam;
        p.objective.per_duration_s = 0.;
        p.vehicles[0].max_route_duration_s = Some(23.5);
        let r = schedule(&p, &Network::new(&p), 0, &stops(2), None).unwrap();
        assert_eq!(r.duration_s, 23.);
        assert_eq!(r.objective_cost, 23.);
    }
}

/// Independent forward replay on a quarter-second grid. All arcs, windows and
/// service times are grid multiples, including the exact max-plus breakpoints.
fn enumerated_cost(p: &Problem, order: &[StopRef]) -> f64 {
    let TravelData::Matrix {
        distances_m,
        durations_s,
    } = &p.travel
    else {
        unreachable!()
    };
    let v = &p.vehicles[0];
    let mut best = f64::INFINITY;
    for tick in 0..=400 {
        let start = tick as f64 / 4.;
        if start < v.shift.start_s || start > v.shift.end_s {
            continue;
        }
        let mut now = start;
        let mut distance = 0.;
        let mut previous = v.start;
        let mut valid = true;
        for s in order {
            let place = &p.jobs[s.job].activities[s.activity].places[0];
            distance += distances_m[previous][place.location].unwrap();
            now += durations_s[previous][place.location].unwrap();
            now = now.max(place.windows[0].start_s);
            if now > place.windows[0].end_s + EPS {
                valid = false;
                break;
            }
            now += place.service_s;
            previous = place.location;
        }
        now += durations_s[previous][v.end].unwrap();
        distance += distances_m[previous][v.end].unwrap();
        if now > v.shift.end_s + EPS
            || v.max_route_duration_s
                .is_some_and(|limit| now - start > limit + EPS)
        {
            valid = false;
        }
        if valid {
            best = best.min(
                distance * p.objective.per_distance_m
                    + (now - start) * p.objective.per_duration_s
                    + p.objective.per_vehicle,
            );
        }
    }
    best
}
#[test]
fn fractional_directed_three_stop_departure_matches_independent_grid() {
    let mut p = fixture();
    p.locations.push("c".into());
    p.vehicles[0].capacity[0] = 3.;
    let mut c = p.jobs[0].clone();
    c.id = "c".into();
    c.activities[0].places[0].location = 3;
    p.jobs.push(c);
    p.travel = TravelData::Matrix {
        distances_m: vec![
            vec![Some(0.), Some(7.), Some(12.), Some(20.)],
            vec![Some(8.), Some(0.), Some(5.), Some(9.)],
            vec![Some(6.), Some(2.), Some(0.), Some(4.)],
            vec![Some(10.), Some(3.), Some(8.), Some(0.)],
        ],
        durations_s: vec![
            vec![Some(0.), Some(7.25), Some(12.), Some(20.)],
            vec![Some(8.), Some(0.), Some(5.5), Some(9.)],
            vec![Some(6.), Some(2.), Some(0.), Some(4.75)],
            vec![Some(10.25), Some(3.), Some(8.), Some(0.)],
        ],
    };
    for (j, (start, end, service)) in
        p.jobs
            .iter_mut()
            .zip([(10., 40., 0.5), (17.25, 60., 1.25), (28.5, 80., 0.75)])
    {
        j.activities[0].places[0].windows = vec![Window {
            start_s: start,
            end_s: end,
        }];
        j.activities[0].places[0].service_s = service;
    }
    p.validate().unwrap();
    for order in [
        vec![0, 1, 2],
        vec![0, 2, 1],
        vec![1, 0, 2],
        vec![1, 2, 0],
        vec![2, 0, 1],
        vec![2, 1, 0],
    ] {
        let order: Vec<_> = order
            .into_iter()
            .map(|job| StopRef { job, activity: 0 })
            .collect();
        let oracle = enumerated_cost(&p, &order);
        let actual = schedule(&p, &Network::new(&p), 0, &order, None);
        assert_eq!(actual.is_ok(), oracle.is_finite());
        if let Ok(r) = actual {
            assert!((r.objective_cost - oracle).abs() < EPS);
        }
    }
}
#[test]
fn distance_only_fixed_clock_rich_and_history_departures_keep_old_candidates() {
    let base = fixture();
    let order = stops(2);
    let mut variants = vec![];
    let mut p = base.clone();
    p.objective.per_duration_s = 0.;
    variants.push(p);
    let mut p = base.clone();
    p.vehicles[0].fixed_start = true;
    variants.push(p);
    let mut p = base.clone();
    p.vehicles[0].fuel = Some(Fuel {
        tank_l: 10.,
        initial_l: 10.,
        reserve_l: 0.,
        litres_per_km: 1.,
        idle_litres_per_hour: 0.,
        load_litres_per_km_per_unit: vec![],
    });
    variants.push(p);
    let mut p = base.clone();
    p.conditions.push(
        serde_json::from_value(
            serde_json::json!({"kind":"traffic","start_s":200,"end_s":300,"duration_multiplier":1}),
        )
        .unwrap(),
    );
    variants.push(p);
    let mut p = base.clone();
    p.jobs[0].activities[0].places[0].windows.push(Window {
        start_s: 50.,
        end_s: 60.,
    });
    variants.push(p);
    let mut p = base.clone();
    p.vehicles[0].visited_locations.push(0);
    variants.push(p);
    let mut p = base.clone();
    p.jobs[0].already_onboard = true;
    p.jobs[0].allowed_vehicle_ids = Some(vec!["v".into()]);
    p.required_job_ids.push("a".into());
    variants.push(p);
    let mut p = base.clone();
    p.vehicles[0].locked_prefix.push(LockedActivity {
        job_id: "a".into(),
        activity_id: "drop".into(),
        place_index: 0,
    });
    p.required_job_ids.push("a".into());
    variants.push(p);
    for p in variants {
        p.validate().unwrap();
        let r = schedule(&p, &Network::new(&p), 0, &order, None).unwrap();
        assert!(
            [0., 3., 43.]
                .iter()
                .any(|t| (r.visits[0].departure_s - t).abs() < 1e-4)
        );
        assert!((r.visits[0].departure_s - 23.).abs() > 1e-4);
    }
    let mut p = base;
    p.vehicles[0].depot_loading_allowed = false;
    assert!(schedule(&p, &Network::new(&p), 0, &order, None).is_err());
}
