use routeforge::{model::*, road_memetic, schedule, travel};
use std::time::{Duration, Instant};

fn fixture() -> Problem {
    let mut distances = vec![vec![30.; 5]; 5];
    for (i, row) in distances.iter_mut().enumerate() {
        row[i] = 0.;
    }
    // Two cheap directed cycles; reverse arcs deliberately remain expensive.
    for (a, b) in [(0, 1), (1, 2), (2, 0), (0, 3), (3, 4), (4, 0)] {
        distances[a][b] = 1.;
    }
    serde_json::from_value(serde_json::json!({
        "locations":["d","a","b","c","e"],"resources":["kg"],
        "travel":{"kind":"matrix","distances_m":distances,"durations_s":distances},
        "vehicles":[{"id":"v0","start":0,"end":0,"capacity":[2],"shift":{"start_s":0,"end_s":1000}},{"id":"v1","start":0,"end":0,"capacity":[2],"shift":{"start_s":0,"end_s":1000}}],
        "jobs":(1..5).map(|i|serde_json::json!({"id":format!("j{i}"),"initial_load":[1],"activities":[{"id":"drop","kind":"delivery","load_change":[-1],"places":[{"location":i,"service_s":0,"windows":[{"start_s":0,"end_s":1000}]}]}]})).collect::<Vec<_>>(),
        "objective":{"per_distance_m":1,"per_duration_s":0,"per_vehicle":0},"config":{"seed":42}
    })).unwrap()
}
fn routes(p: &Problem) -> Vec<Route> {
    let net = travel::Network::new(p);
    [vec![0, 2], vec![1, 3]]
        .iter()
        .enumerate()
        .map(|(v, seq)| {
            schedule::schedule(
                p,
                &net,
                v,
                &seq.iter()
                    .map(|&job| StopRef { job, activity: 0 })
                    .collect::<Vec<_>>(),
                None,
            )
            .unwrap()
        })
        .collect()
}

#[test]
fn directed_capacity_search_publishes_only_canonical_full_incumbent_improvement() {
    let p = fixture();
    for seed in [1, 42, 73] {
        let mut r = routes(&p);
        let before: f64 = r.iter().map(|r| r.objective_cost).sum();
        let stats = road_memetic::improve(
            &p,
            &mut r,
            Instant::now() + Duration::from_millis(25),
            seed,
            road_memetic::Config::default(),
        );
        assert!(stats.supported && stats.clock_certified);
        let after: f64 = r.iter().map(|r| r.objective_cost).sum();
        assert!(after < before);
        let mut jobs: Vec<_> = r
            .iter()
            .flat_map(|r| r.stops.iter().map(|s| s.job))
            .collect();
        jobs.sort_unstable();
        assert_eq!(jobs, vec![0, 1, 2, 3]);
        let net = travel::Network::new(&p);
        for (v, r) in r.iter().enumerate() {
            assert!(schedule::schedule(&p, &net, v, &r.stops, None).is_ok());
        }
    }
}
#[test]
fn binding_time_or_live_state_is_rejected_without_flattening() {
    let p = fixture();
    let original = routes(&p);
    for kind in 0..4 {
        let mut changed = p.clone();
        match kind {
            0 => {
                for v in &mut changed.vehicles {
                    v.max_route_duration_s = Some(5.);
                }
            }
            1 => changed.jobs[0].activities[0].places[0].windows[0].end_s = 10.,
            2 => changed.jobs[0].already_onboard = true,
            _ => changed.vehicles[0].fixed_start = true,
        };
        let mut r = original.clone();
        let before = serde_json::to_vec(&r).unwrap();
        let stats = road_memetic::improve(
            &changed,
            &mut r,
            Instant::now() + Duration::from_millis(30),
            42,
            road_memetic::Config::default(),
        );
        assert!(!stats.supported);
        assert_eq!(before, serde_json::to_vec(&r).unwrap());
    }
}
#[test]
fn dimensional_passenger_fuel_and_visit_history_guards_are_explicit() {
    let p = fixture();
    for kind in 0..5 {
        let mut p = p.clone();
        match kind {
            0 => {
                p.resources = (0..5).map(|i| format!("dimension{i}")).collect();
                for v in &mut p.vehicles {
                    v.capacity = vec![2.; 5];
                }
                for j in &mut p.jobs {
                    j.initial_load = vec![1.; 5];
                    j.activities[0].load_change = vec![-1.; 5];
                }
            }
            1 => {
                p.resources[0] = "seats".into();
                p.jobs[0].passenger_group = Some(PassengerGroup::Female);
            }
            2 => {
                p.vehicles[0].fuel = Some(Fuel {
                    tank_l: 10.,
                    initial_l: 10.,
                    reserve_l: 0.,
                    litres_per_km: 0.1,
                    idle_litres_per_hour: 0.,
                    load_litres_per_km_per_unit: vec![],
                })
            }
            3 => p.vehicles[0].visited_locations.push(1),
            _ => {
                p.required_job_ids.push("j1".into());
                p.vehicles[0].locked_prefix.push(LockedActivity {
                    job_id: "j1".into(),
                    activity_id: "drop".into(),
                    place_index: 0,
                });
            }
        }
        assert!(p.validate().is_ok(), "kind {kind}: {:?}", p.validate());
        assert!(!road_memetic::supports(&p));
    }
}
