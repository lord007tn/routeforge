use routeforge::{
    Problem, Solution,
    model::{Statistics, StopRef, Unassigned},
    schedule::schedule,
    travel::Network,
};
use routeforge_business::{
    Contract, Costs, Piece, Policy, Request, ResultSet, Reward, Terms, Weights, evaluate, optimize,
};
use serde_json::json;
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn problem(distances: &[f64], vehicles: usize, capacity: f64) -> Problem {
    let coordinates: Vec<_> = std::iter::once([0., 0.])
        .chain(distances.iter().map(|&x| [x, 0.]))
        .collect();
    serde_json::from_value(json!({
        "locations": (0..coordinates.len()).map(|i| format!("node-{i}")).collect::<Vec<_>>(),
        "resources": ["pallets"],
        "travel": {"kind":"synthetic_euclidean", "coordinates_m":coordinates, "speed_mps":1.},
        "vehicles": (0..vehicles).map(|i| json!({
            "id":format!("truck-{i}"), "start":0, "end":0,
            "capacity":[capacity], "shift":{"start_s":0.,"end_s":20000.}
        })).collect::<Vec<_>>(),
        "jobs": distances.iter().enumerate().map(|(i,_)| json!({
            "id":format!("job-{i}"), "initial_load":[1.],
            "activities":[{"id":"deliver", "kind":"delivery", "load_change":[-1.],
                "places":[{"location":i+1,"service_s":0.,
                    "windows":[{"start_s":0.,"end_s":20000.}]}]}]
        })).collect::<Vec<_>>(),
        "config":{"time_limit_ms":1000,"max_iterations":0,"seed":17,"allow_partial":true}
    }))
    .unwrap()
}

fn terms(policy: Policy, contracts: Vec<Contract>) -> Terms {
    Terms {
        currency: "USD".into(),
        policy,
        weights: None,
        costs: Costs {
            per_km_minor: 100,
            per_hour_minor: 0,
            per_litre_minor: 0,
            per_vehicle_minor: 0,
        },
        contracts,
    }
}

fn contract(id: &str, pieces: &[(&str, u64)], revenue_minor: u64, reward: Reward) -> Contract {
    Contract {
        id: id.into(),
        revenue_minor,
        reward,
        pieces: pieces
            .iter()
            .map(|&(id, units)| Piece {
                job_id: id.into(),
                units,
            })
            .collect(),
    }
}

// Use the canonical scheduler for route construction, then its independent
// verifier for replay. Economic assertions do not depend on search randomness.
fn scheduled(p: &Problem, jobs_by_vehicle: &[Vec<usize>]) -> Solution {
    let net = Network::new(p);
    let routes: Vec<_> = jobs_by_vehicle
        .iter()
        .enumerate()
        .filter(|(_, jobs)| !jobs.is_empty())
        .map(|(vehicle, jobs)| {
            let stops: Vec<_> = jobs
                .iter()
                .map(|&job| StopRef { job, activity: 0 })
                .collect();
            schedule(p, &net, vehicle, &stops, None).unwrap()
        })
        .collect();
    let served: std::collections::HashSet<_> = jobs_by_vehicle.iter().flatten().copied().collect();
    let unassigned: Vec<_> = p
        .jobs
        .iter()
        .enumerate()
        .filter(|(i, _)| !served.contains(i))
        .map(|(_, j)| Unassigned {
            job_id: j.id.clone(),
            code: "fixture_omission".into(),
            detail: "Explicit optional omission".into(),
        })
        .collect();
    let full = unassigned.is_empty();
    let s = Solution {
        schema_version: 1,
        status: if full {
            "complete_feasible"
        } else {
            "partial_feasible"
        }
        .into(),
        dispatchable: (full || p.config.allow_partial)
            && p.required_job_ids
                .iter()
                .all(|id| !unassigned.iter().any(|u| &u.job_id == id)),
        termination: "deterministic_fixture".into(),
        total_distance_m: routes.iter().map(|r| r.distance_m).sum(),
        total_duration_s: routes.iter().map(|r| r.duration_s).sum(),
        total_fuel_used_l: routes.iter().map(|r| r.fuel_used_l).sum(),
        objective_cost: routes.iter().map(|r| r.objective_cost).sum(),
        unassigned_priority: p
            .jobs
            .iter()
            .enumerate()
            .filter(|(i, _)| !served.contains(i))
            .map(|(_, j)| j.priority)
            .sum(),
        routes,
        unassigned,
        statistics: Statistics::default(),
        data: p.provenance.clone(),
        warnings: vec![],
    };
    routeforge::verify(p, &s).unwrap();
    s
}

fn request(p: Problem, policy: Policy) -> Request {
    Request {
        terms: terms(
            policy,
            vec![contract(
                "loss-making",
                &[("job-0", 1)],
                50,
                Reward::AllOrNothing,
            )],
        ),
        problem: p,
        time_limit_ms: 5000,
        max_candidates: 4,
    }
}

#[test]
fn actual_optimizer_honors_declared_business_policy() {
    for (policy, expected_jobs, expected_contribution) in [
        (Policy::ServiceFirst, 1, -150),
        (Policy::ProfitFirst, 0, 0),
        (Policy::TimeFirst, 0, 0),
        (Policy::CostFirst, 0, 0),
    ] {
        let req = request(problem(&[1000.], 1, 1.), policy);
        let result = optimize(&req).unwrap();
        assert!(result.within_budget);
        assert!(!result.global_optimality_proven);
        assert_eq!(result.generated_candidates, 2);
        let best = result.best.unwrap();
        assert_eq!(best.evaluation.served_jobs, expected_jobs);
        assert_eq!(
            best.evaluation.projected_contribution_minor,
            expected_contribution
        );
        routeforge::verify(&req.problem, &best.solution).unwrap();
    }
}

#[test]
fn required_loss_making_delivery_remains_an_obligation() {
    let mut p = problem(&[1000.], 1, 1.);
    p.required_job_ids = vec!["job-0".into()];
    let req = request(p, Policy::ProfitFirst);
    let best = optimize(&req).unwrap().best.unwrap();
    assert_eq!(best.evaluation.projected_contribution_minor, -150);
    assert_eq!(best.evaluation.served_jobs, 1);
    assert!(best.solution.unassigned.is_empty());
    assert!(best.solution.dispatchable);
}

#[test]
fn weighted_policy_trades_profit_against_time_and_retains_required_work() {
    let mut req = request(problem(&[1000.], 1, 1.), Policy::Weighted);
    req.terms.contracts[0].revenue_minor = 300;
    req.terms.weights = Some(Weights {
        profit: 1,
        ..Weights::default()
    });
    let best = optimize(&req).unwrap().best.unwrap();
    assert_eq!(best.evaluation.served_jobs, 1);
    assert_eq!(best.evaluation.projected_contribution_minor, 100);
    assert_eq!(best.evaluation.weighted_score, Some(360_000_000));

    req.terms.weights.as_mut().unwrap().time = 3600;
    let best = optimize(&req).unwrap().best.unwrap();
    assert_eq!(best.evaluation.served_jobs, 0);
    assert_eq!(best.evaluation.weighted_score, Some(0));

    req.problem.required_job_ids = vec!["job-0".into()];
    let best = optimize(&req).unwrap().best.unwrap();
    assert_eq!(best.evaluation.served_jobs, 1);
    // 100 profit points minus 2000 seconds at 3600 points/hour.
    assert_eq!(best.evaluation.weighted_score, Some(-6_840_000_000));
    routeforge::verify(&req.problem, &best.solution).unwrap();
}

#[test]
fn weighted_policy_requires_explicit_nonzero_weights_and_checks_extreme_values() {
    let p = problem(&[1000.], 1, 1.);
    let mut t = terms(Policy::Weighted, vec![]);
    assert!(t.validate(&p).is_err());
    t.weights = Some(Weights::default());
    assert!(t.validate(&p).is_err());
    t.weights = Some(Weights {
        profit: u32::MAX,
        cost: u32::MAX,
        time: u32::MAX,
        service: u32::MAX,
    });
    t.costs.per_vehicle_minor = u64::MAX - 200;
    let e = evaluate(&p, &t, &scheduled(&p, &[vec![0]])).unwrap();
    assert!(e.weighted_score.unwrap() < 0);
    t.policy = Policy::ProfitFirst;
    assert!(t.validate(&p).is_err());
}

#[test]
fn fleet_bundle_revenue_is_awarded_once_across_two_trucks() {
    let p = problem(&[1000., 2000.], 2, 1.);
    let t = terms(
        Policy::ProfitFirst,
        vec![contract(
            "split-order",
            &[("job-0", 1), ("job-1", 2)],
            1000,
            Reward::AllOrNothing,
        )],
    );
    let full = scheduled(&p, &[vec![0], vec![1]]);
    let e = evaluate(&p, &t, &full).unwrap();
    assert_eq!(full.routes.len(), 2);
    assert_eq!(e.projected_revenue_minor, 1000);
    assert_eq!(e.operating_cost_minor, 600);
    assert_eq!(e.projected_contribution_minor, 400);
    assert_eq!(e.contracts.len(), 1);
    assert_eq!(e.contracts[0].completed_units, 3);
    assert!(e.contracts[0].complete);
}

#[test]
fn incomplete_fleet_bundle_receives_zero_even_when_one_truck_delivers() {
    let p = problem(&[1000., 2000.], 2, 1.);
    let t = terms(
        Policy::ProfitFirst,
        vec![contract(
            "split-order",
            &[("job-0", 1), ("job-1", 2)],
            1000,
            Reward::AllOrNothing,
        )],
    );
    let partial = scheduled(&p, &[vec![0], vec![]]);
    let e = evaluate(&p, &t, &partial).unwrap();
    assert_eq!(e.projected_revenue_minor, 0);
    assert_eq!(e.operating_cost_minor, 200);
    assert_eq!(e.projected_contribution_minor, -200);
    assert_eq!(e.contracts[0].completed_units, 1);
    assert_eq!(e.contracts[0].total_units, 3);
    assert!(!e.contracts[0].complete);
}

#[test]
fn proportional_units_round_down_without_float_money() {
    let p = problem(&[1000., 2000.], 2, 1.);
    let s = scheduled(&p, &[vec![], vec![1]]);
    let t = terms(
        Policy::ServiceFirst,
        vec![contract(
            "part-paid",
            &[("job-0", 1), ("job-1", 2)],
            100,
            Reward::ProportionalPieces,
        )],
    );
    let e = evaluate(&p, &t, &s).unwrap();
    assert_eq!(e.projected_revenue_minor, 66);
    assert_eq!(e.contracts[0].completed_units, 2);
    assert!(!e.contracts[0].complete);
    let t = terms(
        Policy::ServiceFirst,
        vec![contract(
            "large-integer",
            &[("job-0", 1), ("job-1", u64::MAX - 1)],
            u64::MAX,
            Reward::ProportionalPieces,
        )],
    );
    assert_eq!(
        evaluate(&p, &t, &s).unwrap().projected_revenue_minor,
        u64::MAX - 1
    );
}

#[test]
fn physical_quantization_and_component_charges_round_up() {
    let p = problem(&[0.0001], 1, 1.);
    let s = scheduled(&p, &[vec![0]]);
    let mut t = terms(Policy::ServiceFirst, vec![]);
    t.costs.per_km_minor = 1;
    t.costs.per_hour_minor = 1;
    t.costs.per_vehicle_minor = 1;
    // 0.2 mm is billed as 1 mm, 0.2 ms as 1 ms; each positive
    // route component rounds independently to one minor unit.
    assert_eq!(evaluate(&p, &t, &s).unwrap().operating_cost_minor, 3);
}

#[test]
fn overflow_is_an_error_instead_of_saturated_or_wrapped_money() {
    let p = problem(&[1000., 2000.], 2, 1.);
    let s = scheduled(&p, &[vec![0], vec![1]]);
    let mut t = terms(Policy::ServiceFirst, vec![]);
    t.costs.per_km_minor = u64::MAX;
    assert!(
        evaluate(&p, &t, &s)
            .unwrap_err()
            .iter()
            .any(|e| e.contains("cost overflow"))
    );
    t.costs.per_km_minor = 0;
    t.costs.per_vehicle_minor = u64::MAX;
    assert!(
        evaluate(&p, &t, &s)
            .unwrap_err()
            .iter()
            .any(|e| e.contains("fleet operating cost overflow"))
    );
    let t = terms(
        Policy::ServiceFirst,
        vec![
            contract("a", &[("job-0", 1)], u64::MAX, Reward::AllOrNothing),
            contract("b", &[("job-1", 1)], 1, Reward::AllOrNothing),
        ],
    );
    assert!(
        t.validate(&p)
            .unwrap_err()
            .iter()
            .any(|e| e.contains("revenue overflow"))
    );
    let t = terms(
        Policy::ServiceFirst,
        vec![contract(
            "unit-overflow",
            &[("job-0", u64::MAX), ("job-1", 1)],
            1,
            Reward::ProportionalPieces,
        )],
    );
    assert!(
        t.validate(&p)
            .unwrap_err()
            .iter()
            .any(|e| e.contains("units overflow"))
    );
}

#[test]
fn physical_replay_rejects_tampered_plan_before_valuing_it() {
    let p = problem(&[1000.], 1, 1.);
    let mut s = scheduled(&p, &[vec![0]]);
    s.routes[0].distance_m = 0.;
    s.total_distance_m = 0.;
    assert!(evaluate(&p, &terms(Policy::ProfitFirst, vec![]), &s).is_err());
}

#[test]
fn billing_uses_replayed_metrics_across_a_sub_tolerance_rounding_boundary() {
    let p = problem(&[1000.0000001], 1, 1.);
    let mut s = scheduled(&p, &[vec![0]]);
    let mut t = terms(Policy::ProfitFirst, vec![]);
    t.costs.per_km_minor = 1_000_000;
    assert_eq!(
        evaluate(&p, &t, &s).unwrap().operating_cost_minor,
        2_000_001
    );
    // Physical verification intentionally permits a small reporting tolerance.
    // It must not let caller-provided totals shave a separately rounded charge.
    s.routes[0].distance_m = 2000.;
    s.total_distance_m = 2000.;
    routeforge::verify(&p, &s).unwrap();
    assert_eq!(
        evaluate(&p, &t, &s).unwrap().operating_cost_minor,
        2_000_001
    );
}

#[test]
fn unknown_duplicate_and_zero_unit_contract_membership_is_rejected() {
    let p = problem(&[1000., 2000.], 2, 1.);
    for contracts in [
        vec![contract(
            "unknown",
            &[("not-a-job", 1)],
            10,
            Reward::AllOrNothing,
        )],
        vec![contract(
            "duplicate-piece",
            &[("job-0", 1), ("job-0", 1)],
            10,
            Reward::AllOrNothing,
        )],
        vec![
            contract("a", &[("job-0", 1)], 10, Reward::AllOrNothing),
            contract("b", &[("job-0", 1)], 10, Reward::AllOrNothing),
        ],
        vec![
            contract("same", &[("job-0", 1)], 10, Reward::AllOrNothing),
            contract("same", &[("job-1", 1)], 10, Reward::AllOrNothing),
        ],
        vec![contract(
            "zero",
            &[("job-0", 0)],
            10,
            Reward::ProportionalPieces,
        )],
        vec![contract("empty", &[], 10, Reward::AllOrNothing)],
    ] {
        assert!(terms(Policy::ServiceFirst, contracts).validate(&p).is_err());
    }
    let mut t = terms(Policy::ServiceFirst, vec![]);
    t.currency = "usd".into();
    assert!(t.validate(&p).is_err());
}

#[test]
fn non_partial_dispatch_cannot_be_silently_enabled_by_profit_policy() {
    let mut p = problem(&[1000.], 1, 1.);
    p.config.allow_partial = false;
    let best = optimize(&request(p, Policy::ProfitFirst))
        .unwrap()
        .best
        .unwrap();
    assert_eq!(best.evaluation.served_jobs, 1);
    assert_eq!(best.evaluation.projected_contribution_minor, -150);
}

#[test]
fn cli_roundtrips_canonical_request_and_verified_result_as_json() {
    let req = request(problem(&[1000.], 1, 1.), Policy::ProfitFirst);
    let mut child = Command::new(env!("CARGO_BIN_EXE_routeforge-business"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(&req).unwrap())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let result: ResultSet = serde_json::from_slice(&out.stdout).unwrap();
    let best = result.best.unwrap();
    assert_eq!(best.evaluation.currency, "USD");
    assert_eq!(best.evaluation.served_jobs, 0);
    assert_eq!(best.evaluation.projected_contribution_minor, 0);
    routeforge::verify(&req.problem, &best.solution).unwrap();
}

fn profit_request(distances: &[f64], revenues: &[u64], max_candidates: usize) -> Request {
    let mut t = terms(
        Policy::ProfitFirst,
        (0..distances.len())
            .map(|i| {
                let job = format!("job-{i}");
                contract(
                    &format!("c-{i}"),
                    &[(job.as_str(), 1)],
                    revenues[i],
                    Reward::AllOrNothing,
                )
            })
            .collect(),
    );
    t.costs.per_km_minor = 10;
    let mut p = problem(distances, 1, distances.len() as f64);
    // Every selection is physically servable; only money separates them.
    p.vehicles[0].shift.end_s = 1e6;
    for job in &mut p.jobs {
        job.activities[0].places[0].windows[0].end_s = 1e6;
    }
    Request {
        problem: p,
        terms: t,
        time_limit_ms: 5000,
        max_candidates,
    }
}

fn served(plan: &routeforge_business::Plan) -> Vec<String> {
    let mut ids: Vec<String> = plan
        .solution
        .routes
        .iter()
        .flat_map(|r| r.stops.iter().map(|s| format!("job-{}", s.job)))
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

#[test]
fn a_cheap_contract_alone_is_selected_over_costly_high_revenue_work() {
    // Contributions: none 0, A -300, B -290, C 60, AB -210, AC -240, BC -230, ABC -150.
    let req = profit_request(&[-20000., -19000., 1000.], &[100, 90, 80], 128);
    let result = optimize(&req).unwrap();
    assert!(result.within_budget);
    let generated = result.generated_candidates;
    let best = result.best.unwrap();
    assert_eq!(served(&best), ["job-2"]);
    assert_eq!(best.evaluation.projected_revenue_minor, 80);
    assert_eq!(best.evaluation.operating_cost_minor, 20);
    assert_eq!(best.evaluation.projected_contribution_minor, 60);
    routeforge::verify(&req.problem, &best.solution).unwrap();
    // All eight subsets of the three contracts fit within the cap.
    assert_eq!(generated, 8);
}

#[test]
fn two_nearby_contracts_profitable_only_together_are_selected_together() {
    // A truck costs 100; either delivery alone loses, both together earn 18.
    let mut req = profit_request(&[1000., 1100., -20000.], &[70, 70, 100], 128);
    req.terms.costs.per_vehicle_minor = 100;
    let best = optimize(&req).unwrap().best.unwrap();
    assert_eq!(served(&best), ["job-0", "job-1"]);
    assert_eq!(best.evaluation.projected_contribution_minor, 140 - 22 - 100);
    routeforge::verify(&req.problem, &best.solution).unwrap();
}

#[test]
fn a_cheap_contract_is_tried_alone_when_subsets_exceed_the_candidate_cap() {
    // Nine contracts make 512 subsets; the bounded portfolio still tries each
    // contract alone after its revenue prefixes.
    // Far work in both directions loses money in every combination.
    let mut distances: Vec<f64> = (0..8)
        .map(|i| {
            if i % 2 == 0 {
                -50000. - 100. * i as f64
            } else {
                50000. + 100. * i as f64
            }
        })
        .collect();
    distances.push(1000.);
    let mut revenues: Vec<u64> = (0..8).map(|i| 100 + i).collect();
    revenues.push(80);
    let req = profit_request(&distances, &revenues, 32);
    let result = optimize(&req).unwrap();
    assert!(result.generated_candidates <= 32);
    let best = result.best.unwrap();
    assert_eq!(served(&best), ["job-8"]);
    assert_eq!(best.evaluation.projected_contribution_minor, 60);
}
