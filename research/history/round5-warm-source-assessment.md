# Warm operational replanning: source assessment and proposed benchmark

This is a source-only assessment dated2026-10-17. No solver, profiler, build,
test, generator or replay was executed for it. Existing measurements below are
archived evidence for their named old binaries, not current performance or a
result for boundary3a8eefe1. The current EURO known7 experiment is cold depot
dispatch; it does not exercise the operational state described here.

## Existing operational interfaces

The default CLI already exposes `replan`, `validate-replan`, and JSON-lines
`stream`; `improve` is a separate static-world warm-incumbent command
([main.rs:32](../../engines/routeforge-v3/src/main.rs#L32),
[main.rs:79](../../engines/routeforge-v3/src/main.rs#L79)).

`ReplanRequest` contains revision/previous revision, observed `now_s`, the full
currently known Problem, optional previous Solution, one observation per
vehicle, completed activities, cancellations and committed prefixes.
`VehicleState` includes a supplied travel-node location, availability, fuel,
consumed distance/stops, actual route-start time, visited locations and
job-level onboard quantities/pickup clocks
([dynamic.rs:18–87](../../engines/routeforge-v3/src/dynamic.rs#L18)).

The private `prepare()` compiler validates those observations and builds a
residual rich Problem. It removes completed activities, retains their original
definitions, carries remaining per-job load, pins active/onboard jobs to their
actual owner and makes them required. A completed pickup's absolute ride
deadline is intersected with the remaining delivery windows rather than reset.
Onboard availability must equal `now_s`; cancellation cannot erase an active
obligation. Vehicle starts become observed nodes with fixed observed departure,
fuel and remaining lifetime budgets; departed vehicles cannot acquire new
depot-loaded cargo. Prefixes retain vehicle, activity order and chosen place.
Prior routes are hints remapped through stable job/activity IDs, not old arrival
times ([dynamic.rs:252](../../engines/routeforge-v3/src/dynamic.rs#L252),
[378](../../engines/routeforge-v3/src/dynamic.rs#L378),
[517](../../engines/routeforge-v3/src/dynamic.rs#L517),
[657](../../engines/routeforge-v3/src/dynamic.rs#L657)).

`replan()` calls the general seeded rich solver, verifies its residual solution
and returns the residual model, audit and preparation/solver/replay timings.
`verify_replan()` reconstructs the residual and checks its exact equality,
revision/time, solution and audit. It reuses the same `prepare()` implementation:
this detects result tampering but is not an independently implemented state
compiler ([dynamic.rs:769](../../engines/routeforge-v3/src/dynamic.rs#L769)).
The core search clock begins after `Problem::validate`; preparation and CLI
JSON work are additional scopes
([solver.rs:2294](../../engines/routeforge-v3/src/solver.rs#L2294)).

`Session` adds a single-owner transaction boundary: revision/time fences,
bounded event-payload deduplication, append-only completed facts and frozen
completed semantics, persistent accepted place/order commitments, and stale
plan marking after a newer failed world update. Dispatch must additionally
check `plan_current`/`dispatchable`; a distributed owner still needs atomic
revision comparison at publication
([session.rs:30](../../engines/routeforge-v3/src/session.rs#L30),
[194](../../engines/routeforge-v3/src/session.rs#L194),
[252](../../engines/routeforge-v3/src/session.rs#L252)).

Canonical scheduling/verifying enforce initial/onboard loading, fixed starts,
one owner, locks/places, capacity, precedence, ride clocks and rich travel.
In particular, new depot cargo is rejected on departed vehicles unless it is
already onboard ([schedule.rs:35](../../engines/routeforge-v3/src/schedule.rs#L35),
[verify.rs:108](../../engines/routeforge-v3/src/verify.rs#L108)).

## What the current measured kernels and competitors support

| Interface | Observed source scope | Consequence for a warm5k/10k comparison |
|---|---|---|
| Default RouteForge `replan`/`stream` | General rich solver and operational compiler above. | A real interface exists; current large warm quality/latency still needs fresh evidence. |
| Frozenfc and boundary experiment frontend | Only `improve`/`validate`; memetic supports through `penalized_population` → `split_population`, whose guard is2..256jobs. `static_search` rejects locks, visited state, prohibited depot loading, onboard jobs and owner restrictions. | Their cold-screen improvement cannot be credited to warm5k/10k routing. Feeding richer state follows another general path or is unsupported; the new boundary operator is not thereby exercised. |
| HGS-CVRP C API/adapter | One homogeneous capacity, one depot or proven-equivalent depots, scalar deliveries and optional distance matrix; adapter requires a pure-CVRP certificate. The exposed C API has no per-vehicle observed starts, onboard owner, prefix or initial-tour argument. | Current adapter must reject full operational residuals. Arbitrary matrices do not by themselves encode ownership/locks. |
| Competition HGS-VRPTW wrapper | Can supply `-initialSolution`, but each instance remains one static depot wave with unlimited new routes; its environment permanently marks dispatched requests and omits them next epoch. | Initial-solution loading is not ongoing vehicle-state support. |
| Official FILO2 executable/adapter | Exact nearest-integer Euclidean CVRP export; the CLI initializes with Clarke–Wright and exposes no retained-plan/prefix/onboard/start-vector option. Its adapter checks the returned fleet; native search prioritizes route count. | No exact full-warm adapter exists here. This is a statement about these pinned interfaces, not every possible extension of FILO2. |

Source: boundary frontend (`../../engines/routeforge-v3/examples/boundary_swap_memetic.rs`),
[split_population.rs:51](../../engines/routeforge-v3/src/split_population.rs#L51),
[static_search.rs:944](../../engines/routeforge-v3/src/static_search.rs#L944),
`../../benchmarks/cvrp_contract.py`,
common.py:38 (`../../benchmarks/common.py#L38`),
HGS C interface (`../../third_party/HGS-CVRP/Program/C_Interface.h`),
HGS adapter (`../../benchmarks/hgs_adapter.py`),
EURO solver:15 (`../../third_party/euro-neurips-vrp-2022-quickstart/solver.py#L15`),
EURO environment:63 (`../../third_party/euro-neurips-vrp-2022-quickstart/environment.py#L63`),
FILO2 adapter (`../../benchmarks/filo2_adapter.py`),
FILO2 parameters (`../../third_party/filo2/Parameters.hpp`),
FILO2 main:36 (`../../third_party/filo2/main.cpp#L36`).
FILO2's global time limit includes its constructor/preprocessing in this source;
its later core-search timer is a different scope. Neither native time flag
replaces whole-process CPU/wall measurement.

## Existing warm and active stress evidence to retain

Warm support must not be described as absent. Existing
`../../tools/live_stress.py`,
`../../tools/active_stress.py`,
`../../tools/replay_saved_live.py`, and
`../../tools/dynamic_quality_probe.py` already preserve
observed loads, served facts and next-stop commitments, compare warm/cold
identical residuals, or exercise a small shared-budget locked/onboard trap.
`benchmarks/dynamic.py` also compares warm and cold of the same emitted residual;
`warm_controls.py` is static incumbent improvement, not vehicle execution.

The archived 2bf10969 warm/cold report (`../../results/live-stress/round2-2bf10969/REPORT.md`)
contains bus5k/bus10k activity cases and delivery10k. Selected vehicles execute
their first prefix and hold; other vehicles stay undispatched. Some bus rows
remain partial (for example2502/2507 and5002/5007 remaining requests), and the
delivery rows have unequal warm/cold coverage, so their raw costs are not a
fair quality ranking. The 5k/10k bus labels count activities, not job records.

The archived all-occupied report (`../../results/live-stress/all-active/round2-2bf10969/REPORT.md`)
has every vehicle holding positive owner-pinned cargo and a locked next stop,
including1000vehicles/10000outstanding activities and10000/100000. Its second
100000-scale event retained90100requests after actual completions and new
pickup/drop bookings. It reports9.373s whole process,5.838s solver call under a
nominal5s setting, and10.845s additional external validation. These are old
four-core synthetic, partitioned, safe-boundary observations, not current
one-core measurements, hard deadlines, difficult cross-fleet quality evidence
or comparisons against HGS/FILO2. No archived measurement was rerun here.

## Correctness gaps a new world harness must close

1. The model has a current node/time, not heading, in-flight edge progress or
   partial service/refuelling progress. Locks fix activities/places, not a road
   path/ETA; refuelling can occur between locked activities. A mid-road state
   needs a supplied virtual travel node plus an explicit motion/commitment
   contract. Do not teleport a loaded vehicle to a future endpoint/time.
2. `Session` stores no previous per-vehicle observation snapshot. It protects
   execution facts/commitments but does not itself establish across-event
   odometer, stop-count, visited-set, fuel or physical-motion continuity.
   Observations are authoritative beyond individual-request checks.
3. rich_replay.py:81 (`../../benchmarks/rich_replay.py#L81`) starts load from every
   routed member's initial load; `../../benchmarks/rich_check.py`
   adds fixed-start/lock/required/place checks but no independent
   `depot_loading_allowed`/`already_onboard` provenance check. Native canonical
   verification catches that rule; a new independent world oracle must too.
4. Completed semantics and history are immutable within Session, but updated
   forecasts are deliberately allowed. The world checker must retain the actual
   old-leg facts separately from the new forecast, and never reschedule served
   work against the new matrix. `verify_replan` alone shares its compiler.
5. In a closed-loop comparison each backend's physical route choices eventually
   produce different locations, served sets and onboard states. Equal future
   event-stream hashes remain required; identical later residual Problems are
   not expected. Equal residual bytes apply to matched snapshot experiments.

The existing dynamic/session regression sources cover many small adversaries,
including carried ride deadlines, completed-load tampering, required service,
future loaded availability and stale-world handling. This assessment read them;
it did not rerun them.

## Proposed small protocol and implementation order

First implement an independent observed-state ledger and six matched snapshots:
two fixed5000/10000-outstanding-activity worlds, three predeclared observation
boundaries each. A concrete first freight profile has80%of those deliveries
already onboard and20%pending/unloaded:400/800active vehicles carry10jobs each,
100/200still-undeparted vehicles have10queued jobs each, all capacity20 and one
resource. Every active vehicle has a locked next activity. Use overlapping
geography, not disjoint owner corridors; retain a partitioned case only as a
scaling/control case. Later updates execute served work and reveal new jobs;
freeze those batch sizes/times in the input declaration before generation.
Reuse the active/live generators' stable-ID and per-job accounting. Freeze the
source, exact fixture bytes, feasible incoming operational plans, event times
and release schedule before any solver cost. Added jobs change later residual
counts; retain those exact counts rather than repeating the initial case label.
First version explicitly uses safe activity boundaries; a separate mid-leg
case must validate virtual-node/residual-leg semantics before any mid-road claim.

The ledger owns actual execution, load provenance, route-start/consumed budgets,
visited places, onboard pickup clocks and immutable completed records. It
checks monotonic transitions, remaining prefix identity, no transfer/cancellation
of active work, no duplicate/repeated service, and full original-ID accounting.
Require both native `validate-replan` and an independent scalar world replay.
Hash the observed request, compiler output/map, predecessor, event stream,
solution, every executable/source closure, adapter and checker. The online
process gets only the observation and revealed forecast; master/future events
are inaccessible solver inputs. An incoming operational plan is common state,
not another competitor's newly optimized output.

Expose or independently reproduce the existing checked residual compilation
without running one backend's optimization just to obtain every other
backend's input. Reconstruct and compare that compiler output against native
`verify_replan` on small exhaustive/adversarial fixtures first. The preparation,
JSON, adapter, decoding, incumbent retention and canonical checks need explicit
accounting; a nominal search allocation is not end-to-end latency.

There are two scientifically different comparison scopes:

* **Full operational residual.** RouteForge warm/cold and released-general
  controls can consume it. Current HGS/FILO2 adapters return
  `unsupported_adapter` before cost; do not erase owners, starts, load origin,
  locks or absolute clocks to manufacture a three-way native ranking. A future
  rich HGS/FILO adapter must prove each field or use an explicitly named common
  repair/proposal controller applied identically to all backends. Such a result
  compares complete adapter pipelines; it is not native rich-state support or
  an exact projection merely because final replay succeeds.
* **Exact common native subproblem, runnable with current HGS/FILO interfaces.**
  Freeze active vehicles' complete remaining routes, including onboard/locked
  work, identically for every backend. Allow only currently unloaded pending
  deliveries assigned to still-undeparted homogeneous depot vehicles to vary.
  Certify integer Euclidean costs, common availability (uniform time origin
  translation), redundant clocks, scalar capacity and the actual idle fleet.
  Then `full remaining cost = fixed active cost + native CVRP cost` is an exact
  reduction of this declared restricted plan family. Splice the result back
  into the untouched rich world and replay full coverage/load provenance/locks.
  This is a useful warm dispatch/controller comparison with moving work
  preserved; it does **not** test reordering an active vehicle's unlocked suffix.
  In the proposed initial80/20worlds, the mutable native problems are1000/2000,
  not5000/10000stops. Use an actually compatible full static RouteForge frontend
  for that pool, not the<=256-job boundary research example. Common-native
  arrivals must be unloaded scalar depot deliveries; paired pickup/drop, fuel,
  ride-time and mid-leg cases belong to the full-rich/correctness table until
  their native mapping exists. Report total, frozen and mutable activities
  separately, and retain unsupported
  or over-fleet native output as nonrankable. Do not call this full warm5k/10k
  active-route superiority.

For the first three-backend restricted-family table, propose oneCPU4 per
decision, outerCPU21, native nominal30s, common whole-process40CPU/40wall seconds
and8GiB, one thread, seed42, cyclic backend order by snapshot. Charge the common
preparation/adapter/reassembly/validation pipeline identically, retain actual
CPU/wall/RSS and each phase, failures and all input/output receipts. The budget
is a proposed declaration requiring root approval before execution, not a run.
Require zero hard violations and complete equal coverage before comparing
canonical remaining objective; report sunk executed cost separately. No
throughput claim follows when algorithms perform different work.

Only after the matched snapshot checker passes should a second, separately
declared closed-loop experiment execute each backend's own accepted plan in its
own world. Share only exogenous arrivals/forecast releases, never competitor
plans or future realized demand. Compare whole-world completed obligations,
duplicates, violations, realized cost and end-to-end deadline misses. The
current cold known7 table and the restricted native subproblem cannot replace
that final evidence.

No frozen/default source, raw result, executable or harness was modified for
this assessment. No superiority or production-readiness conclusion is made.
