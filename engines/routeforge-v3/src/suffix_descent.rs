//! Bounded same-vehicle activity relocation after accepted customer activities.
//! Unlike suffix reversal, relocation can improve directed-metric local optima.
use crate::{model::*, schedule::schedule, travel::Network};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

const MAX_EVALUATIONS: usize = 4096;
const MAX_ROUTE_EVALUATIONS: usize = 96;
const MAX_ROUTE_ACTIVITIES: usize = 512;

#[derive(Clone, Debug, Default)]
pub struct SuffixStats {
    pub evaluations: usize,
    pub improvements: usize,
    pub routes_changed: usize,
    pub scanned_routes: usize,
    pub skipped_long_routes: usize,
}

/// Search cooperatively within `deadline` and a fixed global evaluation cap.
/// This expects an already feasible incumbent and retains every activity and
/// owner. The full scheduler checks each proposed permutation before mutation.
pub fn improve(p: &Problem, routes: &mut [Route], deadline: Instant) -> SuffixStats {
    improve_affected(p, routes, deadline, &[])
}

/// Localize an observed event to explicitly affected vehicle IDs. An empty
/// selection scans routes once in their existing order. Mandatory verification
/// of the containing Solution remains the caller's responsibility.
pub fn improve_affected(
    p: &Problem,
    routes: &mut [Route],
    deadline: Instant,
    affected_vehicle_ids: &[String],
) -> SuffixStats {
    let mut stats = SuffixStats::default();
    // Local route rescheduling cannot preserve an original cross-route
    // rendezvous. Coordinated inner worlds instead carry fixed endpoint times.
    if !p.transfers.is_empty() || Instant::now() >= deadline {
        return stats;
    }
    let vehicles: HashMap<_, _> = p
        .vehicles
        .iter()
        .enumerate()
        .map(|(i, v)| (v.id.as_str(), i))
        .collect();
    let order: Vec<_> = if affected_vehicle_ids.is_empty() {
        (0..routes.len()).collect()
    } else {
        let lookup: HashMap<_, _> = routes
            .iter()
            .enumerate()
            .map(|(i, r)| (r.vehicle_id.as_str(), i))
            .collect();
        let mut seen = HashSet::new();
        affected_vehicle_ids
            .iter()
            .filter_map(|id| lookup.get(id.as_str()).copied())
            .filter(|index| seen.insert(*index))
            .collect()
    };
    let net = Network::new(p);
    for route_index in order {
        if Instant::now() >= deadline || stats.evaluations >= MAX_EVALUATIONS {
            break;
        }
        let route = &mut routes[route_index];
        let Some(&vehicle) = vehicles.get(route.vehicle_id.as_str()) else {
            continue;
        };
        let fixed = p.vehicles[vehicle].locked_prefix.len();
        let n = route.stops.len();
        if n <= fixed + 1 {
            continue;
        }
        if n > MAX_ROUTE_ACTIVITIES {
            stats.skipped_long_routes += 1;
            continue;
        }
        stats.scanned_routes += 1;
        let before_evaluations = stats.evaluations;
        let mut changed = false;
        'passes: for _ in 0..4 {
            let mut improved = false;
            'scan: for from in fixed..n {
                let mut positions: Vec<usize> = if n - fixed <= 16 {
                    (fixed..n).collect()
                } else {
                    let mut positions = vec![fixed, n - 1];
                    for offset in [1, 2, 4, 8] {
                        if let Some(index) =
                            from.checked_sub(offset).filter(|&index| index >= fixed)
                        {
                            positions.push(index);
                        }
                        if from + offset < n {
                            positions.push(from + offset);
                        }
                    }
                    positions
                };
                positions.sort_unstable();
                positions.dedup();
                for to in positions {
                    if Instant::now() >= deadline
                        || stats.evaluations >= MAX_EVALUATIONS
                        || stats.evaluations - before_evaluations >= MAX_ROUTE_EVALUATIONS
                    {
                        break 'passes;
                    }
                    if from == to {
                        continue;
                    }
                    let mut sequence = route.stops.clone();
                    let activity = sequence.remove(from);
                    sequence.insert(to, activity);
                    stats.evaluations += 1;
                    if let Ok(candidate) = schedule(p, &net, vehicle, &sequence, Some(deadline))
                        && candidate.objective_cost + EPS < route.objective_cost
                    {
                        *route = candidate;
                        stats.improvements += 1;
                        improved = true;
                        changed = true;
                        break 'scan;
                    }
                }
            }
            if !improved {
                break;
            }
        }
        stats.routes_changed += usize::from(changed);
    }
    stats
}
