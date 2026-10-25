# Operational and fleet-size benchmark

This benchmark extends the classic and rich comparisons with **serial event
replanning and explicitly large fleet counts**. It is fictional: distinct planar
pickup/drop locations are synthetic metres, not real roads or provider forecasts.
No cross-solver superiority follows from these runs.

`--trucks` counts the whole mixed fleet: three fifths cargo trucks and two fifths
passenger minibuses. Results distinguish occupied cargo trucks and passenger
vehicles; the legacy `used_trucks` field is the total occupied mixed fleet.

The generator declares kg, pallets and seats; heterogeneous trucks/minibuses;
male/female passenger groups with nonmixing and matching driver permissions;
paired pickups/deliveries and multiple windows; incompatible food/chemical
cargo and refrigerator equipment/temperature limits; fuel and a depot station;
driver calendars and driving-break limits; traffic and weather; and per-vehicle
fixed/distance/time/fuel prices. Every job is required, so incomplete coverage is
nondispatchable. These inputs do not test every possible combination of constraints.

```sh
# Build the engine, then use one otherwise-idle pinned CPU. Output outside Git.
python benchmarks/operations/run.py /path/to/routeforge /tmp/operations-small \
  --jobs 100 --trucks 50 --seeds 1 2 3 --budget-ms 2000 --cpu 2 --dynamic
python benchmarks/operations/run.py /path/to/routeforge /tmp/operations-large \
  --jobs 5000 --trucks 2500 --seeds 1 2 3 --budget-ms 20000 --cpu 2
# At most two paired jobs per vehicle: full coverage needs 5k occupied vehicles.
python benchmarks/operations/run.py /path/to/routeforge /tmp/operations-occupied \
  --jobs 10000 --trucks 5000 --max-stops 4 --seeds 1 2 3 --budget-ms 30000 --cpu 2
```

Dynamic cases carry the prior plan as a hint through a storm/traffic revision,
closure of a previously used directed leg (when a route exists), reopening plus a redirected stop and new order, reduced truck
capacity, unavailable trucks after an accident, and unavailable drivers. These
are repeated **predeparture depot observations**, with no activities physically
completed between revisions. They measure reassignment/replanning, not vehicle
movement, telematics or onboard recovery. Native `operational_updates` regressions
separately exercise real remaining custody after a partial delivery and a changed
capacity, closure/reopening and driver availability.

Every process-successful plan is independently replayed with `validate` or
`validate-replan`. Each arm retains input bytes/SHA256, output, stderr, replay,
coverage, dispatchability, external wall time and Linux peak RSS; the manifest
records binary SHA256, source revision/dirty state, kernel, CPU and budget.
Timeouts/failures remain rows with unknown coverage. Do not rank partial plans by
distance, or interpret a cooperative budget overrun as satisfying a hard deadline.
Input generation, JSON and validation overhead are included in the externally
measured solve/replan process wall time; fresh validation is measured separately.

Counts are separate: jobs, mandatory activities/stops, registered locations and
available/input trucks. The first input has `2*jobs` activities and `2*jobs+1`
locations; dynamic new work reuses existing locations. Three seeds expose some
variance; this is not a production concurrency/capacity guarantee.

When WSL runs against a Windows-created worktree, pass `--git git.exe` so source
identity is read by the Git installation that understands that worktree's paths.

Multi-trip reloads, rest-area routing, synchronized cargo transfers, driver
handovers and fleet contract economics retain their separate engine/integration
regressions and rich regional cohort. They are not present in this generator.
