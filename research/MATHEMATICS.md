# Mathematical model and implementation map

This document describes implemented mathematics. It does not claim a new complexity result or a universally superior algorithm.

## Problem and objective

A job j contains ordered or partially ordered service activities A_j. An activity has one or more alternative places, each with a union of admissible service-start intervals. A route belongs to one vehicle and contains all remaining activities of every assigned job. An unassigned job is explicit.

The solver minimizes this tuple lexicographically:

1. number of omitted operational obligations (onboard or accepted work);
2. sum of omitted job priorities;
3. number of omitted jobs;
4. configured operating cost.

Operating cost is sum over vehicles of distance_weight * metres + duration_weight * seconds + fuel_weight * litres_consumed + fixed_vehicle_cost * used_vehicle. Vehicle count is not an implicit first objective. Route changes are audited; a configurable soft churn penalty is not yet implemented. Accepted prefixes are hard constraints.

For activity i followed by k, the arrival function is T_ik(t) from the supplied directed travel oracle. Service starts in the union of that activity's windows, after arrival. Departure is service_start + service_duration. Precedence edges must be respected. Load on every resource dimension stays between zero and vehicle capacity, including initially onboard loads. Fuel remains above reserve through travel, waiting, service and return. Passenger mixing is evaluated on simultaneous onboard load, rather than on everyone who ever used the route.

Generic multi-activity jobs remain atomic on one vehicle. Transfers are outside the model. The paired maximum ride clock covers pickup departure through drop service start. Refuelling restores a full tank and station candidates are bounded; shared pump occupancy is outside the model.

## Exact restricted backend

For small homogeneous static delivery instances, define D(S,j) as the cheapest depot-to-j path visiting exactly subset S. Arc cost includes weighted distance and static driving time; destination service contributes its weighted duration. The recurrence is:

D(S,j) = service_cost(j) + min over i in S without j of [D(S without j,i) + arc_cost(i,j)].

A complete subset route adds its return arc and fixed vehicle cost. For each capacity-feasible subset S, C(S) is its cheapest tour. A second dynamic program partitions all jobs into at most the available number of vehicles:

F(k,S) = min over nonempty U subset S of [F(k-1,S without U) + C(U)].

A least-bit symmetry rule removes duplicate partition orderings. The engine reconstructs each selected tour and replays it with the rich scheduler and independent verifier.

Applicability is conservative: at most 12 jobs for the fleet partition case, or 16 for a single vehicle; homogeneous static delivery resources; all relevant arcs finite; no fuel, conditions, accepted prefixes or passenger mixing; a conservative upper bound establishes that time and route-distance limits cannot bind. An exact label is issued only after these guards pass and full coverage is found. Otherwise the general heuristic handles the instance without an optimality claim. Directed, nonmetric arc costs and multiple capacity dimensions are allowed. Independent exhaustive permutation/partition tests check the recurrence on small directed instances.

The recurrence follows established subset dynamic programming, including Held and Karp's [A Dynamic Programming Approach to Sequencing Problems](https://doi.org/10.1137/0110015). The implementation and restrictive certificate guards are local code; the original paper is not redistributed.

A second backend enumerates every ordered subset for at most nine atomic single-place visit/delivery jobs and sixteen labelled vehicles, then solves a vehicle-indexed subset partition. It accepts heterogeneous depots/capacities, disjoint windows and passenger eligibility when there is no fuel, dynamic travel, route-duration limit or duration objective. Static earliest service is sufficient for feasibility in that domain. Its termination label is `exact_windowed_enumeration`; the homogeneous subset label is `exact_subset_dp`. Separate full-permutation and vehicle-assignment tests provide independent reference optima. Both certificates use finite `f64` arithmetic and the declared feasibility tolerance; see ENGINE_REVIEW.md for the numerical qualification and pruning arguments.

## Rich heuristic search

Rich feasibility is evaluated by a bounded-label scheduler, retaining alternative windows, places, departure times and fuel detours. Its failure is not a mathematical infeasibility certificate. Construction uses several orderings and insertion variants. Regret compares distinct vehicles, and unsuccessful shortlists can expand.

Depth-two whole-job ejection moves create a transactional chain: insert an omitted root, move blocking jobs, and commit only if every displaced job is reinserted and the objective tuple improves. Failed chains restore all touched routes. Required and accepted work is protected.

Adaptive ruin is bounded on large instances and can target the neighborhoods of omitted jobs. Repair focuses on the newly removed jobs and a bounded neighborhood, avoiding a full retry of thousands of known-omitted requests on every small move. Parallel workers explore construction variants. Feasible fragments may be recombined across disconnected job-vehicle eligibility components because no job, vehicle or modeled shared resource crosses those components. The final verifier remains authoritative.

For static atomic deliveries, a specialized granular descent explores relocation, exchange, directed reversal, and tail exchange using compact sequences. Static time windows, heterogeneous endpoints and compatibility are retained. Its earliest forward timing can reject an improvement that a delayed departure would permit. It verifies resource limits and directed travel costs, then transactionally replays changed routes and requires a strict improvement in actual replayed cost. Neighbor candidate storage is O(n * 32); above 2,000 jobs candidate construction uses spatial/order projections rather than storing a new dense distance matrix. This restricts the neighborhood and does not certify an optimum.

Research context: [Slack Induction by String Removals](https://pubsonline.informs.org/doi/10.1287/trsc.2019.0914) motivates bounded local removal and restoration; our code is not a full implementation of that paper. [Vidal's HGS/SWAP* work](https://arxiv.org/abs/2012.10384) motivates strong inter-route neighborhoods and diversity; v3 does not implement a genetic population or the full SWAP* algorithm. [Dynamic HGS research](https://arxiv.org/abs/2307.11800) provides a comparison point for rolling decisions and future-arrival considerations; a stochastic look-ahead policy is not yet implemented here.

## Rolling operational state

At decision time tau, the input provides actual vehicle position/availability, fuel, distance/stops already consumed, previously visited locations, job-level onboard quantities and completed activity records. Original activity definitions are retained. Completed activities are facts and never rescheduled against updated traffic.

For a carried job, initial residual load equals observed remaining load, its remaining activities are pinned to the observed vehicle, and the job becomes required. If its pickup actually departed at t_pick and has maximum ride time R, the remaining drop's latest service start is clamped to t_pick + R. The remaining single drop no longer uses a newly created pickup clock.

Remaining distance and stop budgets subtract consumed quantities. The duration budget accounts for actual route start and elapsed time. Distinct-place checks use the union of historical and future locations. Live departure is fixed to the observed availability boundary so waiting cannot disappear from fuel or duration accounting. Depot-only cargo cannot be assigned to a departed vehicle: a vehicle loading-policy flag and explicit onboard flag avoid constructing a J-by-V set of vehicle ID strings.

Each locked prefix fixes activity IDs, vehicle and chosen place. It does not freeze a road path or ETA. Every search neighborhood obeys those locks. An infeasible mandatory prefix can reject a planning request; an omitted required onboard job can appear only in a non-dispatchable diagnostic plan. Cargo and passengers never transfer implicitly.

A standalone replan request is an authoritative full snapshot. The persistent session adds revision checks, bounded SHA-256 event deduplication, monotone observation time, and retained execution/commitment facts. Rejected events do not replace its incumbent. Cross-process publication requires the owning application to compare revisions atomically.

The existing snapshot model uses activity/refuelling decision boundaries. It does not infer partial service or refuelling progress from a GPS point. A caller handling mid-road positions supplies a suitable virtual travel node and actual state. A new current matrix/condition snapshot can change future paths/costs without rewriting history. All onboard observations must be available exactly at `now_s`; a future loaded availability could otherwise skip waiting/fuel.

Live results record preparation, solver-call, additional replay, audit and total in-library times; external process wall additionally includes JSON I/O. A failed consistent session update marks the retained old plan stale. JSON parsing enables round-trip accurate `f64` conversion so fractional pickup clocks and derived deadlines survive serialization without changing the residual model. The regression test preserves strict residual equality; it does not widen constraint tolerances.

## Complexity and limits

Subset exact search is exponential and intentionally small. General routing remains heuristic. Search budgets bound cooperative search, while parsing, preparation, final replay and output introduce additional wall time. External process supervision supplies a hard deadline. JSONL commands execute sequentially; event coalescing and preemption of a long solve are hosting responsibilities.

Dense input matrices still require quadratic storage. The synthetic Euclidean oracle is only a benchmark model. Supplied traffic/weather factors use FIFO arc integration; a closure waits out the affected traversal at its origin and does not compute a different road-graph path. Different real road paths must be supplied by a travel provider or future road backend. Weather effects need measured calibration; coefficients in generated fixtures are synthetic.

Driver breaks/duty rules, electric state-of-charge, shared charging/pump queues, inter-vehicle transfers, robust probability guarantees and future-demand prediction are not implemented. Tests and replay evidence establish behavior on exercised inputs, not acceptance for every operational workload.

