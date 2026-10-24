use routeforge::{model::*, solve, verify};
use serde_json::json;

fn problem(handling: f64) -> Problem {
    serde_json::from_value(json!({
        "locations":["depot","hub","shop"],"resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[4.,0.],[8.,0.]],"speed_mps":1.},
        "cargo_policy":{"classes":["food"]},
        "vehicles":[
            {"id":"sender","start":0,"end":0,"capacity":[1.],"shift":{"start_s":0.,"end_s":100.}},
            {"id":"receiver","start":0,"end":0,"capacity":[1.],"shift":{"start_s":0.,"end_s":100.}}
        ],
        "jobs":[
            {"id":"first-leg","cargo":{"class_id":"food","resource":"kg"},"activities":[
                {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":0,"windows":[{"start_s":0.,"end_s":100.}]}]},
                {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":1,"service_s":handling,"windows":[{"start_s":10.,"end_s":10.}]}]}
            ]},
            {"id":"second-leg","cargo":{"class_id":"food","resource":"kg"},"activities":[
                {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":1,"service_s":handling,"windows":[{"start_s":10.,"end_s":10.}]}]},
                {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":2,"windows":[{"start_s":0.,"end_s":100.}]}]}
            ]}
        ],
        "required_job_ids":["first-leg","second-leg"],
        "transfers":[{"id":"handoff","cargo_id":"physical-order","from_job_id":"first-leg","from_activity_id":"drop",
            "to_job_id":"second-leg","to_activity_id":"pickup","location":1,"handling_s":handling}],
        "config":{"time_limit_ms":1000,"max_iterations":0,"parallelism":1,"candidate_vehicles":4,"insertion_beam":32,"schedule_beam":16}
    })).unwrap()
}

fn assert_complete_custody(p: &Problem, s: &Solution, handling: f64) {
    verify(p, s).unwrap();
    assert!(
        s.dispatchable && s.unassigned.is_empty(),
        "{:?}",
        s.unassigned
    );
    let endpoint = |job: &str, activity: &str| {
        s.routes
            .iter()
            .find_map(|r| {
                r.visits
                    .iter()
                    .find(|v| {
                        v.job_id.as_deref() == Some(job)
                            && v.activity_id.as_deref() == Some(activity)
                    })
                    .map(|v| (r, v))
            })
            .unwrap()
    };
    let (send, a) = endpoint("first-leg", "drop");
    let (receive, b) = endpoint("second-leg", "pickup");
    assert_ne!(send.vehicle_id, receive.vehicle_id);
    assert!((a.service_start_s - b.service_start_s).abs() < EPS);
    assert!((a.departure_s - b.departure_s).abs() < EPS);
    assert!((a.departure_s - a.service_start_s - handling).abs() < EPS);
}

#[test]
fn fixed_positive_handling_keeps_complete_custody_with_one_coordinated_retry() {
    let p = problem(2.);
    let s = solve(&p).unwrap();
    assert_complete_custody(&p, &s, 2.);
    assert!(
        s.warnings
            .iter()
            .any(|w| w.contains("evaluated 2 bounded rendezvous attempts"))
    );
}

#[test]
fn near_point_and_multiple_windows_keep_general_rendezvous_search() {
    for multiple in [false, true] {
        let mut p = problem(2.);
        for (job, activity) in [(0, 1), (1, 0)] {
            let windows = &mut p.jobs[job].activities[activity].places[0].windows;
            if multiple {
                windows.push(Window {
                    start_s: 20.,
                    end_s: 20.,
                });
            } else {
                windows[0].end_s += EPS / 2.;
            }
        }
        let s = solve(&p).unwrap();
        assert_complete_custody(&p, &s, 2.);
        assert!(
            s.warnings
                .iter()
                .any(|w| w.contains("evaluated 4 bounded rendezvous attempts"))
        );
    }
}

#[test]
fn zero_handling_does_not_assume_same_vehicle_is_temporally_impossible() {
    let p = problem(0.);
    let s = solve(&p).unwrap();
    assert_complete_custody(&p, &s, 0.);
    assert!(
        s.warnings
            .iter()
            .any(|w| w.contains("evaluated 4 bounded rendezvous attempts"))
    );
}
