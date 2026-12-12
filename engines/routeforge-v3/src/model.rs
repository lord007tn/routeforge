pub use crate::drivers::{Driver, DriverAssignment, DriverHandover, DriverPolicy};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const EPS: f64 = 1e-6;
fn one() -> f64 {
    1.0
}
fn priority() -> u64 {
    1
}
fn yes() -> bool {
    true
}
fn version() -> u32 {
    1
}

/// Catalogue profiles share the routing engine and add input requirements.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum ProblemType {
    #[default]
    #[serde(rename = "GVRPMTW")]
    Gvrpmtw,
    #[serde(rename = "GVRPTW")]
    Gvrptw,
    #[serde(rename = "VRPTW")]
    Vrptw,
    #[serde(rename = "VRPMTW")]
    Vrpmtw,
    #[serde(rename = "MDVRPTW")]
    Mdvrptw,
    #[serde(rename = "MDVRPMTW")]
    Mdvrpmtw,
    #[serde(rename = "SDVRPTW")]
    Sdvrptw,
    #[serde(rename = "SDVRPMTW")]
    Sdvrpmtw,
    #[serde(rename = "DARPTW")]
    Darptw,
    #[serde(rename = "DARPMTW")]
    Darpmtw,
}
impl ProblemType {
    pub fn is_single_window(self) -> bool {
        matches!(
            self,
            Self::Vrptw | Self::Mdvrptw | Self::Sdvrptw | Self::Darptw
        )
    }
    pub fn requires_common_depot(self) -> bool {
        matches!(self, Self::Vrptw | Self::Vrpmtw)
    }
    pub fn is_dial_a_ride(self) -> bool {
        matches!(self, Self::Darptw | Self::Darpmtw)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Problem {
    #[serde(default = "version")]
    pub schema_version: u32,
    #[serde(default)]
    pub problem_type: ProblemType,
    pub locations: Vec<String>,
    pub resources: Vec<String>,
    pub travel: TravelData,
    pub vehicles: Vec<Vehicle>,
    pub jobs: Vec<Job>,
    #[serde(default, skip_serializing_if = "CargoPolicy::is_empty")]
    pub cargo_policy: CargoPolicy,
    /// Explicit same-facility cross-vehicle custody handoffs between atomic legs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transfers: Vec<crate::transfers::SynchronizedTransfer>,
    #[serde(default, skip_serializing_if = "DriverPolicy::is_empty")]
    pub driver_policy: DriverPolicy,
    /// Operational obligations may remain unassigned in a diagnostic result,
    /// but such a result must never be dispatchable.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_job_ids: Vec<String>,
    #[serde(default)]
    pub fuel_stations: Vec<FuelStation>,
    /// Places where drivers may take breaks and daily rests on the way, for
    /// legs too long to drive under the rest rules otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rest_areas: Vec<RestArea>,
    #[serde(default)]
    pub conditions: Vec<Condition>,
    #[serde(default)]
    pub objective: Objective,
    #[serde(default)]
    pub config: Config,
    #[serde(default)]
    pub provenance: Provenance,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TravelData {
    Matrix {
        distances_m: Vec<Vec<Option<f64>>>,
        durations_s: Vec<Vec<Option<f64>>>,
    },
    /// Explicitly synthetic planar metres, never a substitute for a road matrix.
    SyntheticEuclidean {
        coordinates_m: Vec<[f64; 2]>,
        speed_mps: f64,
        /// Optional nearest-multiple distance rounding for explicit benchmark rules.
        #[serde(default)]
        distance_rounding_m: Option<f64>,
    },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub matrix_source: Option<String>,
    pub traffic_source: Option<String>,
    pub weather_source: Option<String>,
    /// Times use the same seconds-from-epoch/origin as all route windows.
    pub valid_until_s: Option<f64>,
    #[serde(default)]
    pub require_horizon_coverage: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Window {
    pub start_s: f64,
    pub end_s: f64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PassengerGroup {
    Male,
    Female,
    Unspecified,
}
impl PassengerGroup {
    pub fn index(self) -> usize {
        match self {
            Self::Male => 0,
            Self::Female => 1,
            Self::Unspecified => 2,
        }
    }
}
/// Bit `g.index()` set for each listed group.
pub(crate) fn group_bits(groups: &[PassengerGroup]) -> u8 {
    groups.iter().fold(0, |m, g| m | 1 << g.index())
}
pub(crate) fn is_all_groups(groups: &[PassengerGroup]) -> bool {
    group_bits(groups) == 0b111
}
pub(crate) fn all_groups() -> Vec<PassengerGroup> {
    vec![
        PassengerGroup::Male,
        PassengerGroup::Female,
        PassengerGroup::Unspecified,
    ]
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vehicle {
    pub id: String,
    pub start: usize,
    pub end: usize,
    pub shift: Window,
    pub capacity: Vec<f64>,
    /// Exact activity prefix accepted by a driver. Refuelling visits may occur
    /// between activities; alternative customer places cannot change.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locked_prefix: Vec<LockedActivity>,
    /// Already visited customer locations, counted in the lifetime place limit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub visited_locations: Vec<usize>,
    /// Live vehicles start at the observed time, including subsequent idle fuel.
    #[serde(default)]
    pub fixed_start: bool,
    #[serde(default = "yes")]
    pub depot_loading_allowed: bool,
    #[serde(default = "all_groups")]
    pub allowed_passenger_groups: Vec<PassengerGroup>,
    #[serde(default)]
    pub no_mixed_passengers: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cargo: Option<CargoCapability>,
    #[serde(default)]
    pub skills: Vec<String>,
    pub max_stops: Option<usize>,
    pub max_places: Option<usize>,
    pub max_distance_m: Option<f64>,
    pub max_route_duration_s: Option<f64>,
    pub fuel: Option<Fuel>,
    /// Driving and rest limits for the vehicle's driver (see `RestRules`).
    /// Declared drivers may override them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rest: Option<crate::drivers::RestRules>,
    /// Cost rates of this vehicle; unset fields keep the objective's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub costs: Option<VehicleCosts>,
    /// Returns to a depot to load more goods (multi-trip routes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reload: Option<Reload>,
}

/// A truck park or other place to rest en route (see `RestRules`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RestArea {
    pub id: String,
    pub location: usize,
}

/// Multi-trip routes. A job's `initial_load` is depot goods, loaded when its
/// trip starts: at the start of the route for the first trip (if
/// `depot_loading_allowed`), else at the `reload` visit that opens the trip.
/// Goods `already_onboard` ride from the start. A reload loads goods only; it
/// unloads nothing. The planner decides where trips end.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reload {
    /// Where goods are loaded; the vehicle's start when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<usize>,
    /// Loading time at each return.
    #[serde(default)]
    pub service_s: f64,
    /// Trips per route, the first included; unlimited when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_trips: Option<usize>,
}

/// Per-vehicle cost rates. Each field that is set replaces the objective's
/// rate on this vehicle's route: `fixed` replaces `per_vehicle` and is paid
/// once when the vehicle serves any work.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VehicleCosts {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixed: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_distance_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_duration_s: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_fuel_l: Option<f64>,
}

impl Vehicle {
    /// The objective rates that price this vehicle's route.
    pub fn rates(&self, objective: &Objective) -> Objective {
        let Some(c) = &self.costs else {
            return objective.clone();
        };
        Objective {
            per_distance_m: c.per_distance_m.unwrap_or(objective.per_distance_m),
            per_duration_s: c.per_duration_s.unwrap_or(objective.per_duration_s),
            per_fuel_l: c.per_fuel_l.unwrap_or(objective.per_fuel_l),
            per_vehicle: c.fixed.unwrap_or(objective.per_vehicle),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct LockedActivity {
    pub job_id: String,
    pub activity_id: String,
    pub place_index: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fuel {
    pub tank_l: f64,
    pub initial_l: f64,
    pub reserve_l: f64,
    pub litres_per_km: f64,
    #[serde(default)]
    pub idle_litres_per_hour: f64,
    #[serde(default)]
    pub load_litres_per_km_per_unit: Vec<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub id: String,
    /// Set by the live-state compiler, never inferred from a prior route.
    #[serde(default)]
    pub already_onboard: bool,
    #[serde(default = "priority")]
    pub priority: u64,
    #[serde(default)]
    pub initial_load: Vec<f64>,
    pub passenger_group: Option<PassengerGroup>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cargo: Option<CargoRequirements>,
    /// FIFO cargo lifetime from loading service start through unloading finish.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cargo_exposure: Option<CargoExposure>,
    #[serde(default)]
    pub required_skills: Vec<String>,
    pub allowed_vehicle_ids: Option<Vec<String>>,
    #[serde(default)]
    pub forbidden_vehicle_ids: Vec<String>,
    /// Paired pickup departure to delivery service start, including onboard waits.
    pub max_ride_time_s: Option<f64>,
    pub activities: Vec<Activity>,
    /// Activity indices. None means all pickups before all deliveries.
    /// Some([]) allows any order consistent with nonnegative job load.
    pub precedence: Option<Vec<[usize; 2]>>,
}

/// Class pairs are unordered: one entry prohibits both directions of mixing.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CargoPolicy {
    pub classes: Vec<String>,
    pub incompatible_pairs: Vec<[String; 2]>,
}
impl CargoPolicy {
    pub fn is_empty(&self) -> bool {
        self.classes.is_empty() && self.incompatible_pairs.is_empty()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CargoRequirements {
    pub class_id: String,
    /// Named resource whose remaining per-job load determines cargo presence.
    pub resource: String,
    #[serde(default)]
    pub required_equipment: Vec<String>,
    /// Acceptable bounds in Celsius, inclusive.
    pub temperature_c: Option<TemperatureRange>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CargoExposure {
    /// Resource whose positive quantity is tracked in FIFO loading cohorts.
    pub resource: String,
    pub max_duration_s: Option<f64>,
    pub max_distance_m: Option<f64>,
    /// Factual onboard state at a declared vehicle odometer boundary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carry: Option<CargoCarry>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CargoCarry {
    pub observed_at_s: f64,
    pub vehicle_id: String,
    pub vehicle_distance_m: f64,
    pub cohorts: Vec<CargoCohort>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CargoCohort {
    pub quantity: f64,
    pub loaded_at_s: f64,
    /// Distance already traveled onboard at the carry observation boundary.
    pub distance_m: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CargoCapability {
    pub equipment: Vec<String>,
    /// Declared maintained bounds of one shared compartment, not selectable
    /// setpoints or telemetry. Must be contained in each job's acceptable range.
    pub temperature_c: Option<TemperatureRange>,
    pub no_mixed_classes: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TemperatureRange {
    pub min_c: f64,
    pub max_c: f64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActivityKind {
    Pickup,
    Delivery,
    Visit,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    pub id: String,
    pub kind: ActivityKind,
    pub load_change: Vec<f64>,
    /// Alternatives: visit exactly one of these places for this activity.
    pub places: Vec<Place>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub location: usize,
    #[serde(default)]
    pub service_s: f64,
    pub windows: Vec<Window>,
    pub allowed_vehicle_ids: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FuelStation {
    pub id: String,
    pub location: usize,
    pub windows: Vec<Window>,
    #[serde(default)]
    pub setup_s: f64,
    pub litres_per_second: f64,
    pub allowed_vehicle_ids: Option<Vec<String>>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ConditionKind {
    Traffic,
    Weather,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub kind: ConditionKind,
    pub start_s: f64,
    pub end_s: f64,
    /// `None` applies globally. `Some([a, b])` applies to the directed arc from a to b.
    pub arc: Option<[usize; 2]>,
    #[serde(default = "one")]
    pub duration_multiplier: f64,
    #[serde(default = "one")]
    pub fuel_multiplier: f64,
    #[serde(default)]
    pub closed: bool,
    pub source: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Objective {
    #[serde(default = "one")]
    pub per_distance_m: f64,
    #[serde(default)]
    pub per_duration_s: f64,
    #[serde(default)]
    pub per_fuel_l: f64,
    #[serde(default)]
    pub per_vehicle: f64,
}
impl Default for Objective {
    fn default() -> Self {
        Self {
            per_distance_m: 1.,
            per_duration_s: 0.,
            per_fuel_l: 0.,
            per_vehicle: 0.,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub time_limit_ms: u64,
    pub max_iterations: usize,
    pub seed: u64,
    pub parallelism: usize,
    pub candidate_vehicles: usize,
    pub insertion_positions: usize,
    pub insertion_beam: usize,
    pub schedule_beam: usize,
    pub regret_batch: usize,
    pub fuel_station_candidates: usize,
    pub max_refuel_hops: usize,
    pub destroy_fraction: f64,
    #[serde(default = "yes")]
    pub allow_partial: bool,
    /// Solving from a previous plan: the search price, in objective units, of
    /// serving a job on another vehicle than that plan did. It steers the
    /// fleet kernel only and is never part of a reported cost. Absent: a
    /// replan uses a tenth of the previous plan's mean cost per job, any
    /// other seeded solve none. Zero: no preference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reassignment_cost: Option<f64>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            time_limit_ms: 5000,
            max_iterations: 2000,
            seed: 42,
            parallelism: 1,
            candidate_vehicles: 12,
            insertion_positions: 16,
            insertion_beam: 24,
            schedule_beam: 8,
            regret_batch: 8,
            fuel_station_candidates: 6,
            max_refuel_hops: 2,
            destroy_fraction: 0.12,
            allow_partial: true,
            reassignment_cost: None,
        }
    }
}

impl Job {
    pub fn initial(&self, dimension: usize) -> f64 {
        self.initial_load.get(dimension).copied().unwrap_or(0.)
    }
    pub fn ride_pair(&self) -> Option<(usize, usize)> {
        if self.activities.len() != 2 {
            return None;
        }
        let pickup = self
            .activities
            .iter()
            .position(|a| a.kind == ActivityKind::Pickup)?;
        let delivery = self
            .activities
            .iter()
            .position(|a| a.kind == ActivityKind::Delivery)?;
        Some((pickup, delivery))
    }
    pub fn edges(&self) -> Vec<[usize; 2]> {
        let mut edges = self.precedence.clone().unwrap_or_else(|| {
            self.activities
                .iter()
                .enumerate()
                .filter(|(_, a)| a.kind == ActivityKind::Pickup)
                .flat_map(|(p, _)| {
                    self.activities
                        .iter()
                        .enumerate()
                        .filter(|(_, a)| a.kind == ActivityKind::Delivery)
                        .map(move |(d, _)| [p, d])
                })
                .collect()
        });
        if self.max_ride_time_s.is_some() {
            if let Some((pickup, delivery)) = self.ride_pair() {
                if !edges.contains(&[pickup, delivery]) {
                    edges.push([pickup, delivery]);
                }
            }
        }
        edges
    }
}

impl Problem {
    /// Kernels using a reduced constraint algebra must decline these extensions.
    pub fn has_advanced_constraints(&self) -> bool {
        self.has_cargo_constraints()
            || !self.driver_policy.is_empty()
            || !self.transfers.is_empty()
            || self.jobs.iter().any(|job| job.cargo_exposure.is_some())
            || self.vehicles.iter().any(|vehicle| vehicle.rest.is_some())
            || self.has_vehicle_costs()
            || self.has_reloads()
    }
    /// Some vehicle may return to a depot to load more goods.
    pub fn has_reloads(&self) -> bool {
        self.vehicles.iter().any(|vehicle| vehicle.reload.is_some())
    }
    /// Some vehicle prices its route differently from the objective.
    pub fn has_vehicle_costs(&self) -> bool {
        self.vehicles.iter().any(|vehicle| vehicle.costs.is_some())
    }
    /// Specialized kernels must explicitly support cargo before relaxing this.
    pub fn has_cargo_constraints(&self) -> bool {
        !self.cargo_policy.is_empty()
            || self.jobs.iter().any(|job| job.cargo.is_some())
            || self.vehicles.iter().any(|vehicle| vehicle.cargo.is_some())
    }
    pub fn seat_dimension(&self) -> Option<usize> {
        self.resources.iter().position(|name| name == "seats")
    }
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        crate::cargo::validate(self, &mut errors);
        crate::transfers::validate(self, &mut errors);
        crate::drivers::validate(self, &mut errors);
        crate::cargo_exposure::validate(self, &mut errors);
        let n = self.locations.len();
        let d = self.resources.len();
        let valid_number = |x: f64| x.is_finite() && x >= 0.;
        if self.schema_version != 1 {
            errors.push("unsupported schema_version".into());
        }
        if n == 0 || d == 0 || self.vehicles.is_empty() {
            errors.push("locations, resources and vehicles must be nonempty".into());
        }
        let mut areas = HashSet::new();
        for a in &self.rest_areas {
            if a.id.trim().is_empty() || !areas.insert(a.id.as_str()) || a.location >= n {
                errors.push(format!("invalid or duplicate rest area {}", a.id));
            }
        }
        if self.problem_type.is_dial_a_ride() && self.seat_dimension().is_none() {
            errors.push("dial-a-ride profiles require a seats resource".into());
        }
        if self.problem_type.requires_common_depot() {
            if let Some(first) = self.vehicles.first() {
                if self
                    .vehicles
                    .iter()
                    .any(|v| v.start != first.start || v.end != first.start)
                {
                    errors.push("VRPTW/VRPMTW require one common start/end depot".into());
                }
            }
        }
        for (name, ids) in [
            ("location", self.locations.clone()),
            ("resource", self.resources.clone()),
            (
                "vehicle",
                self.vehicles.iter().map(|x| x.id.clone()).collect(),
            ),
            ("job", self.jobs.iter().map(|x| x.id.clone()).collect()),
            (
                "fuel station",
                self.fuel_stations.iter().map(|x| x.id.clone()).collect(),
            ),
        ] {
            let mut seen = HashSet::new();
            for id in ids {
                if id.trim().is_empty() || !seen.insert(id) {
                    errors.push(format!("empty or duplicate {name} id"));
                }
            }
        }
        match &self.travel {
            TravelData::Matrix {
                distances_m,
                durations_s,
            } => {
                if distances_m.len() != n
                    || durations_s.len() != n
                    || distances_m.iter().chain(durations_s).any(|r| r.len() != n)
                {
                    errors.push("matrix dimensions must match locations".into());
                } else {
                    for i in 0..n {
                        for j in 0..n {
                            let a = distances_m[i][j];
                            let b = durations_s[i][j];
                            if a.is_some() != b.is_some()
                                || a.into_iter().chain(b).any(|x| !valid_number(x))
                                || (a.is_some_and(|d| d > 0.) && b.is_some_and(|t| t <= 0.))
                            {
                                errors.push(format!("invalid matrix arc {i}->{j}"));
                            }
                            if i == j && (a != Some(0.) || b != Some(0.)) {
                                errors.push("matrix diagonals must be zero".into());
                            }
                        }
                    }
                }
            }
            TravelData::SyntheticEuclidean {
                coordinates_m,
                speed_mps,
                distance_rounding_m,
            } => {
                if coordinates_m.len() != n
                    || !speed_mps.is_finite()
                    || *speed_mps <= 0.
                    || coordinates_m.iter().flatten().any(|x| !x.is_finite())
                    || distance_rounding_m.is_some_and(|x| !x.is_finite() || x <= 0.)
                {
                    errors.push("invalid synthetic coordinate model".into());
                }
            }
        }
        let check_windows = |windows: &[Window]| {
            !windows.is_empty()
                && windows.iter().all(|w| {
                    valid_number(w.start_s) && valid_number(w.end_s) && w.start_s <= w.end_s
                })
        };
        for v in &self.vehicles {
            if v.start >= n
                || v.end >= n
                || v.capacity.len() != d
                || v.capacity.iter().any(|x| !valid_number(*x))
                || !check_windows(&[v.shift])
            {
                errors.push(format!("invalid vehicle {}", v.id));
            }
            if v.max_distance_m
                .into_iter()
                .chain(v.max_route_duration_s)
                .any(|x| !valid_number(x))
            {
                errors.push(format!("invalid limits {}", v.id));
            }
            if v.allowed_passenger_groups.is_empty() {
                errors.push(format!("empty passenger policy {}", v.id));
            }
            if v.rest.as_ref().is_some_and(|r| !r.valid()) {
                errors.push(format!("invalid rest rules {}", v.id));
            }
            if v.reload.as_ref().is_some_and(|r| {
                r.location.is_some_and(|l| l >= n)
                    || !valid_number(r.service_s)
                    || r.max_trips == Some(0)
            }) {
                errors.push(format!("invalid reload {}", v.id));
            }
            if v.reload.is_some()
                && crate::drivers::assignment(self, v).is_some_and(|a| !a.handovers.is_empty())
            {
                errors.push(format!(
                    "reloads with driver handovers are not supported {}",
                    v.id
                ));
            }
            if v.reload.is_some() && !crate::solver::kernel_supports(self) {
                errors.push(format!(
                    "reloads of {} need jobs the fleet kernel plans: at most four resources, \
                     64 cargo classes and three pickups and three deliveries per job",
                    v.id
                ));
            }
            if v.costs.as_ref().is_some_and(|c| {
                [c.fixed, c.per_distance_m, c.per_duration_s, c.per_fuel_l]
                    .iter()
                    .flatten()
                    .any(|x| !valid_number(*x))
            }) {
                errors.push(format!("invalid cost rates {}", v.id));
            }
            if v.no_mixed_passengers && self.seat_dimension().is_none() {
                errors.push("no_mixed_passengers requires a seats resource".into());
            }
            if let Some(f) = &v.fuel {
                if [
                    f.tank_l,
                    f.initial_l,
                    f.reserve_l,
                    f.litres_per_km,
                    f.idle_litres_per_hour,
                ]
                .iter()
                .any(|x| !valid_number(*x))
                    || f.tank_l <= 0.
                    || f.initial_l > f.tank_l + EPS
                    || f.reserve_l > f.initial_l + EPS
                    || (!f.load_litres_per_km_per_unit.is_empty()
                        && f.load_litres_per_km_per_unit.len() != d)
                    || f.load_litres_per_km_per_unit
                        .iter()
                        .any(|x| !valid_number(*x))
                {
                    errors.push(format!("invalid fuel model {}", v.id));
                }
            }
        }
        let mut total_priority = 0u64;
        let vehicle_ids: HashSet<_> = self.vehicles.iter().map(|v| &v.id).collect();
        for j in &self.jobs {
            total_priority = match total_priority.checked_add(j.priority) {
                Some(x) => x,
                None => {
                    errors.push("priority total overflow".into());
                    0
                }
            };
            if j.priority == 0
                || j.activities.is_empty()
                || (!j.initial_load.is_empty() && j.initial_load.len() != d)
                || j.initial_load.iter().any(|x| !valid_number(*x))
            {
                errors.push(format!("invalid job {}", j.id));
            }
            if j.allowed_vehicle_ids
                .as_ref()
                .is_some_and(|ids| ids.iter().any(|id| !vehicle_ids.contains(id)))
            {
                errors.push(format!("unknown allowed vehicle in {}", j.id));
            }
            if j.forbidden_vehicle_ids
                .iter()
                .any(|id| !vehicle_ids.contains(id))
            {
                errors.push(format!("unknown forbidden vehicle in {}", j.id));
            }
            if self.problem_type.is_dial_a_ride() && j.max_ride_time_s.is_none() {
                errors.push(format!("dial-a-ride job {} requires max_ride_time_s", j.id));
            }
            if j.max_ride_time_s.is_some() || self.problem_type.is_dial_a_ride() {
                let pair = j.ride_pair();
                if pair.is_none()
                    || j.initial_load.iter().any(|x| x.abs() > EPS)
                    || j.max_ride_time_s.is_some_and(|x| !valid_number(x))
                {
                    errors.push(format!(
                        "job {} ride limit requires one pickup, one delivery, zero initial load and a finite nonnegative max_ride_time_s",
                        j.id
                    ));
                }
                if let Some((pickup, delivery)) = pair {
                    let a = &j.activities[pickup].load_change;
                    let b = &j.activities[delivery].load_change;
                    if a.len() != d
                        || b.len() != d
                        || !a.iter().any(|x| *x > EPS)
                        || a.iter().zip(b).any(|(a, b)| (*a + *b).abs() > EPS)
                    {
                        errors.push(format!("job {} ride pair must have matching positive pickup and negative delivery quantities", j.id));
                    }
                    if self.problem_type.is_dial_a_ride()
                        && self.seat_dimension().is_some_and(|s| {
                            a.get(s).is_none_or(|x| !x.is_finite() || *x <= EPS)
                                || b.get(s).is_none_or(|x| !x.is_finite() || *x >= -EPS)
                        })
                    {
                        errors.push(format!(
                            "dial-a-ride job {} requires matching positive seat quantities",
                            j.id
                        ));
                    }
                }
            }
            if j.passenger_group.is_some() && self.seat_dimension().is_none() {
                errors.push(format!("passenger job {} requires seats", j.id));
            }
            let mut act_ids = HashSet::new();
            let mut sum = vec![0.; d];
            for (dim, value) in sum.iter_mut().enumerate() {
                *value = j.initial(dim);
            }
            for a in &j.activities {
                if a.id.is_empty()
                    || !act_ids.insert(&a.id)
                    || a.load_change.len() != d
                    || a.load_change.iter().any(|x| !x.is_finite())
                    || a.places.is_empty()
                {
                    errors.push(format!("invalid activity in {}", j.id));
                    continue;
                }
                if a.load_change.iter().any(|x| match a.kind {
                    ActivityKind::Pickup => *x < 0.,
                    ActivityKind::Delivery => *x > 0.,
                    ActivityKind::Visit => x.abs() > EPS,
                }) {
                    errors.push(format!("kind/load mismatch {}:{}", j.id, a.id));
                }
                for (total, change) in sum.iter_mut().zip(&a.load_change) {
                    *total += change;
                }
                for place in &a.places {
                    if place.location >= n
                        || !valid_number(place.service_s)
                        || !check_windows(&place.windows)
                    {
                        errors.push(format!("invalid place {}:{}", j.id, a.id));
                    }
                    if self.problem_type.is_single_window() && place.windows.len() != 1 {
                        errors.push(format!(
                            "single-window profile requires one window per place {}:{}",
                            j.id, a.id
                        ));
                    }
                    if place
                        .allowed_vehicle_ids
                        .as_ref()
                        .is_some_and(|ids| ids.iter().any(|id| !vehicle_ids.contains(id)))
                    {
                        errors.push(format!(
                            "unknown allowed vehicle in place {}:{}",
                            j.id, a.id
                        ));
                    }
                }
            }
            if sum.iter().any(|x| x.abs() > EPS) {
                errors.push(format!("job {} must conserve every load dimension through depot initial load and activities",j.id));
            }
            if let Some(s) = self.seat_dimension() {
                if j.initial(s).fract().abs() > EPS
                    || j.activities
                        .iter()
                        .any(|a| a.load_change.get(s).is_some_and(|x| x.fract().abs() > EPS))
                {
                    errors.push(format!("fractional passengers in {}", j.id));
                }
            }
            let edges = j.edges();
            let count = j.activities.len();
            let mut incoming = vec![0; count];
            let mut outgoing = vec![Vec::new(); count];
            for [a, b] in edges {
                if a >= count || b >= count || a == b {
                    errors.push(format!("invalid precedence {}", j.id));
                    continue;
                }
                incoming[b] += 1;
                outgoing[a].push(b);
            }
            let mut queue: Vec<_> = (0..count).filter(|&i| incoming[i] == 0).collect();
            let mut done = 0;
            while let Some(a) = queue.pop() {
                done += 1;
                for &b in &outgoing[a] {
                    incoming[b] -= 1;
                    if incoming[b] == 0 {
                        queue.push(b);
                    }
                }
            }
            if done != count {
                errors.push(format!("precedence cycle {}", j.id));
            }
        }
        for s in &self.fuel_stations {
            if s.location >= n
                || !check_windows(&s.windows)
                || !valid_number(s.setup_s)
                || !s.litres_per_second.is_finite()
                || s.litres_per_second <= 0.
                || s.allowed_vehicle_ids
                    .as_ref()
                    .is_some_and(|ids| ids.iter().any(|id| !vehicle_ids.contains(id)))
            {
                errors.push(format!("invalid fuel station {}", s.id));
            }
        }
        for c in &self.conditions {
            if !valid_number(c.start_s)
                || !valid_number(c.end_s)
                || c.start_s >= c.end_s
                || !c.duration_multiplier.is_finite()
                || c.duration_multiplier < 1.
                || !c.fuel_multiplier.is_finite()
                || c.fuel_multiplier < 1.
                || c.arc.is_some_and(|[a, b]| a >= n || b >= n)
            {
                errors.push("invalid traffic/weather condition (multipliers must be >=1)".into());
            }
        }
        let cfg = &self.config;
        if cfg.time_limit_ms == 0
            || cfg.parallelism == 0
            || cfg.parallelism > 64
            || [
                cfg.candidate_vehicles,
                cfg.insertion_positions,
                cfg.insertion_beam,
                cfg.schedule_beam,
                cfg.regret_batch,
                cfg.fuel_station_candidates,
            ]
            .contains(&0)
            || cfg.schedule_beam > 128
            || cfg.insertion_beam > 512
            || cfg.max_refuel_hops > 4
            || !cfg.destroy_fraction.is_finite()
            || !(0.0..=0.8).contains(&cfg.destroy_fraction)
            || cfg
                .reassignment_cost
                .is_some_and(|x| !x.is_finite() || x < 0.)
        {
            errors.push("invalid bounded search configuration".into());
        }
        if [
            self.objective.per_distance_m,
            self.objective.per_duration_s,
            self.objective.per_fuel_l,
            self.objective.per_vehicle,
        ]
        .iter()
        .any(|x| !valid_number(*x))
        {
            errors.push("invalid objective weights".into());
        }
        if self
            .provenance
            .valid_until_s
            .is_some_and(|x| !valid_number(x))
        {
            errors.push("invalid provenance horizon".into());
        }
        if self.provenance.require_horizon_coverage
            && self
                .provenance
                .valid_until_s
                .is_none_or(|until| self.vehicles.iter().any(|v| v.shift.end_s > until + EPS))
        {
            errors.push("traffic/weather horizon does not cover every shift".into());
        }
        let job_ids: std::collections::HashMap<_, _> =
            self.jobs.iter().map(|j| (j.id.as_str(), j)).collect();
        let mut required = HashSet::new();
        for id in &self.required_job_ids {
            if !job_ids.contains_key(id.as_str()) || !required.insert(id) {
                errors.push(format!("unknown or duplicate required job {id}"));
            }
        }
        for job in &self.jobs {
            if job.already_onboard
                && (!required.contains(&job.id)
                    || job
                        .allowed_vehicle_ids
                        .as_ref()
                        .is_none_or(|ids| ids.len() != 1)
                    || !(0..d).any(|dim| job.initial(dim) > EPS))
            {
                errors.push(format!(
                    "onboard job {} requires positive observed load, one owner and required status",
                    job.id
                ));
            }
        }
        let mut locked_owner = std::collections::HashMap::new();
        for vehicle in &self.vehicles {
            let historical: HashSet<_> = vehicle.visited_locations.iter().copied().collect();
            if historical.iter().any(|&i| i >= n)
                || vehicle
                    .max_places
                    .is_some_and(|limit| historical.len() > limit)
            {
                errors.push(format!("invalid historical places on {}", vehicle.id));
            }
            let mut seen = HashSet::new();
            for lock in &vehicle.locked_prefix {
                let valid = job_ids.get(lock.job_id.as_str()).is_some_and(|job| {
                    job.activities
                        .iter()
                        .any(|a| a.id == lock.activity_id && lock.place_index < a.places.len())
                });
                if !valid || !seen.insert((&lock.job_id, &lock.activity_id)) {
                    errors.push(format!(
                        "invalid or duplicate locked activity on {}",
                        vehicle.id
                    ));
                }
                if let Some(owner) = locked_owner.insert(&lock.job_id, &vehicle.id) {
                    if owner != &vehicle.id {
                        errors.push(format!("job {} locked to different vehicles", lock.job_id));
                    }
                }
                if !required.contains(&lock.job_id) {
                    errors.push(format!("locked job {} must be required", lock.job_id));
                }
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StopRef {
    pub job: usize,
    pub activity: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Visit {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub driver_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handover_id: Option<String>,
    pub location: usize,
    pub job_id: Option<String>,
    pub activity_id: Option<String>,
    pub station_id: Option<String>,
    /// The rest area of a `rest` visit taken away from the previous stop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rest_area_id: Option<String>,
    pub place_index: Option<usize>,
    pub arrival_s: f64,
    pub service_start_s: f64,
    pub departure_s: f64,
    pub load_after: Vec<f64>,
    pub fuel_after_l: Option<f64>,
    pub fuel_added_l: f64,
    pub distance_from_previous_m: f64,
    pub driving_from_previous_s: f64,
    pub closure_wait_from_previous_s: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    pub vehicle_id: String,
    pub stops: Vec<StopRef>,
    pub visits: Vec<Visit>,
    pub distance_m: f64,
    pub duration_s: f64,
    pub fuel_used_l: f64,
    pub fuel_added_l: f64,
    pub objective_cost: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unassigned {
    pub job_id: String,
    pub code: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Solution {
    pub schema_version: u32,
    pub status: String,
    pub dispatchable: bool,
    pub termination: String,
    pub routes: Vec<Route>,
    pub unassigned: Vec<Unassigned>,
    pub total_distance_m: f64,
    pub total_duration_s: f64,
    pub total_fuel_used_l: f64,
    pub objective_cost: f64,
    pub unassigned_priority: u64,
    pub statistics: Statistics,
    pub data: Provenance,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Statistics {
    pub elapsed_ms: u128,
    pub search_elapsed_ms: u128,
    pub iterations: usize,
    pub candidate_evaluations: usize,
    pub workers: usize,
    pub seed: u64,
}
