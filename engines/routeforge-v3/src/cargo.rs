//! Declared cargo admission and incremental simultaneous class occupancy.
//! The independent output verifier repeats these checks without this tracker.
use crate::{model::*, schedule::Failure};
use std::collections::{HashMap, HashSet};

fn unique_names(names: &[String]) -> bool {
    let mut seen = HashSet::new();
    names
        .iter()
        .all(|name| !name.trim().is_empty() && seen.insert(name))
}
fn valid_temperature(range: TemperatureRange) -> bool {
    range.min_c.is_finite()
        && range.max_c.is_finite()
        && range.min_c >= -273.15
        && range.min_c <= range.max_c
}

pub(crate) fn validate(p: &Problem, errors: &mut Vec<String>) {
    let classes: HashSet<_> = p.cargo_policy.classes.iter().map(String::as_str).collect();
    if !unique_names(&p.cargo_policy.classes) {
        errors.push("empty or duplicate cargo class".into());
    }
    let mut pairs = HashSet::new();
    for [a, b] in &p.cargo_policy.incompatible_pairs {
        let pair = if a < b { (a, b) } else { (b, a) };
        if a == b
            || !classes.contains(a.as_str())
            || !classes.contains(b.as_str())
            || !pairs.insert(pair)
        {
            errors.push(
                "cargo incompatibility must be a unique unordered pair of distinct known classes"
                    .into(),
            );
        }
    }
    for vehicle in &p.vehicles {
        if let Some(cargo) = &vehicle.cargo {
            if !unique_names(&cargo.equipment)
                || cargo
                    .temperature_c
                    .is_some_and(|range| !valid_temperature(range))
            {
                errors.push(format!("invalid cargo capability {}", vehicle.id));
            }
        }
    }
    for job in &p.jobs {
        if let Some(cargo) = &job.cargo {
            let dimension = p.resources.iter().position(|name| name == &cargo.resource);
            if !classes.contains(cargo.class_id.as_str())
                || !unique_names(&cargo.required_equipment)
                || cargo
                    .temperature_c
                    .is_some_and(|range| !valid_temperature(range))
                || dimension.is_none()
            {
                errors.push(format!("invalid cargo requirements {}: known class, named resource and finite ordered temperatures required", job.id));
            }
        }
    }
}

pub(crate) fn compatible(vehicle: &Vehicle, job: &Job) -> bool {
    let Some(required) = &job.cargo else {
        return true;
    };
    required.required_equipment.iter().all(|equipment| {
        vehicle
            .cargo
            .as_ref()
            .is_some_and(|capability| capability.equipment.contains(equipment))
    }) && required.temperature_c.is_none_or(|allowed| {
        vehicle
            .cargo
            .as_ref()
            .and_then(|capability| capability.temperature_c)
            .is_some_and(|maintained| {
                maintained.min_c >= allowed.min_c && maintained.max_c <= allowed.max_c
            })
    })
}

/// Counts active jobs by class. Only transitions across the canonical EPS load
/// boundary update it; changing a quantity within one class is constant work.
pub(crate) struct Occupancy<'a> {
    p: &'a Problem,
    no_mixed: bool,
    active: HashMap<&'a str, usize>,
    active_jobs: HashSet<usize>,
    conflicts: HashMap<&'a str, HashSet<&'a str>>,
}
impl<'a> Occupancy<'a> {
    pub(crate) fn new(p: &'a Problem, vehicle: &Vehicle) -> Self {
        let mut conflicts = HashMap::<&str, HashSet<&str>>::new();
        for [a, b] in &p.cargo_policy.incompatible_pairs {
            conflicts.entry(a).or_default().insert(b);
            conflicts.entry(b).or_default().insert(a);
        }
        Self {
            p,
            no_mixed: vehicle
                .cargo
                .as_ref()
                .is_some_and(|cargo| cargo.no_mixed_classes),
            active: HashMap::new(),
            active_jobs: HashSet::new(),
            conflicts,
        }
    }
    pub(crate) fn update(&mut self, job: usize, after: &[f64]) -> Result<(), Failure> {
        let Some(cargo) = &self.p.jobs[job].cargo else {
            return Ok(());
        };
        let dimension = self
            .p
            .resources
            .iter()
            .position(|name| name == &cargo.resource)
            .expect("validated cargo resource");
        let was_active = self.active_jobs.contains(&job);
        let is_active = after[dimension] > EPS;
        if was_active == is_active {
            return Ok(());
        }
        let class = cargo.class_id.as_str();
        if is_active {
            if (self.no_mixed && self.active.keys().any(|other| *other != class))
                || self.conflicts.get(class).is_some_and(|banned| {
                    banned.iter().any(|other| self.active.contains_key(other))
                })
            {
                return Err(Failure::new(
                    "cargo_mixing",
                    format!("cargo class {class} conflicts with simultaneous onboard cargo"),
                ));
            }
            *self.active.entry(class).or_default() += 1;
            self.active_jobs.insert(job);
        } else if let Some(count) = self.active.get_mut(class) {
            self.active_jobs.remove(&job);
            *count -= 1;
            if *count == 0 {
                self.active.remove(class);
            }
        }
        Ok(())
    }
}
