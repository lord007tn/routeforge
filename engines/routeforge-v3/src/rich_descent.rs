//! Distance-screened descent for atomic deliveries under rich constraints.
//!
//! A geometric delta only chooses which moves to try. Each proposal is fully
//! rescheduled with current windows, fuel, traffic, capacity and compatibility;
//! only a strict improvement in actual configured cost is committed. No rich
//! constraint is projected away. This deliberately complements static_search.
use crate::{model::*, schedule::schedule, travel::Network};
use std::time::Instant;

#[derive(Clone, Copy, Debug, Default)]
pub struct SearchStats {
    pub screened: usize,
    pub scheduled: usize,
    pub accepted: usize,
    pub passes: usize,
}

fn supported(p: &Problem) -> bool {
    p.jobs.len() > 16
        && p.objective.per_distance_m > EPS
        && !crate::static_search::supports(p)
        && p.vehicles.iter().all(|v| v.locked_prefix.is_empty())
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

fn location(p: &Problem, stop: StopRef) -> usize {
    p.jobs[stop.job].activities[0].places[0].location
}

fn neighbour_lists(p: &Problem, net: &Network<'_>, deadline: Instant) -> Vec<Vec<usize>> {
    let n = p.jobs.len();
    let k = 32.min(n.saturating_sub(1));
    let locations: Vec<_> = p
        .jobs
        .iter()
        .map(|j| j.activities[0].places[0].location)
        .collect();
    let mut projections = Vec::new();
    if n > 2000 {
        if let TravelData::SyntheticEuclidean { coordinates_m, .. } = &p.travel {
            for dimension in [0, 1] {
                let mut order: Vec<_> = (0..n).collect();
                order.sort_unstable_by(|&a, &b| {
                    coordinates_m[locations[a]][dimension]
                        .total_cmp(&coordinates_m[locations[b]][dimension])
                });
                projections.push(order);
            }
        } else {
            for anchor in [p.vehicles[0].start, locations[n / 2]] {
                let mut order: Vec<_> = (0..n).collect();
                order.sort_unstable_by(|&a, &b| {
                    net.distance(anchor, locations[a])
                        .total_cmp(&net.distance(anchor, locations[b]))
                });
                projections.push(order);
            }
        }
    }
    let ranks: Vec<Vec<_>> = projections
        .iter()
        .map(|order| {
            let mut ranks = vec![0; n];
            for (position, &job) in order.iter().enumerate() {
                ranks[job] = position;
            }
            ranks
        })
        .collect();
    let mut result = vec![Vec::new(); n];
    for job in 0..n {
        if Instant::now() >= deadline {
            break;
        }
        let mut candidates = if n <= 2000 {
            (0..n).filter(|&other| other != job).collect::<Vec<_>>()
        } else {
            let mut values = Vec::with_capacity(256);
            for (order, ranks) in projections.iter().zip(&ranks) {
                let position = ranks[job];
                values
                    .extend_from_slice(&order[position.saturating_sub(64)..(position + 65).min(n)]);
            }
            values.sort_unstable();
            values.dedup();
            values.retain(|&other| other != job);
            values
        };
        if candidates.len() > k {
            candidates.select_nth_unstable_by(k, |&a, &b| {
                net.distance(locations[job], locations[a])
                    .total_cmp(&net.distance(locations[job], locations[b]))
            });
            candidates.truncate(k);
        }
        candidates.sort_unstable_by(|&a, &b| {
            net.distance(locations[job], locations[a])
                .total_cmp(&net.distance(locations[job], locations[b]))
        });
        result[job] = candidates;
    }
    result
}

fn endpoints(p: &Problem, route: &Route, vehicle: usize, position: usize) -> (usize, usize) {
    let before = if position == 0 {
        p.vehicles[vehicle].start
    } else {
        location(p, route.stops[position - 1])
    };
    let after = if position + 1 == route.stops.len() {
        p.vehicles[vehicle].end
    } else {
        location(p, route.stops[position + 1])
    };
    (before, after)
}

fn sequence_distance(p: &Problem, net: &Network<'_>, vehicle: usize, stops: &[StopRef]) -> f64 {
    if stops.is_empty() {
        return 0.;
    }
    let mut distance = 0.;
    let mut from = p.vehicles[vehicle].start;
    for &stop in stops {
        let to = location(p, stop);
        distance += net.distance(from, to);
        from = to;
    }
    distance + net.distance(from, p.vehicles[vehicle].end)
}

struct Descent<'a, 'b> {
    p: &'a Problem,
    net: &'b Network<'a>,
    routes: &'b mut [Route],
    positions: Vec<Option<(usize, usize)>>,
    deadline: Instant,
    stats: SearchStats,
    compound_phase: bool,
}

impl Descent<'_, '_> {
    fn screened_commit(
        &mut self,
        a: usize,
        b: usize,
        left: Vec<StopRef>,
        right: Vec<StopRef>,
    ) -> bool {
        self.stats.screened += 1;
        let proposed = sequence_distance(self.p, self.net, a, &left)
            + if a == b {
                0.
            } else {
                sequence_distance(self.p, self.net, b, &right)
            };
        let current = sequence_distance(self.p, self.net, a, &self.routes[a].stops)
            + if a == b {
                0.
            } else {
                sequence_distance(self.p, self.net, b, &self.routes[b].stops)
            };
        proposed + EPS < current && self.commit(a, b, left, right)
    }

    // A block moves as an ordered unit. Capacity, windows, eligibility and fuel
    // are checked only on the final transaction by commit's rich scheduler.
    fn compound(&mut self, a: usize, i: usize, b: usize, j: usize) -> bool {
        // Preserve the large-fleet fast path; copying whole route sequences is
        // useful for small rich instances, but not a constant-time evaluator.
        if !self.compound_phase || self.p.jobs.len() > 2000 {
            return false;
        }
        for count in 1..=3 {
            if i + count > self.routes[a].stops.len() {
                break;
            }
            if a == b {
                for gap in [j, j + 1] {
                    if gap >= i && gap <= i + count {
                        continue;
                    }
                    let mut stops = self.routes[a].stops.clone();
                    let moved: Vec<_> = stops.drain(i..i + count).collect();
                    let target = if gap > i { gap - count } else { gap };
                    stops.splice(target..target, moved);
                    if self.screened_commit(a, a, stops, vec![]) {
                        return true;
                    }
                }
            } else if count > 1 {
                for gap in [j, j + 1] {
                    let mut left = self.routes[a].stops.clone();
                    let moved: Vec<_> = left.drain(i..i + count).collect();
                    let mut right = self.routes[b].stops.clone();
                    right.splice(gap..gap, moved);
                    if self.screened_commit(a, b, left, right) {
                        return true;
                    }
                }
            }
            if a != b {
                for exchanged in 1..=2 {
                    if (count == 1 && exchanged == 1) || j + exchanged > self.routes[b].stops.len()
                    {
                        continue;
                    }
                    let mut left = self.routes[a].stops.clone();
                    let mut right = self.routes[b].stops.clone();
                    let to_b: Vec<_> = left.drain(i..i + count).collect();
                    let to_a: Vec<_> = right.drain(j..j + exchanged).collect();
                    left.splice(i..i, to_a);
                    right.splice(j..j, to_b);
                    if self.screened_commit(a, b, left, right) {
                        return true;
                    }
                }
            }
            if Instant::now() >= self.deadline {
                return false;
            }
        }
        false
    }

    fn commit(&mut self, a: usize, b: usize, left: Vec<StopRef>, right: Vec<StopRef>) -> bool {
        if Instant::now() >= self.deadline {
            return false;
        }
        self.stats.scheduled += 1;
        let Ok(left) = schedule(self.p, self.net, a, &left, Some(self.deadline)) else {
            return false;
        };
        if a == b {
            if left.objective_cost + EPS >= self.routes[a].objective_cost {
                return false;
            }
            self.routes[a] = left;
        } else {
            self.stats.scheduled += 1;
            let Ok(right) = schedule(self.p, self.net, b, &right, Some(self.deadline)) else {
                return false;
            };
            if left.objective_cost + right.objective_cost + EPS
                >= self.routes[a].objective_cost + self.routes[b].objective_cost
            {
                return false;
            }
            self.routes[a] = left;
            self.routes[b] = right;
        }
        for vehicle in [a, b] {
            for (position, stop) in self.routes[vehicle].stops.iter().enumerate() {
                self.positions[stop.job] = Some((vehicle, position));
            }
        }
        self.stats.accepted += 1;
        true
    }

    fn explore(&mut self, job: usize, other: usize) -> bool {
        let (Some((a, i)), Some((b, j))) = (self.positions[job], self.positions[other]) else {
            return false;
        };
        if a == b {
            let (first, last) = (i.min(j), i.max(j));
            if first == last {
                return false;
            }
            let mut sequence = self.routes[a].stops.clone();
            sequence[first..=last].reverse();
            self.stats.screened += 1;
            if sequence_distance(self.p, self.net, a, &sequence) + EPS
                < sequence_distance(self.p, self.net, a, &self.routes[a].stops)
                && self.commit(a, a, sequence, vec![])
            {
                return true;
            }
            return self.compound(a, i, b, j);
        }
        let x = location(self.p, self.routes[a].stops[i]);
        let y = location(self.p, self.routes[b].stops[j]);
        let (before, after) = endpoints(self.p, &self.routes[a], a, i);
        let removed = if self.routes[a].stops.len() == 1 {
            -self.net.distance(before, x) - self.net.distance(x, after)
        } else {
            self.net.distance(before, after)
                - self.net.distance(before, x)
                - self.net.distance(x, after)
        };
        if crate::schedule::compatible(self.p, &self.p.vehicles[b], &self.p.jobs[job]) {
            for target in [j, j + 1] {
                let from = if target == 0 {
                    self.p.vehicles[b].start
                } else {
                    location(self.p, self.routes[b].stops[target - 1])
                };
                let to = if target == self.routes[b].stops.len() {
                    self.p.vehicles[b].end
                } else {
                    location(self.p, self.routes[b].stops[target])
                };
                self.stats.screened += 1;
                let delta = removed + self.net.distance(from, x) + self.net.distance(x, to)
                    - self.net.distance(from, to);
                if delta < -EPS {
                    let mut left = self.routes[a].stops.clone();
                    left.remove(i);
                    let mut right = self.routes[b].stops.clone();
                    right.insert(target, StopRef { job, activity: 0 });
                    if self.commit(a, b, left, right) {
                        return true;
                    }
                }
            }
        }
        self.stats.screened += 1;
        let (other_before, other_after) = endpoints(self.p, &self.routes[b], b, j);
        let delta = self.net.distance(before, y) + self.net.distance(y, after)
            - self.net.distance(before, x)
            - self.net.distance(x, after)
            + self.net.distance(other_before, x)
            + self.net.distance(x, other_after)
            - self.net.distance(other_before, y)
            - self.net.distance(y, other_after);
        if delta < -EPS
            && crate::schedule::compatible(self.p, &self.p.vehicles[b], &self.p.jobs[job])
            && crate::schedule::compatible(self.p, &self.p.vehicles[a], &self.p.jobs[other])
        {
            let mut left = self.routes[a].stops.clone();
            left[i] = StopRef {
                job: other,
                activity: 0,
            };
            let mut right = self.routes[b].stops.clone();
            right[j] = StopRef { job, activity: 0 };
            if self.commit(a, b, left, right) {
                return true;
            }
        }
        self.compound(a, i, b, j)
    }
}

/// Input routes must be full-fleet aligned, feasible incumbents. The selected
/// job set is conserved. The caller performs final whole-solution verification.
pub fn improve(p: &Problem, routes: &mut [Route], deadline: Instant) -> SearchStats {
    descent(p, routes, deadline, false)
}

/// Experimental block neighborhood. It improves a directed reversal trap, but
/// regressed the tested cold New York case; it is not used by the solver.
/// Shares the same hard-constraint scheduler and deadline as `improve`.
pub fn improve_with_blocks(p: &Problem, routes: &mut [Route], deadline: Instant) -> SearchStats {
    descent(p, routes, deadline, true)
}

fn descent(p: &Problem, routes: &mut [Route], deadline: Instant, blocks: bool) -> SearchStats {
    if !supported(p) || routes.len() != p.vehicles.len() || Instant::now() >= deadline {
        return SearchStats::default();
    }
    let net = Network::new(p);
    let neighbours = neighbour_lists(p, &net, deadline);
    let mut positions = vec![None; p.jobs.len()];
    for (vehicle, route) in routes.iter().enumerate() {
        for (position, stop) in route.stops.iter().enumerate() {
            positions[stop.job] = Some((vehicle, position));
        }
    }
    let mut search = Descent {
        p,
        net: &net,
        routes,
        positions,
        deadline,
        stats: SearchStats::default(),
        compound_phase: false,
    };
    let mut order: Vec<_> = (0..p.jobs.len())
        .filter(|&job| search.positions[job].is_some())
        .collect();
    let mut rng = p.config.seed.max(1);
    while Instant::now() < deadline {
        let before = search.stats.accepted;
        for i in (1..order.len()).rev() {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            order.swap(i, rng as usize % (i + 1));
        }
        for &job in &order {
            if Instant::now() >= deadline {
                break;
            }
            for &other in &neighbours[job] {
                if Instant::now() >= deadline || search.explore(job, other) {
                    break;
                }
            }
        }
        search.stats.passes += 1;
        if search.stats.accepted == before {
            if blocks && !search.compound_phase && p.jobs.len() <= 2000 {
                search.compound_phase = true;
            } else {
                break;
            }
        } else {
            // Variable-neighborhood descent: exhaust cheap moves before block
            // search, then return to cheap moves after a block improvement.
            search.compound_phase = false;
        }
    }
    search.stats
}
