# Compact two-for-one phase: fixed-work registration

Registered before execution, 2026-10-18, following commit `7fa3910b`.
The preceding generic incidence index preserved the chosen moves but lost
every paired timing. This experiment changes the computational unit to one
fixed operator, following the source-derived endpoint partials in FILO2's
`TwoOneExchange`. It is test-only; it introduces no production mode.

## Mathematical neighborhood

For distinct routes `A=(...,a,u,i,b,...)`, `B=(...,p,v,j,...)`, exchange the
consecutive pair `(u,i)` with singleton `v`, preserving the pair's order:

```text
A' = (...,a,v,b,...), B' = (...,p,u,i,j,...)
delta = c(a,v)+c(v,b)+c(p,u)+c(i,j)
      - c(a,u)-c(i,b)-c(p,v)-c(v,j).
L_A' = L_A-q_u-q_i+q_v <= Q
L_B' = L_B-q_v+q_u+q_i <= Q.
```

The internal pair arc survives. This is the positive-demand symmetric CVRP
profile only. Same-route moves, reversed pairs, other block lengths, SWAP*,
tails, intra-route moves, chain repair and the outer controller are excluded.
Both descriptor directions use a stable original edge/direction ordinal.
An unavailable or currently same-owner descriptor must remain recoverable.
Current load feasibility is separate from the local signed arc cost.

## Inputs and identical work

Fresh archive: `results/competition-round5/tour-search/two-one-ghent2-01`.
Use the same two original canonical Ghent2 inputs, compact problems and actual
constructor rows retained in `incidence-cache-ghent2-01`. Verify their hashes,
constructor costs 150501/265303, original business identities, original-model
certificate and independent route replay before preparation. No optimized
route or competitor output is an initializer. Preserve all 110 supplied
physical owners, including unused ones.

The manifest schema is `two-one-fixed-work-v1`, with 5000/10000 fixtures in
that order, frontier seeds `[17,31,47]`, `accept_limit=32`, `repetitions=30`
and `include_block_witness=true`. Reuse the exact 64-root/512-edge nomination
from the preceding component experiment. Each candidate edge has two ordered
two-for-one directions, rather than 44 generic shapes. Serialize each of the
six registries once before the repetitions.

Add one separate, explicitly synthetic 32-barrier witness with its own fixed
registry and a separate 128-accept guard. It must select exactly 32 actual
two-for-one exchanges, exhaust its registry and reach the independently known
12800-to-7040 cost change. An explicit owner-specific depot-end descriptor
may be used by that witness; it is not added to the six real registries or
presented as new real-world coverage. Retain its registry and all 30 repeated
triples separately. There are 210 declared triple records / 630 arm executions
if all complete, comprising 180 real-frontier and 30 synthetic records.

## Three methods and correctness

1. Full oracle: physically construct both proposed rows and recompute their
   original edge costs, rather than trusting the eight-term delta.
2. Direct scan: a cheap scan of this same fixed neighborhood, sharing endpoint
   removed-arc partials. This is the primary performance comparator.
3. Compact updates: fixed endpoint-role incidence, shared partial costs and
   a phase-local improving priority structure, with current capacity admission.

All arms use identical nomination, candidate structure, stable tie order,
accepted-move cap, checked transaction and output contract. Compare every
selected slot/delta, affected physical row, checked prefix, final complete
state, final cost and stop reason. Fresh state and caches are constructed in
every arm and repetition. Endpoint caches and both roles must update after
relevant predecessor/successor or owner changes. Blocked negative candidates
must wake after load-only changes before the next selection. Old positions
cannot be reused after unrelated insertions. Empty/depot cases must remain
owner-specific.

Regular adversarial fixtures must check remote load-only revival/blocking,
short/absent structures becoming valid, owner changes, shifted indices,
depot boundaries, ties, deadline/zero work and the 32-accept witness before
timing. A component equivalence failure prevents integration. After any
failure, continue only when the current call and owned work are terminal;
retain all registered failures and never reuse an interrupted archive root.

## Timing and declared decision

Pin one worker to CPU 4. Use the ignored release test with
`TOUR_TWO_ONE_MANIFEST` bound to the copied manifest, one test thread and a
nonbinding 300s guard per arm. For repetition index modulo three, use
`full/direct/compact`, `direct/compact/full`, `compact/full/direct`, so each
order occurs ten times per registry. Retain every repetition, including
slow ones. Charge state construction, endpoint/index setup, selection,
checked apply, updates, trace construction and final original-metric replay
to each arm. Report common input/geometry/nomination work separately and
include it in whole-process CPU/wall/RSS measurements.

The generic index's loss and the fact that a drained phase cannot amortize
heap setup motivate distinguishing active and drained frontiers **before any
new measurements**. The component can earn a later controller experiment
only if all of the following hold:

- Every declared record and adversarial check is equivalent, all provenance
  checks pass, and the synthetic witness accepts at least 32 operator moves.
- At least one real frontier at each size accepts a move. On every active real
  frontier and the synthetic witness, compact beats direct strictly in at
  least 24/30 paired totals and has median paired total-time ratio below one.
- For each drained frontier, median paired compact/direct ratio is at most
  1.10, and its nearest-rank 95th percentile is at most 1.25. These are explicit
  engineering overhead limits, not a claim that drained calls became faster.
- At each real size, the sum of its three compact median totals is strictly
  below the corresponding sum for direct. This describes only these nominated
  calls; it does not estimate the production controller's call distribution.

Report each criterion independently, with all ratios and counts. If there is
no active real frontier at a size, the component's real-search benefit remains
unproved and the gate fails. Do not replace the direct baseline with the full
physical oracle to obtain a passing speed result. Do not loosen a gate after
observing results. A pass authorizes review of a separately registered
operator-tier controller, not automatic production integration or a quality
claim. A different operator order changes the trajectory and still needs a
fresh equal-total-budget cold comparison with the Rust parent and FILO2.

The evidence cannot establish rich feasibility, road performance, dynamic
behavior or 10k vehicles. Keep cost dependencies separate from eligibility,
prefix occupancy, clocks, fuel, precedence and observed commitments.
