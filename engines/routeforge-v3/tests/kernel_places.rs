//! Alternative places at fleet-kernel scale (48 jobs, beyond the exact solver).
//! Both search paths must pass; run the suite with `ROUTEFORGE_KERNEL=1` to
//! exercise the kernel, where the chosen place is part of each stop.
use routeforge::{model::*, solve, verify};
use serde_json::{Value, json};

fn place(loc: usize, window: [f64; 2], vehicles: Option<&[&str]>) -> Value {
    let mut v =
        json!({"location":loc,"service_s":10.,"windows":[{"start_s":window[0],"end_s":window[1]}]});
    if let Some(ids) = vehicles {
        v["allowed_vehicle_ids"] = json!(ids);
    }
    v
}

/// 48 deliveries around a depot. Each can be left at the door (radius 100) or
/// at a nearer locker (radius 50). Every fourth door closes before any vehicle
/// can reach it; every sixth locker serves only `v3`.
fn problem() -> Problem {
    let n = 48;
    let mut points = vec![[0., 0.]];
    for i in 0..n {
        let a = i as f64 * std::f64::consts::TAU / n as f64;
        points.push([100. * a.cos(), 100. * a.sin()]);
        points.push([50. * a.cos(), 50. * a.sin()]);
    }
    let jobs: Vec<Value> = (0..n)
        .map(|i| {
            let door = if i % 4 == 0 { [0., 1.] } else { [0., 20000.] };
            let locker_vehicles: Option<&[&str]> = if i % 6 == 0 { Some(&["v3"]) } else { None };
            json!({"id":format!("job-{i}"),"initial_load":[1.],"activities":[{"id":"deliver","kind":"delivery",
                "load_change":[-1.],"places":[place(1 + 2 * i, door, None), place(2 + 2 * i, [0., 20000.], locker_vehicles)]}]})
        })
        .collect();
    serde_json::from_value(json!({
        "locations":(0..points.len()).map(|i| format!("loc-{i}")).collect::<Vec<_>>(),
        "resources":["parcels"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":points,"speed_mps":1.},
        "vehicles":(0..4).map(|v| json!({"id":format!("v{v}"),"start":0,"end":0,
            "shift":{"start_s":0.,"end_s":20000.},"capacity":[16.]})).collect::<Vec<_>>(),
        "jobs":jobs,
        "config":{"time_limit_ms":3000,"max_iterations":2000,"seed":7}
    }))
    .unwrap()
}

fn chosen(s: &Solution) -> Vec<(String, String, usize)> {
    s.routes
        .iter()
        .flat_map(|r| {
            r.visits.iter().filter(|v| v.kind == "activity").map(|v| {
                (
                    r.vehicle_id.clone(),
                    v.job_id.clone().unwrap(),
                    v.place_index.unwrap(),
                )
            })
        })
        .collect()
}

#[test]
fn closed_doors_and_restricted_lockers_choose_a_permitted_place() {
    let p = problem();
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
    let visits = chosen(&s);
    assert_eq!(visits.len(), 48);
    for (vehicle, job, place) in &visits {
        let i: usize = job.trim_start_matches("job-").parse().unwrap();
        if i % 4 == 0 {
            assert_eq!(*place, 1, "{job}: the door closes at t=1");
        }
        if i % 6 == 0 && vehicle != "v3" {
            assert_eq!(*place, 0, "{job}: the locker serves only v3");
        }
    }
}

#[test]
fn a_locked_alternative_place_is_kept() {
    let mut p = problem();
    p.required_job_ids = vec!["job-1".into()];
    p.vehicles[0].locked_prefix = vec![LockedActivity {
        job_id: "job-1".into(),
        activity_id: "deliver".into(),
        place_index: 0,
    }];
    let s = solve(&p).unwrap();
    verify(&p, &s).unwrap();
    assert!(s.unassigned.is_empty(), "{:?}", s.unassigned);
    let first = s
        .routes
        .iter()
        .find(|r| r.vehicle_id == "v0")
        .unwrap()
        .visits[1]
        .clone();
    assert_eq!(first.job_id.as_deref(), Some("job-1"));
    assert_eq!(first.place_index, Some(0));
    assert_eq!(first.location, 3);
}
