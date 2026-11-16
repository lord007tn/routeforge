# Dirty-incidence cache: repeated fixed-work component registration

Registered before execution, 2026-10-18. This test-only prototype follows the
retained adverse primitive-cache diagnostic. The hypothesis is that updating
only affected block descriptors can remove repeated full primitive resolution
while preserving the exact selected moves. Beating an exhaustive oracle alone
is insufficient: the comparator is the existing grouped implementation.
No production mode or cold route-quality claim is introduced.

## Frozen constructor inputs and work

Use the fresh archive
`results/competition-round5/tour-search/incidence-cache-ghent2-01`.
Copy the unchanged constructor-only inputs from
`primitive-cache-ghent2-01/inputs/problem-{5000,10000}.json` and
`construction-{5000,10000}.json`. Preserve their links to seed68's original
canonical Ghent2 inputs, compact inputs, actual `construction_routes`,
constructor costs and original-model certificates. Verify the copied bytes,
business identity restoration and original input SHA before work. Do not
initialize any method with an optimized route. Pad unused physical owners
exactly as the constructor; preserve the supplied 110 vehicles, loads and
capacity.

The manifest is `incidence-fixed-work-v1` with two fixture records in
5000/10000 order, frontier seeds `[17,31,47]`, `accept_limit=32` and
`repetitions=30`. `TOUR_INCIDENCE_MANIFEST` points to that frozen manifest;
the ignored release test entry point is `fixed_work_ghent_incidence_cache`.
These are six frontiers over two reused datasets, not six independent
instances or 180 independent routing problems.

Use the same primitive registry: 64 unique root jobs, 512 ordered nearest or
reverse-neighbor canonical edges, each with one SWAP* slot and 44 cross-route
short-block placements. The latter are 24 exchange and 20 relocation
orientations from the existing five grouped scans, in their exact tie order.
Same-route/overlapping shapes are excluded identically. Depot-adjacent gaps,
whole-source removal and newly empty owners are supported. Empty target
owners have no customer anchor and remain outside the declared no-spare
registry. Tails, intra-route 2-opt, ruin/recreation and the full controller are
outside this component.

Serialize the exact roots, edges and ordered keys once per frontier before
any method starts: six `INCIDENCE_REGISTRY` records. Do not duplicate the
large registry for every repetition. Nomination stays fixed across methods
and repetitions.

## Three primary methods

1. `full`: the existing full primitive oracle recomputes each structurally
   valid signed block delta and independently checks current capacity.
2. `incidence`: a reverse job-to-slot dependency index refreshes only affected
   block costs, with a generation-tagged negative-delta priority structure.
3. `grouped`: the actual existing five `Search.blocks()` scans, with shared
   removed terms, early capacity filtering and whole-route family cache,
   including cached absence. It is not replaced with an artificial primitive
   rescan. The earlier full-rescan local-cost cache is not a primary arm.

All three retain the same conservative route-versioned SWAP* cache, scanning
the 512 SWAP* entries once per sweep and reporting identical shared work.
Stable selection uses the same signed delta and earliest ordered slot. Fresh
states, removal/insertion caches, dependency links, generations and heaps are
created independently for every arm of every repetition.

Dirty dependencies must include actual local string members and cut/join
boundaries, anchors and available partial strings for structurally absent
placements. A too-short or same-owner `None` entry cannot disappear from
invalidation. Re-resolve current owners/positions/contiguity when selected;
never reuse a raw cached move with stale positions or versions.

Signed cost and feasibility have distinct dependencies. Retain a negative
cost even while current loads make it infeasible. Keep blocked entries linked
to the current relevant owners and wake them when a load-only change makes
them feasible, without requiring unrelated local cost changes. Refresh all
affected costs, including nonimproving/absent entries, before selecting from
the heap. Discard stale heap/link generations. Fresh load/owner feasibility
and checked affected-route application remain mandatory.

Each arm stops after 32 accepted strict moves or identical exhaustion of the
fixed registry. Its 300 s deadline is a nonbinding diagnostic guard; any
deadline is failure. Require exact equality of selected slot, signed delta,
affected rows, every reconstructed complete physical-owner state, final
rows/cost, stop reason and shared SWAP* counters.

## Thirty balanced paired repetitions

For each frontier, repetition indices 0–29 use these cyclic orders:

| Index modulo 3 | Ordered arms |
| --- | --- |
| 0 | full, incidence, grouped |
| 1 | incidence, grouped, full |
| 2 | grouped, full, incidence |

Each order occurs exactly 10 times at every frontier. Retain 180
`INCIDENCE_FIXED_WORK` result or failure records, covering 540 arm executions
when all complete. Never remove slow repetitions or choose a favorable
frontier after seeing results. A component equivalence failure prevents
integration; continue remaining declared repetitions only after the current
component call has returned and owned work is terminal. A process interruption
leaves an incomplete failed archive and does not authorize reusing its root.

## Adversarial correctness prerequisites

Before timing, regular deterministic fixtures must compare the incidence
state with fresh full all-slot evaluation after forced edits, including
nonimproving and capacity-infeasible entries. Cover:

- A remote prefix insertion that shifts positions but preserves cost atoms;
  selected moves must use fresh IDs, positions and versions.
- A remote load-only change that revives an infeasible negative entry, then
  blocks it again without a local cost refresh.
- Short partial strings becoming long enough after a non-anchor adjacency
  change; owner changes, same-owner exclusions and reversed strings.
- Depot start/end gaps, whole-source removal, empty owners, tied costs,
  stale generations, expiry and a zero-accept run preserving the floor.
- Keep the deterministic shared-SWAP* long trace, requiring at least 32
  accepted moves with exact three-arm prefix equivalence. It is a control,
  not sufficient evidence for the new block-incidence mechanism.
- Add a deterministic block long trace: 32 independent seven-job two-for-one
  barriers, capacity 8, 64 initially full routes, 224 jobs and 1,440 registry
  slots. Root SWAP* exchanges are capacity-infeasible; the existing block
  exchange improves each barrier from 400 to 220. With fixture-only bound
  128, require at least 32 actual block-primitive accepts with a string length
  greater than 1, exact three-arm prefix equivalence and total cost
  12,800 to 7,040. A shorter trace or a SWAP-only trace is not exercised and
  cannot pass this prerequisite. Short/zero-move Ghent frontiers alone do not
  supply long block-update coverage.

These tests establish this bounded static component's contracts. They do not
establish rich pickup/drop, gender, time-window or dynamic feasibility.

## Charged measurement and evidence

Root alone runs the release test serialized on CPU4, one worker. Compile
before timing and capture the exact native test executable, all executed
Rust/Cargo sources, this protocol, manifest and inputs. Record any process
memory limit consistently. The production executable must remain unchanged.

Every arm total includes its own State/cache/heap/index allocation and
initialization, cost/link refreshes, load wakeups, selection, checked apply,
trace materialization and final original-metric replay. Report setup,
selection, incidence update, application, kernel, replay and total durations.
Common fixture parsing, geometry, registry creation/serialization and
cross-arm comparison are separate, reported costs; they are not hidden
end-to-end savings. Retain whole-process wall/user/system CPU and peak RSS.

Keep every method's work counters and compact affected-row traces. Incidence
counters include initial/dirty refreshes, cost recomputations/reuses and arc
terms, structural absences, changed adjacency/ownership vertices, dependency
and load-link scans/stale entries, dirty nominations, blocked wakeups, heap
pushes/pops/stale/blocked pops, maxima, selection resolutions, feasibility
checks and SWAP* heap updates. They explain units of work; counter ratios are
not runtime estimates. Reconstruct complete owner states from the constructor
and traces rather than serializing all full routes 180 times.

Independently replay every distinct accepted prefix against the original
canonical problem, with exact coverage, capacity, clocks, business identities
and supplied physical owners. Bind any deduplicated replay to every repetition
whose exact trace it certifies; do not silently drop repetition outcomes.
Report this canonical replay outside component timing.

Use durable supervision with frozen command/plan, claim/launched/running
identifiers, stdout/stderr and terminal receipt. Wait for that same owned
process; require terminal state and absent owned work before another native
workload. Verify source/input/executable identities after completion. Retain
all failed preflights, outcomes and logs. Stage all raw files, including
ignored inputs, and require exact indexed blob bytes to match the complete
archive inventory; a summary alone is insufficient.

## Fixed stop/admission criterion

Any equivalence, original replay, deadline, identity or completeness failure
stops integration. Otherwise, compute paired incidence/grouped total-time
ratios for all 30 repetitions at each of the six frontiers. Integration is
considered only if incidence is strictly faster in at least 24/30 pairs and
the median ratio is below 1 at **every** frontier, covering both sizes.
Retain ties and unfavorable ratios. This is a preregistered repeatability
criterion for short component timers, not a confidence bound or a claim
about independent problem instances.

Failure records `stop_component_not_repeatably_faster_than_actual_grouped`;
a pass permits only review of later production integration. It cannot itself
establish a cold solver quality win, FILO2 superiority, rich constraints,
5k/10k dynamic performance or general asymptotic speed. Any later integration
requires its own matched cold quality/resource screen.
