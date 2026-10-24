use routeforge::{
    dynamic::{ReplanRequest, replan, verify_replan},
    model::*,
    schedule::{schedule, sequence_loads},
    session::{Command, Session},
    solve,
    travel::Network,
    verify,
};
use serde_json::{Value, json};

fn problem() -> Problem {
    serde_json::from_value(json!({
        "locations":["depot","food-pickup","food-drop","chemical-pickup","chemical-drop"],
        "resources":["kg"],
        "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[1.,0.],[2.,0.],[3.,0.],[4.,0.]],"speed_mps":1.},
        "vehicles":[{"id":"truck","start":0,"end":0,"capacity":[10.],"shift":{"start_s":0.,"end_s":100.}}],
        "cargo_policy":{"classes":["food","chemical"],"incompatible_pairs":[["food","chemical"]]},
        "jobs": [pair("food","food",1,2),pair("chemical","chemical",3,4)],
        "config":{"time_limit_ms":500,"max_iterations":0,"insertion_beam":64,"schedule_beam":8}
    })).unwrap()
}
fn pair(id: &str, class: &str, pickup: usize, drop: usize) -> Value {
    json!({"id":id,"cargo":{"class_id":class,"resource":"kg"},"activities":[
        {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":pickup,"windows":[{"start_s":0.,"end_s":100.}]}]},
        {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":drop,"windows":[{"start_s":0.,"end_s":100.}]}]}
    ]})
}
fn refs(indices: &[(usize, usize)]) -> Vec<StopRef> {
    indices
        .iter()
        .map(|&(job, activity)| StopRef { job, activity })
        .collect()
}
fn request(p: Problem) -> ReplanRequest {
    serde_json::from_value(json!({
        "revision":2,"previous_revision":1,"now_s":1.,"problem":p,
        "vehicle_states":[{"vehicle_id":"truck","location":1,"available_from_s":1.,"fuel_l":null,
            "distance_consumed_m":1.,"stops_consumed":1,"visited_locations":[1],"route_started_at_s":0.,
            "onboard":[{"job_id":"food","load":[1.]}]}],
        "completed":[{"vehicle_id":"truck","job_id":"food","activity_id":"pickup","place_index":0,"departure_s":1.}]
    })).unwrap()
}
fn chilled(p: &mut Problem) {
    p.vehicles[0].cargo = Some(CargoCapability {
        equipment: vec!["certified-fridge".into()],
        temperature_c: Some(TemperatureRange {
            min_c: 3.,
            max_c: 6.,
        }),
        no_mixed_classes: false,
    });
    let cargo = p.jobs[0].cargo.as_mut().unwrap();
    cargo.required_equipment = vec!["certified-fridge".into()];
    cargo.temperature_c = Some(TemperatureRange {
        min_c: 2.,
        max_c: 8.,
    });
}

#[test]
fn incompatibility_is_symmetric_and_sequential_reuse_is_valid() {
    let p = problem();
    p.validate().unwrap();
    for order in [
        refs(&[(0, 0), (1, 0), (0, 1), (1, 1)]),
        refs(&[(1, 0), (0, 0), (1, 1), (0, 1)]),
    ] {
        assert_eq!(
            sequence_loads(&p, &p.vehicles[0], &order).unwrap_err().code,
            "cargo_mixing"
        );
    }
    for order in [
        refs(&[(0, 0), (0, 1), (1, 0), (1, 1)]),
        refs(&[(1, 0), (1, 1), (0, 0), (0, 1)]),
    ] {
        schedule(&p, &Network::new(&p), 0, &order, None).unwrap();
    }
    let solution = solve(&p).unwrap();
    assert!(solution.unassigned.is_empty());
    verify(&p, &solution).unwrap();
}

#[test]
fn vehicle_can_allow_mixing_or_require_one_class_at_a_time() {
    let mut p = problem();
    p.cargo_policy.incompatible_pairs.clear();
    let overlap = refs(&[(0, 0), (1, 0), (0, 1), (1, 1)]);
    sequence_loads(&p, &p.vehicles[0], &overlap).unwrap();
    p.vehicles[0].cargo = Some(CargoCapability {
        no_mixed_classes: true,
        ..CargoCapability::default()
    });
    assert_eq!(
        sequence_loads(&p, &p.vehicles[0], &overlap)
            .unwrap_err()
            .code,
        "cargo_mixing"
    );
    p.jobs[1].cargo.as_mut().unwrap().class_id = "food".into();
    sequence_loads(&p, &p.vehicles[0], &overlap).unwrap();
}

#[test]
fn simultaneous_depot_load_is_checked_before_the_first_delivery() {
    let mut p = problem();
    for job in &mut p.jobs {
        job.initial_load = vec![1.];
        job.activities.remove(0);
    }
    p.validate().unwrap();
    assert_eq!(
        sequence_loads(&p, &p.vehicles[0], &refs(&[(0, 0), (1, 0)]))
            .unwrap_err()
            .code,
        "cargo_mixing"
    );
    let solution = solve(&p).unwrap();
    assert_eq!(solution.unassigned.len(), 1);
    verify(&p, &solution).unwrap();
}

#[test]
fn cargo_presence_uses_the_declared_resource_and_partial_unloads_stay_active() {
    let mut p = problem();
    p.resources.push("pallets".into());
    p.vehicles[0].capacity.push(10.);
    for job in &mut p.jobs {
        job.cargo.as_mut().unwrap().resource = "pallets".into();
        for activity in &mut job.activities {
            activity.load_change.push(activity.load_change[0]);
        }
    }
    let mut partial = p.jobs[0].activities[1].clone();
    partial.id = "partial-drop".into();
    partial.load_change = vec![-0.5, -0.5];
    p.jobs[0].activities[1].load_change = vec![-0.5, -0.5];
    p.jobs[0].activities.insert(1, partial);
    p.validate().unwrap();
    let order = refs(&[(0, 0), (0, 1), (1, 0), (0, 2), (1, 1)]);
    assert_eq!(
        sequence_loads(&p, &p.vehicles[0], &order).unwrap_err().code,
        "cargo_mixing"
    );
    sequence_loads(
        &p,
        &p.vehicles[0],
        &refs(&[(0, 0), (0, 1), (0, 2), (1, 0), (1, 1)]),
    )
    .unwrap();
}

#[test]
fn thermal_admission_requires_equipment_and_contained_maintained_bounds() {
    let mut p = problem();
    chilled(&mut p);
    let order = refs(&[(0, 0), (0, 1)]);
    sequence_loads(&p, &p.vehicles[0], &order).unwrap();
    for maintained in [
        None,
        Some(TemperatureRange {
            min_c: 0.,
            max_c: 10.,
        }),
        Some(TemperatureRange {
            min_c: -20.,
            max_c: -15.,
        }),
    ] {
        p.vehicles[0].cargo.as_mut().unwrap().temperature_c = maintained;
        assert_eq!(
            sequence_loads(&p, &p.vehicles[0], &order).unwrap_err().code,
            "vehicle_compatibility"
        );
    }
    chilled(&mut p);
    p.vehicles[0].cargo.as_mut().unwrap().equipment.clear();
    assert!(sequence_loads(&p, &p.vehicles[0], &order).is_err());
    chilled(&mut p);
    p.vehicles[0].cargo.as_mut().unwrap().temperature_c = Some(TemperatureRange {
        min_c: 2.,
        max_c: 8.00000001,
    });
    assert!(
        sequence_loads(&p, &p.vehicles[0], &order).is_err(),
        "thermal safety bounds are not widened by EPS"
    );
}

#[test]
fn malformed_cargo_metadata_is_rejected() {
    let p = problem();
    for mutate in 0..8 {
        let mut bad = p.clone();
        match mutate {
            0 => bad.jobs[0].cargo.as_mut().unwrap().resource = "unknown".into(),
            1 => bad.jobs[0].cargo.as_mut().unwrap().class_id = "unknown".into(),
            2 => bad.cargo_policy.classes.push("food".into()),
            3 => bad
                .cargo_policy
                .incompatible_pairs
                .push(["chemical".into(), "food".into()]),
            4 => bad.cargo_policy.incompatible_pairs[0][1] = "unknown".into(),
            5 => {
                bad.jobs[0].cargo.as_mut().unwrap().temperature_c = Some(TemperatureRange {
                    min_c: 8.,
                    max_c: 2.,
                })
            }
            6 => {
                bad.jobs[0].cargo.as_mut().unwrap().temperature_c = Some(TemperatureRange {
                    min_c: f64::NAN,
                    max_c: 8.,
                })
            }
            _ => {
                bad.vehicles[0].cargo = Some(CargoCapability {
                    temperature_c: Some(TemperatureRange {
                        min_c: -274.,
                        max_c: 8.,
                    }),
                    ..CargoCapability::default()
                })
            }
        }
        assert!(bad.validate().is_err(), "mutation {mutate}");
    }
    let mut unknown = serde_json::to_value(p).unwrap();
    unknown["jobs"][0]["cargo"]["maximum_exposure_s"] = json!(60.);
    assert!(serde_json::from_value::<Problem>(unknown).is_err());
}

#[test]
fn independent_verifier_rejects_a_plan_generated_without_conflict_rules() {
    let p = problem();
    let mut relaxed = p.clone();
    relaxed.cargo_policy.incompatible_pairs.clear();
    let route = schedule(
        &relaxed,
        &Network::new(&relaxed),
        0,
        &refs(&[(0, 0), (1, 0), (0, 1), (1, 1)]),
        None,
    )
    .unwrap();
    let mut solution = solve(&relaxed).unwrap();
    solution.total_distance_m = route.distance_m;
    solution.total_duration_s = route.duration_s;
    solution.total_fuel_used_l = route.fuel_used_l;
    solution.objective_cost = route.objective_cost;
    solution.routes = vec![route];
    verify(&relaxed, &solution).unwrap();
    assert!(
        verify(&p, &solution)
            .unwrap_err()
            .join(" ")
            .contains("incompatible cargo")
    );
}

#[test]
fn independent_verifier_checks_declared_equipment_and_temperature() {
    let mut p = problem();
    chilled(&mut p);
    let solution = solve(&p).unwrap();
    assert!(solution.unassigned.is_empty());
    p.vehicles[0].cargo.as_mut().unwrap().temperature_c = Some(TemperatureRange {
        min_c: 0.,
        max_c: 10.,
    });
    assert!(
        verify(&p, &solution)
            .unwrap_err()
            .join(" ")
            .contains("cargo equipment/temperature")
    );
}

#[test]
fn replay_metrics_do_not_price_tolerated_reported_totals_or_departure_nudges() {
    let mut p = problem();
    p.jobs.truncate(1);
    p.vehicles[0].fixed_start = true;
    p.jobs[0].activities[0].places[0].service_s = 7.;
    let mut solution = solve(&p).unwrap();
    let original = routeforge::verify::replay_metrics(&p, &solution).unwrap();
    assert_eq!(original.routes[0].distance_m, 4.);
    assert_eq!(original.routes[0].duration_s, 11.);
    assert_eq!(original.routes[0].fuel_used_l, 0.);
    solution.routes[0].distance_m += 0.00005;
    solution.routes[0].duration_s += 0.00005;
    solution.routes[0].fuel_used_l += 0.00005;
    solution.total_distance_m += 0.00005;
    solution.total_duration_s += 0.00005;
    solution.total_fuel_used_l += 0.00005;
    for visit in solution.routes[0].visits.iter_mut().skip(1) {
        visit.departure_s += 0.00005;
    }
    let replay = routeforge::verify::replay_metrics(&p, &solution).unwrap();
    assert_eq!(replay.routes[0].distance_m, 4.);
    assert_eq!(replay.routes[0].duration_s, 11.);
    assert_eq!(replay.total_duration_s, 11.);
    assert_eq!(replay.routes[0].fuel_used_l, 0.);
}

#[test]
fn live_replanning_keeps_cargo_load_and_rejects_lost_refrigeration() {
    let mut p = problem();
    chilled(&mut p);
    let request = request(p);
    let result = replan(&request).unwrap();
    verify_replan(&request, &result).unwrap();
    assert!(result.solution.dispatchable);
    assert_eq!(result.residual_problem.jobs[0].initial_load, vec![1.]);
    assert!(result.residual_problem.jobs[0].cargo.is_some());
    let mut failed = request.clone();
    failed.problem.vehicles[0].cargo = None;
    assert!(
        replan(&failed)
            .unwrap_err()
            .join(" ")
            .contains("observed cargo")
    );
}

#[test]
fn observed_incompatible_load_cannot_be_repaired_by_reordering_the_future() {
    let mut request = request(problem());
    request.now_s = 3.;
    let state = &mut request.vehicle_states[0];
    state.available_from_s = 3.;
    state.location = 3;
    state.distance_consumed_m = 3.;
    state.stops_consumed = 2;
    state.visited_locations.push(3);
    state
        .onboard
        .push(serde_json::from_value(json!({"job_id":"chemical","load":[1.]})).unwrap());
    request.completed.push(serde_json::from_value(json!({"vehicle_id":"truck","job_id":"chemical","activity_id":"pickup","place_index":0,"departure_s":3.})).unwrap());
    assert!(
        replan(&request)
            .unwrap_err()
            .join(" ")
            .contains("simultaneous onboard cargo")
    );
}

#[test]
fn completed_cargo_definitions_and_global_class_policy_are_append_only() {
    let p = problem();
    let mut session = Session::default();
    session
        .apply(Command::Initialize {
            event_id: "initialize".into(),
            revision: 1,
            problem: Box::new(p.clone()),
        })
        .unwrap();
    session
        .apply(Command::Replan {
            event_id: "pickup".into(),
            base_revision: 1,
            request: Box::new(request(p.clone())),
        })
        .unwrap();
    for change_policy in [false, true] {
        let mut update = request(p.clone());
        update.revision = 3;
        update.previous_revision = Some(2);
        update.now_s = 2.;
        update.vehicle_states[0].available_from_s = 2.;
        if change_policy {
            update.problem.cargo_policy.incompatible_pairs.clear();
        } else {
            update.problem.jobs[0].cargo.as_mut().unwrap().class_id = "chemical".into();
        }
        let error = session
            .apply(Command::Replan {
                event_id: format!("rewrite-{change_policy}"),
                base_revision: 2,
                request: Box::new(update),
            })
            .unwrap_err();
        assert!(error.join(" ").contains("semantics"));
        assert_eq!(session.revision(), Some(2));
    }
}

#[test]
fn specialized_backends_decline_cargo_instead_of_ignoring_it() {
    let mut p = problem();
    for job in &mut p.jobs {
        job.initial_load = vec![1.];
        job.activities.remove(0);
    }
    let mut without = p.clone();
    without.cargo_policy = CargoPolicy::default();
    for job in &mut without.jobs {
        job.cargo = None;
    }
    assert!(routeforge::static_search::supports(&without));
    assert!(routeforge::route_pool::supports(&without));
    assert!(routeforge::exact::solve_if_supported(&without).is_some());
    assert!(!routeforge::static_search::supports(&p));
    assert!(!routeforge::route_pool::supports(&p));
    assert!(!routeforge::savings::supports(&p));
    assert!(!routeforge::penalized_population::supports(&p));
    assert!(!routeforge::dynamic_memetic::supports(&p));
    assert!(routeforge::exact::solve_if_supported(&p).is_none());
}

#[test]
fn unrelated_capacity_service_and_passenger_contracts_still_apply() {
    let mut p = problem();
    p.resources.push("seats".into());
    p.vehicles[0].capacity.push(2.);
    p.vehicles[0].allowed_passenger_groups = vec![PassengerGroup::Female];
    for job in &mut p.jobs {
        for activity in &mut job.activities {
            activity.load_change.push(0.);
        }
    }
    p.jobs[0].passenger_group = Some(PassengerGroup::Male);
    p.jobs[0].activities[0].load_change[1] = 1.;
    p.jobs[0].activities[1].load_change[1] = -1.;
    assert!(sequence_loads(&p, &p.vehicles[0], &refs(&[(0, 0), (0, 1)])).is_err());
    p.jobs[0].passenger_group = Some(PassengerGroup::Female);
    p.jobs[0].activities[0].places[0].service_s = 9.;
    let route = schedule(&p, &Network::new(&p), 0, &refs(&[(0, 0), (0, 1)]), None).unwrap();
    assert_eq!(
        route.visits[1].departure_s - route.visits[1].service_start_s,
        9.
    );
    p.vehicles[0].capacity[0] = 0.5;
    assert!(sequence_loads(&p, &p.vehicles[0], &refs(&[(0, 0), (0, 1)])).is_err());
}
