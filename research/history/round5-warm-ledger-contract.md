# Independent ledger contract for warm dynamic routing

Source-only assessment, 2026-10-17. No helper, solver, compiler, test, profiler,
fixture generator or benchmark was executed. This document proposes a contract;
it is not runtime verification or a new measured result. It supplements
[the existing assessment](round5-warm-source-assessment.md). The measured CPU
campaign was left undisturbed. No solver or checker source was changed.

The smallest defensible next benchmark is a sequence of **matched operational
snapshots at safe boundaries**, produced by an independent execution ledger.
Vehicles retain actual locations, original route-start clocks, load ownership,
fuel, consumed budgets and accepted activity/place commitments. Their unlocked
remaining suffixes may change. This exercises real warm state without claiming
that the present interfaces support arbitrary interruption on a road segment.
The current HGS adapters cannot exactly solve that full residual. An explicitly
restricted idle-depot dispatch comparison is possible, with smaller mutable
stop counts reported separately.

## Source facts and their limits

| Source anchor | What the source establishes | What it does not establish |
|---|---|---|
| [dynamic.rs:18](../../engines/routeforge-v3/src/dynamic.rs#L18), [41](../../engines/routeforge-v3/src/dynamic.rs#L41), [74](../../engines/routeforge-v3/src/dynamic.rs#L74) | Full observed world, per-vehicle node/availability/fuel/odometer/stops/start/onboard state, completed activities and commitments are accepted. | The observation was physically reached from the last observation. |
| [dynamic.rs:181](../../engines/routeforge-v3/src/dynamic.rs#L181), [263](../../engines/routeforge-v3/src/dynamic.rs#L263), [315](../../engines/routeforge-v3/src/dynamic.rs#L315) | Current observations have finite bounds; completion order, per-job load and owner agree with supplied history. Loaded availability must equal `now_s`. | Exact historical travel, refuelling, idle burn, prior odometer or previously observed onboard provenance. |
| [dynamic.rs:384](../../engines/routeforge-v3/src/dynamic.rs#L384), [431](../../engines/routeforge-v3/src/dynamic.rs#L431), [448](../../engines/routeforge-v3/src/dynamic.rs#L448) | Completed activities disappear from residual work; remaining load is carried; active/onboard work is required on its owner; pickup departure plus ride limit caps delivery **service start**. | That a supplied completion time was feasible on the executed road history. |
| [dynamic.rs:517](../../engines/routeforge-v3/src/dynamic.rs#L517), [538](../../engines/routeforge-v3/src/dynamic.rs#L538), [557](../../engines/routeforge-v3/src/dynamic.rs#L557) | Historical stop/place lower bounds, departure detection, remaining distance/stops/duration budgets and observed fuel compile into the residual. New depot loading is prohibited after departure. | Exact equality with an independently accumulated execution ledger. |
| [dynamic.rs:587](../../engines/routeforge-v3/src/dynamic.rs#L587), [657](../../engines/routeforge-v3/src/dynamic.rs#L657) | Accepted activity order/place survives; prior routes become stable-ID order hints with served work removed. | A commitment to a road path, arrival time, or refuelling visit. |
| [dynamic.rs:769](../../engines/routeforge-v3/src/dynamic.rs#L769), [802](../../engines/routeforge-v3/src/dynamic.rs#L802) | Replanning invokes the general seeded solver; validation reconstructs and compares the residual and replays the solution. | Independent residual compilation: both paths call the same private `prepare()`. The field named `independent_replay_ms` is native route verification, not an independent world-state compiler. |
| [session.rs:30](../../engines/routeforge-v3/src/session.rs#L30), [246](../../engines/routeforge-v3/src/session.rs#L246), [282](../../engines/routeforge-v3/src/session.rs#L282), [298](../../engines/routeforge-v3/src/session.rs#L298) | Revision/time fences, completed fact/semantic immutability and surviving accepted commitments. | The session stores no previous `VehicleState`, complete executed-leg ledger or physical telemetry continuity check. |
| [session.rs:349](../../engines/routeforge-v3/src/session.rs#L349), [172](../../engines/routeforge-v3/src/session.rs#L172) | A failed newer solve marks the retained plan stale; callers can inspect `plan_current` and `dispatchable`. | Permission to dispatch an old plan just because its JSON remains available. |
| [verify.rs:108](../../engines/routeforge-v3/src/verify.rs#L108), [191](../../engines/routeforge-v3/src/verify.rs#L191), [289](../../engines/routeforge-v3/src/verify.rs#L289), [446](../../engines/routeforge-v3/src/verify.rs#L446) | Native residual replay checks loading/eligibility, forecast travel, service-start ride time, fuel and remaining budgets. | Across-revision realized movement or correct supplied initial state. |
| rich_replay.py:81 (`../../benchmarks/rich_replay.py#L81`), rich_check.py:5 (`../../benchmarks/rich_check.py#L5`) | Separate Python residual route replay plus fixed starts, locks, required work and historical place counts. | Independent `depot_loading_allowed` / `already_onboard` provenance enforcement, or an execution ledger. |

These are source observations. The counterexamples and proposed state machine
below are deductions from those contracts and have not been executed.

## The ledger is the authority, not solver output

Keep a canonical, append-only world log keyed by stable resource, vehicle, job,
activity, place and location IDs. Array indices are transport encodings only.
Persist the source definition/hash and forecast revision used for every
executed interval. Keep **realized facts** separately from the latest forecast.
The solver receives only revealed jobs, observations and available forecasts;
the master exogenous event stream and unrevealed future demand remain outside
its files, process environment and IPC.

Each vehicle record needs:

* Original start/end, shift and lifetime bounds; immutable actual first
  departure once it exists; latest execution clock and current stable node.
* Mode: undispatched, holding, travelling, waiting for service, servicing,
  refuelling, ended or failed. The first benchmark exposes only undispatched,
  holding or ended states to a solver. The other modes remain in the simulator.
* Exact accumulated distance, completed customer-activity count, set of visited
  customer locations, elapsed route clock, fuel burned/added/remaining, and a
  job-to-load map with owner and actual pickup departure.
* The accepted plan revision, exact remaining accepted activity/place prefix,
  and the current executed segment/visit identity when an interval is open.

Every executed event records predecessor ledger hash, vehicle, plan revision,
kind, source/destination IDs, actual ready/departure/arrival/service-start/finish
times, distance, closure waiting, driving, load before/after, fuel before/burned/
added/after, and source oracle/definition hashes. Completed customer activities
also append the native `CompletedActivity` projection. Travel, idle holds and
refuelling remain ledger facts even though that projection cannot express them.
No solver-reported total is an input to physical execution.

For resource vector dimension `d`, derive, rather than trust:

```
q[j,d,t] = initial depot load of j actually loaded on its owner
           + sum of load_change[d] of j's executed customer activities
load[v,d,t] = sum(q[j,d,t] for j owned by v)
distance[v,t] = initial attested odometer + sum(realized segment distances)
stops[v,t] = initial attested count + number of executed customer activities
visited[v,t] = initial attested places union executed customer locations
fuel[v,t] = initial attested fuel + sum(realized refuel additions)
            - sum(realized travel and idle/service burn)
```

Initial onboard freight without pickup history is allowed only through an
explicit initial loading attestation: owner, time, depot/location, quantity and
definition hash. A new `initial_load` field is a depot obligation, not evidence
that its cargo appeared on an active vehicle. Subsequent onboard quantities
must equal this ledger exactly. Initial passenger loads requiring a ride clock
need an attested actual pickup fact; the native clock must not be invented.

Apply load changes atomically at customer **service completion**, matching the
published `load_after` model. Start the ride clock at pickup departure; end it
at delivery service start, matching [schedule.rs:669](../../engines/routeforge-v3/src/schedule.rs#L669).
Keep cargo aboard throughout waiting and delivery service. Check capacity,
per-job nonnegative load, passenger eligibility/mixing and fuel reserve after
each physical transition and throughout monotone burn intervals. Customer
time windows constrain service start, not service finish; shifts also constrain
finish ([verify.rs:276](../../engines/routeforge-v3/src/verify.rs#L276)).

Stops count customer activities, not road nodes, start/end visits or refuelling.
Places count unique executed customer locations. Returning to an old location
increments stops but need not increment places. Do not collapse distinct
stable location IDs merely because coordinates coincide.

Lifetime route duration uses `current/finish time - original route start`, so
holding during replanning consumes its budget. Idle vehicles that never left
retain a null route start. Do not charge a per-vehicle activation fee again
after every replan; the native remaining-horizon objective currently includes
one `per_vehicle` for each emitted route ([verify.rs:446](../../engines/routeforge-v3/src/verify.rs#L446)).
Use distance-only for the first comparative contract, or explicitly separate
native remaining-plan score from once-per-activation realized economic cost.

## Travel and forecast clock semantics

All event times, windows, conditions, observations and provenance horizons use
one declared seconds-from-origin clock. Preserve both distance in metres and
duration in seconds; a duration matrix is not a metre objective.
[model.rs:88](../../engines/routeforge-v3/src/model.rs#L88) allows separate directed
distance/duration matrices or an explicitly synthetic Euclidean model.
Weather is a supplied duration/fuel/closure condition, not a live data feed:
[model.rs:274](../../engines/routeforge-v3/src/model.rs#L274). Declare its source,
release time and validity horizon; synthetic weather remains labelled synthetic.

The independent scalar oracle should derive interval motion with exact rational
arithmetic on tiny integer/rational fixtures. On an arc of base distance `D`
and base driving work `T`, with load held constant during travel, let
`mu(t)` and `nu(t)` be products of applicable global and directed-arc duration
and fuel multipliers. Advance base work at rate `1 / mu(t)` and integrate fuel:

```
work = integral(1 / mu(t), departure..arrival) = T
rate_l_per_m = (litres_per_km + dot(load_rate, load)) / 1000
travel_burn = (D/T) * rate_l_per_m * integral(nu(t)/mu(t), departure..arrival)
idle_burn = idle_litres_per_hour * idle_seconds / 3600
```

Treat zero base time, zero-length arcs and same-node travel explicitly, not by
division. Native same-index travel has zero distance/time/fuel
([travel.rs:163](../../engines/routeforge-v3/src/travel.rs#L163)); a distinct
zero-time, positive-distance arc still burns distance fuel
([travel.rs:236](../../engines/routeforge-v3/src/travel.rs#L236)). Tiny tests must
cover both. For large floating inputs predeclare absolute/relative tolerances
per unit; do not use tolerance to allow discrete owner/identity/count changes.

Native closures have a specific abstraction: if a forecast closure intersects
a prospective traversal, the whole traversal is postponed at its origin and
recomputed, with origin waiting fuel charged
([travel.rs:200](../../engines/routeforge-v3/src/travel.rs#L200),
[253](../../engines/routeforge-v3/src/travel.rs#L253)). They do not strand a vehicle
partway along an edge. Example: base work 10 s, ready 0, closure [5,10), unit
speed otherwise: native semantics depart 10 and arrive 20, rather than drive
0..5, wait at a midpoint, and finish at 15. This is a source-derived example,
not an executed test result.

For the **first safe-boundary profile**, actual execution uses the oracle
version pinned at each segment's departure. Later forecast revisions affect
only segments not yet begun. No update retroactively changes old distance,
arrival, idle fuel, service time or pickup clock. This defines forecast changes
with committed started legs; it does not claim reaction to surprise physical
closures or weather on an in-flight road segment. Frozen forecast and realized
oracle hashes remain separate even when this profile deliberately makes them
equal for a committed leg.

Refuelling follows the existing full-tank abstraction: after station waiting
burn, add `tank - current_fuel`, take `setup + added / rate`, finish within one
station window, and leave at full tank. Native code burns idle fuel while
waiting, not during refuelling service ([verify.rs:331](../../engines/routeforge-v3/src/verify.rs#L331)).
Replicate that declared abstraction for equality with native feasibility;
do not silently substitute a more physical engine-on fuel model. Fuel added
is an actual station event, never inferred from a higher next observation.

## Event progression and the smallest implementable experiment

First implement matched snapshots; defer wall-clock-moving closed loop. A
matched snapshot is actual warm state produced by executing a declared incoming
plan in the independent ledger. It measures optimizing that state offline;
simulated time is frozen during each timed solver call. This is **warm snapshot
reoptimization**, not evidence of dispatch latency while vehicles keep moving.
Each backend receives identical revealed state/forecast bytes at that snapshot
and the same feasible incoming plan where its interface supports one. Never use
another backend's freshly optimized route as the common incoming plan.

Produce snapshots with this deterministic procedure:

1. Start from a verified ledger seed/attested initial state and feasible incoming
   plan. Execute actual segments, waiting, service, refuelling and end travel.
   Do not copy published future arrival/fuel values as observations; recompute.
2. At a declared exogenous release time `T`, stop issuing new segment/service
   starts under the old plan. Finish an already-started travel plus its already
   committed next activity/refuelling transaction. A vehicle merely holding can
   stay where it is. This drain rule must be declared in the fixture manifest.
3. Let `B` be the latest such actual finish across vehicles. Earlier finishers
   hold at their real last node until `B`, burning idle fuel and ride/duration
   budgets. No vehicle jumps to a future endpoint at time `T`. If a mandatory
   obligation or reserve cannot survive draining/holding, retain a world failure;
   do not repair observations or drop a passenger to make a snapshot feasible.
4. Queue exogenous events released in `[T,B]` and expose all that are released
   by `B` in deterministic `(release_time, event_id)` order. A newly released
   forecast does not rewrite a started leg. Report `B-T` and extra holding cost;
   a long drain is a reaction delay, not fast replanning.
5. Emit `now_s=B`. Every loaded observation has `available_from_s=B`; fuel/load/
   location/counters are ledger values at `B`. Completed records retain their
   individual actual departure times. Undispatched vehicles retain their depot,
   null route start and zero executed budgets; availability is `max(B, shift.start)`.
6. Compile the full residual independently and cross-check exact stable-ID maps,
   remaining activities, load, owner restrictions, required jobs, shortened ride
   windows, fixed starts, fuel and residual lifetime budgets against the native
   compiler output. `prepare()` is private; expose a checked compile-only path
   later or use a separately named diagnostic frontend. Do not optimize with
   RouteForge just to create every comparator's input or give it extra search.
7. Invoke each supported backend under the same declared CPU/wall/thread/memory
   envelope. Validate revision/state binding, native full residual replay and
   the independent ledger's projected future route replay. Require identical
   complete service coverage and zero hard violations before ranking cost.

The drain rule is common simulation policy, not a property of the solver. These
snapshots contain physical continuity and active obligations, but a quality
result applies to safe-boundary suffix reoptimization only. Report total,
completed, onboard, frozen, mutable and newly revealed activities; jobs and
activities are different counts. Report assignment flexibility and order
flexibility separately: owner-pinned activities can still have reorderable
suffixes and are not automatically frozen. A restricted comparison freezing
8,000 of 10,000 activities has 2,000 mutable activities, not 10,000.

A second, separately declared closed-loop profile can execute each backend's
own accepted plans and measure realized service. Before implementation choose
one explicit planning/dispatch clock rule. Simply solving from state at `B`
and dispatching those same timestamps at `B + process_wall_time` is invalid:
holding fuel, ride time, traffic and windows advanced during the solve. A sound
option is a common predeclared hold/deadline barrier `S=B+delta`: predict the
deterministic holding state at `S`, optimize a residual whose fixed starts are
`S`, and dispatch only at `S` after an actual ledger/state/revision comparison.
The request's `now_s=S` would be a **declared target state**, not telemetry
observed at request arrival `B`; keep those timestamps distinct in the harness.
New arrivals/forecast releases during the planning interval follow a declared
queue/invalidation policy, and all backends pay the same holding interval.
Late, stale or state-mismatched output cannot dispatch. This needs explicit
tests and protocol work before any closed-loop or real-time claim; it is not
implemented by the existing `Session` fields alone.

## Active and residual legs: reject unsupported states explicitly

The ledger can represent an open leg, with original endpoints, departure,
realized work/distance/fuel accrued and oracle history. `ReplanRequest` cannot
express a heading, remaining edge, or incomplete customer/refuelling service:
it provides a node and availability ([dynamic.rs:41](../../engines/routeforge-v3/src/dynamic.rs#L41)).
In the first profile, drain to a safe boundary rather than pretending an open
leg has finished. The already committed next activity remains on its vehicle
at its selected place until actual completion.

A future mid-leg adapter must supply an explicit residual-leg travel node and
prove `old accrued + residual = actual total` for time, distance and fuel.
Permitted continuations and turn/diversion policy must be explicit; a virtual
node must not gain zero-cost edges to arbitrary jobs. Started service needs its
remaining duration and immutable load-change boundary; started refuelling needs
its remaining quantity/rate/setup phase. None is encoded by merely adding a GPS
coordinate or locking the next activity. Reject such inputs as unsupported until
both the model and independent oracle implement the chosen semantics.

## Invariants and concrete missing-check counterexamples

Require monotone revision and observation clock; append-only facts; immutable
completed IDs/owner/place/service/load semantics; immutable first departure;
exact ledger odometer/stops/places/fuel; exact per-job onboard provenance;
surviving commitment order/owner/place; no duplicate service, cargo transfer or
active cancellation without an explicit recovery event. Hold or travel does not
create/deplete cargo. Forecast revision alone cannot alter executed state.

Counterexamples below are deliberately locally plausible; no claim is made
that they were run:

* At revision 2, a vehicle already started at 0 and has distance 1,000 m, fuel
  8 L, no completed customer stop and no load. At revision 3, time increases
  but the caller supplies the same location/start and distance 0, fuel 10 L,
  with no refuelling event. Current numeric/history tests can accept each
  observation and Session has no old vehicle snapshot to compare. A distance
  budget can be restored and fuel created. The ledger rejects both mismatches.
* A loaded vehicle picked up one rider at A at time 1. At time 2 the caller
  retains that same completion, onboard load/clock and visited set, but changes
  the current node to remote B and supplies arbitrary in-range consumed
  distance/fuel. Current history checks need not reject this impossible A→B
  movement because historical travel is not replayed. The ledger requires
  actual reachable travel intervals; an owner lock alone cannot prove motion.
* A vehicle starts with one depot-loaded job, has no completed customer activity
  yet, and then supplies an empty onboard list at a later revision. The native
  compiler can lose the evidence of the prior onboard owner because that
  observation is not retained in Session. The ledger retains the loading
  attestation and disallows disappearance/reassignment without a delivery or
  explicit transfer/recovery event. This differs from the already checked case
  of positive load following a supplied completed pickup.
* In a residual-only Python replay, insert a new positive-initial-load depot
  delivery on a departed vehicle, while ordinary capacity, owner eligibility
  and service times fit. `rich_replay` sums initial loads and `rich_check` adds
  no loading-provenance guard; canonical Rust compatibility rejects it. The
  independent ledger must reject it before trusting any plan totals.

## Honest HGS comparison boundary

The pinned HGS C interface (`../../third_party/HGS-CVRP/Program/C_Interface.h#L26`)
accepts one depot, one homogeneous capacity, demands and coordinates or a cost
matrix. It has no per-vehicle live start vector, onboard owner, locked prefix or
incoming-tour argument. hgs_adapter.py:28 (`../../benchmarks/hgs_adapter.py#L28`)
requires certify_cvrp (`../../benchmarks/cvrp_contract.py#L6`); its current zero-origin
and redundant-clock proof cannot certify the full operational residual.
common.py:39 (`../../benchmarks/common.py#L39`) rejects conditions, fuel, locks/fixed
starts, required jobs and eligibility constraints. These guards describe the
installed adapters, not a universal inability to extend HGS mathematically.

The competition HGS-VRPTW wrapper accepts an initial solution but explicitly
uses unlimited vehicles (solver.py:38 (`../../third_party/euro-neurips-vrp-2022-quickstart/solver.py#L38`)).
Its environment removes dispatched requests at the next epoch
(environment.py:164 (`../../third_party/euro-neurips-vrp-2022-quickstart/environment.py#L164`),
269 (`../../third_party/euro-neurips-vrp-2022-quickstart/environment.py#L269`)); it does
not retain ongoing active vehicles to reoptimize their suffixes. Its existing
dynamic results therefore cannot be renamed warm operational results.

Two comparison tables are legitimate:

1. **Full warm residual:** general RouteForge warm/cold/release controls retain
   all live state; current HGS/FILO adapters are `unsupported_adapter`. A newly
   proposed HGS rich controller would be a separate complete pipeline and
   needs its own exact/heuristic mapping specification and common CPU budget.
2. **Restricted common native dispatch:** freeze every active vehicle's entire
   remaining route on every backend. Reoptimize only unloaded scalar deliveries
   on still-undeparted homogeneous idle-depot vehicles, under the real idle
   fleet limit. Prove common availability/time-origin translation, distance-only
   objective, static travel, redundant windows/duration bounds, and the exact
   projection certificate. For FILO additionally prove its supported integer
   Euclidean metric. Then `full remaining cost = fixed active cost + idle CVRP
   cost` exactly within this declared restricted family. Splice back and replay
   all original state/loading/locks. No new depot freight enters active vehicles.

The restricted extraction must be implemented and independently checked; it is
not accomplished by deleting unsupported fields and trusting the static guard.
The current guard does not itself establish loading provenance. Report the
native mutable pool size (for example 1,000/2,000 in the earlier proposed 80/20
worlds), alongside 5,000/10,000 total outstanding activities. Such a result
cannot prove beating HGS on 5,000/10,000 mutable active stops. Time-varying
traffic, fuel, paired pickups/dropoffs and passenger restrictions remain full
rich/correctness cases until a supported common mapping exists.

## Independent tiny tests to write before scaling

These are proposed, unexecuted tests. Implement the ledger separately from
native `prepare`, `Network`, and Python `rich_replay`; use exact small expected
values and independently computed route orders, not snapshots of solver output.

| Tiny fixture | Required assertion |
|---|---|
| One depot delivery plus two observations; no service between them | Distance reset, fuel creation, changed first departure and lost onboard attestation each fail independently. |
| A→B distance 100 m, base 10 s, fuel 1 L/100 m; event at 4 s | First version drains to actual arrival/service boundary, never reports B at 4. Future mid-leg model accounts 40/60 m and 0.4/0.6 L under unit speed. |
| Two vehicles finish at 10 and 20; first holds with 0.1 L/s idle burn | Common boundary 20; first pays 1 L and actual customer departure remains 10. Loaded availability equals 20. |
| Pickup departure 3; delivery windows [5,6] and [10,20]; ride limit 8 | Remaining windows cap to [5,6] and [10,11]; service at 11 allowed, 11+epsilon beyond declared tolerance rejected. Ride clock never restarts at replan. |
| Two-dimension cargo with pickup +[2,5], partial drops -[1,2], -[1,3] | Same owner, per-job residual [1,3] after first drop, no transfer, exact capacity/load and original-ID accounting. |
| Two services at the same customer location plus a refuel | Stops increase by 2, places by 1, refuel increases neither; fuel addition requires station event. |
| Base 10 s, multiplier 2 during [0,10), then 1 | Depart 0, arrive 15; exact piecewise work and fuel integral, not departure-time multiplier 20. |
| Base 10 s, closure [5,10), ready 0 | Under declared native abstraction depart 10, arrive 20 and pay 10 s origin idle burn. Do not turn this into an unmodelled midpoint wait. |
| New forecast after started leg; same old completion log | Old realized times/distance/fuel remain byte-identical; only future unstarted travel uses new revision. |
| Full tank 10, station arrival fuel 7, wait 2 s at 0.5 L/s; setup 1, rate 2 L/s | Wait leaves 6, add 4, refuel service 3 s, finish fuel 10; station window must include full service. |
| New depot-loaded delivery versus a genuine zero-initial-load pickup/drop pair | Departed vehicle rejects new depot cargo but may pick up legally at its actual reachable pickup point. |
| One male and one female onboard under homogeneous-only/no-mixing policy | Validate allowed group and simultaneous loads separately; no new plan can erase existing passenger facts to satisfy policy. |
| Required onboard drop becomes infeasible after forecast update | Preserve obligation/failure; stale retained plan is nondispatchable, never silently count it as served. |
| Frozen active route plus 3 pending jobs and 2 idle vehicles | Enumerate every idle assignment/order and show full-rich feasible costs equal fixed active plus certified native costs; paired/fuel/time-dependent variants reject extraction. |
| Candidate result for revision r arrives after r+1 world event | Do not dispatch; keep output and deadline/stale reason in denominator. |

After tiny exact checks, compare the independent compiler against native
`validate-replan` on adversarial cases including place remapping after ride
window filtering, complete/partial jobs, cancellation, availability and exhausted
budgets. Keep successful and failing fixtures. Then freeze the ledger/checker,
source/executable closure, incoming plans, exogenous stream, releases, clocks,
common comparator contract and CPU/wall/order rules **before** solver cost.
Run 5k and 10k operational snapshots only after those gates. Broader seed/layout
and closed-loop experiments need their own declaration; no result exists here.
