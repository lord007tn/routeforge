use crate::model::*;
use std::{cell::RefCell, collections::HashMap, sync::Arc};

type DepartureKey = (usize, usize, u64, u64, u64);

#[derive(Clone, Copy, Debug)]
pub struct Leg {
    pub departure_s: f64,
    pub arrival_s: f64,
    pub distance_m: f64,
    pub driving_s: f64,
    pub closure_wait_s: f64,
    pub fuel_l: f64,
}

/// Integrates time-varying link speed, rather than jumping between independent
/// departure-time durations. Positive speeds preserve FIFO. Closures postpone
/// the whole traversal at its origin; a vehicle is never scheduled through one.
pub struct Network<'a> {
    pub problem: &'a Problem,
    global: Vec<usize>,
    arcs: HashMap<(usize, usize), Vec<usize>>,
    station_indices: Vec<Vec<usize>>,
    departures: RefCell<HashMap<DepartureKey, Option<f64>>>,
    /// Optional row-major copy of a travel matrix with distance and duration
    /// side by side (NaN marks a missing arc), and its transpose: one cache
    /// line per lookup instead of two nested rows, and contiguous rows for
    /// lookups towards a fixed destination. See `with_flat_matrix`.
    flat: Option<Arc<Flat>>,
}

struct Flat {
    n: usize,
    rows: Vec<[f64; 2]>,
    columns: Vec<[f64; 2]>,
}

thread_local! {
    static SHARED: RefCell<Option<SharedMatrix>> = const { RefCell::new(None) };
}

/// One flat matrix copy for several workers on the same problem, instead of
/// one per worker (30.6 MiB each at 1,001 locations).
#[derive(Clone)]
pub(crate) struct SharedMatrix {
    /// Address of the distances it was copied from. `scoped` is only called
    /// while that problem is borrowed, so no other matrix can have it.
    source: usize,
    flat: Arc<Flat>,
}

impl SharedMatrix {
    fn source(problem: &Problem) -> Option<usize> {
        match &problem.travel {
            TravelData::Matrix { distances_m, .. } => Some(distances_m.as_ptr() as usize),
            _ => None,
        }
    }
    pub(crate) fn of(problem: &Problem) -> Option<Self> {
        Some(Self {
            source: Self::source(problem)?,
            flat: Flat::copy(problem)?,
        })
    }
    /// Run `f` with `shared` used by `Network::with_flat_matrix` on this
    /// thread for the same travel matrix.
    pub(crate) fn scoped<T>(shared: Option<Self>, f: impl FnOnce() -> T) -> T {
        let before = SHARED.with(|s| s.replace(shared));
        let out = f();
        SHARED.with(|s| *s.borrow_mut() = before);
        out
    }
}

impl Flat {
    /// Flat copies of a complete matrix with at most `FLAT_MAX_LOCATIONS`
    /// locations.
    fn copy(problem: &Problem) -> Option<Arc<Flat>> {
        let TravelData::Matrix {
            distances_m,
            durations_s,
        } = &problem.travel
        else {
            return None;
        };
        let n = distances_m.len();
        if n > Network::FLAT_MAX_LOCATIONS
            || durations_s.len() != n
            || !distances_m
                .iter()
                .chain(durations_s)
                .all(|row| row.len() == n)
        {
            return None;
        }
        let mut rows = Vec::with_capacity(n * n);
        for (d_row, t_row) in distances_m.iter().zip(durations_s) {
            rows.extend(d_row.iter().zip(t_row).map(|pair| match pair {
                (Some(d), Some(t)) => [*d, *t],
                _ => [f64::NAN; 2],
            }));
        }
        let mut columns = vec![[f64::NAN; 2]; n * n];
        for from in 0..n {
            for to in 0..n {
                columns[to * n + from] = rows[from * n + to];
            }
        }
        Some(Arc::new(Flat { n, rows, columns }))
    }
}

impl<'a> Network<'a> {
    pub fn new(problem: &'a Problem) -> Self {
        let mut global = Vec::new();
        let mut arcs = HashMap::<_, Vec<_>>::new();
        for (i, c) in problem.conditions.iter().enumerate() {
            if let Some([a, b]) = c.arc {
                arcs.entry((a, b)).or_default().push(i);
            } else {
                global.push(i);
            }
        }
        let vehicle_ids: HashMap<_, _> = problem
            .vehicles
            .iter()
            .enumerate()
            .map(|(index, vehicle)| (vehicle.id.as_str(), index))
            .collect();
        let mut station_indices = vec![Vec::new(); problem.vehicles.len()];
        for (station, data) in problem.fuel_stations.iter().enumerate() {
            if let Some(ids) = &data.allowed_vehicle_ids {
                for id in ids {
                    if let Some(&vehicle) = vehicle_ids.get(id.as_str()) {
                        if !station_indices[vehicle].contains(&station) {
                            station_indices[vehicle].push(station);
                        }
                    }
                }
            } else {
                for list in &mut station_indices {
                    list.push(station);
                }
            }
        }
        Self {
            problem,
            global,
            arcs,
            station_indices,
            departures: RefCell::new(HashMap::new()),
            flat: None,
        }
    }
    /// Locations up to which `with_flat_matrix` copies a travel matrix
    /// (2 x 64 MiB).
    pub const FLAT_MAX_LOCATIONS: usize = 2048;
    /// As `new`, plus flat copies of a matrix with at most
    /// `FLAT_MAX_LOCATIONS` locations, for search loops dominated by lookups.
    pub fn with_flat_matrix(problem: &'a Problem) -> Self {
        let mut net = Self::new(problem);
        let source = SharedMatrix::source(problem);
        net.flat = SHARED
            .with(|s| {
                let shared = s.borrow();
                let shared = shared.as_ref().filter(|x| Some(x.source) == source)?;
                Some(shared.flat.clone())
            })
            .or_else(|| Flat::copy(problem));
        net
    }
    pub fn stations(&self, vehicle: usize) -> &[usize] {
        &self.station_indices[vehicle]
    }
    /// Arrival times do not depend on load. Reuse the direct departure bound
    /// across candidate insertions instead of repeating 32 FIFO inversions.
    pub fn latest_departure(
        &self,
        from: usize,
        to: usize,
        target: f64,
        vehicle: &Vehicle,
        load: &[f64],
    ) -> Option<f64> {
        let key = (
            from,
            to,
            target.to_bits(),
            vehicle.shift.start_s.to_bits(),
            vehicle.shift.end_s.to_bits(),
        );
        if let Some(value) = self.departures.borrow().get(&key) {
            return *value;
        }
        let result = (|| {
            let mut low = vehicle.shift.start_s;
            let mut high = target.min(vehicle.shift.end_s);
            if high <= low + EPS
                || self
                    .leg(from, to, low, vehicle, load)
                    .is_none_or(|leg| leg.arrival_s > target + EPS)
            {
                return None;
            }
            if self.is_static(from, to) {
                return self.base(from, to).map(|(_, time)| {
                    (target - time).clamp(vehicle.shift.start_s, vehicle.shift.end_s)
                });
            }
            for _ in 0..32 {
                let mid = (low + high) / 2.;
                if self
                    .leg(from, to, mid, vehicle, load)
                    .is_some_and(|leg| leg.arrival_s <= target)
                {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            Some(low)
        })();
        let mut cache = self.departures.borrow_mut();
        if cache.len() >= 100_000 {
            cache.clear();
        }
        cache.insert(key, result);
        result
    }
    #[inline]
    pub fn base(&self, from: usize, to: usize) -> Option<(f64, f64)> {
        if let Some(f) = &self.flat {
            let [d, t] = f.rows[from * f.n + to];
            return (!d.is_nan()).then_some((d, t));
        }
        self.base_slow(from, to)
    }
    /// `base` for loops over origins towards one destination: the same
    /// values, read from the transposed copy when present.
    #[inline]
    pub fn base_to(&self, from: usize, to: usize) -> Option<(f64, f64)> {
        if let Some(f) = &self.flat {
            let [d, t] = f.columns[to * f.n + from];
            return (!d.is_nan()).then_some((d, t));
        }
        self.base_slow(from, to)
    }
    fn base_slow(&self, from: usize, to: usize) -> Option<(f64, f64)> {
        match &self.problem.travel {
            TravelData::Matrix {
                distances_m,
                durations_s,
            } => Some((distances_m[from][to]?, durations_s[from][to]?)),
            TravelData::SyntheticEuclidean {
                coordinates_m,
                speed_mps,
                distance_rounding_m,
            } => {
                let a = coordinates_m[from];
                let b = coordinates_m[to];
                let raw = (a[0] - b[0]).hypot(a[1] - b[1]);
                let d = distance_rounding_m.map_or(raw, |step| (raw / step).round() * step);
                Some((d, d / speed_mps))
            }
        }
    }
    pub fn distance(&self, from: usize, to: usize) -> f64 {
        self.base(from, to).map_or(f64::INFINITY, |x| x.0)
    }
    pub fn is_static(&self, from: usize, to: usize) -> bool {
        self.global.is_empty() && !self.arcs.contains_key(&(from, to))
    }
    pub fn leg(
        &self,
        from: usize,
        to: usize,
        ready: f64,
        vehicle: &Vehicle,
        load: &[f64],
    ) -> Option<Leg> {
        let (distance, base_time) = self.base(from, to)?;
        if !distance.is_finite() || !base_time.is_finite() {
            return None;
        }
        if from == to {
            return Some(Leg {
                departure_s: ready,
                arrival_s: ready,
                distance_m: 0.,
                driving_s: 0.,
                closure_wait_s: 0.,
                fuel_l: 0.,
            });
        }
        let per_m = vehicle.fuel.as_ref().map_or(0., |f| {
            (f.litres_per_km
                + f.load_litres_per_km_per_unit
                    .iter()
                    .zip(load)
                    .map(|(a, b)| a * b)
                    .sum::<f64>())
                / 1000.
        });
        let idle_per_s = vehicle
            .fuel
            .as_ref()
            .map_or(0., |f| f.idle_litres_per_hour / 3600.);
        let empty = Vec::new();
        let local = self.arcs.get(&(from, to)).unwrap_or(&empty);
        if self.global.is_empty() && local.is_empty() {
            let arrival = ready + base_time;
            let fuel = distance * per_m;
            return (arrival.is_finite() && fuel.is_finite()).then_some(Leg {
                departure_s: ready,
                arrival_s: arrival,
                distance_m: distance,
                driving_s: base_time,
                closure_wait_s: 0.,
                fuel_l: fuel,
            });
        }
        let mut departure = ready;
        for _ in 0..=self.global.len() + local.len() + 1 {
            if departure > vehicle.shift.end_s + EPS {
                return None;
            }
            let mut t = departure;
            let mut remaining = base_time;
            let mut fuel = 0.;
            let mut blocked_until = None;
            for _ in 0..=(self.global.len() + local.len()) * 2 + 2 {
                let mut multiplier = 1.;
                let mut fuel_multiplier = 1.;
                let mut next = f64::INFINITY;
                for &idx in self.global.iter().chain(local) {
                    let c = &self.problem.conditions[idx];
                    if c.start_s <= t + EPS && t < c.end_s - EPS {
                        if c.closed {
                            blocked_until =
                                Some(blocked_until.map_or(c.end_s, |x: f64| x.max(c.end_s)));
                        }
                        multiplier *= c.duration_multiplier;
                        fuel_multiplier *= c.fuel_multiplier;
                    }
                    if c.start_s > t + EPS {
                        next = next.min(c.start_s);
                    }
                    if c.end_s > t + EPS {
                        next = next.min(c.end_s);
                    }
                }
                if blocked_until.is_some() {
                    break;
                }
                if !multiplier.is_finite() || !fuel_multiplier.is_finite() {
                    return None;
                }
                if base_time <= EPS {
                    fuel = distance * per_m * fuel_multiplier;
                    remaining = 0.;
                    break;
                }
                let dt = (remaining * multiplier).min(next - t);
                if !dt.is_finite() || dt < 0. {
                    return None;
                }
                let work = dt / multiplier;
                fuel += distance * (work / base_time) * per_m * fuel_multiplier;
                remaining -= work;
                t += dt;
                if remaining <= EPS {
                    break;
                }
            }
            if let Some(end) = blocked_until {
                departure = end;
                continue;
            }
            if remaining > EPS || !fuel.is_finite() || !t.is_finite() {
                return None;
            }
            let wait = departure - ready;
            return Some(Leg {
                departure_s: departure,
                arrival_s: t,
                distance_m: distance,
                driving_s: t - departure,
                closure_wait_s: wait,
                fuel_l: fuel + wait * idle_per_s,
            });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matrix(scale: f64) -> Problem {
        let row = |a: usize| -> Vec<Option<f64>> {
            (0..3)
                .map(|b| (a != 2 || b != 0).then_some(scale * (3 * a + b) as f64))
                .collect()
        };
        let rows: Vec<_> = (0..3).map(row).collect();
        serde_json::from_value(serde_json::json!({
            "locations":["a","b","c"],"resources":["load"],
            "travel":{"kind":"matrix","distances_m":rows,"durations_s":rows},
            "vehicles":[],"jobs":[],"config":{"time_limit_ms":100,"seed":1}}))
        .unwrap()
    }

    /// The shared copy serves its own matrix only, in both directions, with
    /// missing arcs, and ends with its scope.
    #[test]
    fn a_shared_matrix_serves_only_the_problem_it_was_copied_from() {
        let (p, other) = (matrix(1.), matrix(2.));
        let shared = SharedMatrix::of(&p).unwrap();
        let copy = shared.flat.clone();
        let uses = |q: &Problem| {
            let net = Network::with_flat_matrix(q);
            let plain = Network::new(q);
            for a in 0..3 {
                for b in 0..3 {
                    assert_eq!(net.base(a, b), plain.base(a, b));
                    assert_eq!(net.base_to(a, b), plain.base(a, b));
                }
            }
            Arc::ptr_eq(net.flat.as_ref().unwrap(), &copy)
        };
        SharedMatrix::scoped(Some(shared), || {
            assert!(uses(&p));
            assert!(!uses(&other));
            // A copied problem has a matrix of its own.
            assert!(!uses(&p.clone()));
        });
        assert!(!uses(&p));
    }
}
