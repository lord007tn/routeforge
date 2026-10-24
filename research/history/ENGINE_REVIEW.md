# Engine correctness review

Reviewed `engines/routeforge-v3/src/exact.rs`, `granular.rs`, the eligibility-component recombination in `solver.rs`, and their interaction with the residual planning model. This is a source audit plus independent finite-instance tests, not a proof of global optimality for the rich heuristic engine.

## Findings and limits

No critical mathematical pruning or plan-publication defect was found in the reviewed accepted profiles. The following qualifications remain important:

1. **Certificates are computational and profile-specific.** Both exact backends use finite `f64` arithmetic and the model's feasibility tolerance. They perform exhaustive combinatorial optimization over their accepted profile; this is not an independently checkable rational/integer lower-bound certificate. Near-tied floating-point objectives can depend on accumulation order. Describe the result with this numerical qualification rather than claiming a machine-checked theorem over arbitrary real-valued inputs.
2. **The configured search budget is not a hard process deadline.** The homogeneous subset DP has no periodic clock check, the tiny windowed backend checks its enumeration clock every 256 visited nodes, and subset partitioning/final replay are additional work. Their small profile caps bound practical work, but external cancellation remains necessary for a strict end-to-end SLA. An exact result is labelled exact only after enumeration finishes; a timed-out windowed enumeration returns to the heuristic backend without a certificate.
3. **Conservative granular timing can miss improvements.** Its earliest forward schedule includes waiting from `shift.start_s`; the rich scheduler may legally depart later and find a shorter route duration. This can reject a valid duration-limited candidate or mis-rank candidates. It does not publish that surrogate as final truth: every changed route is rescheduled, and an independently recomputed actual-cost floor prevents a worse incumbent from being committed.
4. **Granular descent is a restricted neighborhood.** Neighbors are attached to already assigned jobs, so it does not directly open a previously empty vehicle or assign an omitted job. Required jobs are conserved by its moves; ownership of onboard work comes from the residual model's singleton allowed-vehicle restriction. General construction/repair remains responsible for coverage and empty-vehicle activation.
5. **Input-state assumptions are explicit.** `granular::improve` receives valid, full-fleet-indexed incumbent routes from the solver; it is not itself a validator for arbitrary externally fabricated route arrays. Warm hints are rescheduled before entering it. Final whole-solution verification remains mandatory.

An older test expecting every binding-window input to be rejected by `exact::solve_if_supported` became stale when the tiny heterogeneous windowed backend was introduced. Root was notified: guards should be tested against genuinely unsupported duration objectives/route-duration limits, not against features the new backend deliberately supports.

## Homogeneous subset DP

The accepted domain is atomic, single-place, static deliveries; all jobs are compatible with all vehicles, and vehicle capacity, endpoints, shifts and route limits agree. Fuel, traffic/weather conditions, locked prefixes, passenger nonmixing and historical places are excluded. A customer window must cover the complete vehicle shift.

For each subset and final job, Held-Karp-style DP minimizes additive weighted travel plus service duration. A single label per `(subset, last)` is justified here because the conservative upper bounds `max_arc_duration * (n + 1) + total_service` and `max_arc_distance * (n + 1)` establish that time/distance limits cannot make a more expensive label necessary. Capacity and stop limits depend only on the subset. Nonnegative initial demands make capacity infeasibility monotone under adding jobs.

The vehicle partition DP considers all nonempty feasible subsets. Requiring a subset to contain the remaining mask's least significant bit removes symmetry between identical vehicles; it does not remove a labelled heterogeneous assignment because those are excluded from this backend. The best number of used vehicles is selected, and every reconstructed route is replayed before whole-solution verification. Complete coverage means priority/required-job tradeoffs are irrelevant to this certificate.

## Tiny heterogeneous windowed enumeration

The accepted domain is at most nine atomic single-place delivery/visit jobs and sixteen vehicles. Travel is static, no vehicle has fuel or a route-duration limit, and duration carries no objective weight. Locked prefixes, historical places, alternative places and ride clocks are excluded.

For each labelled vehicle the recursion enumerates every ordered subset. Its only pruning is justified by nonnegative travel/service/demand or explicit compatibility: cumulative distance, cumulative initial load, stop count, distinct places, shift completion and fixed passenger-group compatibility. For a fixed sequence, serving as early as possible is sufficient for static time-window feasibility because waiting is permitted and no duration/ride/fuel side constraint is active. Disjoint windows choose the earliest attainable service across all windows.

The subsequent vehicle-indexed subset DP considers every assignment, including unused vehicles. There is no homogeneous-vehicle symmetry shortcut in this backend. Distance plus the global per-used-vehicle charge is additive; earliest timing does not affect that objective. `fixed_start` is a boolean fixing departure at the residual vehicle's `shift.start_s`, which is exactly the enumeration start. Dynamic residual construction updates that start time and remaining route budgets before solving.

## Granular descent and dynamic state

Compact metrics compute actual vehicle endpoints, directed static travel, eligibility, cumulative initial delivery load, time windows, service, shift completion, maximum stops/distance/duration, historical distinct places and initial passenger groups. They do not assume identical depot indices or symmetric road costs. All moves conserve complete single-activity jobs; inter-route moves call compatibility against their new vehicle.

The compact objective is a search surrogate whenever departure optimization changes waiting. Changed routes are replayed transactionally through the rich scheduler; any failed route aborts the whole proposal. Only a strict improvement in actual replayed incumbent cost is published. Fuel, dynamic road conditions and locked prefixes make this module return without changing routes.

For live plans, onboard jobs must be required and have exactly one owner, as enforced by input validation. Departed vehicles cannot acquire new depot-loaded goods because `depot_loading_allowed` and `already_onboard` participate in compatibility. Residual construction subtracts consumed stop/distance/duration budgets and carries historical places. These protections are therefore retained by granular moves rather than inferred from old plan timestamps.

## Eligibility-component recombination

Connect vehicles whenever any single job is eligible for both; each job belongs to the connected component containing its eligible vehicles. A route cannot contain a job from a different component. In the current model every hard constraint is local to one vehicle/job: resources are per-vehicle capacities, station opening/access conditions are exogenous, and there is no shared station stock, charging queue, fleet-wide driver pool or global emission budget.

Consequently feasible fragments from different workers can be combined independently. Missing-required count, unassigned-priority sum, unassigned count and route cost are additive component quantities. Minimizing that tuple lexicographically within each independent component minimizes their sum over the Cartesian product of retained worker fragments. Jobs with no eligible vehicle remain unassigned once. Whole-solution verification checks the reconstructed aggregate.

**This proof must be revisited if any fleet-wide coupling is introduced**, such as limited shared refuelling slots, charger occupancy, transfers between vehicles, global stock or a fleet-wide resource budget. A shared station identifier alone does not create coupling because the present model has no shared station-capacity constraint.

The later guarded default implementation in `src/decomposition.rs` uses that same exact partition to solve components, rather than only recombining complete-worker fragments. It requires at least two configured workers, 2–128 nonempty components, at least 32 jobs in each component, and a minimum 10 ms component slice. Dense matrices above 2,000 global locations are excluded, and an estimate of simultaneous copies of dominant travel/location-name data must not exceed 512 MiB. This is a shared-data copying guard, not a total-RSS guarantee: route/search state, allocator overhead and other model fields consume additional memory. Too many tiny fixed-owner components fall back to the ordinary engine before cloning subproblems.

Global travel/location indices remain unchanged. Every job/place/station vehicle-ID restriction is filtered to its component, while vehicle locks, owner restrictions and required IDs retain their meanings. A viable rescheduled incumbent is split by its current IDs and indices into warm hints; the aggregate is independently replayed against the original problem. It replaces that viable global floor only on a strict lexicographic improvement. A guard, extraction, child-solve or replay failure falls back to ordinary global search with the remaining deadline and original floor intact.

Worker count is bounded by component count. Component slices divide remaining wall time by `ceil(components / workers)`, preventing a nondivisible final wave from receiving a full additional wall budget; each queued component also caps its slice to the global remaining deadline. Post-scheduling replay/serialization overhead remains subject to the same soft-budget qualification as the rest of the engine.

## Independent test evidence

`tests/audit_exact.rs` implements a separate full-permutation/labelled-vehicle-assignment oracle, without calling the production scheduler, travel oracle or subset recurrence for reference costs. Thirty-two directed heterogeneous cases vary capacities, opposite endpoints, eligibility, stop/place/distance limits, service durations and disjoint windows. Certified solutions match the independently enumerated optimum, and duration-limit/duration-objective guards are tested separately. Both audit tests pass.

Existing `tests/exact.rs` separately checks the homogeneous weighted-distance/duration, multidimensional-capacity recurrence against exhaustive permutation/route-boundary enumeration. `solver.rs` has a component test combining two complementary feasible worker fragments, and `tests/search_v3.rs` checks stable-ID warm hints, whole-job salvage, priority-safe ejection and mandatory work.

`tests/decomposition.rs` adds four integration regressions: foreign job/place/station IDs are removed correctly while interleaved global job indices are restored; reversed job/vehicle ordering, fixed prefixes and changed travel preserve a valid warm floor; ineligible jobs remain explicit outside the solved components; and a single eligible bridge job correctly prevents an invalid split. All four pass. The integrated source also passes Clippy across all targets with warnings denied.

The no-op ALNS follow-up avoids repeated cloning when all work is assigned and protected. It retains bounded legal within-route descent, skips locked-prefix positions, and returns empty problems without ruin iterations. Dedicated regressions check fully locked required work, a required-but-unlocked route that still improves, and an empty workload.

The timed integrated search candidate is identified by executable SHA256 `240f1b65c8dd1eed3baa1dd9add6fa63612078f38ecc5d5431d086a74fbebe7e`; its 87-test check receipt is preserved in `results/release/search-release-240f1b65/`. The packaged executable `8d6c6a96b115da137a446690fd0b937e02f0f664ef53367f86f2d45242bf652f` additionally fixes accepted-location identity across session events. `results/release/checks.txt` now records 89 passing Rust tests, 12 passing Python tests, and all-target Clippy with warnings denied. These validate implementation behavior; route-quality and live-scale claims retain the separate timed binaries' actual identities.

The session follow-up records each pending commitment's selected location ID rather than trusting its array index across full model replacements. It checks this identity before consuming completed commitments and also requires completion at the accepted place index. Two new regressions reproduce substitution after initialization/replanning and during completion. Future time windows and travel forecasts remain mutable. The actual JSONL demonstration separately exercises initialization, observed-state replanning, duplicate detection, substitution rejection and a current snapshot.
