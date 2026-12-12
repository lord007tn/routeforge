//! Reproducible, saved-artifact rich road replanning experiment.
//! Observations are simulated execution of emitted visits, never provider facts.
use routeforge::{
    drivers::{CompletedDriverHandover, Driver, DriverHandover},
    dynamic::{
        CommittedPrefix, CompletedActivity, OnboardJob, ReplanRequest, ReplanResult, VehicleState,
    },
    model::*,
    schedule::schedule,
    solve_seeded,
    travel::Network,
    verify, verify_replan,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    time::Instant,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn fail<T>(message: impl Into<String>) -> Result<T> {
    Err(message.into().into())
}
fn engine<T>(value: std::result::Result<T, Vec<String>>) -> Result<T> {
    value.map_err(|errors| errors.join("; ").into())
}
fn read<T: serde::de::DeserializeOwned>(path: impl AsRef<Path>) -> Result<T> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
fn write(path: impl AsRef<Path>, value: &impl Serialize) -> Result<()> {
    let file = fs::File::create(path)?;
    let mut writer = BufWriter::with_capacity(1024 * 1024, file);
    serde_json::to_writer(&mut writer, value)?;
    writer.flush()?;
    Ok(())
}
fn sha(path: &Path) -> Result<String> {
    Ok(format!("{:x}", Sha256::digest(fs::read(path)?)))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeedStop {
    job_id: String,
    activity_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeedRoute {
    vehicle_id: String,
    stops: Vec<SeedStop>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeedOrder {
    schema_version: u32,
    kind: String,
    cold_optimization: bool,
    activity_stops: usize,
    jobs: usize,
    vehicles: usize,
    routes: Vec<SeedRoute>,
    labels: Value,
}

fn witness(p: &Problem, order: &SeedOrder) -> Result<Solution> {
    if order.schema_version != 1
        || order.cold_optimization
        || order.kind != "constructed_reference_road_order"
        || order.jobs != p.jobs.len()
        || order.vehicles != p.vehicles.len()
        || order.activity_stops != p.jobs.iter().map(|j| j.activities.len()).sum::<usize>()
    {
        return fail("seed sidecar does not match the declared construction protocol");
    }
    let jobs: HashMap<_, _> = p
        .jobs
        .iter()
        .enumerate()
        .map(|(i, j)| (j.id.as_str(), i))
        .collect();
    let vehicles: HashMap<_, _> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(i, v)| (v.id.as_str(), i))
        .collect();
    let net = Network::new(p);
    let mut routes = Vec::new();
    for seed in &order.routes {
        let v = *vehicles
            .get(seed.vehicle_id.as_str())
            .ok_or("unknown witness vehicle")?;
        let mut stops = Vec::new();
        for stop in &seed.stops {
            let job = *jobs
                .get(stop.job_id.as_str())
                .ok_or("unknown witness job")?;
            let activity = p.jobs[job]
                .activities
                .iter()
                .position(|a| a.id == stop.activity_id)
                .ok_or("unknown witness activity")?;
            stops.push(StopRef { job, activity });
        }
        if !stops.is_empty() {
            routes
                .push(schedule(p, &net, v, &stops, None).map_err(|f| {
                    format!("witness {} {}: {}", seed.vehicle_id, f.code, f.detail)
                })?);
        }
    }
    let s = Solution { schema_version:1, status:"complete_feasible".into(), dispatchable:true,
        termination:"constructed_reference_road_order_witness".into(), unassigned:vec![],
        total_distance_m:routes.iter().map(|r|r.distance_m).sum(),
        total_duration_s:routes.iter().map(|r|r.duration_s).sum(),
        total_fuel_used_l:routes.iter().map(|r|r.fuel_used_l).sum(),
        objective_cost:routes.iter().map(|r|r.objective_cost).sum(), routes,
        unassigned_priority:0, statistics:Statistics::default(), data:p.provenance.clone(),
        warnings:vec!["Constructed warm witness using public reference route order, not a cold optimization result.".into()] };
    engine(verify(p, &s))?;
    Ok(s)
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Observed {
    now_s: f64,
    states: Vec<VehicleState>,
    completed: Vec<CompletedActivity>,
    handovers: Vec<CompletedDriverHandover>,
}
fn origin(p: &Problem) -> Observed {
    Observed {
        now_s: 0.,
        completed: vec![],
        handovers: vec![],
        states: p
            .vehicles
            .iter()
            .map(|v| VehicleState {
                vehicle_id: v.id.clone(),
                location: v.start,
                available_from_s: 0.,
                fuel_l: None,
                distance_consumed_m: 0.,
                stops_consumed: 0,
                route_started_at_s: None,
                visited_locations: vec![],
                onboard: vec![],
                available: true,
                current_driver_id: p
                    .driver_policy
                    .assignments
                    .iter()
                    .find(|a| a.vehicle_id == v.id)
                    .map(|a| a.initial_driver_id.clone()),
            })
            .collect(),
    }
}

/// Park a small active subset after two customer activities, extending only to
/// its next emitted driver handover when that handover is still pending.
/// The observed clock includes all intervening driver buffers and travel. We
/// stop before either endpoint of a custody handoff: those cannot be observed
/// independently. Unexecuted routes stay physically at their observed origin.
fn checkpoint(
    p: &Problem,
    previous: &Solution,
    old: &Observed,
) -> Result<(Observed, Vec<CommittedPrefix>, Value)> {
    let mut out = old.clone();
    let mut candidates: Vec<_> = previous.routes.iter().collect();
    candidates.sort_by_key(|r| (r.vehicle_id != "vehicle-2", r.vehicle_id.clone()));
    let active = (p.vehicles.len() / 10).max(1);
    let transfer_endpoints: HashSet<_> = p
        .transfers
        .iter()
        .flat_map(|t| {
            [
                (t.from_job_id.as_str(), t.from_activity_id.as_str()),
                (t.to_job_id.as_str(), t.to_activity_id.as_str()),
            ]
        })
        .collect();
    let mut prefixes = Vec::new();
    let mut observed_routes = 0;
    let mut last_clock = old.now_s;
    let mut activities_added = 0;
    let mut handovers_added = 0;
    let mut routes_extended_for_handover = 0;
    for route in candidates {
        if observed_routes >= active {
            break;
        }
        let state = out
            .states
            .iter_mut()
            .find(|s| s.vehicle_id == route.vehicle_id)
            .ok_or("missing factual vehicle")?;
        let mut odo = state.distance_consumed_m;
        let mut cut = None;
        let mut activities = 0;
        let mut progressed = false;
        let mut driver = state.current_driver_id.clone();
        // A legal plan may load several orders before the early depot swap.
        // Parking after only two pickups and then moving the observed clock
        // past that swap window would manufacture an avoidable driver failure.
        // Execute the real emitted prefix through the pending swap instead.
        let pending_handover = route
            .visits
            .iter()
            .find(|v| {
                v.kind == "driver_handover"
                    && v.handover_id.as_ref().is_some_and(|id| {
                        !old.handovers
                            .iter()
                            .any(|h| h.vehicle_id == route.vehicle_id && &h.handover_id == id)
                    })
            })
            .and_then(|v| v.handover_id.as_deref());
        let mut handover_observed = pending_handover.is_none();
        let mut extended = false;
        for (index, visit) in route.visits.iter().enumerate() {
            if visit.kind == "activity"
                && transfer_endpoints.contains(&(
                    visit.job_id.as_deref().ok_or("activity lacks job")?,
                    visit.activity_id.as_deref().ok_or("activity lacks ID")?,
                ))
            {
                break;
            }
            odo += visit.distance_from_previous_m;
            if visit.kind == "driver_handover" {
                let from = driver.clone().ok_or("handover lacks preceding driver")?;
                let to = visit
                    .driver_id
                    .clone()
                    .ok_or("handover lacks replacement")?;
                out.handovers.push(CompletedDriverHandover {
                    vehicle_id: route.vehicle_id.clone(),
                    handover_id: visit.handover_id.clone().ok_or("handover lacks ID")?,
                    from_driver_id: from,
                    to_driver_id: to.clone(),
                    location: visit.location,
                    service_start_s: visit.service_start_s,
                    departure_s: visit.departure_s,
                });
                driver = Some(to);
                handovers_added += 1;
                progressed = true;
                cut = Some(index);
                if visit.handover_id.as_deref() == pending_handover {
                    handover_observed = true;
                }
                if activities >= 2 && handover_observed {
                    break;
                }
            }
            if visit.kind == "activity" {
                let job = visit.job_id.as_ref().ok_or("activity lacks job")?;
                let id = visit.activity_id.as_ref().ok_or("activity lacks ID")?;
                if out
                    .completed
                    .iter()
                    .any(|r| r.job_id == *job && r.activity_id == *id)
                {
                    return fail("emitted future plan repeats a historical completion");
                }
                out.completed.push(CompletedActivity {
                    vehicle_id: route.vehicle_id.clone(),
                    job_id: job.clone(),
                    activity_id: id.clone(),
                    place_index: visit.place_index.ok_or("activity lacks place")?,
                    departure_s: visit.departure_s,
                    distance_consumed_m: Some(odo),
                });
                state.stops_consumed += 1;
                if !state.visited_locations.contains(&visit.location) {
                    state.visited_locations.push(visit.location);
                }
                activities += 1;
                activities_added += 1;
                progressed = true;
                cut = Some(index);
                let definition = p
                    .jobs
                    .iter()
                    .find(|j| j.id == *job)
                    .and_then(|j| j.activities.iter().find(|a| a.id == *id))
                    .ok_or("emitted activity not in original world")?;
                if activities >= 2 || definition.kind == ActivityKind::Delivery {
                    if handover_observed {
                        break;
                    }
                    extended = true;
                }
            }
        }
        if !progressed {
            continue;
        }
        let cut = cut.ok_or("progress lacks observation boundary")?;
        let visit = &route.visits[cut];
        // Recompute to the exact chosen boundary; the loop may have seen an
        // unrecorded terminal visit after the last completed customer.
        state.distance_consumed_m += route.visits[..=cut]
            .iter()
            .map(|v| v.distance_from_previous_m)
            .sum::<f64>();
        state.location = visit.location;
        state.current_driver_id = driver;
        state.route_started_at_s = state
            .route_started_at_s
            .or_else(|| route.visits.first().map(|v| v.departure_s));
        last_clock = last_clock.max(visit.departure_s);
        if let Some(next) = route.visits[cut + 1..]
            .iter()
            .find(|v| v.kind == "activity")
        {
            // An explicitly accepted prefix freezes one next activity, not a
            // whole future route or all vehicle assignments.
            if prefixes.len() < 2 {
                prefixes.push(CommittedPrefix {
                    vehicle_id: route.vehicle_id.clone(),
                    activities: vec![LockedActivity {
                        job_id: next.job_id.clone().ok_or("prefix job missing")?,
                        activity_id: next.activity_id.clone().ok_or("prefix activity missing")?,
                        place_index: next.place_index.ok_or("prefix place missing")?,
                    }],
                });
            }
        }
        observed_routes += 1;
        routes_extended_for_handover += usize::from(extended);
    }
    out.now_s = last_clock.max(old.now_s + 120.) + 60.;
    let dims = p.resources.len();
    let mut loads: HashMap<&str, (String, Vec<f64>)> = HashMap::new();
    for record in &out.completed {
        let job = p
            .jobs
            .iter()
            .find(|j| j.id == record.job_id)
            .ok_or("completed definition missing")?;
        let a = job
            .activities
            .iter()
            .find(|a| a.id == record.activity_id)
            .ok_or("completed activity missing")?;
        let entry = loads.entry(&job.id).or_insert_with(|| {
            (
                record.vehicle_id.clone(),
                (0..dims).map(|d| job.initial(d)).collect(),
            )
        });
        if entry.0 != record.vehicle_id {
            return fail("checkpoint split an atomic leg");
        }
        for (load, delta) in entry.1.iter_mut().zip(&a.load_change) {
            *load += delta;
        }
    }
    for state in &mut out.states {
        state.available_from_s = out.now_s;
        state.onboard = loads
            .iter()
            .filter(|(_, (owner, load))| {
                owner == &state.vehicle_id && load.iter().any(|q| *q > EPS)
            })
            .map(|(job, (_, load))| OnboardJob {
                job_id: (*job).into(),
                load: load.clone(),
                pickup_departure_s: None,
            })
            .collect();
        state.onboard.sort_by(|a, b| a.job_id.cmp(&b.job_id));
    }
    let locked: HashSet<_> = prefixes
        .iter()
        .flat_map(|x| x.activities.iter().map(|a| a.job_id.as_str()))
        .collect();
    let touched: HashSet<_> = out.completed.iter().map(|r| r.job_id.as_str()).collect();
    let free = p
        .jobs
        .iter()
        .filter(|j| !locked.contains(j.id.as_str()) && !touched.contains(j.id.as_str()))
        .count();
    let meta = json!({"kind":"simulated_parked_execution_of_emitted_visits","observed_routes":observed_routes,
        "completed_activities_added":activities_added,"completed_handovers_added":handovers_added,
        "routes_extended_for_pending_handover":routes_extended_for_handover,
        "free_unstarted_original_jobs":free,"original_jobs":p.jobs.len(),"now_s":out.now_s,
        "accepted_prefix_activities":prefixes.iter().map(|p|p.activities.len()).sum::<usize>()});
    Ok((out, prefixes, meta))
}

fn change_world(
    p: &mut Problem,
    observed: &Observed,
    prefixes: &[CommittedPrefix],
    revision: u64,
) -> Result<Value> {
    let protected: HashSet<String> = observed
        .completed
        .iter()
        .map(|r| r.job_id.clone())
        .chain(
            prefixes
                .iter()
                .flat_map(|p| p.activities.iter().map(|a| a.job_id.clone())),
        )
        .collect();
    let transfer_jobs: HashSet<String> = p
        .transfers
        .iter()
        .flat_map(|t| [t.from_job_id.clone(), t.to_job_id.clone()])
        .collect();
    let changed = p
        .jobs
        .iter_mut()
        .rev()
        .find(|j| !protected.contains(j.id.as_str()) && !transfer_jobs.contains(j.id.as_str()))
        .ok_or("no unexecuted uncommitted stop available to change")?;
    let place = &mut changed
        .activities
        .last_mut()
        .ok_or("empty future job")?
        .places[0];
    let old_location = place.location;
    place.location = 1 + (place.location % (p.locations.len() - 1));
    place.service_s += 30.;
    let changed_id = changed.id.clone();
    let template = p
        .jobs
        .iter()
        .find(|j| !transfer_jobs.contains(j.id.as_str()))
        .ok_or("missing ordinary job")?
        .clone();
    let add = (p.jobs.len() / 100).max(2);
    let mut added = Vec::new();
    for i in 0..add {
        let mut j = template.clone();
        j.id = format!("new-r{revision}-{i:04}");
        j.activities[0].places[0].location = 0;
        j.activities[0].places[0].windows = vec![Window {
            start_s: observed.now_s,
            end_s: 1_000_000.,
        }];
        j.activities[1].places[0].location =
            1 + ((i * 37 + revision as usize * 83) % (p.locations.len() - 1));
        added.push(j.id.clone());
        p.required_job_ids.push(j.id.clone());
        p.jobs.push(j);
    }
    // A second observation must introduce a second capacity change rather than
    // silently repeat the first vehicle's already reduced two-kg capacity.
    // Prefer the next unstarted fleet member, retaining actual onboard load if
    // every remaining candidate has already departed.
    let target = if revision == 2 {
        p.vehicles.len().checked_sub(1).ok_or("no vehicles")?
    } else {
        (0..p.vehicles.len())
            .rev()
            .find(|&index| {
                p.vehicles[index].capacity[0] > 2.0 + EPS
                    && observed
                        .states
                        .iter()
                        .find(|s| s.vehicle_id == p.vehicles[index].id)
                        .is_some_and(|state| state.route_started_at_s.is_none())
            })
            .or_else(|| {
                (0..p.vehicles.len())
                    .rev()
                    .find(|&index| p.vehicles[index].capacity[0] > 2.0 + EPS)
            })
            .ok_or("no distinct vehicle remains for the second capacity shock")?
    };
    let vehicle = &mut p.vehicles[target];
    let onboard = observed
        .states
        .iter()
        .find(|s| s.vehicle_id == vehicle.id)
        .ok_or("shock state missing")?
        .onboard
        .iter()
        .map(|j| j.load[0])
        .sum::<f64>();
    let before = vehicle.capacity[0];
    vehicle.capacity[0] = 2.0_f64.max(onboard);
    let shocked_id = vehicle.id.clone();
    let after = vehicle.capacity[0];
    p.conditions = vec![
        Condition {
            kind: ConditionKind::Traffic,
            start_s: observed.now_s,
            end_s: observed.now_s + 14_400.,
            arc: None,
            duration_multiplier: if revision == 2 { 1.2 } else { 1.35 },
            fuel_multiplier: 1.,
            closed: false,
            source: Some(
                "synthetic traffic what-if over real road distances; not measured traffic".into(),
            ),
        },
        Condition {
            kind: ConditionKind::Weather,
            start_s: observed.now_s,
            end_s: observed.now_s + 7_200.,
            arc: None,
            duration_multiplier: 1.05,
            fuel_multiplier: 1.02,
            closed: false,
            source: Some("synthetic rain what-if; not measured weather".into()),
        },
    ];
    let mut relief = None;
    if revision == 2 {
        let state = observed
            .states
            .iter()
            .find(|s| s.vehicle_id == "vehicle-2")
            .ok_or("relief state missing")?;
        if !observed
            .handovers
            .iter()
            .any(|h| h.handover_id == "depot-relief")
        {
            return fail(
                "FULL checkpoint must have physically observed the declared initial driver handover",
            );
        }
        let new_driver = "driver-2-live-relief".to_string();
        p.driver_policy.drivers.push(Driver {
            id: new_driver.clone(),
            working_windows: vec![Window {
                start_s: observed.now_s,
                end_s: 1_000_000.,
            }],
            forbidden_windows: vec![],
            allowed_passenger_groups: vec![
                PassengerGroup::Male,
                PassengerGroup::Female,
                PassengerGroup::Unspecified,
            ],
            rest: None,
        });
        let current = state
            .current_driver_id
            .as_ref()
            .ok_or("missing current relief identity")?;
        let old = p
            .driver_policy
            .drivers
            .iter_mut()
            .find(|d| &d.id == current)
            .ok_or("current driver undefined")?;
        old.working_windows
            .last_mut()
            .ok_or("driver calendar empty")?
            .end_s = observed.now_s + 600.;
        p.driver_policy
            .assignments
            .iter_mut()
            .find(|a| a.vehicle_id == state.vehicle_id)
            .ok_or("assignment missing")?
            .handovers
            .push(DriverHandover {
                id: "live-midroute-relief".into(),
                to_driver_id: new_driver,
                location: state.location,
                window: Window {
                    start_s: observed.now_s,
                    end_s: observed.now_s + 600.,
                },
                buffer_s: 90.,
                replacement_ready_at_s: observed.now_s,
            });
        relief = Some(
            json!({"vehicle_id":state.vehicle_id,"location":state.location,"buffer_s":90.,"readiness":"synthetic guaranteed replacement at observed parked node"}),
        );
    }
    Ok(
        json!({"added_job_ids":added,"changed_future_job":changed_id,"old_location":old_location,
        "new_location":p.jobs.iter().find(|j|j.id==changed_id).unwrap().activities.last().unwrap().places[0].location,
        "capacity_change":{"vehicle_id":shocked_id,"before_kg":before,"after_kg":after},
        "traffic":"synthetic global time band","weather":"synthetic rain time band","planned_live_handover":relief}),
    )
}

fn cpu_seconds() -> Option<f64> {
    let stat = fs::read_to_string("/proc/self/stat").ok()?;
    let (_, tail) = stat.rsplit_once(") ")?;
    let fields: Vec<_> = tail.split_whitespace().collect();
    // Linux fields14/15 are utime/stime; field3 starts `tail`. The runner records
    // CLK_TCK externally rather than assuming a 100 Hz kernel for measurement.
    let ticks: f64 = fields.get(11)?.parse::<f64>().ok()? + fields.get(12)?.parse::<f64>().ok()?;
    let hz = std::env::var("BENCH_CLK_TCK").ok()?.parse::<f64>().ok()?;
    (hz > 0.).then_some(ticks / hz)
}
fn memory_hwm_kib() -> Option<u64> {
    fs::read_to_string("/proc/self/status")
        .ok()?
        .lines()
        .find_map(|l| {
            l.strip_prefix("VmHWM:")
                .and_then(|t| t.split_whitespace().next())
                .and_then(|n| n.parse().ok())
        })
}
fn summary(s: &Solution) -> Value {
    json!({"status":s.status,"dispatchable":s.dispatchable,"assigned_jobs":s.routes.iter()
        .flat_map(|r|r.visits.iter().filter(|v|v.kind=="activity").filter_map(|v|v.job_id.as_deref()))
        .collect::<HashSet<_>>().len(),"unassigned_jobs":s.unassigned.len(),
        "assigned_activity_stops":s.routes.iter().map(|r|r.stops.len()).sum::<usize>(),"routes":s.routes.len(),
        "distance_m":s.total_distance_m,"duration_s":s.total_duration_s,"objective_cost":s.objective_cost,
        "driver_handover_visits":s.routes.iter().flat_map(|r|&r.visits).filter(|v|v.kind=="driver_handover").count(),
        "iterations":s.statistics.iterations,"candidate_evaluations":s.statistics.candidate_evaluations,
        "search_elapsed_ms":s.statistics.search_elapsed_ms,"engine_elapsed_ms":s.statistics.elapsed_ms,
        "termination":s.termination,"warnings":s.warnings})
}

/// Compare both arms to the same previous plan, even when the cold request has
/// no seed. Native cold audit fields alone cannot measure prior-plan churn.
fn independent_churn(
    previous: &Solution,
    current: &Solution,
    completed: &[CompletedActivity],
) -> Value {
    let done: HashSet<_> = completed
        .iter()
        .map(|r| (r.job_id.as_str(), r.activity_id.as_str()))
        .collect();
    let owners = |s: &Solution| {
        let mut map = HashMap::new();
        for r in &s.routes {
            for v in r.visits.iter().filter(|v| v.kind == "activity") {
                if let (Some(job), Some(activity)) = (&v.job_id, &v.activity_id)
                    && !done.contains(&(job.as_str(), activity.as_str()))
                {
                    map.insert(job.clone(), r.vehicle_id.clone());
                }
            }
        }
        map
    };
    let successors = |s: &Solution| {
        let mut map = HashMap::new();
        for r in &s.routes {
            let keys: Vec<String> = r
                .visits
                .iter()
                .filter(|v| v.kind == "activity")
                .filter_map(|v| {
                    let job = v.job_id.as_ref()?;
                    let activity = v.activity_id.as_ref()?;
                    (!done.contains(&(job.as_str(), activity.as_str())))
                        .then(|| format!("{job}:{activity}"))
                })
                .collect();
            let mut from = "START".to_string();
            for to in keys.into_iter().chain(std::iter::once("END".into())) {
                map.insert((r.vehicle_id.clone(), from), to.clone());
                from = to;
            }
        }
        map
    };
    let old = owners(previous);
    let new = owners(current);
    let a = successors(previous);
    let b = successors(current);
    json!({"reference":"same previous emitted plan, completed activities removed",
        "retained_assignments":old.iter().filter(|(j,v)|new.get(*j)==Some(*v)).count(),
        "reassigned_jobs":old.iter().filter(|(j,v)|new.get(*j).is_some_and(|n|n!=*v)).count(),
        "previously_assigned_now_unassigned":old.keys().filter(|j|!new.contains_key(*j)).count(),
        "newly_assigned_jobs":new.keys().filter(|j|!old.contains_key(*j)).count(),
        "changed_or_removed_old_successors":a.iter().filter(|(k,v)|b.get(*k)!=Some(*v)).count()})
}

fn arm(
    directory: &Path,
    request: &ReplanRequest,
    full_budget_ms: u64,
) -> Result<(ReplanResult, Value)> {
    fs::create_dir_all(directory)?;
    write(directory.join("request.json"), request)?;
    let start = Instant::now();
    let cpu = cpu_seconds();
    let decoded_request: ReplanRequest = read(directory.join("request.json"))?;
    let result = engine(routeforge::replan(&decoded_request))?;
    write(directory.join("result.json"), &result)?;
    // Re-read the complete serialized pair. This includes rebuilding residual
    // observations rather than trusting the saved residual supplied by search.
    let saved_request: ReplanRequest = read(directory.join("request.json"))?;
    let saved_result: ReplanResult = read(directory.join("result.json"))?;
    engine(verify_replan(&saved_request, &saved_result))?;
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.;
    let meta = json!({"full_elapsed_ms":elapsed_ms,"full_budget_ms":full_budget_ms,
        "within_full_budget":elapsed_ms<=full_budget_ms as f64,
        "cpu_seconds":cpu_seconds().zip(cpu).map(|(after,before)|after-before),
        "memory_hwm_kib_cumulative_process":memory_hwm_kib(),"independent_saved_pair_replay":true,
        "violations":0,"timings":result.timings,"audit":result.audit,"solution":summary(&result.solution),
        "request_sha256":sha(&directory.join("request.json"))?,"result_sha256":sha(&directory.join("result.json"))?});
    write(directory.join("metrics.json"), &meta)?;
    Ok((result, meta))
}

fn run(fixture: &Path, output: &Path, initial_ms: u64, dynamic_ms: u64) -> Result<()> {
    if output.exists() {
        return fail("output already exists; preserve prior evidence");
    }
    fs::create_dir_all(output)?;
    let mut p: Problem = read(fixture.join("problem.json"))?;
    let order: SeedOrder = read(fixture.join("seed-order.json"))?;
    engine(p.validate())?;
    if p.jobs.iter().any(|j| {
        j.allowed_vehicle_ids.is_some()
            || !j.forbidden_vehicle_ids.is_empty()
            || j.activities
                .iter()
                .any(|a| a.places.iter().any(|pl| pl.allowed_vehicle_ids.is_some()))
    }) {
        return fail("benchmark requires free future vehicle assignments in the original world");
    }
    let initial = witness(&p, &order)?;
    write(output.join("constructed-witness.json"), &initial)?;
    let saved_initial: Solution = read(output.join("constructed-witness.json"))?;
    engine(verify(&p, &saved_initial))?;
    p.config.time_limit_ms = initial_ms;
    let start = Instant::now();
    let cpu = cpu_seconds();
    let initial_improved = engine(solve_seeded(&p, Some(&initial)))?;
    write(output.join("initial-improved.json"), &initial_improved)?;
    let saved: Solution = read(output.join("initial-improved.json"))?;
    engine(verify(&p, &saved))?;
    write(
        output.join("initial-metrics.json"),
        &json!({"elapsed_ms":start.elapsed().as_secs_f64()*1000.,
        "cpu_seconds":cpu_seconds().zip(cpu).map(|(a,b)|a-b),"budget_ms":initial_ms,
        "saved_replay":true,"constructed_witness":summary(&initial),"improved":summary(&initial_improved)}),
    )?;
    if !initial_improved.dispatchable || !initial_improved.unassigned.is_empty() {
        return fail(
            "initial improvement failed to retain the complete constructed feasible witness; partial artifacts preserved",
        );
    }
    let mut previous = initial_improved;
    let mut observed = origin(&p);
    let mut revisions = Vec::new();
    for revision in 2..=3 {
        let root = output.join(format!("revision-{revision}"));
        fs::create_dir_all(&root)?;
        let (next, prefixes, checkpoint_metadata) = checkpoint(&p, &previous, &observed)?;
        write(root.join("observed.json"), &next)?;
        let changes = change_world(&mut p, &next, &prefixes, revision)?;
        p.config.time_limit_ms = dynamic_ms;
        let warm = ReplanRequest {
            schema_version: 1,
            revision,
            previous_revision: Some(revision - 1),
            now_s: next.now_s,
            problem: p.clone(),
            previous_solution: Some(previous.clone()),
            vehicle_states: next.states.clone(),
            completed: next.completed.clone(),
            completed_driver_handovers: next.handovers.clone(),
            cancelled_job_ids: vec![],
            committed_prefixes: prefixes,
        };
        let mut cold = warm.clone();
        cold.previous_solution = None;
        let mut warm_world = serde_json::to_value(&warm)?;
        warm_world
            .as_object_mut()
            .unwrap()
            .remove("previous_solution");
        let mut cold_world = serde_json::to_value(&cold)?;
        cold_world
            .as_object_mut()
            .unwrap()
            .remove("previous_solution");
        if warm_world != cold_world {
            return fail("warm/cold observations or budgets diverged");
        }
        write(root.join("world.json"), &warm_world)?;
        // Alternate order by revision; both arms share the same process and
        // matrix input, and receive exactly the same observed world.
        let ((warm_result, warm_meta), (cold_result, cold_meta)) = if revision % 2 == 0 {
            (
                arm(&root.join("warm"), &warm, 30_000)?,
                arm(&root.join("cold"), &cold, 30_000)?,
            )
        } else {
            let cold_run = arm(&root.join("cold"), &cold, 30_000)?;
            (arm(&root.join("warm"), &warm, 30_000)?, cold_run)
        };
        let meta = json!({"revision":revision,"same_observed_world_and_backend_budget":true,
            "world_sha256":sha(&root.join("world.json"))?,"checkpoint":checkpoint_metadata,
            "updates":changes,"warm":warm_meta,"cold":cold_meta,
            "warm_independent_churn":independent_churn(&previous,&warm_result.solution,&next.completed),
            "cold_independent_churn":independent_churn(&previous,&cold_result.solution,&next.completed)});
        write(root.join("comparison.json"), &meta)?;
        revisions.push(meta);
        previous = warm_result.solution;
        observed = next;
    }
    let manifest = json!({"fixture":fixture.display().to_string(),"fixture_problem_sha256":sha(&fixture.join("problem.json"))?,
        "fixture_seed_sha256":sha(&fixture.join("seed-order.json"))?,"variant":"FULL",
        "declared_labels":order.labels,"initial_search_budget_ms":initial_ms,"dynamic_backend_budget_ms":dynamic_ms,
        "dynamic_full_budget_ms":30_000,"cpu_affinity":fs::read_to_string("/proc/self/status").ok().and_then(|s|s.lines().find(|l|l.starts_with("Cpus_allowed_list:")).map(str::to_owned)),
        "workers":p.config.parallelism,"memory_hwm_kib_cumulative_process":memory_hwm_kib(),"revisions":revisions});
    write(output.join("summary.json"), &manifest)?;
    println!("{}", serde_json::to_string(&manifest)?);
    Ok(())
}

fn replay(output: &Path, fixture: &Path) -> Result<()> {
    let mut p: Problem = read(fixture.join("problem.json"))?;
    let manifest: Value = read(output.join("summary.json"))?;
    let initial_ms = manifest["initial_search_budget_ms"]
        .as_u64()
        .ok_or("missing initial budget")?;
    let dynamic_ms = manifest["dynamic_backend_budget_ms"]
        .as_u64()
        .ok_or("missing dynamic budget")?;
    if manifest["variant"] != "FULL"
        || initial_ms == 0
        || initial_ms > 30_000
        || dynamic_ms == 0
        || dynamic_ms > 20_000
        || manifest["dynamic_full_budget_ms"] != 30_000
        || manifest["workers"] != 1
        || p.config.parallelism != 1
        || manifest["fixture_problem_sha256"] != sha(&fixture.join("problem.json"))?
        || manifest["fixture_seed_sha256"] != sha(&fixture.join("seed-order.json"))?
    {
        return fail("saved summary does not bind the fixture and registered one-worker budgets");
    }
    let initial_metrics: Value = read(output.join("initial-metrics.json"))?;
    if initial_metrics["budget_ms"] != initial_ms {
        return fail("initial measurement budget disagrees with the saved summary");
    }
    for name in ["constructed-witness.json", "initial-improved.json"] {
        engine(verify(&p, &read::<Solution>(output.join(name))?))?;
    }
    let mut previous: Solution = read(output.join("initial-improved.json"))?;
    let mut observed = origin(&p);
    let mut arms = 0;
    for revision in 2..=3 {
        // Reconstruct the simulated factual event stream from the preceding
        // saved emitted plan. Core replay intentionally trusts history; this
        // additional check binds that history to this experiment's simulation.
        // It establishes simulation lineage, never external GPS/driver truth.
        let (next, prefixes, _) = checkpoint(&p, &previous, &observed)?;
        let _: Value = change_world(&mut p, &next, &prefixes, revision)?;
        p.config.time_limit_ms = dynamic_ms;
        let expected = ReplanRequest {
            schema_version: 1,
            revision,
            previous_revision: Some(revision - 1),
            now_s: next.now_s,
            problem: p.clone(),
            previous_solution: None,
            vehicle_states: next.states.clone(),
            completed: next.completed.clone(),
            completed_driver_handovers: next.handovers.clone(),
            cancelled_job_ids: vec![],
            committed_prefixes: prefixes,
        };
        let mut expected_world = serde_json::to_value(&expected)?;
        expected_world
            .as_object_mut()
            .unwrap()
            .remove("previous_solution");
        let root = output.join(format!("revision-{revision}"));
        if read::<Value>(root.join("observed.json"))? != serde_json::to_value(&next)?
            || read::<Value>(root.join("world.json"))? != expected_world
        {
            return fail(
                "saved observations/world do not follow the preceding emitted plan and declared updates",
            );
        }
        let mut worlds = Vec::new();
        let mut next_previous = None;
        for arm in ["warm", "cold"] {
            let directory = output.join(format!("revision-{revision}/{arm}"));
            let request: ReplanRequest = read(directory.join("request.json"))?;
            let result: ReplanResult = read(directory.join("result.json"))?;
            let metrics: Value = read(directory.join("metrics.json"))?;
            if metrics["full_budget_ms"] != manifest["dynamic_full_budget_ms"]
                || metrics["request_sha256"] != sha(&directory.join("request.json"))?
                || metrics["result_sha256"] != sha(&directory.join("result.json"))?
            {
                return fail("saved arm hashes or full budget disagree with raw artifacts");
            }
            if arm == "warm" {
                if serde_json::to_value(&request.previous_solution)?
                    != serde_json::to_value(Some(&previous))?
                {
                    return fail("warm hint is not the preceding emitted plan");
                }
                next_previous = Some(result.solution.clone());
            } else if request.previous_solution.is_some() {
                return fail("cold request contains an optimization hint");
            }
            engine(verify_replan(&request, &result))?;
            let mut world = serde_json::to_value(&request)?;
            world.as_object_mut().unwrap().remove("previous_solution");
            if world != expected_world {
                return fail(
                    "saved request changes simulated observations, updates or registered budgets",
                );
            }
            worlds.push(world);
            arms += 1;
        }
        if worlds[0] != worlds[1] {
            return fail("saved warm/cold worlds differ");
        }
        previous = next_previous.ok_or("missing saved warm trajectory")?;
        observed = next;
    }
    println!(
        "{}",
        json!({"independent_fresh_process_replay":true,"simulation_lineage_reconstructed":true,
        "external_execution_observations":false,"initial_plans":2,"dynamic_pairs":arms,
        "saved_summary_sha256":sha(&output.join("summary.json"))?})
    );
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 4 {
        return fail(
            "usage: fleet-operations-road-benchmark run FIXTURE OUTPUT [INITIAL_MS=30000] [DYNAMIC_MS=20000] | replay OUTPUT FIXTURE",
        );
    }
    let mode = &args[1];
    let first = PathBuf::from(&args[2]);
    let second = PathBuf::from(&args[3]);
    if mode == "replay" {
        return replay(&first, &second);
    }
    if mode != "run" {
        return fail("unknown command");
    }
    let initial_ms = args
        .get(4)
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(30_000);
    let dynamic_ms = args
        .get(5)
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(20_000);
    if initial_ms > 30_000 || dynamic_ms > 20_000 {
        return fail("registered budgets cannot be enlarged");
    }
    let result = run(&first, &second, initial_ms, dynamic_ms);
    if let Err(error) = &result
        && second.exists()
    {
        let _ = write(
            second.join("failure.json"),
            &json!({"error":error.to_string(),"partial_artifacts_preserved":true}),
        );
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Problem {
        let pair = |id: &str, drop: usize| {
            json!({"id":id,"activities":[
                {"id":"pickup","kind":"pickup","load_change":[1.],"places":[{"location":0,"service_s":1.,"windows":[{"start_s":0.,"end_s":1000.}]}]},
                {"id":"drop","kind":"delivery","load_change":[-1.],"places":[{"location":drop,"service_s":1.,"windows":[{"start_s":0.,"end_s":1000.}]}]}
            ]})
        };
        serde_json::from_value(json!({"locations":["depot","a","b"],"resources":["kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":[[0.,0.],[5.,0.],[10.,0.]],"speed_mps":1.},
            "vehicles":(0..3).map(|i|json!({"id":format!("vehicle-{i}"),"start":0,"end":0,"capacity":[10.],"shift":{"start_s":0.,"end_s":1000.}})).collect::<Vec<_>>(),
            "jobs":[pair("a",1),pair("b",2)],
            "driver_policy":{"drivers":(0..3).map(|i|json!({"id":format!("driver-{i}"),"working_windows":[{"start_s":0.,"end_s":1000.}]})).collect::<Vec<_>>(),
                "assignments":(0..3).map(|i|json!({"vehicle_id":format!("vehicle-{i}"),"initial_driver_id":format!("driver-{i}")})).collect::<Vec<_>>()}
        })).unwrap()
    }
    fn constructed(p: &Problem, sequence: &[(usize, usize)]) -> Solution {
        let order = SeedOrder {
            schema_version: 1,
            kind: "constructed_reference_road_order".into(),
            cold_optimization: false,
            activity_stops: p.jobs.iter().map(|j| j.activities.len()).sum(),
            jobs: p.jobs.len(),
            vehicles: p.vehicles.len(),
            labels: json!({}),
            routes: vec![SeedRoute {
                vehicle_id: "vehicle-2".into(),
                stops: sequence
                    .iter()
                    .map(|&(j, a)| SeedStop {
                        job_id: p.jobs[j].id.clone(),
                        activity_id: p.jobs[j].activities[a].id.clone(),
                    })
                    .collect(),
            }],
        };
        witness(p, &order).unwrap()
    }

    #[test]
    fn checkpoint_keeps_actual_loads_driver_and_accepted_next_activity() {
        let p = fixture();
        let s = constructed(&p, &[(0, 0), (1, 0), (0, 1), (1, 1)]);
        let old = origin(&p);
        let (observed, prefix, meta) = checkpoint(&p, &s, &old).unwrap();
        assert_eq!(observed.completed.len(), 2);
        assert!(
            observed
                .completed
                .iter()
                .all(|r| r.distance_consumed_m == Some(0.))
        );
        let active = &observed.states[2];
        assert_eq!(active.current_driver_id.as_deref(), Some("driver-2"));
        assert_eq!(active.onboard.len(), 2);
        assert_eq!(active.stops_consumed, 2);
        assert_eq!(active.available_from_s, observed.now_s);
        assert_eq!(active.visited_locations, vec![0]);
        assert_eq!(prefix[0].activities[0].job_id, "a");
        assert_eq!(prefix[0].activities[0].activity_id, "drop");
        assert_eq!(meta["observed_routes"], 1);
        assert!(old.completed.is_empty());
        assert!(old.states.iter().all(|s| s.route_started_at_s.is_none()));
    }

    #[test]
    fn completion_odometers_are_cumulative_travel_to_each_physical_boundary() {
        let mut p = fixture();
        p.jobs[0].activities[0].places[0].location = 1;
        p.jobs[0].activities[1].places[0].location = 2;
        let s = constructed(&p, &[(0, 0), (0, 1), (1, 0), (1, 1)]);
        let (observed, _, _) = checkpoint(&p, &s, &origin(&p)).unwrap();
        assert_eq!(observed.completed[0].distance_consumed_m, Some(5.));
        assert_eq!(observed.completed[1].distance_consumed_m, Some(10.));
        assert_eq!(observed.states[2].distance_consumed_m, 10.);
        assert_eq!(observed.states[2].location, 2);
        assert!(observed.states[2].onboard.is_empty());
    }

    #[test]
    fn checkpoint_executes_four_real_pickups_then_the_pending_swap_before_parking() {
        let mut p = fixture();
        let template = p.jobs[0].clone();
        p.jobs = (0..4)
            .map(|i| {
                let mut job = template.clone();
                job.id = format!("load-{i}");
                job.activities[0].places[0].service_s = 15.;
                job.activities[0].places[0].windows = vec![Window {
                    start_s: i as f64 * 15.,
                    end_s: i as f64 * 15.,
                }];
                // Delivery work occurs after the initial driver's calendar ends;
                // this is a required operational replacement, not an optional swap
                // on a route that could finish before t=120.
                job.activities[1].places[0].windows = vec![Window {
                    start_s: 180.,
                    end_s: 1000.,
                }];
                job
            })
            .collect();
        p.driver_policy.drivers[2].working_windows[0].end_s = 120.;
        p.driver_policy.drivers.push(Driver {
            id: "relief".into(),
            working_windows: vec![Window {
                start_s: 0.,
                end_s: 1000.,
            }],
            forbidden_windows: vec![],
        });
        p.driver_policy.assignments[2]
            .handovers
            .push(DriverHandover {
                id: "depot-relief".into(),
                to_driver_id: "relief".into(),
                location: 0,
                window: Window {
                    start_s: 60.,
                    end_s: 120.,
                },
                buffer_s: 60.,
                replacement_ready_at_s: 60.,
            });
        let sequence: Vec<_> = (0..4)
            .map(|j| (j, 0))
            .chain((0..4).map(|j| (j, 1)))
            .collect();
        let s = constructed(&p, &sequence);
        let h = s.routes[0]
            .visits
            .iter()
            .position(|v| v.kind == "driver_handover")
            .unwrap();
        assert_eq!(
            s.routes[0].visits[..h]
                .iter()
                .filter(|v| v.kind == "activity")
                .count(),
            4
        );
        let (observed, prefix, meta) = checkpoint(&p, &s, &origin(&p)).unwrap();
        assert_eq!(observed.completed.len(), 4);
        assert_eq!(observed.handovers.len(), 1);
        assert_eq!(observed.handovers[0].service_start_s, 60.);
        assert_eq!(observed.handovers[0].departure_s, 120.);
        assert_eq!(
            observed.states[2].current_driver_id.as_deref(),
            Some("relief")
        );
        assert_eq!(observed.states[2].onboard.len(), 4);
        assert_eq!(observed.states[2].distance_consumed_m, 0.);
        assert_eq!(observed.now_s, 180.);
        assert_eq!(prefix[0].activities[0].activity_id, "drop");
        assert_eq!(meta["routes_extended_for_pending_handover"], 1);
    }

    #[test]
    fn churn_compares_cold_and_warm_to_the_same_prior_owner() {
        let p = fixture();
        let old = constructed(&p, &[(0, 0), (1, 0), (0, 1), (1, 1)]);
        let mut new = old.clone();
        new.routes[0].vehicle_id = "vehicle-0".into();
        let churn = independent_churn(&old, &new, &[]);
        assert_eq!(churn["reassigned_jobs"], 2);
        assert_eq!(churn["retained_assignments"], 0);
        assert_eq!(churn["changed_or_removed_old_successors"], 5);
        let mut completed = vec![];
        for (job, activity) in [("a", "pickup"), ("a", "drop")] {
            completed.push(CompletedActivity {
                vehicle_id: "vehicle-2".into(),
                job_id: job.into(),
                activity_id: activity.into(),
                place_index: 0,
                departure_s: 1.,
                distance_consumed_m: Some(0.),
            });
        }
        assert_eq!(
            independent_churn(&old, &new, &completed)["reassigned_jobs"],
            1
        );
    }
}
