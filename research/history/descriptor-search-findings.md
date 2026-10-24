# What the FILO2 map changed, and what seed68 disproved

Reviewed 2026-10-18 against the pinned upstream checkout
`17b8f844b4779832d673b59d6ba28aedee1cba52`. The
[full FILO2 execution and mathematics map](filo2-audit-2026-10-18/README.md)
remains the source reference. The new
six-outcome screen (`../../results/competition-round5/tour-search/route-descriptor-ghent2-68/summary.json`)
tests a concrete response to that map, not a claim that a heap is a new
optimization algorithm.

The opt-in descriptor controller adds a changed-adjacency frontier, crosses
the previous education owner mask, caches improving and nonimproving family
results, refreshes dependency changes, and re-educates after repaired chain
improvements. Its Rust tests pass, but equal-budget cold route quality gets
worse at both 5k and 10k. It is not promoted. Detailed costs, violations,
resources and work counts are in RESULTS (`../../engines/tour-search/verification/RESULTS.md`).

## A shared heap does not mean shared computation

| Mechanism | FILO2 | Current descriptor experiment |
| --- | --- | --- |
| Cache item | One primitive operator applied to nominated endpoints | Best result of an aggregate move-family search |
| Evaluation | Cheap endpoint arc terms for ordinary short moves | SWAP* insertion queries, tail orientations, or repeated block scans |
| Cost dependency | Local adjacency for applicable primitive operators | Whole-route owner/version stamps for every family |
| Feasibility | Rechecked against current state before execution | Checked family builders and original affected-route replay |
| Lifetime | Heap reset per operator application; affected descriptors updated within it | Registry reset per bounded education call |
| Control | Operator tiers; earlier tier restarts after chain improvement | Bounded education/chain closure then another proposal |

FILO2's OneOneExchange (`../../third_party/filo2/localsearch/OneOneExchange.hpp`)
stores endpoint terms and marks local affected incidence.
AbstractOperator (`../../third_party/filo2/localsearch/AbstractOperator.hpp`)
initializes negative primitive deltas before checking current capacity.
This does not mean every FILO2 operator has identical dependencies.

Our descriptor evaluation (`../../engines/tour-search/src/route_descent/descriptor.rs`)
calls SWAP*, eight tail variants and five short-block scans. Each block
scan itself loops over lengths and orientations in
route_descent (`../../engines/tour-search/src/route_descent.rs`).
After either whole-route version changes, the family cache refreshes even
when many local arc terms stayed unchanged. This is safe, but potentially
more expensive than primitive delta reuse.

In seed68, 11.07M/10.84M stale refreshes account for 57.47%/58.11% of family
evaluations. The candidate completes 2760/2608 basins versus the parent's
4319/4352. Neither count measures phase time or proves the cause of the
quality loss. Candidate nomination, move order, closure, caps and trajectory
also differ in this bundled experiment.

## The mathematical dependency to exploit

For a customer i on `(a,i,b)` relocated into gap `(p,j)` on a distinct route,

```text
delta = c(a,b) - c(a,i) - c(i,b)
      + c(p,i) + c(i,j) - c(p,j).
```

For fixed costs this expression depends on the listed endpoint arcs. Route
load can change without changing the cost delta; capacity must still be
rechecked before execution. A primitive cache can therefore separate local
cost dependencies from current feasibility. Same-route overlaps, changed
ownership and boundary cases still require explicit legality handling.

SWAP* is different: removing each customer and choosing its best reinsertion
gap on the other route depends on gaps throughout that route. Local endpoint
stamps alone cannot certify its cached best gap. Keep conservative route
dependencies there unless a separate exact insertion structure proves more.

The next proposed experiment is a fixed-work primitive-delta comparison,
before another cold quality profile. Freeze the same route states, root/edge
registry and placement shapes; require identical selected deltas, ties,
routes and cost over 32 accepted moves or identical exhaustion. Compare
setup, kernel and common final replay across three paired 5k/10k fixtures.
Count arc computations, family refreshes, feasibility rechecks and phase
time. This experiment is not implemented or measured by this report.

## Rich constraints change the required state

The capacity-only benchmark rejects passenger and live constraints before
projection. Those checks are not the reason it loses to FILO2. The current
rich implementation and missing contracts are mapped separately in
[rich-constraint-search-map](../rich-constraint-search-map.md).

Male/female vehicle whitelists, job/vehicle restrictions and skills can
filter assignments cheaply. Flexible no-mixed buses instead require
simultaneous occupancy checks. `M+, M-, F+, F-` may be legal on one flexible
bus; `M+, F+, M-, F-` is illegal. A route-wide gender mask would reject the
legal sequence. General freight conflicts, compartments and route-wide
cargo no-mix policies are not implemented in the current schema.

For signed pickup/drop loads, a segment summary per resource can retain
`(delta, minPrefix, maxPrefix)` and compose two segments by

```text
delta_AB = delta_A + delta_B
min_AB = min(min_A, delta_A + min_B)
max_AB = max(max_A, delta_A + max_B).
```

Check the result against the actual initial onboard load and vehicle
capacity. This does not replace per-job precedence, ownership and load
checks: one job cannot deliver another job's load. Passenger mixing requires
boundary-state information beyond these independent aggregate extrema.

Multiple windows, chosen places, departure-dependent traffic/weather, fuel
and ride limits require scheduling labels or transfer functions. Live
reoptimization additionally preserves actual onboard owners and commitments
in v3. Cache validity must include policy, conditions and vehicle-state
revisions as well as route state. Full current scheduling remains the
admission authority; these summaries are possible accelerators, not an
implemented general fast rich kernel or evidence of 10k live vehicles.
