//! Independent complete-assignment/permutation oracle for the tiny VRPTW
//! certificate. Neither exact recurrence, production scheduler nor travel
//! oracle computes these reference costs.
use routeforge::{Problem, model::TravelData};
use serde_json::json;
use std::collections::HashSet;

fn instance(seed: usize) -> Problem {
    let nodes = 6;
    let distances: Vec<Vec<f64>> = (0..nodes)
        .map(|a| {
            (0..nodes)
                .map(|b| {
                    if a == b {
                        0.
                    } else {
                        ((a * 17 + b * 31 + seed * 13) % 29 + 1) as f64
                    }
                })
                .collect()
        })
        .collect();
    let durations: Vec<Vec<f64>> = (0..nodes)
        .map(|a| {
            (0..nodes)
                .map(|b| {
                    if a == b {
                        0.
                    } else {
                        ((a * 11 + b * 7 + seed * 3) % 7 + 1) as f64
                    }
                })
                .collect()
        })
        .collect();
    serde_json::from_value(json!({
        "locations":(0..nodes).map(|i|format!("loc-{i}")).collect::<Vec<_>>(),
        "resources":["load"],"travel":{"kind":"matrix","distances_m":distances,"durations_s":durations},
        "vehicles":[
            {"id":"v0","start":0,"end":1,"capacity":[3.],"shift":{"start_s":0.,"end_s":100.},"max_stops":2,"max_places":2,"max_distance_m":100.},
            {"id":"v1","start":1,"end":0,"capacity":[5.],"shift":{"start_s":3.,"end_s":100.},"max_stops":3,"max_places":3,"max_distance_m":120.}
        ],
        "jobs":(0..4).map(|i| {
            let quantity=(1+(seed+i)%2) as f64;
            let ready=((seed*3+i*7)%25) as f64;
            let owners=if i==0 && seed%4==0 {Some(vec!["v0"])} else if i==3 && seed%5==0 {Some(vec!["v1"])} else {None};
            json!({"id":format!("j{i}"),"allowed_vehicle_ids":owners,"initial_load":[quantity],"activities":[{
                "id":"drop","kind":"delivery","load_change":[-quantity],"places":[{"location":i+2,"service_s":2.,"windows":[
                    {"start_s":ready,"end_s":ready+6.},{"start_s":ready+10.,"end_s":ready+25.}
                ]}]
            }]})
        }).collect::<Vec<_>>(),
        "objective":{"per_distance_m":1.,"per_vehicle":7.},
        "config":{"time_limit_ms":1000,"max_iterations":0}
    })).unwrap()
}

fn route_cost(p: &Problem, vehicle: usize, route: &[usize]) -> Option<f64> {
    if route.is_empty() {
        return Some(0.);
    }
    let v = &p.vehicles[vehicle];
    if v.max_stops.is_some_and(|limit| route.len() > limit) {
        return None;
    }
    let load: f64 = route.iter().map(|&job| p.jobs[job].initial_load[0]).sum();
    if load > v.capacity[0] + 1e-9 {
        return None;
    }
    let locations: HashSet<_> = route
        .iter()
        .map(|&job| p.jobs[job].activities[0].places[0].location)
        .collect();
    if v.max_places.is_some_and(|limit| locations.len() > limit) {
        return None;
    }
    let TravelData::Matrix {
        distances_m,
        durations_s,
    } = &p.travel
    else {
        unreachable!()
    };
    let mut from = v.start;
    let mut time = v.shift.start_s;
    let mut distance = 0.;
    for &job in route {
        let job = &p.jobs[job];
        if job
            .allowed_vehicle_ids
            .as_ref()
            .is_some_and(|ids| !ids.contains(&v.id))
        {
            return None;
        }
        let place = &job.activities[0].places[0];
        distance += distances_m[from][place.location]?;
        time += durations_s[from][place.location]?;
        time = place
            .windows
            .iter()
            .map(|window| time.max(window.start_s))
            .zip(&place.windows)
            .filter(|(start, window)| *start <= window.end_s + 1e-9)
            .map(|(start, _)| start)
            .min_by(f64::total_cmp)?
            + place.service_s;
        from = place.location;
    }
    distance += distances_m[from][v.end]?;
    time += durations_s[from][v.end]?;
    if time > v.shift.end_s + 1e-9
        || v.max_distance_m
            .is_some_and(|limit| distance > limit + 1e-9)
    {
        return None;
    }
    Some(distance + 7.)
}

fn brute(p: &Problem, order: &mut Vec<usize>, pending: &mut Vec<usize>, best: &mut f64) {
    if pending.is_empty() {
        // Every ordered assignment to two labelled vehicles appears as a
        // permutation split at one of these boundaries; empty routes included.
        for cut in 0..=order.len() {
            if let (Some(a), Some(b)) = (
                route_cost(p, 0, &order[..cut]),
                route_cost(p, 1, &order[cut..]),
            ) {
                *best = best.min(a + b);
            }
        }
        return;
    }
    for index in 0..pending.len() {
        let job = pending.remove(index);
        order.push(job);
        brute(p, order, pending, best);
        order.pop();
        pending.insert(index, job);
    }
}

#[test]
fn heterogeneous_windowed_certificates_match_an_independent_exhaustive_oracle() {
    let mut certified = 0;
    for seed in 0..32 {
        let p = instance(seed);
        p.validate().unwrap();
        let mut optimum = f64::INFINITY;
        brute(
            &p,
            &mut vec![],
            &mut (0..p.jobs.len()).collect(),
            &mut optimum,
        );
        match routeforge::exact::solve_if_supported(&p) {
            Some(Ok(solution)) => {
                certified += 1;
                assert_eq!(solution.termination, "exact_windowed_enumeration");
                assert!(
                    optimum.is_finite(),
                    "infeasible oracle case certified, seed={seed}"
                );
                assert!(
                    (solution.objective_cost - optimum).abs() < 1e-6,
                    "seed={seed}, actual={}, reference={optimum}",
                    solution.objective_cost
                );
                routeforge::verify(&p, &solution).unwrap();
            }
            Some(Err(errors)) => panic!("exact replay failed, seed={seed}: {errors:?}"),
            None => assert!(
                !optimum.is_finite(),
                "feasible tiny supported case skipped, seed={seed}"
            ),
        }
    }
    assert!(
        certified >= 20,
        "too few feasible certificate cases exercised: {certified}"
    );
}

#[test]
fn windowed_certificate_guards_reject_duration_limits_and_departure_costs() {
    let mut p = instance(0);
    p.vehicles[0].max_route_duration_s = Some(15.);
    assert!(routeforge::exact::solve_if_supported(&p).is_none());
    let mut p = instance(0);
    p.objective.per_duration_s = 1.;
    assert!(routeforge::exact::solve_if_supported(&p).is_none());
}
