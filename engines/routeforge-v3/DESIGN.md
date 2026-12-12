# Search and correctness model

RouteForge uses one canonical model for ten routing profile codes. Profiles impose input requirements; they do not select different solvers. [PROFILES.md](PROFILES.md) defines the exact profile semantics, including the multiwindow GVRPTW alias.

## Data flow

~~~mermaid
flowchart TD
  A[Validate canonical problem and profile] --> B[Build shared static eligibility lists]
  B --> C[Parallel seeded workers]
  C --> D{Homogeneous unconstrained CVRP?}
  D -->|Yes| E[Nearest-neighbour tour and bounded capacity split]
  D -->|No or no usable seed| F[Bounded insertion construction]
  E --> G[ALNS and eligible incumbent descent]
  F --> G
  G --> H[Bounded end-phase local descent]
  H --> I[Independent Rust visit replay]
  I --> J[Feasible routes and explicit unassigned jobs]
~~~

`src/model.rs` validates dimensions, finite values, IDs, load conservation, precedence, profile rules and search settings. `src/travel.rs` supplies the directed travel model. `src/schedule.rs` schedules a fixed customer activity sequence; `src/solver.rs` searches assignments and orders. `src/verify.rs` reconstructs resources from published visits without calling the scheduler. `tools/acceptance.py` supplies a separate Python replay, including its own travel calculation, when explicitly run.

## Eligibility and general construction

Static eligibility combines job allowed/forbidden IDs, skills, passenger policy, per-activity resource checks and at least one compatible place for each activity. Equivalent restrictions share immutable eligibility lists across workers. Indexed vehicle IDs let explicit job allowed lists restrict candidates before compatibility checks, avoiding full fleet scans for sparse lists. Compatible station IDs are also preindexed per vehicle. These indexes preserve the same constraint semantics.

For insertion, a bounded heap retains a nearby eligible vehicle shortlist. One eligible empty vehicle is preserved when occupied vehicles would otherwise fill the shortlist. Proximity is a heuristic; using an activity's first alternative in rankings can miss a more useful vehicle.

Candidate construction follows the job's precedence graph and inserts ready activities at bounded positions, preserving other jobs' existing order. End positions remain available for sequential passenger groups. A distance-ranked beam limits the activity-order/position combinations. Complete candidates pass load, precedence, atomic-job and passenger checks before full scheduling.

Only if every normal candidate order fails to produce a feasible scheduled insertion across the shortlisted vehicles, a multi-activity job gets a whole-job block fallback. One topological activity order is inserted contiguously at up to four positions per shortlisted route: the two best geometric positions, the head and the tail, with duplicates removed. Full scheduling and resource checks still apply, as does the deadline. The fallback preserves other jobs' order and uses memory linear in route length; it does not enumerate every topological order, insertion or vehicle. A failed bounded search still does not prove infeasibility.

General repair uses regret across a bounded batch, with priority and window ordering. A missing second feasible insertion favors constrained jobs. Proposals are reused within a batch only while none of a job's eligible routes has changed; invalidation includes eligible routes outside the previous shortlist and previously failed options. Initial construction uses a batch of one above 2,000 jobs when the configured batch exceeds four; ALNS repair retains the configured regret batch. A zero-travel lower bound removes shift/window-incompatible vehicles before shortlist selection. There is no exhaustive fallback when the shortlist or beams omit a useful insertion.

## Fleet kernel search

Each iteration of `src/fleet_kernel.rs` cuts strings of stops from the routes around a seed job, inserts the removed and nearby unassigned jobs again, and descends locally on the changed routes. Coverage is compared before cost.

- **Related jobs.** The gap between release times counts as the distance the fleet drives in a third of it, so the ranking does not depend on the unit of time or on speed. Distances use the shorter direction of a directed matrix: a road one way is enough to make two places neighbours.
- **Strings** hold at most ten stops, whatever the number of stops per job, and an average iteration removes about 13 jobs. Where the matrix has missing roads a job rarely fits into a short gap, so strings there hold up to ten jobs and the average is ten.
- **Temperature** falls from 3 to 0.03 times the mean cost per job, from 0.2 times for a complete plan that was annealed before. It follows the time used or the iterations used, whichever is further along.
- **Insertion.** On vehicles whose screen is exact, jobs of one stop, or of one pickup and one delivery, at fixed places are screened by distance first; only positions cheaper than the best so far are timed. With a price on time the cost of a position is an estimate, as in the general screen.
- **Linked jobs** (`Search::link`). Where a matrix has missing roads, a place may be reachable only from a few others, and its job has no feasible position until one of those is on the route. Runs of up to six stops, from up to twelve unassigned jobs, are followed along existing roads between two nodes of a route and inserted together. Work per call is capped. It covers jobs of one stop or one pickup and one delivery at fixed places, without transfers, on vehicles without fuel, reload, rest or driver rules. Requests whose matrix is complete skip it. A missed job is still no proof that it cannot be served.
- **Local search** looks for moves of single-stop deliveries and visits by distance and fixed vehicle cost alone, and keeps one only if the replayed cost falls; a move that only saves priced time is not found. Pickup-and-delivery pairs improve through ruin and recreate.

## Homogeneous CVRP construction

A guarded construction path applies to single-resource depot-origin deliveries with homogeneous capacity/shifts, equivalent common depot positions, universal eligibility, one place per delivery, broad windows covering the shift, no fuel/conditions and no duration-cost term. Candidate demands must fit a vehicle. Full route scheduling still checks the resulting routes and all supplied limits.

The path builds nearest-neighbour giant tours with bounded seed variants and a construction sub-budget. Prefix sums of demand and chain distance support dynamic programming over contiguous tour segments, capacity and a bounded route count. The split cost includes travel and fixed used-vehicle cost. If no usable seed is produced, general construction remains available.

The dynamic program solves only the selected tour's bounded split problem. It does not prove a globally optimal tour, fleet size or VRP solution. Rich pickup/delivery, narrow windows, heterogeneous fleets, compatibility restrictions and fuel use the general path.

## Time, load and ride-time scheduling

A label stores location, time, load-related state, fuel, distance, consumed/refilled fuel, open pickup departure times and its visit prefix. For each customer activity it considers compatible alternative places and their windows, adds waiting/service, and enumerates bounded fuel detours. Labels are ranked by incurred cost, then time and fuel; only a bounded number survive. When a fuel-constrained beam has more than one slot, pruning can reserve its last slot for a fuel-rich prefix while retaining the cost-best prefix. This helps avoid discarding every prefix able to reach a later stop. It remains a beam rather than an exact nondominated frontier.

Every served job remains on one vehicle. Per-job carried load stays nonnegative even when unrelated cargo is onboard. The vehicle load is checked initially and after every activity. Seat groups are checked against the vehicle and against currently onboard groups; a vehicle can empty before switching groups.

For a paired job with `max_ride_time_s`, ride time runs from pickup departure to delivery service start. Travel, onboard waiting, intervening visits and refuelling count; pickup service and delivery service do not. The scheduler tracks the pickup departure and rejects late dropoffs. DARP profiles require this bound and their stricter seat/pair shape; generic multi-activity jobs remain available without a ride-time limit.

Candidate initial departures include shift start and direct departures reaching first-activity window starts. Static links use their baseline duration to obtain the bound directly; dynamic links use the existing 32-step FIFO arrival inversion. Results are cached for repeated queries. This does not exhaustively explore departures around later condition changes.

## Fuel scheduling

A feasible direct leg remains available. When it leaves at least 60% of tank capacity, fuel detours are skipped at that step. Otherwise the scheduler examines nearby compatible stations up to the configured candidate/hop limits without repeating a station within that leg. This can miss a useful early refill or a complex station path.

~~~text
distance fuel = distance_m / 1000
              * (litres_per_km
                 + sum(load[d] * load_litres_per_km_per_unit[d]))
              * distance-weighted active fuel multipliers
idle fuel     = waiting_or_service_s * idle_litres_per_hour / 3600
~~~

Closure waiting, activity waiting and activity service consume idle fuel. Station waiting also consumes idle fuel; setup/pumping assumes the engine is off. Refuelling fills the tank. Arrival, waiting, service and later legs must preserve the reserve. Station opening times bound the whole refuelling operation. End location, shift, distance and route-duration limits are checked after the final leg. Fuel cost uses consumption, not litres bought. Partial fills and shared station/pump queues are absent.

## Time-dependent travel

A matrix supplies baseline distance/driving time for each directed link; paired null entries make a link unreachable. Synthetic Euclidean travel instead uses planar coordinates and speed, optionally rounding each edge distance to a supplied metre increment before deriving duration. It is not road routing.

If baseline driving time is `b`, advancing `dt` seconds under multiplier `m` completes `dt / m` seconds of baseline progress. Integration continues across profile boundaries until `b` is consumed. Multipliers are finite and at least one; overlaps multiply. Positive progress under this common time-varying link model preserves FIFO arrival ordering.

A closure encountered during a proposed traversal restarts the whole traversal after the closure at its origin. Discarded partial driving is not charged; waiting at the origin consumes idle fuel. This differs from waiting mid-link and can break later windows, shift or reserve constraints.

The model uses supplied link profiles. It does not fetch forecasts, calibrate coefficients, choose road detours or verify provider truth. Applying factors to already traffic-adjusted durations may double-count delays. Changing road paths and vehicle-specific baseline road access belong upstream.

## ALNS, local descent and parallelism

Workers remove random jobs, geographically related jobs, high marginal travel jobs, or jobs concentrated on one route. All activities of a removed job leave together. Shortened routes are rescheduled because removal can change waiting/fuel feasibility; remaining jobs return to the unassigned set if the shortened route cannot be scheduled.

Coverage is lexicographic: unassigned priority, then unassigned count, then operating cost. Simulated annealing can accept a worse cost only at equal coverage. The best state is retained independently of current-state acceptance. Adaptive operator rewards favor accepted candidates and new bests; current state periodically returns to the best.

A reserved end phase applies bounded local descent to the best state. It considers intra-route reversals, with route-suffix exchanges and individual swaps on smaller instances, plus a restricted three-route cycle neighborhood for tiny cases. Full scheduling validates each accepted change. Time/pass limits prevent exhaustive descent, so termination does not certify a local optimum.

For medium instances with `50 < jobs.len() <= 200`, one activity per job and no traffic/weather conditions, local descent also improves the constructed state before ALNS and the best incumbent every 50 ALNS iterations. Those calls share the search deadline; the final phase retains its reserved budget. This placement is part of the current search policy, with its case-specific quality effects measured in the [benchmark results](../../docs/results/).

Rayon workers use derived seeds and a shared monotonic deadline; output iteration/evaluation counts sum worker work. The fixed seed helps reproduce a configuration, but wall-clock limits, parallel timing and floating-point arithmetic do not promise identical routes across machines or runs.

## Verification and result boundary

Every successful solve runs the Rust verifier. It checks vehicle/job identity, atomic completeness, exact activity occurrence, precedence, chosen-place eligibility, windows/service, travel, initial/evolving loads, passenger policy, paired ride time, fuel/refill conservation, specified end depots, route bounds and totals. It does not call `schedule` or `sequence_loads`; it shares `Network` as the travel model. The separately invoked Python checker implements its own travel/resource replay.

Input comparisons use a practical `1e-6` tolerance and published-value reconstruction uses an absolute `1e-4` tolerance. These checks are not a formal proof, data authentication or an optimality certificate. Provenance/warnings record supplied information rather than certify it.

A verified partial plan is a successful result. `allow_partial=false` marks it non-dispatchable but does not turn a bounded insertion failure into a proof of infeasibility. `no_eligible_vehicle` reflects exact static exclusions; `no_feasible_insertion_found` can reflect search limits or the deadline.

## Runtime and coverage limits

The shared budget bounds search approximately, not total process time. Parsing/input validation happen outside it; eligibility setup and an executing candidate may overrun checks, and final replay/output add work. Zero ALNS iterations still permits construction and bounded final improvement. Beams and candidate limits are quality/runtime choices, not guarantees of arbitrary input-size safety.

Large constrained city tests currently expose unassigned-job gaps. Broad-window synthetic fixtures, road-matrix inputs, DARP pairs and fuel-constrained cases stress different parts of the engine; success on one does not establish success on the others. The [benchmark results](../../docs/results/) and the [classic comparison](../../benchmarks/compare/README.md) record measured quality, time, coverage and provenance without assuming superiority.

Dense matrices have quadratic storage and validation cost, plus JSON parsing overhead. Coordinate benchmarks avoid that cost but do not model roads. Production deployment would additionally require operational validation of supplied travel/profile data, dispatch behavior and failure handling; these remain outside local solver tests.
