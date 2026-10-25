//! Synthetic rich feasibility case with an independently replayed constructed witness.
use routeforge::{model::*, schedule::schedule, travel::Network};
use routeforge_business::{Contract, Costs, Piece, Policy, Request, Reward, Terms};
use serde_json::json;
use std::{env, fs, path::PathBuf, time::Instant};

fn main() {
    let args: Vec<_> = env::args().collect();
    let jobs: usize = args.get(1).expect("jobs").parse().expect("integer jobs");
    let vehicles: usize = args
        .get(2)
        .expect("vehicles")
        .parse()
        .expect("integer vehicles");
    let ms: u64 = args
        .get(3)
        .expect("milliseconds")
        .parse()
        .expect("integer milliseconds");
    let artifact_dir = args.get(4).map(PathBuf::from);
    if let Some(directory) = &artifact_dir {
        fs::create_dir_all(directory).expect("artifact directory");
    }
    assert!(jobs > 0 && vehicles >= 6);
    let started = Instant::now();
    let mut coordinates = vec![[0., 0.]];
    let mut fleet = Vec::new();
    for v in 0..vehicles {
        let passenger = v % 6 >= 3;
        fleet.push(json!({
            "id":format!("v{v}"),"start":0,"end":0,"shift":{"start_s":0.,"end_s":30000.},
            "capacity":if passenger {vec![0.,40.]} else {vec![1200.,0.]},
            "allowed_passenger_groups":match v%6 {3=>vec!["female"],4=>vec!["male"],_=>vec!["female","male","unspecified"]},
            "no_mixed_passengers":v%6==5,
            "cargo":if v%6==0 {json!({"equipment":["refrigerated"],"temperature_c":{"min_c":3.,"max_c":6.}})} else {serde_json::Value::Null},
            "max_distance_m":500000.,"max_route_duration_s":30000.,
            "fuel":{"tank_l":100.,"initial_l":100.,"reserve_l":5.,"litres_per_km":0.2,"idle_litres_per_hour":0.3}
        }));
    }
    let mut requests = Vec::new();
    for j in 0..jobs {
        let owner = j % vehicles;
        let x = (owner % 12) as f64 * 2000. + (j / vehicles % 10) as f64 * 20.;
        let y = (owner / 12) as f64 * 1500.;
        coordinates.push([x + 50., y + 100.]);
        coordinates.push([x + 100., y + 200.]);
        let passenger = owner % 6 >= 3;
        let load = if passenger {
            vec![0., 1.]
        } else {
            vec![10., 0.]
        };
        let minus: Vec<_> = load.iter().map(|x| -x).collect();
        let cargo = match owner % 6 {
            0 => {
                json!({"class_id":"food","resource":"kg","required_equipment":["refrigerated"],"temperature_c":{"min_c":2.,"max_c":8.}})
            }
            1 => json!({"class_id":"food","resource":"kg"}),
            2 => json!({"class_id":"hazard","resource":"kg"}),
            _ => serde_json::Value::Null,
        };
        let group = if !passenger {
            serde_json::Value::Null
        } else {
            json!(
                if owner % 6 == 3 || (owner % 6 == 5 && (j / vehicles) % 2 == 0) {
                    "female"
                } else {
                    "male"
                }
            )
        };
        requests.push(json!({"id":format!("j{j}"),"cargo":cargo,"passenger_group":group,
            "allowed_vehicle_ids":[format!("v{owner}")],"max_ride_time_s":20000.,
            "activities":[
                {"id":"pickup","kind":"pickup","load_change":load,"places":[{"location":2*j+1,"service_s":60.,"windows":[{"start_s":0.,"end_s":10000.},{"start_s":12000.,"end_s":27000.}]}]},
                {"id":"deliver","kind":"delivery","load_change":minus,"places":[{"location":2*j+2,"service_s":90.,"windows":[{"start_s":0.,"end_s":28000.}]}]}
            ]}));
    }
    let p:Problem=serde_json::from_value(json!({
        "locations":(0..coordinates.len()).map(|i|format!("loc{i}")).collect::<Vec<_>>(),
        "resources":["kg","seats"],"cargo_policy":{"classes":["food","hazard"],"incompatible_pairs":[["food","hazard"]]},
        "travel":{"kind":"synthetic_euclidean","coordinates_m":coordinates,"speed_mps":12.},
        "vehicles":fleet,"jobs":requests,"required_job_ids":(0..jobs).map(|j|format!("j{j}")).collect::<Vec<_>>(),
        "conditions":[
            {"kind":"traffic","start_s":1000.,"end_s":2500.,"duration_multiplier":1.2,"source":"synthetic_congestion"},
            {"kind":"weather","start_s":4000.,"end_s":5000.,"duration_multiplier":1.1,"fuel_multiplier":1.05,"source":"synthetic_weather_assumption"}
        ],"config":{"time_limit_ms":ms,"max_iterations":100,"parallelism":1,"seed":20261019}
    })).expect("canonical fixture");
    p.validate().expect("fixture valid");
    let net = Network::new(&p);
    let mut routes = Vec::new();
    for v in 0..vehicles {
        let stops: Vec<_> = (v..jobs)
            .step_by(vehicles)
            .flat_map(|job| [StopRef { job, activity: 0 }, StopRef { job, activity: 1 }])
            .collect();
        if !stops.is_empty() {
            routes
                .push(schedule(&p, &net, v, &stops, None).expect("constructed witness scheduled"));
        }
    }
    let witness = Solution {
        schema_version: 1,
        status: "complete_feasible".into(),
        dispatchable: true,
        termination: "constructed_synthetic_witness".into(),
        total_distance_m: routes.iter().map(|r| r.distance_m).sum(),
        total_duration_s: routes.iter().map(|r| r.duration_s).sum(),
        total_fuel_used_l: routes.iter().map(|r| r.fuel_used_l).sum(),
        objective_cost: routes.iter().map(|r| r.objective_cost).sum(),
        routes,
        unassigned: vec![],
        unassigned_priority: 0,
        statistics: Statistics::default(),
        data: p.provenance.clone(),
        warnings: vec![],
    };
    routeforge::verify(&p, &witness).expect("independent witness replay");
    if let Some(directory) = &artifact_dir {
        fs::write(
            directory.join("world.canonical.json"),
            serde_json::to_vec(&p).expect("world JSON"),
        )
        .expect("save world");
        fs::write(
            directory.join("witness.plan.json"),
            serde_json::to_vec(&witness).expect("witness JSON"),
        )
        .expect("save witness");
    }
    let witness_ms = started.elapsed().as_millis();
    let contracts = (0..jobs)
        .collect::<Vec<_>>()
        .chunks(3)
        .enumerate()
        .map(|(i, group)| Contract {
            id: format!("contract{i}"),
            pieces: group
                .iter()
                .map(|j| Piece {
                    job_id: format!("j{j}"),
                    units: 1,
                })
                .collect(),
            revenue_minor: 30000,
            reward: Reward::AllOrNothing,
        })
        .collect();
    let request = Request {
        problem: p,
        terms: Terms {
            currency: "USD".into(),
            policy: Policy::ProfitFirst,
            weights: None,
            costs: Costs {
                per_km_minor: 50,
                per_hour_minor: 2000,
                per_litre_minor: 150,
                per_vehicle_minor: 500,
            },
            contracts,
        },
        time_limit_ms: ms,
        max_candidates: 2,
    };
    if let Some(directory) = &artifact_dir {
        fs::write(
            directory.join("business-request.json"),
            serde_json::to_vec(&request).expect("request JSON"),
        )
        .expect("save request");
    }
    let result = routeforge_business::optimize(&request).expect("valid business request");
    if let Some(directory) = &artifact_dir {
        fs::write(
            directory.join("business-result.json"),
            serde_json::to_vec(&result).expect("result JSON"),
        )
        .expect("save result");
    }
    let best=result.best.as_ref().map(|plan|json!({"served_jobs":plan.evaluation.served_jobs,"routes":plan.solution.routes.len(),
        "projected_revenue_minor":plan.evaluation.projected_revenue_minor,"operating_cost_minor":plan.evaluation.operating_cost_minor,
        "distance_m":plan.solution.total_distance_m,"duration_s":plan.solution.total_duration_s}));
    println!(
        "{}",
        json!({"synthetic":true,"travel":"planar_not_road","jobs":jobs,"activity_stops":2*jobs,"vehicles":vehicles,
        "fixed_job_owners":true,"constructed_witness_verified":true,"witness_build_and_replay_ms":witness_ms,
        "status":result.status,"best":best,"elapsed_ms":result.elapsed_ms,"within_budget":result.within_budget,"attempts":result.attempts,
        "global_optimality_proven":false})
    );
}
