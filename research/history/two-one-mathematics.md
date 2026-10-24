# One operator phase: cost, dependencies and what its result can prove

This is the premeasurement mathematical contract for the test-only
compact two-for-one experiment (`../../engines/tour-search/verification/two-one-protocol.md`).
It follows the measured loss of the generic incidence index. It is not a new
quality or speed result. The equations are derived from the route change;
the [FILO2 map](filo2-audit-2026-10-18/algorithm-map-followup.md) identifies the
corresponding upstream source and broader controller differences.

For distinct physical owners, exchange `(u,i)` from `(...,a,u,i,b,...)` with
`v` from `(...,p,v,j,...)`, preserving the consecutive pair's direction.
The internal arc `(u,i)` cancels. Hence

```text
delta(i,j) = [-c(a,u)-c(i,b)] + [-c(p,v)-c(v,j)]
           + c(a,v)+c(v,b)+c(p,u)+c(i,j).
```

The first bracket is a partial cost for endpoint `i`; the second is one for
endpoint `j`. A fixed nominated edge supplies `c(i,j)`. For symmetric travel
the opposite descriptor direction can reuse that edge cost. Both endpoint
partials can be shared across all incident candidate edges, rather than
independently resolving dozens of generic shapes for every edge.

Current capacity is a different predicate:

```text
L_A - q_u - q_i + q_v <= Q
L_B - q_v + q_u + q_i <= Q.
```

Because this profile has complete positive-demand depot deliveries and
feasible initial rows, route total load bounds imply the vehicle's delivery
prefix capacity bounds. This shortcut does not extend to pickup/drop jobs or
arbitrary observed onboard state. Source/target owners must be distinct,
`u,i,v` must be actual customers, and the pair must exist contiguously.
A route-end boundary is owner-specific, even though its travel location is
the common depot. A depot boundary cannot be moved as if it were a customer.

## Why a small affected set is sufficient for these costs

Endpoint facts are its current owner, predecessor, predecessor's predecessor,
successor and corresponding removed-arc terms. Let `C` contain every customer
whose predecessor, successor or physical owner changed in a checked edit.
It includes moved customers even when their internal string arcs survive.

If an endpoint's owner, predecessor or successor changes, it belongs to `C`.
If only its predecessor's predecessor changes, its old/current predecessor
belongs to `C`; that endpoint is an old or new successor of a member of `C`.
Thus candidate endpoint refreshes are covered by

```text
C union oldSuccessor(C) union newSuccessor(C).
```

Refresh owner-specific route-end facts for both edited owners separately.
A fixed reverse endpoint-to-slot index then identifies every possibly changed
descriptor. This also covers absent, same-owner and nonimproving descriptors;
they cannot be discarded permanently. The prototype still constructs and
maintains physical route state and checks complete transactions. No constant
time bound is claimed for the whole accepted edit or end-to-end solver.

Route loads can change without changing any of these cost facts. Negative
but infeasible entries therefore keep links to both current physical owners.
After an owner load changes, wake its blocked entries before selecting another
minimum. Recheck current structure/owners/capacity on selection and materialize
current positions and versions only for a transaction that may be applied.
Cached integer vector positions cannot survive arbitrary route insertions.

After dirty-cost refresh and blocked wakeup, the desired invariant is

```text
chosen(S) = argmin (delta_d(S), original_slot_d)
            over current structurally valid, capacity-feasible d with delta_d<0.
```

The claim is relative to this fixed sparse registry only. Exact equality of
every chosen slot, physical prefix, final state and stop condition against the
independent full-row oracle is a prerequisite, not a speed measurement.
The external Python checker separately reconstructs the exchange, computes
the best feasible nominated delta and tie, checks integer rounded distances
and replays the original canonical constraints at every real-data prefix.

## Why the direct scan remains the primary comparator

A heap can avoid rescanning unchanged edges after accepted moves, but its
initialization and updates are not free. A capacity-first direct scan shares
the same endpoint partials and can be cheaper when there are few feasible
improvements. The registration retains both active and drained frontiers,
charges setup in every arm, and distinguishes their performance gates before
timing. A long synthetic sequence of independent barrier exchanges tests
amortization; it cannot replace a real
search benefit or estimate how frequently such chains occur in production.

Even a component pass would only motivate a new operator-tier controller.
Running one operator to closure changes the move order compared with choosing
globally across 44 shapes. Activation, ruin/recreation, basin acceptance and
ejection repair still determine the overall trajectory. A later cold comparison
must measure route quality against the actual parent and FILO2 under identical
complete CPU/wall budgets. No component timing establishes that result.

Passenger eligibility, simultaneous occupancy, route-wide cargo conflicts,
precedence, ride clocks, fuel, time-dependent travel and commitments remain
separate state. Their [constraint map](filo2-audit-2026-10-18/constraint-map-followup.md)
prevents this capacity-only cache from being treated as a rich feasibility
certificate.
