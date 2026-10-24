//! Exhaustive subset dynamic programming for a deliberately narrow profile.
//! The applicability guards are part of the certificate: no binding timing,
//! no fuel, no commitments, homogeneous vehicles and atomic static deliveries.
//! Other inputs fall through to the rich heuristic engine unchanged.
use crate::{
    model::*,
    schedule::{compatible, schedule},
    travel::Network,
    verify,
};
use std::time::Instant;

pub fn solve_if_supported(p: &Problem) -> Option<Result<Solution, Vec<String>>> {
    if p.has_advanced_constraints() {
        return None;
    }
    solve_static_subsets(p).or_else(|| solve_small_windowed(p))
}

fn solve_static_subsets(p: &Problem) -> Option<Result<Solution, Vec<String>>> {
    let begin = Instant::now();
    let n = p.jobs.len();
    let first = p.vehicles.first()?;
    if n == 0
        || n > if p.vehicles.len() == 1 { 16 } else { 12 }
        || !p.conditions.is_empty()
        || !p.fuel_stations.is_empty()
        || p.vehicles.iter().any(|v| {
            v.start != first.start
                || v.end != first.end
                || v.capacity != first.capacity
                || v.shift != first.shift
                || v.max_stops != first.max_stops
                || v.max_places != first.max_places
                || v.max_distance_m != first.max_distance_m
                || v.max_route_duration_s != first.max_route_duration_s
                || v.fuel.is_some()
                || v.no_mixed_passengers
                || !v.locked_prefix.is_empty()
                || !v.visited_locations.is_empty()
                || v.max_places.is_some_and(|m| m < n)
                || p.jobs.iter().any(|j| !compatible(p, v, j))
        })
        || p.jobs.iter().any(|j| {
            j.activities.len() != 1
                || j.max_ride_time_s.is_some()
                || j.activities[0].kind != ActivityKind::Delivery
                || j.activities[0].places.len() != 1
                || j.activities[0]
                    .load_change
                    .iter()
                    .enumerate()
                    .any(|(d, &q)| (q + j.initial(d)).abs() > EPS)
                || !j.activities[0].places[0]
                    .windows
                    .iter()
                    .any(|w| w.start_s <= first.shift.start_s && w.end_s >= first.shift.end_s)
        })
    {
        return None;
    }
    let net = Network::new(p);
    let locations: Vec<_> = p
        .jobs
        .iter()
        .map(|j| j.activities[0].places[0].location)
        .collect();
    let nodes: Vec<_> = std::iter::once(first.start)
        .chain(locations.iter().copied())
        .chain(std::iter::once(first.end))
        .collect();
    let mut max_distance: f64 = 0.;
    let mut max_duration: f64 = 0.;
    for &a in &nodes {
        for &b in &nodes {
            let (distance, duration) = net.base(a, b)?;
            max_distance = max_distance.max(distance);
            max_duration = max_duration.max(duration);
        }
    }
    let service: f64 = p
        .jobs
        .iter()
        .map(|j| j.activities[0].places[0].service_s)
        .sum();
    let distance_bound = max_distance * (n + 1) as f64;
    let duration_bound = max_duration * (n + 1) as f64 + service;
    // A single best label per (subset,last) is exact only when timing and
    // distance constraints cannot discard that label in favour of another.
    if duration_bound > first.shift.end_s - first.shift.start_s + EPS
        || first
            .max_distance_m
            .is_some_and(|limit| distance_bound > limit + EPS)
        || first
            .max_route_duration_s
            .is_some_and(|limit| duration_bound > limit + EPS)
    {
        return None;
    }
    let arc = |a, b| {
        let (distance, duration) = net.base(a, b).expect("all relevant arcs checked");
        distance * p.objective.per_distance_m + duration * p.objective.per_duration_s
    };
    let count = 1usize << n;
    let mut values = vec![f64::INFINITY; count * n];
    let mut parent = vec![u8::MAX; count * n];
    let mut feasible = vec![false; count];
    let mut demand = vec![vec![0.; p.resources.len()]; count];
    let mut tour = vec![f64::INFINITY; count];
    let mut last = vec![0usize; count];
    let mut evaluated = 0;
    for mask in 1..count {
        let j = mask.trailing_zeros() as usize;
        let before = mask ^ (1 << j);
        let (earlier, current) = demand.split_at_mut(mask);
        for (d, value) in current[0].iter_mut().enumerate() {
            *value = earlier[before][d] + p.jobs[j].initial(d);
        }
        feasible[mask] = demand[mask]
            .iter()
            .zip(&first.capacity)
            .all(|(a, b)| *a <= *b + EPS)
            && first
                .max_stops
                .is_none_or(|m| mask.count_ones() as usize <= m);
        // Capacities are nonnegative; supersets cannot revive an overloaded tour.
        if !feasible[mask] {
            continue;
        }
        for j in 0..n {
            if mask & (1 << j) == 0 {
                continue;
            }
            let previous = mask ^ (1 << j);
            let service_cost =
                p.jobs[j].activities[0].places[0].service_s * p.objective.per_duration_s;
            if previous == 0 {
                values[mask * n + j] = arc(first.start, locations[j]) + service_cost;
            } else {
                for k in 0..n {
                    if previous & (1 << k) == 0 {
                        continue;
                    }
                    let cost =
                        values[previous * n + k] + arc(locations[k], locations[j]) + service_cost;
                    evaluated += 1;
                    if cost < values[mask * n + j] {
                        values[mask * n + j] = cost;
                        parent[mask * n + j] = k as u8;
                    }
                }
            }
            let cost =
                values[mask * n + j] + arc(locations[j], first.end) + p.objective.per_vehicle;
            if cost < tour[mask] {
                tour[mask] = cost;
                last[mask] = j;
            }
        }
    }
    let full = count - 1;
    let subsets = if p.vehicles.len() == 1 {
        if !tour[full].is_finite() {
            return None;
        }
        vec![full]
    } else {
        let kmax = p.vehicles.len().min(n);
        let mut partition = vec![f64::INFINITY; (kmax + 1) * count];
        let mut chosen = vec![0usize; (kmax + 1) * count];
        partition[0] = 0.;
        for k in 1..=kmax {
            for mask in 1..count {
                if (mask.count_ones() as usize) < k {
                    continue;
                }
                let anchor = mask & mask.wrapping_neg();
                let mut sub = mask;
                while sub != 0 {
                    if sub & anchor != 0 && feasible[sub] {
                        let cost = partition[(k - 1) * count + (mask ^ sub)] + tour[sub];
                        evaluated += 1;
                        if cost < partition[k * count + mask] {
                            partition[k * count + mask] = cost;
                            chosen[k * count + mask] = sub;
                        }
                    }
                    sub = (sub - 1) & mask;
                }
            }
        }
        let mut k = (1..=kmax)
            .min_by(|&a, &b| partition[a * count + full].total_cmp(&partition[b * count + full]))
            .unwrap();
        if !partition[k * count + full].is_finite() {
            return None;
        }
        let mut remaining = full;
        let mut subsets = Vec::new();
        while remaining != 0 {
            let sub = chosen[k * count + remaining];
            if sub == 0 {
                return Some(Err(vec!["subset reconstruction failed".into()]));
            }
            subsets.push(sub);
            remaining ^= sub;
            k -= 1;
        }
        subsets
    };
    let mut routes = Vec::new();
    for (vehicle, &subset) in subsets.iter().enumerate() {
        let mut mask = subset;
        let mut j = last[mask];
        let mut stops = Vec::new();
        loop {
            stops.push(StopRef {
                job: j,
                activity: 0,
            });
            let prev = parent[mask * n + j];
            mask ^= 1 << j;
            if mask == 0 {
                break;
            }
            j = prev as usize;
        }
        stops.reverse();
        match schedule(p, &net, vehicle, &stops, None) {
            Ok(route) => routes.push(route),
            Err(e) => {
                return Some(Err(vec![format!(
                    "exact route failed replay: {}",
                    e.detail
                )]));
            }
        }
    }
    let mut result = Solution {
        schema_version: 1, status: "complete_feasible".into(), dispatchable: true,
        termination: "exact_subset_dp".into(), unassigned: vec![], unassigned_priority: 0,
        total_distance_m: routes.iter().map(|r|r.distance_m).sum(),
        total_duration_s: routes.iter().map(|r|r.duration_s).sum(),
        total_fuel_used_l: 0., objective_cost: routes.iter().map(|r|r.objective_cost).sum(),
        routes, data: p.provenance.clone(), warnings: vec![
            "Exact optimum for the accepted homogeneous static delivery profile; this certificate does not apply to general rich routing.".into()
        ],
        statistics: Statistics { elapsed_ms: 0, search_elapsed_ms: begin.elapsed().as_millis(),
            iterations: 0, candidate_evaluations: evaluated, workers: 1, seed: p.config.seed },
    };
    if matches!(p.travel, TravelData::SyntheticEuclidean { .. }) {
        result
            .warnings
            .push("Synthetic planar travel model: not road-network routing.".into());
    }
    if let Err(errors) = verify(p, &result) {
        return Some(Err(errors));
    }
    result.statistics.elapsed_ms = begin.elapsed().as_millis();
    Some(Ok(result))
}

// Tiny heterogeneous static VRPTW: exhaustive ordered-subset enumeration with
// exact earliest-arrival feasibility and vehicle-indexed subset partitioning.
// No duration objective/limit, fuel, alternative places or dynamic road costs:
// these guards make earliest static service sufficient for feasibility.
fn solve_small_windowed(p: &Problem) -> Option<Result<Solution, Vec<String>>> {
    use std::time::Duration;
    let started = Instant::now();
    let n = p.jobs.len();
    let vcount = p.vehicles.len();
    if n == 0
        || n > 9
        || vcount > 16
        || !p.conditions.is_empty()
        || p.objective.per_duration_s != 0.
        || p.vehicles.iter().any(|v| {
            v.fuel.is_some()
                || v.max_route_duration_s.is_some()
                || !v.locked_prefix.is_empty()
                || !v.visited_locations.is_empty()
        })
        || p.jobs.iter().any(|j| {
            j.activities.len() != 1
                || j.activities[0].places.len() != 1
                || j.max_ride_time_s.is_some()
                || !matches!(
                    j.activities[0].kind,
                    ActivityKind::Visit | ActivityKind::Delivery
                )
                || j.activities[0]
                    .load_change
                    .iter()
                    .enumerate()
                    .any(|(d, &x)| (x + j.initial(d)).abs() > EPS)
        })
    {
        return None;
    }
    let deadline = started.checked_add(Duration::from_millis(p.config.time_limit_ms))?;
    let states = 1usize << n;
    let net = Network::new(p);
    struct Enumeration<'p, 'a> {
        p: &'p Problem,
        net: &'a Network<'p>,
        vehicle: usize,
        deadline: Instant,
        costs: Vec<f64>,
        paths: Vec<Vec<StopRef>>,
        evaluations: usize,
        complete: bool,
    }
    impl Enumeration<'_, '_> {
        fn visit(
            &mut self,
            mask: usize,
            location: usize,
            progress: (f64, f64),
            load: &[f64],
            groups: u8,
            path: &mut Vec<StopRef>,
        ) {
            let (time, distance) = progress;
            self.evaluations += 1;
            if self.evaluations % 256 == 0 && Instant::now() >= self.deadline {
                self.complete = false;
                return;
            }
            let vehicle = &self.p.vehicles[self.vehicle];
            if let Some((d, t)) = self.net.base(location, vehicle.end) {
                let total = distance + d;
                if time + t <= vehicle.shift.end_s + EPS
                    && vehicle
                        .max_distance_m
                        .is_none_or(|limit| total <= limit + EPS)
                {
                    let cost = total * self.p.objective.per_distance_m
                        + if mask == 0 {
                            0.
                        } else {
                            self.p.objective.per_vehicle
                        };
                    if cost < self.costs[mask] {
                        self.costs[mask] = cost;
                        self.paths[mask] = path.clone();
                    }
                }
            }
            if vehicle.max_stops.is_some_and(|m| path.len() >= m) {
                return;
            }
            for j in 0..self.p.jobs.len() {
                if !self.complete {
                    return;
                }
                if mask & (1 << j) != 0 {
                    continue;
                }
                let job = &self.p.jobs[j];
                if !compatible(self.p, vehicle, job) {
                    continue;
                }
                let mut next_load = load.to_vec();
                for (d, value) in next_load.iter_mut().enumerate() {
                    *value += job.initial(d);
                }
                if next_load
                    .iter()
                    .zip(&vehicle.capacity)
                    .any(|(x, c)| *x > *c + EPS)
                {
                    continue;
                }
                let mut next_groups = groups;
                if self
                    .p
                    .seat_dimension()
                    .is_some_and(|d| job.initial(d) > EPS)
                {
                    next_groups |= 1
                        << job
                            .passenger_group
                            .unwrap_or(PassengerGroup::Unspecified)
                            .index();
                }
                if vehicle.no_mixed_passengers && next_groups.count_ones() > 1 {
                    continue;
                }
                let place = &job.activities[0].places[0];
                let Some((d, t)) = self.net.base(location, place.location) else {
                    continue;
                };
                let distance = distance + d;
                if vehicle
                    .max_distance_m
                    .is_some_and(|limit| distance > limit + EPS)
                {
                    continue;
                }
                let Some(service_start) = place
                    .windows
                    .iter()
                    .filter_map(|w| {
                        let start = (time + t).max(w.start_s);
                        (start <= w.end_s + EPS).then_some(start)
                    })
                    .min_by(|a, b| a.total_cmp(b))
                else {
                    continue;
                };
                let finish = service_start + place.service_s;
                if finish > vehicle.shift.end_s + EPS {
                    continue;
                }
                path.push(StopRef {
                    job: j,
                    activity: 0,
                });
                let places: std::collections::HashSet<_> = path
                    .iter()
                    .map(|r| self.p.jobs[r.job].activities[0].places[0].location)
                    .collect();
                if vehicle.max_places.is_none_or(|limit| places.len() <= limit) {
                    self.visit(
                        mask | (1 << j),
                        place.location,
                        (finish, distance),
                        &next_load,
                        next_groups,
                        path,
                    );
                }
                path.pop();
            }
        }
    }
    let mut route_costs = Vec::new();
    let mut route_paths = Vec::new();
    let mut evaluations = 0;
    for vehicle in 0..vcount {
        let mut enumeration = Enumeration {
            p,
            net: &net,
            vehicle,
            deadline,
            costs: vec![f64::INFINITY; states],
            paths: vec![vec![]; states],
            evaluations: 0,
            complete: true,
        };
        enumeration.costs[0] = 0.;
        enumeration.visit(
            0,
            p.vehicles[vehicle].start,
            (p.vehicles[vehicle].shift.start_s, 0.),
            &vec![0.; p.resources.len()],
            0,
            &mut vec![],
        );
        if !enumeration.complete {
            return None;
        }
        evaluations += enumeration.evaluations;
        route_costs.push(enumeration.costs);
        route_paths.push(enumeration.paths);
    }
    let mut dp = vec![f64::INFINITY; (vcount + 1) * states];
    let mut choices = vec![0; (vcount + 1) * states];
    dp[0] = 0.;
    for vehicle in 0..vcount {
        for mask in 0..states {
            let mut sub = mask;
            loop {
                let cost = dp[vehicle * states + (mask ^ sub)] + route_costs[vehicle][sub];
                if cost < dp[(vehicle + 1) * states + mask] {
                    dp[(vehicle + 1) * states + mask] = cost;
                    choices[(vehicle + 1) * states + mask] = sub;
                }
                if sub == 0 {
                    break;
                }
                sub = (sub - 1) & mask;
            }
        }
    }
    let mut mask = states - 1;
    if !dp[vcount * states + mask].is_finite() {
        return None;
    }
    let mut routes = Vec::new();
    for vehicle in (0..vcount).rev() {
        let sub = choices[(vehicle + 1) * states + mask];
        mask ^= sub;
        if sub != 0 {
            match schedule(p, &net, vehicle, &route_paths[vehicle][sub], None) {
                Ok(route) => routes.push(route),
                Err(e) => return Some(Err(vec![e.detail])),
            }
        }
    }
    let mut result=Solution{schema_version:1,status:"complete_feasible".into(),dispatchable:true,
        termination:"exact_windowed_enumeration".into(),unassigned:vec![],unassigned_priority:0,
        total_distance_m:routes.iter().map(|r|r.distance_m).sum(),total_duration_s:routes.iter().map(|r|r.duration_s).sum(),
        total_fuel_used_l:0.,objective_cost:routes.iter().map(|r|r.objective_cost).sum(),routes,
        statistics:Statistics{elapsed_ms:0,search_elapsed_ms:started.elapsed().as_millis(),iterations:0,
            candidate_evaluations:evaluations,workers:1,seed:p.config.seed},data:p.provenance.clone(),
        warnings:vec!["Exact optimum for the accepted tiny static single-place delivery/visit time-window profile; other rich variants are heuristic.".into()]};
    if matches!(p.travel, TravelData::SyntheticEuclidean { .. }) {
        result
            .warnings
            .push("Synthetic planar travel model: not road-network routing.".into());
    }
    if let Err(errors) = verify(p, &result) {
        return Some(Err(errors));
    }
    result.statistics.elapsed_ms = started.elapsed().as_millis();
    Some(Ok(result))
}
