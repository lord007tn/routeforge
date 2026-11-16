//! Declared driver calendars and exclusive, ordered vehicle handovers.
//! Replacement readiness is an input fact; this module does not route drivers.
use crate::model::{EPS, PassengerGroup, Problem, Vehicle, Window};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DriverPolicy {
    pub drivers: Vec<Driver>,
    pub assignments: Vec<DriverAssignment>,
}
impl DriverPolicy {
    pub fn is_empty(&self) -> bool {
        self.drivers.is_empty() && self.assignments.is_empty()
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Driver {
    pub id: String,
    pub working_windows: Vec<Window>,
    #[serde(default)]
    pub forbidden_windows: Vec<Window>,
    /// Passenger groups that may ride while this driver is in control; every
    /// group when omitted. An empty list allows no passengers.
    #[serde(default = "crate::model::all_groups", skip_serializing_if = "is_all")]
    pub allowed_passenger_groups: Vec<PassengerGroup>,
    /// Driving and rest limits for this driver; the vehicle's `rest` when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rest: Option<RestRules>,
}
fn is_all(groups: &[PassengerGroup]) -> bool {
    crate::model::is_all_groups(groups)
}

/// Driving and rest limits of one driver, or of a vehicle's implicit driver,
/// for example EU Regulation (EC) No 561/2006: at most 4.5 h of driving before
/// a 45 min break (or 15 min then 30 min), at most 9 h of daily driving (10 h
/// twice a week) before an 11 h daily rest (or 3 h then 9 h, or a reduced 9 h
/// rest three times between weekly rests), at most 56 h a week and 90 h in two
/// consecutive weeks. Only driving time (`driving_from_previous_s`) counts
/// towards the limits. A break is a stationary period without work: a `rest`
/// visit, a parked `driver_wait`, or, when `waiting_counts_as_rest`, waiting
/// for a service window. Service, refuelling, handovers and closure waits are
/// not breaks. Every limit beyond the first two is optional; the `driven_*`,
/// `*_left` and `*_taken` fields carry the driver's state into a plan or a
/// live replan, for example from a tachograph.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RestRules {
    /// Longest driving time without a qualifying break.
    pub max_continuous_driving_s: f64,
    /// Shortest stationary, work-free period that resets continuous driving.
    pub break_s: f64,
    /// A break taken in two parts, each at least as long as its entry, in
    /// this order (EU: 900 then 1800 s).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split_break_s: Option<[f64; 2]>,
    /// Longest driving time between daily rests; no daily limit when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_daily_driving_s: Option<f64>,
    /// Daily driving allowed on an extended day (EU: 10 h), at most
    /// `daily_extensions_left` times.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extended_daily_driving_s: Option<f64>,
    /// Shortest daily rest, which resets both clocks. Without it a daily limit
    /// is a hard cap and no daily rest is scheduled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily_rest_s: Option<f64>,
    /// A daily rest taken in two parts, in this order (EU: 3 h then 9 h).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split_daily_rest_s: Option<[f64; 2]>,
    /// A shorter daily rest (EU: 9 h) allowed `reduced_daily_rests_left` times.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reduced_daily_rest_s: Option<f64>,
    /// Longest driving time in the current week; a hard cap within the plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_weekly_driving_s: Option<f64>,
    /// Longest driving time in this and the previous week together.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_fortnight_driving_s: Option<f64>,
    /// Whether waiting for a service window, if at least `break_s` long,
    /// counts as a break.
    #[serde(default = "waiting_rests")]
    pub waiting_counts_as_rest: bool,
    /// Driving since the last qualifying break when the shift (or a live
    /// replan) starts, for example from a tachograph.
    #[serde(default)]
    pub driven_since_break_s: f64,
    /// Driving since the last daily rest when the shift or replan starts.
    #[serde(default)]
    pub driven_today_s: f64,
    /// Driving so far this week and in the whole of the previous week.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub driven_this_week_s: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub driven_last_week_s: f64,
    /// Extended driving days and reduced daily rests still available.
    #[serde(default, skip_serializing_if = "is_zero_count")]
    pub daily_extensions_left: u32,
    #[serde(default, skip_serializing_if = "is_zero_count")]
    pub reduced_daily_rests_left: u32,
    /// The first part of a split break, or of a split daily rest, has been
    /// taken since the last full one.
    #[serde(default, skip_serializing_if = "is_false")]
    pub break_part_taken: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub daily_rest_part_taken: bool,
    /// Today's driving already uses an extension.
    #[serde(default, skip_serializing_if = "is_false")]
    pub extended_today: bool,
}
fn waiting_rests() -> bool {
    true
}
fn is_zero(x: &f64) -> bool {
    *x == 0.
}
fn is_zero_count(x: &u32) -> bool {
    *x == 0
}
fn is_false(x: &bool) -> bool {
    !*x
}

/// Driving since the last break, since the last daily rest and this week,
/// with the split, extension and reduction state of `RestRules`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RestClock {
    pub since_break: f64,
    pub today: f64,
    pub week: f64,
    pub extensions: u32,
    pub reductions: u32,
    pub break_part: bool,
    pub daily_part: bool,
    pub extended: bool,
}

impl RestRules {
    pub fn valid(&self) -> bool {
        let positive = |x: f64| x.is_finite() && x > 0.;
        let state = |x: f64| x.is_finite() && x >= 0.;
        // Two parts, each shorter than the whole, that add up to at least it.
        let split = |parts: Option<[f64; 2]>, whole: Option<f64>| {
            parts.is_none_or(|[a, b]| {
                whole.is_some_and(|w| positive(a) && positive(b) && b < w && a + b + EPS >= w)
            })
        };
        positive(self.max_continuous_driving_s)
            && positive(self.break_s)
            && self.max_daily_driving_s.is_none_or(positive)
            && self
                .daily_rest_s
                .is_none_or(|d| positive(d) && d + EPS >= self.break_s)
            && (self.daily_rest_s.is_none() || self.max_daily_driving_s.is_some())
            && split(self.split_break_s, Some(self.break_s))
            && split(self.split_daily_rest_s, self.daily_rest_s)
            && self.reduced_daily_rest_s.is_none_or(|r| {
                self.daily_rest_s
                    .is_some_and(|d| r + EPS >= self.break_s && r <= d + EPS)
            })
            && self.extended_daily_driving_s.is_none_or(|e| {
                self.max_daily_driving_s.is_some_and(|m| e + EPS >= m) && e.is_finite()
            })
            && self.max_weekly_driving_s.is_none_or(positive)
            && self.max_fortnight_driving_s.is_none_or(positive)
            && state(self.driven_since_break_s)
            && self.driven_since_break_s <= self.max_continuous_driving_s + EPS
            && state(self.driven_today_s)
            && self.driven_today_s <= self.daily_cap(self.extended_today) + EPS
            && state(self.driven_this_week_s)
            && state(self.driven_last_week_s)
            && self.driven_this_week_s <= self.weekly_cap() + EPS
    }
    /// Daily driving allowed today, with or without an extension.
    fn daily_cap(&self, extended: bool) -> f64 {
        let daily = self.max_daily_driving_s.unwrap_or(f64::INFINITY);
        if extended {
            self.extended_daily_driving_s.unwrap_or(daily)
        } else {
            daily
        }
    }
    /// Driving allowed this week: the weekly cap, and the fortnight cap less
    /// last week's driving.
    fn weekly_cap(&self) -> f64 {
        let week = self.max_weekly_driving_s.unwrap_or(f64::INFINITY);
        let fortnight = self
            .max_fortnight_driving_s
            .map_or(f64::INFINITY, |f| f - self.driven_last_week_s);
        week.min(fortnight)
    }
    /// Clocks at the start of the driver's control.
    pub fn clock(&self) -> RestClock {
        RestClock {
            since_break: self.driven_since_break_s,
            today: self.driven_today_s,
            week: self.driven_this_week_s,
            extensions: self.daily_extensions_left,
            reductions: self.reduced_daily_rests_left,
            break_part: self.break_part_taken,
            daily_part: self.daily_rest_part_taken,
            extended: self.extended_today,
        }
    }
    /// A completed daily rest: a new day, the week and its allowances carry on.
    fn new_day(clock: &mut RestClock) {
        *clock = RestClock {
            week: clock.week,
            extensions: clock.extensions,
            reductions: clock.reductions,
            ..RestClock::default()
        };
    }
    /// Credit a stationary, work-free period of `seconds`.
    pub fn credit(&self, clock: &mut RestClock, seconds: f64) {
        let at_least = |x: Option<f64>| x.is_some_and(|d| seconds + EPS >= d);
        let second = |x: Option<[f64; 2]>| at_least(x.map(|[_, b]| b));
        let first = |x: Option<[f64; 2]>| at_least(x.map(|[a, _]| a));
        if at_least(self.daily_rest_s) || (clock.daily_part && second(self.split_daily_rest_s)) {
            Self::new_day(clock);
            return;
        }
        if clock.reductions > 0
            && self.daily_rest_s.is_some()
            && at_least(self.reduced_daily_rest_s)
        {
            clock.reductions -= 1;
            Self::new_day(clock);
            return;
        }
        if !clock.daily_part && first(self.split_daily_rest_s) {
            clock.daily_part = true;
        }
        if seconds + EPS >= self.break_s || (clock.break_part && second(self.split_break_s)) {
            clock.since_break = 0.;
            clock.break_part = false;
        } else if !clock.break_part && first(self.split_break_s) {
            clock.break_part = true;
        }
    }
    /// The daily rest that would complete the day now: the second part of a
    /// split rest, a reduced rest while any is left, else the full rest.
    fn daily_rest_now(&self, clock: &RestClock) -> Option<f64> {
        let full = self.daily_rest_s?;
        if clock.daily_part {
            if let Some([_, b]) = self.split_daily_rest_s {
                return Some(b);
            }
        }
        if clock.reductions > 0 {
            if let Some(r) = self.reduced_daily_rest_s {
                return Some(r.min(full));
            }
        }
        Some(full)
    }
    /// The pause to take before driving `driving` seconds: `Some(None)` when
    /// none is needed, `Some(Some(s))` for a break or daily rest of `s`
    /// seconds, `None` when no pause can make the leg legal (it alone exceeds
    /// a limit, the week's driving would exceed its cap, or the day's limit
    /// without a declared daily rest). A day that can still be extended is
    /// extended rather than ended.
    pub fn pause_before(&self, clock: &RestClock, driving: f64) -> Option<Option<f64>> {
        let longest_day = self.daily_cap(clock.extended || clock.extensions > 0);
        if driving > self.max_continuous_driving_s + EPS
            || driving > longest_day + EPS
            || clock.week + driving > self.weekly_cap() + EPS
        {
            return None;
        }
        if clock.today + driving > self.daily_cap(clock.extended || clock.extensions > 0) + EPS {
            return self.daily_rest_now(clock).map(Some);
        }
        if clock.since_break + driving > self.max_continuous_driving_s + EPS {
            let rest = match self.split_break_s {
                Some([_, b]) if clock.break_part => b,
                _ => self.break_s,
            };
            return Some(Some(rest));
        }
        Some(None)
    }
    /// Count `driving` seconds, extending the day when its normal limit is
    /// passed and an extension is left; false when a limit is exceeded.
    pub fn drive(&self, clock: &mut RestClock, driving: f64) -> bool {
        clock.since_break += driving;
        clock.today += driving;
        clock.week += driving;
        if clock.today > self.daily_cap(false) + EPS && !clock.extended {
            if clock.extensions == 0 || self.extended_daily_driving_s.is_none() {
                return false;
            }
            clock.extensions -= 1;
            clock.extended = true;
        }
        clock.since_break <= self.max_continuous_driving_s + EPS
            && clock.today <= self.daily_cap(clock.extended) + EPS
            && clock.week <= self.weekly_cap() + EPS
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DriverAssignment {
    pub vehicle_id: String,
    pub initial_driver_id: String,
    #[serde(default)]
    pub handovers: Vec<DriverHandover>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DriverHandover {
    pub id: String,
    pub to_driver_id: String,
    pub location: usize,
    pub window: Window,
    /// Both drivers perform this work before the replacement takes control.
    pub buffer_s: f64,
    /// Host-observed or contractually guaranteed readiness at `location`.
    pub replacement_ready_at_s: f64,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompletedDriverHandover {
    pub vehicle_id: String,
    pub handover_id: String,
    pub from_driver_id: String,
    pub to_driver_id: String,
    pub location: usize,
    pub service_start_s: f64,
    pub departure_s: f64,
}

fn valid_window(w: Window) -> bool {
    w.start_s.is_finite() && w.start_s >= 0. && w.end_s.is_finite() && w.end_s > w.start_s
}
pub(crate) fn validate(p: &Problem, errors: &mut Vec<String>) {
    let policy = &p.driver_policy;
    if policy.is_empty() {
        return;
    }
    let mut drivers = HashSet::new();
    for driver in &policy.drivers {
        if driver.id.trim().is_empty()
            || !drivers.insert(driver.id.as_str())
            || driver.rest.as_ref().is_some_and(|r| !r.valid())
            || driver.working_windows.is_empty()
            || driver
                .working_windows
                .iter()
                .chain(&driver.forbidden_windows)
                .any(|w| !valid_window(*w))
        {
            errors.push(format!("invalid/duplicate driver calendar {}", driver.id));
        }
    }
    let vehicles: HashSet<_> = p.vehicles.iter().map(|v| v.id.as_str()).collect();
    let mut assigned = HashSet::new();
    let mut ownership = HashSet::new();
    for assignment in &policy.assignments {
        if !vehicles.contains(assignment.vehicle_id.as_str())
            || !assigned.insert(assignment.vehicle_id.as_str())
        {
            errors.push("unknown or duplicate driver vehicle assignment".into());
        }
        let mut handovers = HashSet::new();
        for id in std::iter::once(&assignment.initial_driver_id)
            .chain(assignment.handovers.iter().map(|h| &h.to_driver_id))
        {
            if !drivers.contains(id.as_str()) || !ownership.insert(id.as_str()) {
                errors.push(format!(
                    "unknown or multiply assigned driver {id}; driver routing is not modeled"
                ));
            }
        }
        for h in &assignment.handovers {
            if h.id.trim().is_empty()
                || !handovers.insert(h.id.as_str())
                || h.location >= p.locations.len()
                || !valid_window(h.window)
                || !h.buffer_s.is_finite()
                || h.buffer_s <= 0.
                || !h.replacement_ready_at_s.is_finite()
                || h.replacement_ready_at_s < 0.
                || h.replacement_ready_at_s + h.buffer_s > h.window.end_s + EPS
            {
                errors.push(format!("invalid/duplicate driver handover {}", h.id));
            }
        }
    }
    if assigned.len() != vehicles.len() {
        errors
            .push("driver_policy requires an explicit driver assignment for every vehicle".into());
    }
}
pub(crate) fn assignment<'a>(p: &'a Problem, v: &Vehicle) -> Option<&'a DriverAssignment> {
    p.driver_policy
        .assignments
        .iter()
        .find(|a| a.vehicle_id == v.id)
}
pub(crate) fn calendar(p: &Problem, id: &str) -> Vec<Window> {
    let Some(driver) = p.driver_policy.drivers.iter().find(|d| d.id == id) else {
        return vec![];
    };
    driver_calendar(driver)
}
fn driver_calendar(driver: &Driver) -> Vec<Window> {
    let mut windows = driver.working_windows.clone();
    windows.sort_by(|a, b| a.start_s.total_cmp(&b.start_s));
    let mut merged: Vec<Window> = Vec::new();
    for w in windows {
        if let Some(last) = merged.last_mut().filter(|last| w.start_s <= last.end_s) {
            last.end_s = last.end_s.max(w.end_s);
        } else {
            merged.push(w);
        }
    }
    for forbidden in &driver.forbidden_windows {
        let mut next = Vec::new();
        for w in merged {
            if forbidden.end_s <= w.start_s || forbidden.start_s >= w.end_s {
                next.push(w);
                continue;
            }
            if forbidden.start_s > w.start_s {
                next.push(Window {
                    start_s: w.start_s,
                    end_s: forbidden.start_s,
                });
            }
            if forbidden.end_s < w.end_s {
                next.push(Window {
                    start_s: forbidden.end_s,
                    end_s: w.end_s,
                });
            }
        }
        merged = next;
    }
    merged
}
pub(crate) fn available(p: &Problem, id: &str, start: f64, finish: f64) -> bool {
    start.is_finite()
        && finish.is_finite()
        && finish + EPS >= start
        && calendar(p, id)
            .iter()
            .any(|w| start >= w.start_s - EPS && finish <= w.end_s + EPS)
}
/// Immutable per-route resolution avoids a roster scan for each visit/label.
pub(crate) struct DriverContext<'a> {
    pub assignment: Option<&'a DriverAssignment>,
    ids: Vec<&'a str>,
    windows: Vec<Vec<Window>>,
    /// Passenger-group bits each driver in the chain may carry.
    groups: Vec<u8>,
    /// Rest rules of each driver in the chain; one entry, the vehicle's, when
    /// the vehicle has no declared drivers.
    rest: Vec<Option<RestRules>>,
    unmanaged: bool,
}

/// Resolve a whole fleet without scanning both rosters for each vehicle.
pub(crate) struct DriverIndex<'a> {
    p: &'a Problem,
    assignments: HashMap<&'a str, &'a DriverAssignment>,
    drivers: HashMap<&'a str, &'a Driver>,
}
impl<'a> DriverIndex<'a> {
    pub fn new(p: &'a Problem) -> Self {
        Self {
            p,
            assignments: p
                .driver_policy
                .assignments
                .iter()
                .map(|a| (a.vehicle_id.as_str(), a))
                .collect(),
            drivers: p
                .driver_policy
                .drivers
                .iter()
                .map(|d| (d.id.as_str(), d))
                .collect(),
        }
    }
    pub fn context(&self, v: &Vehicle) -> DriverContext<'a> {
        DriverContext::resolved(
            self.p,
            v,
            self.assignments.get(v.id.as_str()).copied(),
            |id| self.drivers.get(id).copied(),
        )
    }
}

/// Per vehicle, the passenger groups at least one of its drivers may carry.
/// Without a driver policy every group is allowed.
pub(crate) fn vehicle_group_bits(p: &Problem) -> Vec<u8> {
    if p.driver_policy.is_empty() {
        return vec![0b111; p.vehicles.len()];
    }
    let by_driver: HashMap<&str, u8> = p
        .driver_policy
        .drivers
        .iter()
        .map(|d| {
            (
                d.id.as_str(),
                crate::model::group_bits(&d.allowed_passenger_groups),
            )
        })
        .collect();
    let by_vehicle: HashMap<&str, &DriverAssignment> = p
        .driver_policy
        .assignments
        .iter()
        .map(|a| (a.vehicle_id.as_str(), a))
        .collect();
    p.vehicles
        .iter()
        .map(|v| {
            by_vehicle.get(v.id.as_str()).map_or(0b111, |a| {
                std::iter::once(a.initial_driver_id.as_str())
                    .chain(a.handovers.iter().map(|h| h.to_driver_id.as_str()))
                    .fold(0, |m, id| m | by_driver.get(id).copied().unwrap_or(0b111))
            })
        })
        .collect()
}
impl<'a> DriverContext<'a> {
    pub fn new(p: &'a Problem, v: &Vehicle) -> Self {
        Self::resolved(p, v, assignment(p, v), |id| {
            p.driver_policy.drivers.iter().find(|d| d.id == id)
        })
    }
    fn resolved(
        p: &'a Problem,
        v: &Vehicle,
        assignment: Option<&'a DriverAssignment>,
        driver: impl Fn(&str) -> Option<&'a Driver>,
    ) -> Self {
        let ids: Vec<_> = assignment
            .into_iter()
            .flat_map(|a| {
                std::iter::once(a.initial_driver_id.as_str())
                    .chain(a.handovers.iter().map(|h| h.to_driver_id.as_str()))
            })
            .collect();
        let windows = ids
            .iter()
            .map(|id| driver(id).map_or_else(Vec::new, driver_calendar))
            .collect();
        let groups = ids
            .iter()
            .map(|id| {
                driver(id).map_or(0b111, |d| {
                    crate::model::group_bits(&d.allowed_passenger_groups)
                })
            })
            .collect();
        let rest = if ids.is_empty() {
            vec![v.rest.clone()]
        } else {
            ids.iter()
                .map(|id| {
                    driver(id)
                        .and_then(|d| d.rest.clone())
                        .or_else(|| v.rest.clone())
                })
                .collect()
        };
        Self {
            assignment,
            ids,
            windows,
            groups,
            rest,
            unmanaged: p.driver_policy.is_empty(),
        }
    }
    /// Rest rules for driver `index` of the chain.
    pub fn rest(&self, index: usize) -> Option<&RestRules> {
        self.rest.get(index).and_then(Option::as_ref)
    }
    /// Clocks when driver `index` takes control (zero without rules).
    pub fn rest_clock(&self, index: usize) -> RestClock {
        self.rest(index).map(RestRules::clock).unwrap_or_default()
    }
    /// Every passenger group in `onboard` (bits) may ride with driver `index`.
    pub fn carries(&self, index: usize, onboard: u8) -> bool {
        self.unmanaged || onboard == 0 || self.groups.get(index).is_some_and(|g| onboard & !g == 0)
    }
    pub fn id(&self, index: usize) -> Option<&'a str> {
        self.ids.get(index).copied()
    }
    pub fn calendar(&self, index: usize) -> &[Window] {
        self.windows.get(index).map_or(&[], Vec::as_slice)
    }
    pub fn available(&self, index: usize, start: f64, finish: f64) -> bool {
        self.unmanaged
            || (start.is_finite()
                && finish.is_finite()
                && finish + EPS >= start
                && self
                    .calendar(index)
                    .iter()
                    .any(|w| start >= w.start_s - EPS && finish <= w.end_s + EPS))
    }
    pub fn work_start(
        &self,
        index: usize,
        earliest: f64,
        duration: f64,
        latest: f64,
    ) -> Option<f64> {
        if self.unmanaged {
            return (earliest <= latest + EPS).then_some(earliest);
        }
        self.calendar(index)
            .iter()
            .filter_map(|w| {
                let start = earliest.max(w.start_s);
                (start <= latest + EPS && start + duration <= w.end_s + EPS).then_some(start)
            })
            .min_by(f64::total_cmp)
    }
    pub fn handover_start(&self, index: usize, h: &DriverHandover, earliest: f64) -> Option<f64> {
        let mut best: Option<f64> = None;
        for a in self.calendar(index) {
            for b in self.calendar(index + 1) {
                let start = earliest
                    .max(h.window.start_s)
                    .max(h.replacement_ready_at_s)
                    .max(a.start_s)
                    .max(b.start_s);
                if start + h.buffer_s <= a.end_s.min(b.end_s).min(h.window.end_s) + EPS
                    && best.is_none_or(|prior| start < prior)
                {
                    best = Some(start);
                }
            }
        }
        best
    }
}

/// Reduce an explicit observed handover prefix without inferring facts from a plan.
pub(crate) fn residual_policy(
    p: &Problem,
    states: &[crate::dynamic::VehicleState],
    completed: &[CompletedDriverHandover],
    now: f64,
) -> Result<DriverPolicy, Vec<String>> {
    if p.driver_policy.is_empty() {
        return if completed.is_empty() && states.iter().all(|s| s.current_driver_id.is_none()) {
            Ok(p.driver_policy.clone())
        } else {
            Err(vec!["driver observations require driver_policy".into()])
        };
    }
    let mut grouped: HashMap<&str, Vec<&CompletedDriverHandover>> = HashMap::new();
    for record in completed {
        grouped.entry(&record.vehicle_id).or_default().push(record);
    }
    let mut result = p.driver_policy.clone();
    let states: HashMap<_, _> = states.iter().map(|s| (s.vehicle_id.as_str(), s)).collect();
    for a in &mut result.assignments {
        let state = states
            .get(a.vehicle_id.as_str())
            .ok_or_else(|| vec!["missing driver vehicle observation".to_string()])?;
        let records = grouped.remove(a.vehicle_id.as_str()).unwrap_or_default();
        let mut current = a.initial_driver_id.clone();
        let mut previous = 0.;
        for (index, record) in records.iter().enumerate() {
            let h = a
                .handovers
                .get(index)
                .ok_or_else(|| vec!["observed handovers exceed declared chain".to_string()])?;
            if record.handover_id != h.id
                || record.from_driver_id != current
                || record.to_driver_id != h.to_driver_id
                || record.location != h.location
                || !record.service_start_s.is_finite()
                || !record.departure_s.is_finite()
                || record.service_start_s + EPS < previous
                || record.service_start_s + EPS < h.window.start_s.max(h.replacement_ready_at_s)
                || (record.departure_s - record.service_start_s - h.buffer_s).abs() > EPS
                || record.departure_s > now.min(state.available_from_s).min(h.window.end_s) + EPS
                || !available(p, &current, record.service_start_s, record.departure_s)
                || !available(
                    p,
                    &h.to_driver_id,
                    record.service_start_s,
                    record.departure_s,
                )
            {
                return Err(vec![
                    "invalid or out-of-order observed driver handover".into(),
                ]);
            }
            current = h.to_driver_id.clone();
            previous = record.departure_s;
        }
        if state.current_driver_id.as_deref() != Some(current.as_str()) {
            return Err(vec![format!(
                "observed current driver does not match completed handover chain for {}",
                a.vehicle_id
            )]);
        }
        a.initial_driver_id = current;
        a.handovers.drain(..records.len());
    }
    if !grouped.is_empty() {
        return Err(vec!["observed handover on unknown vehicle".into()]);
    }
    // Completed drivers need no residual assignment and must not be reused silently.
    Ok(result)
}

pub(crate) fn completed_semantics(
    p: &Problem,
    record: &CompletedDriverHandover,
) -> Result<serde_json::Value, Vec<String>> {
    let a = p
        .driver_policy
        .assignments
        .iter()
        .find(|a| a.vehicle_id == record.vehicle_id)
        .ok_or_else(|| vec!["completed driver assignment removed".to_string()])?;
    let index = a
        .handovers
        .iter()
        .position(|h| h.id == record.handover_id)
        .ok_or_else(|| vec!["completed driver handover definition removed".to_string()])?;
    let h = &a.handovers[index];
    let from = if index == 0 {
        &a.initial_driver_id
    } else {
        &a.handovers[index - 1].to_driver_id
    };
    Ok(
        serde_json::json!({"from":from,"to":h.to_driver_id,"location":p.locations.get(h.location),"buffer_s":h.buffer_s,"replacement_ready_at_s":h.replacement_ready_at_s}),
    )
}
