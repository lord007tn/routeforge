//! Sparse-neighbourhood descent for static atomic delivery instances.
//! Candidate evaluation uses compact stop sequences and direct resource/cost
//! arithmetic; the rich scheduler replays the complete result before commit.
//! Static windows use conservative earliest-start forward evaluation. Final
//! replay can choose better departures; unsupported rich profiles are untouched.
use crate::{
    model::*,
    schedule::{compatible, schedule},
    travel::Network,
};
use std::{collections::HashSet, time::Instant};

#[derive(Clone, Copy)]
struct Metrics {
    cost: f64,
}
struct Candidate {
    a: usize,
    b: usize,
    left: Vec<StopRef>,
    right: Vec<StopRef>,
    lm: Metrics,
    rm: Metrics,
    delta: f64,
}

fn supported(p: &Problem) -> bool {
    !p.has_advanced_constraints()
        && p.jobs.len() > 16
        && p.conditions.is_empty()
        && p.vehicles
            .iter()
            .all(|v| v.fuel.is_none() && v.locked_prefix.is_empty())
        && p.jobs.iter().all(|j| {
            j.max_ride_time_s.is_none()
                && j.activities.len() == 1
                && j.activities[0].kind == ActivityKind::Delivery
                && j.activities[0].places.len() == 1
                && j.activities[0]
                    .load_change
                    .iter()
                    .enumerate()
                    .all(|(d, &q)| (q + j.initial(d)).abs() <= EPS)
        })
}

fn metrics(p: &Problem, net: &Network<'_>, vehicle: usize, stops: &[StopRef]) -> Option<Metrics> {
    if stops.is_empty() {
        return Some(Metrics { cost: 0. });
    }
    let v = &p.vehicles[vehicle];
    if v.max_stops.is_some_and(|limit| stops.len() > limit) {
        return None;
    }
    let mut load = vec![0.; p.resources.len()];
    let mut distance = 0.;
    let mut clock = v.shift.start_s;
    let mut previous = v.start;
    let mut places: HashSet<_> = v.visited_locations.iter().copied().collect();
    let mut groups = 0u8;
    for stop in stops {
        let job = &p.jobs[stop.job];
        let place = &job.activities[0].places[0];
        if !compatible(p, v, job) {
            return None;
        }
        if p.seat_dimension().is_some_and(|d| job.initial(d) > EPS) {
            groups |= 1
                << job
                    .passenger_group
                    .unwrap_or(PassengerGroup::Unspecified)
                    .index();
        }
        for (d, value) in load.iter_mut().enumerate() {
            *value += job.initial(d);
        }
        let (d, t) = net.base(previous, place.location)?;
        distance += d;
        clock += t;
        let start = place
            .windows
            .iter()
            .filter_map(|w| {
                let start = clock.max(w.start_s);
                (start <= w.end_s + EPS).then_some(start)
            })
            .min_by(|a, b| a.total_cmp(b))?;
        clock = start + place.service_s;
        previous = place.location;
        if v.max_places.is_some() {
            places.insert(place.location);
        }
    }
    if load.iter().zip(&v.capacity).any(|(a, b)| *a > *b + EPS)
        || (v.no_mixed_passengers && groups.count_ones() > 1)
        || v.max_places.is_some_and(|limit| places.len() > limit)
    {
        return None;
    }
    let (d, t) = net.base(previous, v.end)?;
    distance += d;
    clock += t;
    let duration = clock - v.shift.start_s;
    if !distance.is_finite()
        || !duration.is_finite()
        || duration > v.shift.end_s - v.shift.start_s + EPS
        || v.max_distance_m.is_some_and(|limit| distance > limit + EPS)
        || v.max_route_duration_s
            .is_some_and(|limit| duration > limit + EPS)
    {
        return None;
    }
    Some(Metrics {
        cost: distance * p.objective.per_distance_m
            + duration * p.objective.per_duration_s
            + p.objective.per_vehicle,
    })
}

fn neighbours(p: &Problem, net: &Network<'_>, deadline: Instant) -> Vec<Vec<usize>> {
    let n = p.jobs.len();
    let k = 32.min(n.saturating_sub(1));
    let loc: Vec<_> = p
        .jobs
        .iter()
        .map(|j| j.activities[0].places[0].location)
        .collect();
    let mut x: Vec<_> = (0..n).collect();
    let mut y = x.clone();
    if n > 2000 {
        match &p.travel {
            TravelData::SyntheticEuclidean { coordinates_m, .. } => {
                x.sort_unstable_by(|&a, &b| {
                    coordinates_m[loc[a]][0].total_cmp(&coordinates_m[loc[b]][0])
                });
                y.sort_unstable_by(|&a, &b| {
                    coordinates_m[loc[a]][1].total_cmp(&coordinates_m[loc[b]][1])
                });
            }
            _ => {
                let depot = p.vehicles[0].start;
                x.sort_unstable_by(|&a, &b| {
                    net.distance(depot, loc[a])
                        .total_cmp(&net.distance(depot, loc[b]))
                });
                let anchor = loc[*x.last().unwrap()];
                y.sort_unstable_by(|&a, &b| {
                    net.distance(anchor, loc[a])
                        .total_cmp(&net.distance(anchor, loc[b]))
                });
            }
        }
    }
    let mut xp = vec![0; n];
    let mut yp = vec![0; n];
    for (i, &j) in x.iter().enumerate() {
        xp[j] = i;
    }
    for (i, &j) in y.iter().enumerate() {
        yp[j] = i;
    }
    let mut result = vec![vec![]; n];
    for i in 0..n {
        if Instant::now() >= deadline {
            break;
        }
        let mut candidates: Vec<_> = if n <= 2000 {
            (0..n).filter(|&j| j != i).collect()
        } else {
            let mut indices = Vec::with_capacity(256);
            indices.extend(
                x[xp[i].saturating_sub(64)..(xp[i] + 65).min(n)]
                    .iter()
                    .copied(),
            );
            indices.extend(
                y[yp[i].saturating_sub(64)..(yp[i] + 65).min(n)]
                    .iter()
                    .copied(),
            );
            indices.sort_unstable();
            indices.dedup();
            indices.retain(|&j| j != i);
            indices
        };
        if candidates.len() > k {
            candidates.select_nth_unstable_by(k, |&a, &b| {
                net.distance(loc[i], loc[a])
                    .total_cmp(&net.distance(loc[i], loc[b]))
            });
            candidates.truncate(k);
        }
        candidates.sort_unstable_by(|&a, &b| {
            net.distance(loc[i], loc[a])
                .total_cmp(&net.distance(loc[i], loc[b]))
        });
        result[i] = candidates;
    }
    result
}

fn consider(
    p: &Problem,
    net: &Network<'_>,
    info: &[Metrics],
    vehicles: (usize, usize),
    sequences: (Vec<StopRef>, Vec<StopRef>),
    best: &mut Option<Candidate>,
    evaluations: &mut usize,
) {
    let (a, b) = vehicles;
    let (left, right) = sequences;
    *evaluations += 1;
    let Some(lm) = metrics(p, net, a, &left) else {
        return;
    };
    let rm = if a == b {
        Metrics { cost: 0. }
    } else {
        let Some(m) = metrics(p, net, b, &right) else {
            return;
        };
        m
    };
    let delta = lm.cost + rm.cost - info[a].cost - if a == b { 0. } else { info[b].cost };
    if delta < -1e-6 && best.as_ref().is_none_or(|c| delta < c.delta - 1e-9) {
        *best = Some(Candidate {
            a,
            b,
            left,
            right,
            lm,
            rm,
            delta,
        });
    }
}

pub fn improve(p: &Problem, routes: &mut [Route], deadline: Instant) -> usize {
    if !supported(p) || routes.len() != p.vehicles.len() || Instant::now() >= deadline {
        return 0;
    }
    if routes.iter().any(|r| {
        r.stops
            .iter()
            .any(|s| s.job >= p.jobs.len() || s.activity != 0)
    }) {
        return 0;
    }
    let incumbent_cost: f64 = routes.iter().map(|r| r.objective_cost).sum();
    let net = Network::new(p);
    let mut sequences: Vec<_> = routes.iter().map(|r| r.stops.clone()).collect();
    let Some(mut info): Option<Vec<_>> = sequences
        .iter()
        .enumerate()
        .map(|(v, s)| metrics(p, &net, v, s))
        .collect()
    else {
        return 0;
    };
    let before: f64 = info.iter().map(|m| m.cost).sum();
    let near = neighbours(p, &net, deadline);
    let mut owner = vec![usize::MAX; p.jobs.len()];
    let mut position = vec![0; p.jobs.len()];
    for (v, stops) in sequences.iter().enumerate() {
        for (i, s) in stops.iter().enumerate() {
            owner[s.job] = v;
            position[s.job] = i;
        }
    }
    let mut evaluations = 0;
    let mut changed = HashSet::new();
    for pass in 0..100 {
        let mut improvements = 0;
        for offset in 0..p.jobs.len() {
            if Instant::now() >= deadline {
                break;
            }
            let u = (offset + pass * 17) % p.jobs.len();
            let a = owner[u];
            if a == usize::MAX {
                continue;
            }
            let i = position[u];
            let mut best = None;
            for &v in &near[u] {
                if Instant::now() >= deadline {
                    break;
                }
                let b = owner[v];
                if b == usize::MAX {
                    continue;
                }
                let j = position[v];
                for insertion in [j, j + 1] {
                    if a == b {
                        if insertion == i || insertion == i + 1 {
                            continue;
                        }
                        let mut left = sequences[a].clone();
                        let stop = left.remove(i);
                        left.insert(
                            if insertion > i {
                                insertion - 1
                            } else {
                                insertion
                            },
                            stop,
                        );
                        consider(
                            p,
                            &net,
                            &info,
                            (a, b),
                            (left, vec![]),
                            &mut best,
                            &mut evaluations,
                        );
                    } else {
                        let mut left = sequences[a].clone();
                        let mut right = sequences[b].clone();
                        let stop = left.remove(i);
                        right.insert(insertion, stop);
                        consider(
                            p,
                            &net,
                            &info,
                            (a, b),
                            (left, right),
                            &mut best,
                            &mut evaluations,
                        );
                    }
                }
                if a == b {
                    let mut left = sequences[a].clone();
                    let lo = i.min(j);
                    let hi = i.max(j);
                    if lo != hi {
                        left[lo..=hi].reverse();
                        consider(
                            p,
                            &net,
                            &info,
                            (a, b),
                            (left, vec![]),
                            &mut best,
                            &mut evaluations,
                        );
                    }
                } else {
                    let mut left = sequences[a].clone();
                    let mut right = sequences[b].clone();
                    std::mem::swap(&mut left[i], &mut right[j]);
                    consider(
                        p,
                        &net,
                        &info,
                        (a, b),
                        (left, right),
                        &mut best,
                        &mut evaluations,
                    );
                    // Directed 2-opt*: exchange tails without reversing them.
                    let left: Vec<_> = sequences[a][..=i]
                        .iter()
                        .chain(&sequences[b][j + 1..])
                        .copied()
                        .collect();
                    let right: Vec<_> = sequences[b][..=j]
                        .iter()
                        .chain(&sequences[a][i + 1..])
                        .copied()
                        .collect();
                    consider(
                        p,
                        &net,
                        &info,
                        (a, b),
                        (left, right),
                        &mut best,
                        &mut evaluations,
                    );
                }
            }
            if let Some(candidate) = best {
                let Candidate {
                    a,
                    b,
                    left,
                    right,
                    lm,
                    rm,
                    ..
                } = candidate;
                sequences[a] = left;
                info[a] = lm;
                changed.insert(a);
                if a != b {
                    sequences[b] = right;
                    info[b] = rm;
                    changed.insert(b);
                }
                for v in [a, b] {
                    for (idx, s) in sequences[v].iter().enumerate() {
                        owner[s.job] = v;
                        position[s.job] = idx;
                    }
                }
                improvements += 1;
            }
        }
        if improvements == 0 || Instant::now() >= deadline {
            break;
        }
    }
    if info.iter().map(|m| m.cost).sum::<f64>() >= before - 1e-6 {
        return evaluations;
    }
    let mut replayed = Vec::new();
    for vehicle in changed {
        match schedule(p, &net, vehicle, &sequences[vehicle], None) {
            Ok(route) => replayed.push((vehicle, route)),
            Err(_) => return evaluations,
        }
    }
    let actual_cost = incumbent_cost
        + replayed
            .iter()
            .map(|(v, r)| r.objective_cost - routes[*v].objective_cost)
            .sum::<f64>();
    if actual_cost >= incumbent_cost - 1e-6 {
        return evaluations;
    }
    // Replay all changed routes before atomically replacing any incumbent route.
    for (vehicle, route) in replayed {
        routes[vehicle] = route;
    }
    evaluations
}
