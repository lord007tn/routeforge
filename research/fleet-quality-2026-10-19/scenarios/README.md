# Mixed operations over original Loggi roads

The [final 10b results](../RESULTS-2026-10-20.md) retain complete 200-case and large
warm coverage. Large cold coverage is still partial: 1,755/2,428 and 3,568/4,853
jobs, versus baseline 956/2,428 and 1,380/4,853. The separate exact-residual proofs
below establish feasibility for both large cold inputs; the optimizer did not
consume their proof orders. These omissions are search failures. The
[ledger](../EXPERIMENT-LEDGER.md) retains the final 5k cold regression against
05b's 1,860 jobs and the final 10k increase over 05b's 3,008.

These are fictional fleet operations over the preserved Loggi-n1001-k31
symmetrized road-distance matrix from metropolitan Rio de Janeiro. Original
10m edge units are converted to metres by the pinned existing parser. The
original 1,001 road nodes stay unchanged; 5k/10k activities repeat orders at
these locations. Durations use synthetic 12m/s baseline speed. Traffic, rain,
closures, people, consignments, driver availability and every event are
synthetic. This is a combined business-constraint workload, not a claim that
these operations occurred or that the solver handles 10k unique road nodes.

The 200-activity smoke uses 18 vehicles. Larger defaults are 150 at 5k and
300 at 10k. Six repeated roles provide multiple eligible vehicles for each
major service: flexible/refrigerated/chemical trucks and male/female/nonmixed
buses. Eligibility uses capabilities, skills and vector capacities. No job or
place has an owner allowlist. The constructed witness uses contiguous chunks
of the published reference order, so it contributes prior routing work and is
never reported as cold optimization.

All positive workload jobs are required. Each case includes:

- `kg`, integer `seats` and `pallets` resource dimensions and heterogeneous
  capacities; paired trips carry two simultaneous orders in a cohort.
- Chilled food requiring certified refrigeration and maintained 3–6°C within
  acceptable 2–8°C; incompatible chemicals, and compatible mixed parcel/food
  prefixes on flexible trucks. Other trucks permit one class at a time.
- Male-only, female-only and sequential nonmixed passenger service. Flexible
  buses reuse the same vehicle for both groups in separate onboard periods.
- Four-activity jobs with two pickups and partial FIFO deliveries, explicit
  loading/boarding/unloading service, two available time windows per regular
  activity and finite cargo/ride limits.
- A synchronized 30s crossdock between distinct vehicles; the same physical
  cargo's lifetime and distance span both legs. A forced 60s depot handover
  and selected drivers' 600s forbidden work intervals are explicit. These
  intervals do not represent statutory rest compliance or driver routing.
- Synthetic baseline road congestion/rain and an actual traversal-specific
  closure. Each shift is 8–16h. Generation rejects a witness exceeding 14h
  instead of inflating the horizon. Cargo limits are calculated from the
  witness's onboard travel/service plus 25% and 60s/100m safety slack.

Fuel is enabled by default in the 200 smoke on refrigerated trucks, using
100–300km tank ranges, 1.1L initial fuel versus 1L reserve and a real scheduled
depot refuel. A subset of cold orders requires the dedicated cold compartment
available only on that role, so a full-coverage smoke cannot avoid every fueled
truck by moving all its work onto flexible trucks. Use `--fuel on` to request this profile at larger scales; generation
rejects trips outside the declared range. Default 5k/10k cases omit fuel, so
their results must not be described as testing refuelling. All initial/current
fuel observations are retained in request materialization. Temperature bounds
are declared capability admission, not measured temperature telemetry.

`calibration.json` is arithmetic construction evidence. **Only successful
native scheduling plus independent replay establishes feasibility for the exact
problem used by that witness.** Original and updated full-world witnesses start
at time zero; they do not prove feasibility of a later observed residual model.
Do not reduce constraints or remove failed jobs merely to pass this check.
Record failed attempts; if a fleet is insufficient, change the declared fixture
under a new name and report that calibration explicitly.

Root execution sequence (workers do not execute these):

```text
python research/fleet-quality-2026-10-19/scenarios/test_scenarios.py
python research/fleet-quality-2026-10-19/scenarios/test_inventory.py
python research/fleet-quality-2026-10-19/scenarios/generate.py --stops 200 --output CASE-200
FROZEN_RUNNER witness CASE-200 WITNESS-200.json
python research/fleet-quality-2026-10-19/scenarios/materialize.py --fixture CASE-200 --witness WITNESS-200.json --output REQUESTS-200
FROZEN_RUNNER witness REQUESTS-200/updated-witness-fixture UPDATED-WITNESS-200.json
FROZEN_RUNNER run REQUESTS-200/positive-warm RESULT-WARM
FROZEN_RUNNER run REQUESTS-200/positive-cold RESULT-COLD
FROZEN_RUNNER replay RESULT-WARM
FROZEN_RUNNER replay RESULT-COLD
python research/fleet-quality-2026-10-19/scenarios/inventory.py --result RESULT-WARM/result.json --output RESULT-WARM/inventory.json
python tools/fleet/prove-fleet-residual.py REQUESTS-200 RESULT-COLD/result.json RESIDUAL-PROOF-200
FROZEN_RUNNER witness RESIDUAL-PROOF-200 RESIDUAL-PROOF-200/witness.json
```

The request builder simulates the actual emitted prefix of vehicle-2 through
its handover and two customer activities, parks it for 30s, and retains every
pickup quantity, clock, odometer, driver event and current fuel value. Less
than 3% of original jobs acquire custody/accepted-prefix restrictions; at least
97% remain freely assignable. The live world reduces that vehicle's capacity
while containing actual load, redirects one unobserved parcel drop to an
alternate counter, adds a required request, and supplies bounded synthetic
congestion/rain/closure shocks. Matched warm/cold requests share exactly the
same physical world; only the previous-plan hint differs. Verify the updated
full-world witness against its changed time-zero model. Feasibility from the
actual observed boundary requires a separate witness against the residual model
prepared from the exact request, including current clocks, parked vehicles,
driver calendars, custody and accepted prefixes. Reusing an old order does not
make those distinct problems equivalent.

The separate 200 residual proof (`../../../results/fleet-quality-2026-10-19/checks/residual-proof-200-attempt01.log`)
saved and independently replayed all 200 remaining activity stops. The
5k proof05b attempt (`../../../results/fleet-quality-2026-10-19/checks/residual-proof05b.stderr.log`),
using an untimed witness beam of 128 recorded in its
manifest (`../../../datasets/fleet-quality-2026-10-19/residual-5000-proof05b/manifest.json`),
failed while reusing the old order at `vehicle-17`, `mixed-000257:drop` with
`ride_time: no retained schedule`. At `now_s=180`, departures and their alignment
with driver breaks differ from the time-zero full-world witness. This attempt
does not establish residual feasibility, but it also does not prove that the
route order or whole input is infeasible: the scheduler retains bounded timing
labels and other assignments or timing branches remain possible. Preserve this
failed attempt. Witness precision changes must remain untimed, and any emitted
visits must also replay under the untouched actual residual problem. A residual
witness's order is never supplied to the cold optimizer.

That earlier unknown 5k feasibility status is superseded by the
solved residual proof06b (`../../../results/fleet-quality-2026-10-19/checks/residual-solved-proof06b.stdout.log`).
The root checked exact equality between the 06b cold and warm prepared residual
problems, then used the untouched cold problem and stops from the separate full
warm result. The pinned native witness command saved and independently replayed
all 5,000 residual activity stops for all 2,428 jobs, with a successful
receipt (`../../../results/fleet-quality-2026-10-19/checks/residual-solved-proof06b.receipt.json`)
and provenance manifest (`../../../datasets/fleet-quality-2026-10-19/residual-5000-solved-proof06b/manifest.json`).
Actual 5k residual feasibility is therefore proven for that exact model. The
partial timed cold result remains a coverage failure, and the old-order bounded
proof failures remain recorded without an order-infeasibility claim.

The 09 warm 10k pilot (`../../../results/fleet-quality-2026-10-19/checks/summarize-mixed-pilot09.log`)
subsequently covers all 4,853 jobs in 21.815s with fresh replay exit code 0,
superseding earlier warm omissions of `mixed-000257`. Its baseline remains partial,
so no matched distance gain qualifies. The separate
solved cold-residual proof09 (`../../../results/fleet-quality-2026-10-19/checks/residual-solved-proof09.stdout.log`)
uses a separately solved identical residual order, then schedules and replays
all 10,000 remaining activity stops under the untouched cold problem. Its
manifest (`../../../datasets/fleet-quality-2026-10-19/residual-10000-solved-proof09/manifest.json`)
records exact residual equality and no cold consumption; its
receipt (`../../../results/fleet-quality-2026-10-19/checks/residual-solved-proof09.receipt.json`)
records exit code 0. Actual 5k and 10k residual feasibility is now proven for
these exact models. Partial cold coverage remains an optimizer search failure,
not an infeasibility conclusion. No post-run proof order was supplied to the
cold optimizer.

Separate outputs `unservable-deadline` and `rejected-missing-odometer` are
negative probes, not members of the positive coverage workload. The former
adds a required zero-width immediate pickup at a positive-distance node while
every observed vehicle remains at depot; its expected result is incomplete
and nondispatchable. The latter removes required factual cargo odometer
evidence and must be rejected. Do not count either as an optimizer quality loss.

`inventory.py` examines saved emitted visits for actual feature use, including
fuel additions, handovers, closure waits, capacity saturation, mixed compatible
cargo and sequential group reuse. The published exercised-feature inventory in
[SCENARIO-COVERAGE.md](../SCENARIO-COVERAGE.md) comes from the original full-world
witnesses. It must not be attributed to the later residual proofs or cold outputs.
For separately inventorying replans use `--result` so actual residual
initial loads and emitted solution match. Inventory does not replace native
replay or assert optimality. `driver_wait_s` counts explicit driver-wait visits.
`forbidden_window_wait_overlap_s` separately intersects emitted parked waiting
with the controlling driver's declared forbidden intervals, merging overlapping
calendar intervals before summation. It includes activity/refuel/handover waits;
before handover handling starts, the old driver controls the vehicle. This is
temporal overlap, not proof that a calendar restriction caused the whole wait:
customer windows, replacement readiness or other causes may overlap. Working
window gaps without an explicit forbidden interval are excluded. Exposure-job
counts do not measure lifetime utilization or replace whole-transfer replay.
Compare all source/binary versions on identical
saved request bytes, worker count, CPU affinity and search/full-pipeline budget.
