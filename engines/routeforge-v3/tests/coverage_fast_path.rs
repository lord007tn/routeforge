use routeforge::{model::*, solve, verify};
use serde_json::json;

fn wide_depot_fleet() -> Problem {
    serde_json::from_value(json!({
        "locations":["depot","customer"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[100.,0.]],"speed_mps":1.},
        "cargo_policy":{"classes":["food"]},
        "vehicles":(0..8).map(|i|json!({
            "id":format!("truck-{i}"),"start":0,"end":0,"capacity":[12.],"max_stops":24,
            "shift":{"start_s":10.,"end_s":1000.}
        })).collect::<Vec<_>>(),
        "jobs":(0..96).map(|i|json!({"id":format!("job-{i}"),"cargo":{"class_id":"food","resource":"kg"},"activities":[
            {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{
                "location":0,"service_s":1.,"windows":[{"start_s":0.,"end_s":1.},{"start_s":10.,"end_s":1000.}]
            }]},
            {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{
                "location":1,"service_s":1.,"windows":[{"start_s":10.,"end_s":1000.}]
            }]}
        ]})).collect::<Vec<_>>(),
        "config":{"time_limit_ms":2000,"max_iterations":0,"parallelism":1,
            "candidate_vehicles":4,"insertion_beam":8,"schedule_beam":8}
    }))
    .unwrap()
}

#[test]
fn wide_depot_pairs_cover_the_fleet_without_search_iterations() {
    let p = wide_depot_fleet();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(
        s.dispatchable && s.unassigned.is_empty(),
        "{:?}",
        s.unassigned
    );
    assert_eq!(s.statistics.iterations, 0);
    // At most twelve pairs fit under each vehicle's stop limit. All eight
    // vehicles must make the 200m round trip, and one trip each is sufficient.
    assert_eq!(s.routes.len(), 8);
    assert!((s.total_distance_m - 1600.).abs() < EPS);
    for route in &s.routes {
        assert_eq!(route.stops.len(), 24);
        let visits: Vec<_> = route
            .visits
            .iter()
            .filter(|visit| visit.kind == "activity")
            .collect();
        assert!(visits[..12].iter().all(|visit| visit.location == 0));
        assert!(visits[12..].iter().all(|visit| visit.location == 1));
        assert!((visits[11].load_after[0] - 12.).abs() < EPS);
    }
}

#[test]
fn wide_depot_coalescing_cannot_change_an_accepted_prefix() {
    let mut p = wide_depot_fleet();
    p.vehicles.truncate(1);
    p.jobs.truncate(2);
    p.required_job_ids.push("job-0".into());
    p.vehicles[0].locked_prefix = ["pickup", "drop"]
        .into_iter()
        .map(|activity_id| LockedActivity {
            job_id: "job-0".into(),
            activity_id: activity_id.into(),
            place_index: 0,
        })
        .collect();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(
        s.dispatchable && s.unassigned.is_empty(),
        "{:?}",
        s.unassigned
    );
    assert_eq!(s.statistics.iterations, 0);
    assert!((s.total_distance_m - 400.).abs() < EPS);
    assert!(s.routes[0].stops[..2].iter().all(|stop| stop.job == 0));
    assert_eq!(
        (s.routes[0].stops[0].activity, s.routes[0].stops[1].activity),
        (0, 1)
    );
}

#[test]
fn wide_windows_still_need_an_interior_delivery_for_a_short_ride() {
    let mut p = wide_depot_fleet();
    p.vehicles.truncate(1);
    p.jobs.truncate(2);
    p.locations.push("nearby-customer".into());
    if let TravelData::SyntheticEuclidean { coordinates_m, .. } = &mut p.travel {
        coordinates_m.push([11., 0.]);
    }
    p.vehicles[0].capacity[0] = 2.;
    p.vehicles[0].shift = Window {
        start_s: 0.,
        end_s: 205.,
    };
    for job in &mut p.jobs {
        for activity in &mut job.activities {
            activity.places[0].service_s = 0.;
            activity.places[0].windows = vec![p.vehicles[0].shift];
        }
        p.required_job_ids.push(job.id.clone());
    }
    p.jobs[0].priority = 2;
    p.jobs[1].activities[1].places[0].location = 2;
    p.jobs[1].max_ride_time_s = Some(50.);
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(
        s.dispatchable && s.unassigned.is_empty(),
        "{:?}",
        s.unassigned
    );
    assert_eq!(s.statistics.iterations, 0);
    // A return for the second pickup finishes at222, beyond the shift. A
    // depot pickup followed by the far drop exceeds the50-second ride bound.
    // Serving the near drop on the outward trip satisfies both in200seconds.
    assert!((s.total_distance_m - 200.).abs() < EPS);
    let deliveries: Vec<_> = s.routes[0]
        .visits
        .iter()
        .filter(|visit| visit.activity_id.as_deref() == Some("drop"))
        .map(|visit| visit.location)
        .collect();
    assert_eq!(deliveries, vec![2, 1]);
}

#[test]
fn invalid_matrix_diagonals_are_rejected() {
    let mut p = wide_depot_fleet();
    p.vehicles.truncate(1);
    p.jobs.truncate(2);
    p.travel = TravelData::Matrix {
        distances_m: vec![vec![Some(50.), Some(100.)], vec![Some(100.), Some(50.)]],
        durations_s: vec![vec![Some(50.), Some(100.)], vec![Some(100.), Some(50.)]],
    };
    let errors = solve(&p).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|error| error == "matrix diagonals must be zero")
    );
}
