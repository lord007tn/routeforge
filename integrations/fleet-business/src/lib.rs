//! Fleet-level economics over independently replayed canonical plans.
//! Monetary values are projected, not earned or posted to an accounting ledger.
use routeforge::{Problem, Solution, model::Unassigned};
use serde::{Deserialize, Serialize};
use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Policy {
    ServiceFirst,
    ProfitFirst,
    TimeFirst,
    CostFirst,
    Weighted,
}

/// Relative values: profit/cost per minor currency unit, time per fleet hour,
/// and service per served priority point. The comparison uses exact integers.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Weights {
    pub profit: u32,
    pub cost: u32,
    pub time: u32,
    pub service: u32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reward {
    AllOrNothing,
    ProportionalPieces,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    pub job_id: String,
    pub units: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub id: String,
    pub pieces: Vec<Piece>,
    pub revenue_minor: u64,
    pub reward: Reward,
}

/// One currency, with integer minor units and explicit physical rate bases.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Costs {
    pub per_km_minor: u64,
    pub per_hour_minor: u64,
    pub per_litre_minor: u64,
    pub per_vehicle_minor: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terms {
    pub currency: String,
    pub policy: Policy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weights: Option<Weights>,
    pub costs: Costs,
    pub contracts: Vec<Contract>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub problem: Problem,
    pub terms: Terms,
    /// Shared cooperative wall budget, including selection, routing and replay.
    pub time_limit_ms: u64,
    pub max_candidates: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractValue {
    pub id: String,
    pub completed_units: u64,
    pub total_units: u64,
    pub complete: bool,
    pub projected_revenue_minor: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evaluation {
    pub currency: String,
    pub projected_revenue_minor: u64,
    pub operating_cost_minor: u64,
    pub projected_contribution_minor: i128,
    pub served_priority: u64,
    pub served_jobs: usize,
    pub fleet_duration_s: f64,
    /// Weighted utility multiplied by 3,600,000 (milliseconds per hour).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weighted_score: Option<i128>,
    pub contracts: Vec<ContractValue>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub solution: Solution,
    pub evaluation: Evaluation,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attempt {
    pub selected_jobs: usize,
    pub elapsed_ms: u128,
    pub accepted: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResultSet {
    pub status: String,
    pub best: Option<Plan>,
    pub attempts: Vec<Attempt>,
    pub elapsed_ms: u128,
    pub time_limit_ms: u64,
    pub within_budget: bool,
    pub generated_candidates: usize,
    pub global_optimality_proven: bool,
}

fn fail(message: impl Into<String>) -> Vec<String> {
    vec![message.into()]
}

impl Terms {
    pub fn validate(&self, p: &Problem) -> Result<(), Vec<String>> {
        match (self.policy, self.weights) {
            (Policy::Weighted, Some(w))
                if w.profit > 0 || w.cost > 0 || w.time > 0 || w.service > 0 => {}
            (Policy::Weighted, _) => {
                return Err(fail(
                    "weighted policy requires at least one positive weight",
                ));
            }
            (_, Some(_)) => return Err(fail("weights require the weighted policy")),
            (_, None) => {}
        }
        if self.currency.len() != 3 || !self.currency.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err(fail(
                "currency must be one explicit three-letter uppercase code",
            ));
        }
        let ids: HashSet<_> = p.jobs.iter().map(|j| j.id.as_str()).collect();
        let mut contracts = HashSet::new();
        let mut assigned = HashSet::new();
        let mut revenue = 0u64;
        for contract in &self.contracts {
            if contract.id.is_empty()
                || !contracts.insert(&contract.id)
                || contract.pieces.is_empty()
            {
                return Err(fail(
                    "contract IDs must be nonempty/unique and pieces nonempty",
                ));
            }
            let mut units = 0u64;
            for piece in &contract.pieces {
                if piece.units == 0
                    || !ids.contains(piece.job_id.as_str())
                    || !assigned.insert(&piece.job_id)
                {
                    return Err(fail(
                        "piece must name one known job, have positive units, and belong to only one contract",
                    ));
                }
                units = units
                    .checked_add(piece.units)
                    .ok_or_else(|| fail("contract units overflow"))?;
            }
            revenue = revenue
                .checked_add(contract.revenue_minor)
                .ok_or_else(|| fail("contract revenue overflow"))?;
        }
        Ok(())
    }
}

fn quantum(value: f64, scale: f64) -> Result<u64, Vec<String>> {
    let scaled = (value * scale).ceil();
    // Exclusive bound avoids saturating float-to-integer conversion at 2^64.
    if !value.is_finite() || value < 0. || !scaled.is_finite() || scaled >= (u64::MAX as f64) {
        return Err(fail(
            "physical metric cannot be represented at declared billing precision",
        ));
    }
    Ok(scaled as u64)
}

fn priced(units: u64, rate: u64, denominator: u64) -> Result<u64, Vec<String>> {
    let product = u128::from(units) * u128::from(rate);
    let rounded = product.div_ceil(u128::from(denominator));
    u64::try_from(rounded).map_err(|_| fail("operating cost overflow"))
}

/// Independently replay physical facts before deriving money from them.
pub fn evaluate(
    p: &Problem,
    terms: &Terms,
    solution: &Solution,
) -> Result<Evaluation, Vec<String>> {
    terms.validate(p)?;
    let replay = routeforge::verify::replay_metrics(p, solution)?;
    let served: HashSet<_> = solution
        .routes
        .iter()
        .flat_map(|r| r.stops.iter().map(|s| s.job))
        .collect();
    let by_id: HashMap<_, _> = p
        .jobs
        .iter()
        .enumerate()
        .map(|(i, j)| (j.id.as_str(), i))
        .collect();
    let mut contracts = Vec::new();
    let mut revenue = 0u64;
    for c in &terms.contracts {
        let total = c.pieces.iter().map(|p| p.units).sum::<u64>(); // validated checked sum
        let completed = c
            .pieces
            .iter()
            .filter(|piece| served.contains(&by_id[piece.job_id.as_str()]))
            .map(|p| p.units)
            .sum::<u64>();
        let complete = completed == total;
        let reward = match c.reward {
            Reward::AllOrNothing => {
                if complete {
                    c.revenue_minor
                } else {
                    0
                }
            }
            Reward::ProportionalPieces => u64::try_from(
                u128::from(c.revenue_minor) * u128::from(completed) / u128::from(total),
            )
            .map_err(|_| fail("reward overflow"))?,
        };
        revenue = revenue
            .checked_add(reward)
            .ok_or_else(|| fail("revenue overflow"))?;
        contracts.push(ContractValue {
            id: c.id.clone(),
            completed_units: completed,
            total_units: total,
            complete,
            projected_revenue_minor: reward,
        });
    }
    let mut cost = 0u64;
    for route in &replay.routes {
        // Round each route's component up to a minor unit; no hidden float money.
        for charge in [
            priced(
                quantum(route.distance_m, 1000.)?,
                terms.costs.per_km_minor,
                1_000_000,
            )?,
            priced(
                quantum(route.duration_s, 1000.)?,
                terms.costs.per_hour_minor,
                3_600_000,
            )?,
            priced(
                quantum(route.fuel_used_l, 1000.)?,
                terms.costs.per_litre_minor,
                1000,
            )?,
            terms.costs.per_vehicle_minor,
        ] {
            cost = cost
                .checked_add(charge)
                .ok_or_else(|| fail("fleet operating cost overflow"))?;
        }
    }
    let served_priority = served
        .iter()
        .try_fold(0u64, |sum, &j| sum.checked_add(p.jobs[j].priority))
        .ok_or_else(|| fail("served priority overflow"))?;
    let contribution = i128::from(revenue) - i128::from(cost);
    let weighted_score = terms
        .weights
        .map(|w| {
            // All monetary totals and priority are checked u64 values, weights u32;
            // the four products and time quantum fit i128 without saturation.
            let duration_ms = quantum(replay.total_duration_s, 1000.)?;
            Ok::<_, Vec<String>>(
                3_600_000
                    * (i128::from(w.profit) * contribution - i128::from(w.cost) * i128::from(cost)
                        + i128::from(w.service) * i128::from(served_priority))
                    - i128::from(w.time) * i128::from(duration_ms),
            )
        })
        .transpose()?;
    Ok(Evaluation {
        currency: terms.currency.clone(),
        projected_revenue_minor: revenue,
        operating_cost_minor: cost,
        projected_contribution_minor: contribution,
        served_priority,
        served_jobs: served.len(),
        fleet_duration_s: replay.total_duration_s,
        weighted_score,
        contracts,
    })
}

fn preference(policy: Policy, a: &Evaluation, b: &Evaluation) -> Ordering {
    let service = a
        .served_priority
        .cmp(&b.served_priority)
        .then(a.served_jobs.cmp(&b.served_jobs));
    let profit = a
        .projected_contribution_minor
        .cmp(&b.projected_contribution_minor);
    let time = b.fleet_duration_s.total_cmp(&a.fleet_duration_s);
    let cost = b.operating_cost_minor.cmp(&a.operating_cost_minor);
    match policy {
        Policy::ServiceFirst => service.then(profit).then(time),
        Policy::ProfitFirst => profit.then(service).then(time),
        Policy::TimeFirst => time.then(profit).then(service),
        Policy::CostFirst => cost.then(profit).then(service),
        Policy::Weighted => a
            .weighted_score
            .cmp(&b.weighted_score)
            .then(service)
            .then(profit)
            .then(time),
    }
}

fn protected(p: &Problem) -> HashSet<&str> {
    p.required_job_ids
        .iter()
        .map(String::as_str)
        .chain(
            p.jobs
                .iter()
                .filter(|j| j.already_onboard)
                .map(|j| j.id.as_str()),
        )
        .chain(
            p.vehicles
                .iter()
                .flat_map(|v| v.locked_prefix.iter().map(|a| a.job_id.as_str())),
        )
        .collect()
}

/// Deterministic selection portfolio over optional bundles: each contract's
/// optional pieces form one bundle, and each optional job outside every
/// contract its own. Every bundle subset is tried when all fit within
/// `max_candidates`; otherwise the protected base, everything, revenue
/// prefixes, each bundle alone, all-but-one-contract sets and pairs of
/// bundles, in that order, up to the cap. Each selection is still routed by a
/// bounded search, so no economic optimum is proved either way.
fn selections(request: &Request) -> Vec<Vec<usize>> {
    let p = &request.problem;
    let mandatory = protected(p);
    let base: Vec<_> = p
        .jobs
        .iter()
        .enumerate()
        .filter(|(_, j)| mandatory.contains(j.id.as_str()))
        .map(|(i, _)| i)
        .collect();
    if base.len() == p.jobs.len() {
        return vec![base];
    }
    let mut candidates = Vec::new();
    let mut push = |mut selected: Vec<usize>| {
        selected.sort_unstable();
        selected.dedup();
        if candidates.len() < request.max_candidates && !candidates.contains(&selected) {
            candidates.push(selected);
        }
        candidates.len() >= request.max_candidates
    };
    let ids: HashMap<_, _> = p
        .jobs
        .iter()
        .enumerate()
        .map(|(i, j)| (j.id.as_str(), i))
        .collect();
    let mut contracts: Vec<_> = request.terms.contracts.iter().collect();
    contracts.sort_by(|a, b| b.revenue_minor.cmp(&a.revenue_minor).then(a.id.cmp(&b.id)));
    let mut bundles: Vec<Vec<usize>> = contracts
        .iter()
        .map(|c| {
            c.pieces
                .iter()
                .filter(|piece| !mandatory.contains(piece.job_id.as_str()))
                .map(|piece| ids[piece.job_id.as_str()])
                .collect::<Vec<_>>()
        })
        .filter(|optional| !optional.is_empty())
        .collect();
    let in_contract: HashSet<&str> = contracts
        .iter()
        .flat_map(|c| c.pieces.iter().map(|piece| piece.job_id.as_str()))
        .collect();
    bundles.extend(
        p.jobs
            .iter()
            .enumerate()
            .filter(|(_, j)| {
                !mandatory.contains(j.id.as_str()) && !in_contract.contains(j.id.as_str())
            })
            .map(|(i, _)| vec![i]),
    );
    let with = |chosen: &[usize]| {
        let mut selected = base.clone();
        for &b in chosen {
            selected.extend(&bundles[b]);
        }
        selected
    };
    // Include the protected baseline early: cost/time can intentionally decline optional work.
    push(base.clone());
    if push((0..p.jobs.len()).collect()) {
        return candidates;
    }
    if bundles.len() < usize::BITS as usize && (1usize << bundles.len()) <= request.max_candidates {
        // Every subset, fewer bundles first.
        let mut masks: Vec<usize> = (1..(1usize << bundles.len()) - 1).collect();
        masks.sort_by_key(|m| (m.count_ones(), *m));
        for m in masks {
            let chosen: Vec<usize> = (0..bundles.len()).filter(|b| m >> b & 1 == 1).collect();
            push(with(&chosen));
        }
        return candidates;
    }
    let mut cumulative = base.clone();
    for c in &contracts {
        let optional: Vec<_> = c
            .pieces
            .iter()
            .filter(|piece| !mandatory.contains(piece.job_id.as_str()))
            .map(|piece| ids[piece.job_id.as_str()])
            .collect();
        if optional.is_empty() {
            continue;
        }
        cumulative.extend(optional);
        if push(cumulative.clone()) {
            return candidates;
        }
    }
    // A cheap bundle can be the only profitable one, away from the costly
    // high-revenue work that prefixes add first.
    for b in 0..bundles.len() {
        if push(with(&[b])) {
            return candidates;
        }
    }
    for c in contracts.iter().rev() {
        let excluded: HashSet<_> = c.pieces.iter().map(|piece| piece.job_id.as_str()).collect();
        if excluded.iter().all(|id| mandatory.contains(id)) {
            continue;
        }
        if push(
            p.jobs
                .iter()
                .enumerate()
                .filter(|(_, j)| {
                    mandatory.contains(j.id.as_str()) || !excluded.contains(j.id.as_str())
                })
                .map(|(i, _)| i)
                .collect(),
        ) {
            return candidates;
        }
    }
    // Two bundles can share one trip and be profitable only together.
    for a in 0..bundles.len() {
        for b in a + 1..bundles.len() {
            if push(with(&[a, b])) {
                return candidates;
            }
        }
    }
    candidates
}

fn restore(
    p: &Problem,
    indices: &[usize],
    mut solution: Solution,
) -> Result<Solution, Vec<String>> {
    for route in &mut solution.routes {
        for stop in &mut route.stops {
            stop.job = *indices
                .get(stop.job)
                .ok_or_else(|| fail("backend returned invalid local job index"))?;
        }
    }
    let included: HashSet<_> = indices.iter().copied().collect();
    for (i, j) in p.jobs.iter().enumerate() {
        if !included.contains(&i) {
            solution.unassigned.push(Unassigned {
                job_id: j.id.clone(),
                code: "business_selection".into(),
                detail: "Optional job omitted by declared business policy candidate".into(),
            });
        }
    }
    let priorities: HashMap<_, _> = p.jobs.iter().map(|j| (j.id.as_str(), j.priority)).collect();
    solution.unassigned_priority = 0;
    for u in &solution.unassigned {
        let priority = priorities
            .get(u.job_id.as_str())
            .ok_or_else(|| fail("backend returned unknown unassigned job"))?;
        solution.unassigned_priority = solution
            .unassigned_priority
            .checked_add(*priority)
            .ok_or_else(|| fail("unassigned priority overflow"))?;
    }
    let full = solution.unassigned.is_empty();
    solution.status = if full {
        "complete_feasible"
    } else {
        "partial_feasible"
    }
    .into();
    let missing: HashSet<_> = solution
        .unassigned
        .iter()
        .map(|u| u.job_id.as_str())
        .collect();
    solution.dispatchable =
        (full || p.config.allow_partial) && protected(p).iter().all(|id| !missing.contains(id));
    // Original weights describe reporting, while routing used the declared policy's hint weights.
    for r in &mut solution.routes {
        let o = p
            .vehicles
            .iter()
            .find(|v| v.id == r.vehicle_id)
            .map_or_else(|| p.objective.clone(), |v| v.rates(&p.objective));
        r.objective_cost = r.distance_m * o.per_distance_m
            + r.duration_s * o.per_duration_s
            + r.fuel_used_l * o.per_fuel_l
            + o.per_vehicle;
    }
    solution.objective_cost = solution.routes.iter().map(|r| r.objective_cost).sum();
    routeforge::verify(p, &solution)?;
    Ok(solution)
}

pub fn optimize(request: &Request) -> Result<ResultSet, Vec<String>> {
    let start = Instant::now();
    request.problem.validate()?;
    request.terms.validate(&request.problem)?;
    if request.time_limit_ms == 0 || !(2..=128).contains(&request.max_candidates) {
        return Err(fail(
            "positive shared time_limit_ms and 2..=128 max_candidates required",
        ));
    }
    let deadline = start
        .checked_add(Duration::from_millis(request.time_limit_ms))
        .ok_or_else(|| fail("business time budget overflows clock"))?;
    let sets = selections(request);
    let mut best: Option<Plan> = None;
    let mut attempts = Vec::new();
    for (position, selected) in sets.iter().enumerate() {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        let begin = now;
        let remaining = deadline
            .duration_since(now)
            .as_millis()
            .min(u128::from(u64::MAX)) as u64;
        let mut p = request.problem.clone();
        p.jobs = selected.iter().map(|&i| p.jobs[i].clone()).collect();
        let slice_ms = remaining / (sets.len() - position) as u64;
        // Leave cooperative headroom for restoring indices and independent replay.
        // The final monotonic check still excludes any late candidate.
        let replay_headroom = (slice_ms / 10).clamp(1, 500);
        p.config.time_limit_ms = slice_ms
            .saturating_sub(replay_headroom)
            .max(1)
            .min(p.config.time_limit_ms);
        let c = &request.terms.costs;
        p.objective.per_distance_m = c.per_km_minor as f64 / 1000.;
        p.objective.per_duration_s = c.per_hour_minor as f64 / 3600.;
        p.objective.per_fuel_l = c.per_litre_minor as f64;
        p.objective.per_vehicle = c.per_vehicle_minor as f64;
        if matches!(request.terms.policy, Policy::TimeFirst) {
            p.objective.per_distance_m = 0.;
            p.objective.per_duration_s = 1.;
            p.objective.per_fuel_l = 0.;
            p.objective.per_vehicle = 0.;
        }
        if let Some(w) = request.terms.weights {
            let operating = f64::from(w.profit) + f64::from(w.cost);
            p.objective.per_distance_m *= operating;
            p.objective.per_duration_s =
                p.objective.per_duration_s * operating + f64::from(w.time) / 3600.;
            p.objective.per_fuel_l *= operating;
            p.objective.per_vehicle *= operating;
        }
        // The business terms price every vehicle alike; per-vehicle rates
        // still price the reported routes (see `restore`).
        for v in &mut p.vehicles {
            v.costs = None;
        }
        let candidate = routeforge::solve(&p).and_then(|s|restore(&request.problem, selected, s)).and_then(|s|{
            if !s.dispatchable { return Err(fail("candidate did not cover obligations or original request forbids partial dispatch")); }
            let e = evaluate(&request.problem,&request.terms,&s)?;
            Ok(Plan {solution:s,evaluation:e})
        });
        let elapsed = begin.elapsed().as_millis();
        match candidate {
            Ok(plan) => {
                let within = Instant::now() <= deadline;
                if within
                    && best.as_ref().is_none_or(|old| {
                        preference(request.terms.policy, &plan.evaluation, &old.evaluation).is_gt()
                    })
                {
                    best = Some(plan);
                }
                attempts.push(Attempt {
                    selected_jobs: selected.len(),
                    elapsed_ms: elapsed,
                    accepted: within,
                    detail: if within {
                        "verified candidate"
                    } else {
                        "candidate finished after shared deadline; excluded"
                    }
                    .into(),
                });
            }
            Err(errors) => attempts.push(Attempt {
                selected_jobs: selected.len(),
                elapsed_ms: elapsed,
                accepted: false,
                detail: errors.join("; "),
            }),
        }
    }
    let within_budget = Instant::now() <= deadline;
    Ok(ResultSet {
        status: if best.is_some() {
            "verified_candidate_selected"
        } else {
            "no_dispatch_found_not_proven_infeasible"
        }
        .into(),
        best,
        attempts,
        elapsed_ms: start.elapsed().as_millis(),
        time_limit_ms: request.time_limit_ms,
        within_budget,
        generated_candidates: sets.len(),
        global_optimality_proven: false,
    })
}
