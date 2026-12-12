//! Combines the plans of several workers (trial `pool`, see
//! `fleet_kernel::Trials`).
//!
//! First the best selection of one worker's route per vehicle in which no job
//! appears twice, by bounded branch and bound. Then, for each job the result
//! still misses, another worker's route that serves it is put into the plan
//! and the kernel places the work this displaces. A completed selection is
//! the best within these routes only; it proves nothing about the request.

use super::*;

/// Vehicles whose workers disagree, beyond which no selection is attempted.
const MAX_DISPUTED: usize = 512;
const MAX_NODES: usize = 20_000;
/// Routes of other workers tried for missing jobs.
const MAX_GRAFTS: usize = 8;

type Score = (usize, u64, usize, f64);

fn less(a: &Score, b: &Score) -> bool {
    (a.0, a.1, a.2) < (b.0, b.1, b.2) || ((a.0, a.1, a.2) == (b.0, b.1, b.2) && a.3 < b.3 - 1e-6)
}

fn jobs_of(route: &Route) -> Vec<usize> {
    let mut jobs: Vec<usize> = route.stops.iter().map(|s| s.job).collect();
    jobs.sort_unstable();
    jobs.dedup();
    jobs
}

struct Choice<'a> {
    /// `None` leaves the vehicle unused.
    route: Option<&'a Route>,
    jobs: Vec<usize>,
    cost: f64,
}

struct Selection<'a> {
    /// Choices per disputed vehicle.
    choices: Vec<Vec<Choice<'a>>>,
    /// Protected and priority of each job.
    worth: Vec<(bool, u64)>,
    used: Vec<bool>,
    picked: Vec<Option<usize>>,
    best: Score,
    best_picked: Option<Vec<Option<usize>>>,
    /// Jobs a remaining choice can serve carry the stamp of the node.
    seen: Vec<usize>,
    nodes: usize,
    deadline: Instant,
}

impl Selection<'_> {
    fn compatible(&self, choice: &Choice<'_>) -> bool {
        choice.jobs.iter().all(|&j| !self.used[j])
    }

    fn search(&mut self, cost: f64) {
        self.nodes += 1;
        if self.nodes > MAX_NODES || (self.nodes % 64 == 0 && Instant::now() >= self.deadline) {
            return;
        }
        let stamp = self.nodes;
        let mut bound: Score = (0, 0, 0, cost);
        // Branch on the vehicle with the fewest choices left.
        let mut next: Option<(usize, usize)> = None;
        for v in 0..self.choices.len() {
            if self.picked[v].is_some() {
                continue;
            }
            let (mut open, mut cheapest) = (0, f64::INFINITY);
            for n in 0..self.choices[v].len() {
                if !self.compatible(&self.choices[v][n]) {
                    continue;
                }
                open += 1;
                cheapest = cheapest.min(self.choices[v][n].cost);
                for &j in &self.choices[v][n].jobs {
                    self.seen[j] = stamp;
                }
            }
            if open == 0 {
                return;
            }
            bound.3 += cheapest;
            if next.is_none_or(|(_, fewest)| open < fewest) {
                next = Some((v, open));
            }
        }
        for (j, &(protected, priority)) in self.worth.iter().enumerate() {
            if !self.used[j] && self.seen[j] != stamp {
                bound.0 += usize::from(protected);
                bound.1 += priority;
                bound.2 += 1;
            }
        }
        if !less(&bound, &self.best) {
            return;
        }
        let Some((v, _)) = next else {
            self.best = bound;
            self.best_picked = Some(self.picked.clone());
            return;
        };
        for n in 0..self.choices[v].len() {
            if !self.compatible(&self.choices[v][n]) {
                continue;
            }
            for &j in &self.choices[v][n].jobs {
                self.used[j] = true;
            }
            self.picked[v] = Some(n);
            self.search(cost + self.choices[v][n].cost);
            self.picked[v] = None;
            for &j in &self.choices[v][n].jobs {
                self.used[j] = false;
            }
        }
    }
}

/// The best plan made of whole routes of `states`, one per vehicle, if it
/// beats `best`.
pub(super) fn select_routes(
    p: &Problem,
    states: &[&State],
    best: &State,
    stay: Option<&fleet_kernel::Stay>,
    deadline: Instant,
) -> Option<State> {
    let price = |v: usize, route: &Route| {
        route.objective_cost + stay.map_or(0., |s| s.route_cost(v, route))
    };
    let mut disputed: Vec<usize> = Vec::new();
    let mut choices: Vec<Vec<Choice<'_>>> = Vec::new();
    let mut used = vec![false; p.jobs.len()];
    let mut agreed = 0.;
    let mut routes = best.routes.clone();
    for (v, vehicle) in p.vehicles.iter().enumerate() {
        let mut options: Vec<Choice<'_>> = Vec::new();
        for state in states {
            let route = &state.routes[v];
            if route.stops.is_empty() {
                continue;
            }
            let (jobs, cost) = (jobs_of(route), price(v, route));
            match options.iter_mut().find(|c| c.jobs == jobs) {
                Some(same) if cost < same.cost => {
                    same.cost = cost;
                    same.route = Some(route);
                }
                Some(_) => {}
                None => options.push(Choice {
                    route: Some(route),
                    jobs,
                    cost,
                }),
            }
        }
        // Goods on board and committed work stay on their vehicle.
        let committed = !vehicle.locked_prefix.is_empty()
            || options
                .iter()
                .any(|c| c.jobs.iter().any(|&j| p.jobs[j].already_onboard));
        let everywhere = states.iter().all(|s| !s.routes[v].stops.is_empty());
        match (options.len(), options.first()) {
            (0, _) => {}
            (1, Some(only)) if everywhere => {
                for &j in &only.jobs {
                    used[j] = true;
                }
                agreed += only.cost;
                routes[v] = only.route.cloned()?;
            }
            _ => {
                options.sort_by(|a, b| {
                    b.jobs
                        .len()
                        .cmp(&a.jobs.len())
                        .then(a.cost.total_cmp(&b.cost))
                });
                if !committed {
                    options.push(Choice {
                        route: None,
                        jobs: Vec::new(),
                        cost: 0.,
                    });
                }
                disputed.push(v);
                choices.push(options);
            }
        }
    }
    if disputed.len() > MAX_DISPUTED {
        return None;
    }
    let protected = protected_ids(p);
    let mut selection = Selection {
        picked: vec![None; choices.len()],
        choices,
        worth: p
            .jobs
            .iter()
            .map(|j| (protected.contains(j.id.as_str()), j.priority))
            .collect(),
        used,
        best: (
            best.missing_required(p),
            best.priority(p),
            best.unassigned.len(),
            best.cost() + stay.map_or(0., |s| s.cost(&best.routes)),
        ),
        best_picked: None,
        seen: vec![0; p.jobs.len()],
        nodes: 0,
        deadline,
    };
    selection.search(agreed);
    let picked = selection.best_picked?;
    for ((&v, options), n) in disputed.iter().zip(&selection.choices).zip(picked) {
        routes[v] = options[n?]
            .route
            .cloned()
            .unwrap_or_else(|| empty_route(&p.vehicles[v].id));
    }
    Some(with_missing(p, routes))
}

fn with_missing(p: &Problem, routes: Vec<Route>) -> State {
    let mut served = vec![false; p.jobs.len()];
    for stop in routes.iter().flat_map(|r| &r.stops) {
        served[stop.job] = true;
    }
    State {
        routes,
        unassigned: (0..p.jobs.len()).filter(|&j| !served[j]).collect(),
    }
}

/// `plan` with `route` on vehicle `v`: its jobs leave their other routes, and
/// the jobs only `v` served before become unassigned.
fn graft(p: &Problem, net: &Network<'_>, plan: &State, v: usize, route: &Route) -> Option<State> {
    let jobs = jobs_of(route);
    let mut routes = plan.routes.clone();
    for (w, other) in routes.iter_mut().enumerate() {
        if w == v
            || !other
                .stops
                .iter()
                .any(|s| jobs.binary_search(&s.job).is_ok())
        {
            continue;
        }
        let rest: Vec<StopRef> = other
            .stops
            .iter()
            .copied()
            .filter(|s| jobs.binary_search(&s.job).is_err())
            .collect();
        *other = if rest.is_empty() {
            empty_route(&p.vehicles[w].id)
        } else {
            schedule(p, net, w, &rest, None).ok()?
        };
    }
    routes[v] = route.clone();
    Some(with_missing(p, routes))
}

/// A better plan than the best of `states` by combining them before
/// `deadline`, with the kernel steps and evaluations spent on it.
pub(super) fn recombine(
    p: &Problem,
    eligible: &[Arc<[usize]>],
    states: &[&State],
    stay: Option<&fleet_kernel::Stay>,
    deadline: Instant,
) -> Option<(State, usize, usize)> {
    // Synchronized halves of a transfer may not be separated or joined here.
    if !crate::transfers::kernel_pairs().is_empty() {
        return None;
    }
    let best = *states.iter().min_by(|a, b| a.compare_staying(b, p, stay))?;
    let now = Instant::now();
    let remaining = deadline.saturating_duration_since(now);
    let mut plan = select_routes(p, states, best, stay, now + remaining / 4);
    let selected = plan.is_some();
    let (mut steps, mut evaluations, mut grafts) = (0, 0, 0);
    if fleet_kernel::supported(p) {
        let net = Network::new(p);
        let mut improve = |from: &State, share: u32| {
            let now = Instant::now();
            let slice = deadline.saturating_duration_since(now) / share;
            if slice < Duration::from_millis(20) {
                return None;
            }
            let seed = p.config.seed.wrapping_add(0x5EED + u64::from(share));
            let end = now + slice;
            let out = fleet_kernel::solve(p, eligible, Some(from), end - slice / 5, end, seed);
            steps += out.iterations;
            evaluations += out.evaluations;
            Some(out.state)
        };
        let protected = protected_ids(p);
        let mut missing = plan.as_ref().unwrap_or(best).unassigned.clone();
        missing.sort_by_key(|&j| {
            let job = &p.jobs[j];
            (
                !protected.contains(job.id.as_str()),
                std::cmp::Reverse(job.priority),
            )
        });
        'jobs: for j in missing {
            let mut tried: Vec<(usize, Vec<usize>)> = Vec::new();
            for state in states {
                let current = plan.as_ref().unwrap_or(best);
                if !current.unassigned.contains(&j) {
                    break;
                }
                if grafts >= MAX_GRAFTS {
                    break 'jobs;
                }
                let Some(v) = state
                    .routes
                    .iter()
                    .position(|r| r.stops.iter().any(|s| s.job == j))
                else {
                    continue;
                };
                let option = (v, jobs_of(&state.routes[v]));
                if tried.contains(&option) {
                    continue;
                }
                tried.push(option);
                let Some(mixed) = graft(p, &net, current, v, &state.routes[v]) else {
                    continue;
                };
                grafts += 1;
                let Some(found) = improve(&mixed, 4) else {
                    break 'jobs;
                };
                if found.compare_staying(current, p, stay) == Ordering::Less {
                    plan = Some(found);
                }
            }
        }
        // Whatever time is left continues the best plan.
        if p.config.max_iterations > 0 {
            let current = plan.as_ref().unwrap_or(best);
            if let Some(found) = improve(current, 1) {
                if found.compare_staying(current, p, stay) == Ordering::Less {
                    plan = Some(found);
                }
            }
        }
    }
    if std::env::var_os("ROUTEFORGE_DIAGNOSTICS").is_some() {
        let everywhere = best
            .unassigned
            .iter()
            .filter(|j| states.iter().all(|s| s.unassigned.contains(j)))
            .count();
        eprintln!(
            "{}",
            serde_json::json!({"event":"worker_recombination","workers":states.len(),
            "best_missing":best.unassigned.len(),"missing_in_every_worker":everywhere,
            "selected_routes":selected,"grafts":grafts,
            "missing_after":plan.as_ref().unwrap_or(best).unassigned.len()})
        );
    }
    plan.map(|plan| (plan, steps, evaluations))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Visits on a line; the vehicles start together.
    fn visits(jobs: usize, vehicles: usize, stops: usize, required: &[usize]) -> Problem {
        let work: Vec<_> = (0..jobs)
            .map(|j| {
                json!({"id":format!("j{j}"),"activities":[{"id":"v","kind":"visit",
                "load_change":[0.],"places":[{"location":j + 1,"service_s":0.,
                "windows":[{"start_s":0.,"end_s":90000.}]}]}]})
            })
            .collect();
        let fleet: Vec<_> = (0..vehicles)
            .map(|v| {
                json!({"id":format!("v{v}"),"start":0,"end":0,"capacity":[1.],
                "max_stops":stops,"shift":{"start_s":0.,"end_s":90000.}})
            })
            .collect();
        let p: Problem = serde_json::from_value(json!({
            "locations":(0..=jobs).map(|i| format!("l{i}")).collect::<Vec<_>>(),
            "resources":["load"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":
                (0..=jobs).map(|i| [10. * i as f64, 0.]).collect::<Vec<_>>(),"speed_mps":1.},
            "vehicles":fleet,"jobs":work,"objective":{"per_distance_m":1.},
            "required_job_ids":required.iter().map(|j| format!("j{j}")).collect::<Vec<_>>(),
            "config":{"time_limit_ms":1000,"max_iterations":200,"allow_partial":true,"seed":3}}))
        .unwrap();
        p.validate().unwrap();
        p
    }

    fn state(p: &Problem, routes: &[Vec<usize>]) -> State {
        let net = Network::new(p);
        let routes = routes
            .iter()
            .enumerate()
            .map(|(v, jobs)| {
                let stops: Vec<StopRef> = jobs
                    .iter()
                    .map(|&job| StopRef { job, activity: 0 })
                    .collect();
                if stops.is_empty() {
                    empty_route(&p.vehicles[v].id)
                } else {
                    schedule(p, &net, v, &stops, None).unwrap()
                }
            })
            .collect();
        with_missing(p, routes)
    }

    fn score(p: &Problem, s: &State) -> Score {
        (
            s.missing_required(p),
            s.priority(p),
            s.unassigned.len(),
            s.cost(),
        )
    }

    fn soon() -> Instant {
        Instant::now() + Duration::from_secs(20)
    }

    /// The selection equals complete enumeration of one route per vehicle.
    #[test]
    fn selected_routes_match_enumeration() {
        let p = visits(9, 3, 4, &[0, 4]);
        let mut rng = Rng(9);
        let mut improved = 0;
        for _ in 0..200 {
            let states: Vec<State> = (0..4)
                .map(|_| {
                    let mut jobs: Vec<usize> = (0..9).collect();
                    rng.shuffle(&mut jobs);
                    let mut rest = jobs.into_iter();
                    let routes: Vec<Vec<usize>> = (0..3)
                        .map(|_| {
                            let n = rng.index(4);
                            rest.by_ref().take(n).collect()
                        })
                        .collect();
                    state(&p, &routes)
                })
                .collect();
            let refs: Vec<&State> = states.iter().collect();
            let best = *refs.iter().min_by(|a, b| a.compare(b, &p)).unwrap();
            let found = select_routes(&p, &refs, best, None, soon());
            let mut target = score(&p, best);
            for code in 0..5usize.pow(3) {
                let routes: Vec<Route> = (0..3)
                    .map(|v| match code / 5usize.pow(v as u32) % 5 {
                        4 => empty_route(&p.vehicles[v].id),
                        s => states[s].routes[v].clone(),
                    })
                    .collect();
                let mut served = [0; 9];
                for s in routes.iter().flat_map(|r| &r.stops) {
                    served[s.job] += 1;
                }
                if served.iter().all(|&n| n <= 1) {
                    let s = score(&p, &with_missing(&p, routes));
                    if less(&s, &target) {
                        target = s;
                    }
                }
            }
            let got = score(&p, found.as_ref().unwrap_or(best));
            assert!(
                !less(&target, &got) && !less(&got, &target),
                "{got:?} {target:?}"
            );
            improved += usize::from(found.is_some());
        }
        assert!(improved > 20, "{improved}");
    }

    /// No worker serves every required job and their routes overlap, so no
    /// selection does either; putting in another worker's route does.
    #[test]
    fn another_workers_route_recovers_a_required_job() {
        let p = visits(4, 2, 2, &[0, 1, 2, 3]);
        let a = state(&p, &[vec![0, 1], vec![2]]);
        let b = state(&p, &[vec![0], vec![1, 3]]);
        let refs = [&a, &b];
        let best = *refs.iter().min_by(|x, y| x.compare(y, &p)).unwrap();
        assert_eq!(best.missing_required(&p), 1);
        assert!(select_routes(&p, &refs, best, None, soon()).is_none());
        let eligible = eligibility(&p);
        let end = Instant::now() + Duration::from_millis(800);
        let (plan, _, _) = recombine(&p, &eligible, &refs, None, end).unwrap();
        assert!(plan.unassigned.is_empty());
        let net = Network::new(&p);
        for (v, route) in plan.routes.iter().enumerate() {
            if !route.stops.is_empty() {
                schedule(&p, &net, v, &route.stops, None).unwrap();
            }
        }
    }

    /// Taking a job off its old route keeps the rest of that route, and the
    /// work the new route displaces is reported as missing.
    #[test]
    fn a_graft_accounts_for_every_job() {
        let p = visits(5, 2, 4, &[]);
        let plan = state(&p, &[vec![0, 1], vec![2, 3]]);
        let donor = state(&p, &[vec![4, 2], vec![]]);
        let net = Network::new(&p);
        let mixed = graft(&p, &net, &plan, 0, &donor.routes[0]).unwrap();
        assert_eq!(jobs_of(&mixed.routes[0]), vec![2, 4]);
        assert_eq!(jobs_of(&mixed.routes[1]), vec![3]);
        assert_eq!(mixed.unassigned, vec![0, 1]);
    }

    #[test]
    fn committed_vehicles_keep_a_route_and_transfer_pairs_are_left_alone() {
        let mut p = visits(4, 2, 2, &[0, 1]);
        p.vehicles[0].locked_prefix =
            serde_json::from_value(json!([{"job_id":"j1","activity_id":"v","place_index":0}]))
                .unwrap();
        p.validate().unwrap();
        let a = state(&p, &[vec![1], vec![2]]);
        let b = state(&p, &[vec![1, 3], vec![0]]);
        let chosen = select_routes(&p, &[&a, &b], &a, None, soon()).unwrap();
        assert_eq!(jobs_of(&chosen.routes[0]), vec![1, 3]);
        assert_eq!(chosen.unassigned, vec![2]);
        // Even where the committed job collides with better work.
        let c = state(&p, &[vec![1, 0], vec![]]);
        let d = state(&p, &[vec![1], vec![0, 3]]);
        let chosen = select_routes(&p, &[&c, &d], &c, None, soon()).unwrap();
        assert_eq!(jobs_of(&chosen.routes[0]), vec![1]);
        let eligible = eligibility(&p);
        crate::transfers::with_kernel_pairs(vec![("j0".into(), "j2".into())], || {
            assert!(recombine(&p, &eligible, &[&a, &b], None, soon()).is_none());
        });
    }
}
