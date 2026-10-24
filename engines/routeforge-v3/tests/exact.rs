use routeforge::{Problem, model::TravelData, solve, verify};
use serde_json::json;

fn instance(seed: usize) -> Problem {
    let n = 6;
    let distances: Vec<Vec<f64>> = (0..=n)
        .map(|i| {
            (0..=n)
                .map(|j| {
                    if i == j {
                        0.
                    } else {
                        ((i * 19 + j * 7 + seed * 11) % 23 + 1) as f64
                    }
                })
                .collect()
        })
        .collect();
    let durations: Vec<Vec<f64>> = (0..=n)
        .map(|i| {
            (0..=n)
                .map(|j| {
                    if i == j {
                        0.
                    } else {
                        ((i * 5 + j * 17 + seed * 3) % 13 + 1) as f64
                    }
                })
                .collect()
        })
        .collect();
    serde_json::from_value(json!({
        "locations":(0..=n).map(|i|i.to_string()).collect::<Vec<_>>(), "resources":["weight","volume"],
        "travel":{"kind":"matrix","distances_m":distances,"durations_s":durations},
        "vehicles":(0..3).map(|i|json!({"id":format!("v{i}"),"start":0,"end":0,
            "capacity":[3.,5.],"shift":{"start_s":0.,"end_s":10000.}})).collect::<Vec<_>>(),
        "jobs":(0..n).map(|i|json!({"id":format!("j{i}"),"initial_load":[1.,(i%2+1)as f64],
            "activities":[{"id":"drop","kind":"delivery","load_change":[-1.,-((i%2+1)as f64)],
            "places":[{"location":i+1,"service_s":(i+1) as f64,"windows":[{"start_s":0.,"end_s":10000.}]}]}]})).collect::<Vec<_>>(),
        "objective":{"per_distance_m":2.,"per_duration_s":3.,"per_vehicle":7.},
        "config":{"time_limit_ms":1000,"max_iterations":0}
    })).unwrap()
}

// Independent exhaustive permutations and route-boundary enumerations. This
// does not use the subset recurrence or the scheduler to compute reference cost.
fn brute(p: &Problem, order: &mut Vec<usize>, remaining: &mut Vec<usize>, best: &mut f64) {
    if !remaining.is_empty() {
        for i in 0..remaining.len() {
            let j = remaining.remove(i);
            order.push(j);
            brute(p, order, remaining, best);
            order.pop();
            remaining.insert(i, j);
        }
        return;
    }
    let TravelData::Matrix {
        distances_m,
        durations_s,
    } = &p.travel
    else {
        unreachable!()
    };
    let arc =
        |a: usize, b: usize| distances_m[a][b].unwrap() * 2. + durations_s[a][b].unwrap() * 3.;
    for cuts in 0usize..1 << (order.len() - 1) {
        let vehicles = cuts.count_ones() as usize + 1;
        if vehicles > p.vehicles.len() {
            continue;
        }
        let mut cost = vehicles as f64 * 7.;
        let mut load = [0., 0.];
        let mut previous = 0;
        let mut valid = true;
        for (i, &j) in order.iter().enumerate() {
            for (d, value) in load.iter_mut().enumerate() {
                *value += p.jobs[j].initial(d);
            }
            cost += arc(previous, j + 1) + (j + 1) as f64 * 3.;
            previous = j + 1;
            if i + 1 == order.len() || cuts & (1 << i) != 0 {
                if load[0] > 3. || load[1] > 5. {
                    valid = false;
                    break;
                }
                cost += arc(previous, 0);
                previous = 0;
                load = [0., 0.];
            }
        }
        if valid {
            *best = best.min(cost);
        }
    }
}

#[test]
fn exact_directed_multiresource_cost_matches_independent_enumeration() {
    for seed in 0..5 {
        let p = instance(seed);
        let solution = solve(&p).unwrap();
        assert_eq!(solution.termination, "exact_subset_dp");
        verify(&p, &solution).unwrap();
        let mut optimum = f64::INFINITY;
        brute(
            &p,
            &mut vec![],
            &mut (0..p.jobs.len()).collect(),
            &mut optimum,
        );
        assert!(
            (solution.objective_cost - optimum).abs() < 1e-6,
            "seed={seed}, got={} ref={optimum}",
            solution.objective_cost
        );
    }
}

#[test]
fn exact_certificate_is_withheld_for_binding_or_passenger_constraints() {
    let mut p = instance(0);
    p.vehicles[0].no_mixed_passengers = true;
    assert!(routeforge::exact::solve_if_supported(&p).is_none());
    let mut p = instance(0);
    p.jobs[0].activities[0].places[0].windows[0].end_s = 20.;
    assert!(routeforge::exact::solve_if_supported(&p).is_none());
    let mut p = instance(0);
    p.vehicles[0].max_distance_m = Some(5.);
    assert!(routeforge::exact::solve_if_supported(&p).is_none());
}
