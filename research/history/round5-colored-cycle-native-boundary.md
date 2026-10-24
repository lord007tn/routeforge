# Bounded exchange integration: native boundary review

2026-10-17. Source review and design decision only. No native adapter, profile
extraction, build, test or optimizer run is asserted by this document. The
current frozen v4 quality campaign must finish before choosing its native base.
The pure graph and insertion components retain their separate evidence.

## Chosen policy boundary

The next native proposal should retain the selected base's ordinary cycle call
and try the bounded free-insertion graph only when that original call returns
false and the original deadline has not expired. Keep the existing call
frequency, seed, ordinary education, RNG and outer acceptance statements.

This ordering matters: the old cycle obtains third-route targets from the
second outgoing job's neighborhood. A graph built from four routes near the
root does not contain every old candidate. Graph optimality within its supplied
vertices cannot justify removing those old candidates. Even the chosen ordering
does not prove equal-budget search dominance: extra unsuccessful scans consume
time and can change subsequent trajectories.

The source call sites are `baselines/baseline-release-4409/source/src/
localized_cvrp.rs:1142` and `results/competition-round5/large-global-order/
convergent-education-finite01/package/src/localized_cvrp.rs:1162`.

## Reuse exact arithmetic without importing a search policy

The v4 `large_global_order_adapter.rs` already supplies `go_integer` at186,
`GlobalOrderV1::certify` at248 and `arc` at324. Its certificate proves the
integer load/objective bounds and native/Network arc agreement required by the
pure integer replacement weights. Ordinary `integer_geometry` alone is
insufficient: it does not certify the objective multiplier or demand values.

Baseline4409 has no global-order module. If it is the chosen base, extract the
mathematical certificate and arc verification into one private shared module.
Do not import ring retention, OX, geographic ordering or extra education merely
to obtain this certificate. For a v4 base, wrappers must preserve the original
global controller's polling/counter behavior. The extraction needs its own
equivalence tests; a textually similar new certificate is not that proof.

Cache the immutable problem certificate once per search. Revalidating all N
jobs for every small proposal would defeat the intended bounded operation.
Its one-time cost still belongs inside the existing solve budget.

## Avoid full-fleet replay per proposal

Existing `GlobalOrderV1::replay` at342 scans complete coverage and constructs
fleet-wide route/load/cost/owner/position arrays. `GlobalOrderPhysical::capture`
at39 clones the full physical search. These are appropriate to the existing
whole-assignment transaction; neither is a bounded cycle transaction.

Prepare at most five changed route orders and640 jobs privately. Reconstruct
each winner by deleting its outgoing job and inserting its incoming job at
the witnessed shortened-route gap. Check the affected multiset, full loads,
integer costs, native `route_cost` words and canonical `schedule` result for
each actual physical vehicle. Validate the chosen cycle's summed W against
the difference of those complete affected costs. No full-problem dense matrix
or second global pending backup is needed.

There are no route-version fields in the current localized search. This is a
synchronous private call. Before installation compare the captured affected
orders, each affected job's owner/position and affected load/cost words.
Do not claim stale-version protection. A later asynchronous proposal API
would require an explicit revision protocol covering every mutation path.

## Preserve the iteration journal

Original `remember`/`refresh`/`rollback` are at baseline194/200/213. A route
already saved by ruin/repair must retain its iteration-start snapshot. Replacing
that snapshot with a per-exchange route would make outer rejection restore
the wrong solution.

Prepare route vectors, any newly needed journal entries and activation capacity
before the final deadline poll. Publication then completes without callbacks,
polls or observers between route assignments and refreshes. It changes only
selected routes/loads/costs, their jobs' owner/position entries, total cost,
the existing saved/snapshot journal, boundary activation and explicitly scoped
move counters. Keep the original protected-best update and commit/rollback
order in the caller. A pending v4 whole-assignment transaction retains its own
existing backup and rollback semantics.

No callback may observe transient duplicate ownership while several routes
are being installed. Allocation failure or a panic is not an established
recoverable transaction guarantee; tests must state the actual boundary.

## Deadline, refusal and model boundaries

Distinguish applied, no move, ineligible, expired and inconsistent-state
outcomes. Ordinary ineligibility/no-cycle leaves the old policy result intact.
Expiry stops new work. Physical/cache disagreement must refuse this kernel and
preserve the public incumbent, not continue algebra on disagreeing state.

Poll during selection, native arc requests, private materialization and
canonical scheduling, and immediately before publication. The unchanged pure
DFS has at most2713 states and no internal deadline callback; check before and
after it. Physical publication is also non-interruptible. These bounded pieces
are not a hard end-to-end clock guarantee and consume the existing budget.

The native certificate remains restricted to static homogeneous rounded
Euclidean deliveries with certified integer values and nonbinding temporal
bounds. It does not admit traffic/weather, fuel, passenger policies, skills,
pickup precedence, onboard work or commitments. Preserve other guarded solver
paths and canonical verification for those models. A directed pure planner
does not expand the native model's support.

## Required integration evidence

Before a quality comparison, bind the actual source/artifact closure and verify:

- Literal deletion/all-gap agreement for2–5 changed routes, singleton and
  shared-location cases, and all four capacity dimensions.
- Exact state retention on every detected expiry/refusal, affected-route
  footprint, corrupt/stale metadata refusal and complete canonical replay.
- Already-saved routes after ruin/repair, multiple exchanges before outer
  rejection, and v4 pending-global rollback when that is the selected base.
- Certificate/arc extraction equivalence, legacy-positive examples retained
  by the original-first call order, and actual native free-gap move occurrence.
- A fresh ordinary artifact and the same CPU/time-budget quality protocol.

These are obligations. The current15-test graph pass proves only its bounded
signed-graph contract; it is not an engine quality or scaling result.
