# Own two-parent route-column complementarity census

Status: source-only pre-cost protocol. No diagnostic, test, helper, replay or
solver is authorized by this document. Root reviews these sources before a
separate GO outside the dynamic measurement hold. The earlier finite oracle,
its tests/protocol and root's ORACLE-RESULT remain frozen.

## Fixed population and provenance

Use exactly the six saved own solutions bound in CENSUS-INPUTS.json: baseline
440950f1 and own first-improving candidate da17880a, seed42, from complete suites
r5-road-first01-1, -2 and -3, respectively the400,600 and1000-customer Loggi
models. Pair only the two own solutions of the same byte-identical original
input. The manifest pins all18 input/solution/result files. It is an inventory
of saved files, not a new run. No comparator route, plan or value is an algorithm
input. Do not add another suite, seed or selected subset after observing a result.

Require both saved result records to identify the declared own binaries,
profile original, seed42, the expected input and solution hashes, complete
validated ranking-eligible outcomes, and the full original customer/fleet
counts. Recheck every file hash after processing, including on failure. Root
must freeze the diagnostic source and unchanged replay files before execution.

## Independent feasibility and arithmetic

The independent diagnostic accepts only the actual homogeneous static
depot-delivery model: one delivery/place per customer, integral nonnegative
resource demands, identical capacity/depot/shift vehicles, no conditional,
passenger, operational, fuel, compatibility or other extra constraints, zero
service and windows covering the full shift. Reject unrecognized physical
fields. Require a complete nonnegative integer distance matrix, finite static
durations, integer distance/fixed weights, zero duration/fuel weights and a
maximum complete-fleet objective bound below2^53. Check the conservative
all-orders duration bound against the unchanged original shift. No distances,
durations, demands, capacities or windows are rounded, projected or replaced.

Validate each original parent independently from its stop orders: exact full
customer coverage, no repeated route/vehicle/customer, route loads, fleet
count, directed matrix distance, integer weighted cost and published totals.
Then run the unchanged frozen rich_check/rich_replay as a secondary schedule
check. Reconstruct the selected own routes on homogeneous vehicle slots,
preserving their original stop orders and visit schedules. Independently
validate the reconstructed full cover and costs, then run the same secondary
replay. Do not invoke a native solver or generate new route orders.

## Exact two-parent reduction

For complete partitions A and B, every job belongs to exactly one A-route and
one B-route. Give each route occurrence a binary selection variable. A job's
exact-cover constraint is therefore `x_A + x_B = 1`. Make a bipartite graph with
route occurrences as vertices and a job's two routes joined by an edge. In a
connected component, adjacent variables are complements. Connectivity and
bipartiteness force all A variables to agree and all B variables to be their
complements. Thus each component has exactly two choices: all its A routes or
all its B routes. Either side covers exactly the same component job union.
Every retained-column exact cover is a choice of one side in each component,
and every such choice is a cover. Parallel job edges do not affect the proof.

If two columns have identical customer sets, replace either by the cheaper
original order, breaking ties deterministically. Homogeneous vehicles and the
all-orders clock certificate make their other feasibility conditions identical;
both use one vehicle. This preserves the optimum. An identical A/B route set
is an isolated one-A/one-B component, so this deduplication neither connects
components nor introduces a third choice. Report ordering gains from this
replacement separately from gains requiring component assignment switches.

For components t, side costs c(t,s) and route counts r(t,s), use the exact DP

    D(0,0)=0
    D(t+1,k+r(t,s)) = min(D(t+1,k+r(t,s)), D(t,k)+c(t,s)).

Discard states exceeding the unchanged available fleet. Take the minimum final
state over k<=fleet and retain side backpointers. Both original parents are
feasible, so a final state exists. This is exact over all and only retained
columns from these two parents. Graph construction and traversal are linear
in jobs/routes; sorting canonical witness IDs adds O(jobs*log(jobs)) work.
The DP uses O(components*fleet) time and stored backpointers; no exponential search
over the full400--1000-customer union is needed. This reduction does not extend
unchanged to three or more complete parents.

## Report and decision fixed before execution

Report all three cases, both original costs/counts, same-job-set replacement
costs, unique column counts, every component's job/route cardinalities and
side costs, fleet DP states, chosen sides, exact optimum and reconstructed
full route witnesses. Compute gains against the best own parent and against
the best same-set-replaced parent. Report structural coverage of a hypothetical
`|U|<=64`, at-most-eight selected nonempty routes operator in each direction,
including whether the candidate side fits those selected slots. These are
descriptive flags; they do not freeze implementation guards or justify tuning
them after this census. Full DP switches may trade route counts across several
components and need not fit a single bounded operator call.

Independently test the component DP against exhaustive subsets of tiny retained
column families, including duplicate sets with different order costs, multiple
components, cross-component fleet tradeoffs, a connected no-mix case, and
infeasible route-count limits. Test malformed coverage and unsupported models.
Do not mirror the DP recurrence as its only test.

Preserve the first failure with partial completed-case results and pre/post
hashes. No retry or alternative selection is automatic. If every exact optimum
equals the best own parent, record negative occurrence evidence for this fixed
offline population and stop before native integration. Any positive result is
offline complementarity between two terminal own solutions. It does not show
that a running population discarded those columns before fitness deduplication,
that bounded operators can recover all the gain, or that an archive wins after
paying its CPU cost. Actual pre-dedup occurrence, native CPU and road quality
each require separate evidence and authorization. No superiority claim follows.
