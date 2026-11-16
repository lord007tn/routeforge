# Primitive short-block cache: fixed-work component diagnostic

Registered before timing, 2026-10-18. This diagnostic follows the adverse
seed68 descriptor screen. It tests a specific cost-reuse hypothesis, not cold
route quality or superiority over FILO2. Implementation remains under
`cfg(test)`; no production search mode is added.

## Fixed inputs and work

Use fresh root `results/competition-round5/tour-search/primitive-cache-ghent2-01`.
The two datasets are the unchanged original Ghent2 5000/10000 prefixes and
the exact compact inputs captured by seed68. Extract only actual
`construction_routes` and constructor cost from those captured native
outputs. No optimized route initializes a method. Verify original input,
compact input, output and constructor identities before the run and retain
copies/derivations. Pad unused physical owners exactly as the constructor;
preserve the 110 supplied vehicles and original capacity/demands.

The manifest schema is `primitive-fixed-work-v1`, two fixture records in
5000/10000 order, frontier seeds `[17,31,47]` and accept limit32. These are
six frontier fixtures over two reused datasets, not six independent routing
instances. Each fixture nominates64 unique root jobs and512 ordered nearest
or reverse-neighbor canonical edges. Retain the exact roots, edges and full
ordered primitive registry before any method begins. Nomination does not
grow or differ between methods.

Each edge has one conservative SWAP* slot and44 primitive cross-route
short-block placements:24 exchange orientations and20 relocate orientations
from the existing five grouped scans. Same-route/overlap shapes are excluded
identically. Empty targets have no customer anchor and are outside this
no-spare registry. Depot-adjacent gaps, whole-source removal and newly empty
owners remain valid supported cases. Tails, intra-route2opt, spare nomination,
recreation and the complete controller are outside this component.

## Three methods

1. Full primitive reference: resolve every placement and recompute its signed
   cost each sweep.
2. Cached primitive: retain signed cost using actual local strings and cut/
   join endpoints; rematerialize positions and independently check current
   ownership, contiguity, lengths and capacity on every visit. Retain cost
   even when current capacity makes a negative-delta move infeasible.
3. Actual grouped reference: use existing `Search.blocks()` scans with shared
   terms and early capacity checks, caching the best family move or None by
   whole-route dependencies. This is the relevant existing implementation
   comparison; beating the deliberately exhaustive primitive reference alone
   does not justify integration.

Every method uses the same whole-route SWAP* cache and must report identical
SWAP* work. Stable ties follow the original edge/family/primitive traversal.
Fresh states/caches start from identical constructors. Use balanced Latin
orders full/cached/grouped, cached/grouped/full, grouped/full/cached over
the three frontier seeds at each size.

Stop each method after32 accepted strict moves or exhaustion of the fixed
registry. Its generous300s deadline must remain nonbinding. Require identical
chosen slots, deltas, affected rows, every reconstructed complete physical
owner state, final rows/cost, stop state and shared SWAP* counters. Any
difference or deadline is retained as failure; no speed claim follows.
Retain all six result records or failure records and continue remaining
fixtures after a component failure. The process exits unsuccessful if any
declared fixture fails.

## Measurement and admission

Root alone executes the release test on CPU4, one worker, without another
native workload. Compile before timing, retain the test executable/source
identities, and launch under durable supervision with full process wall,
user/system CPU and RSS evidence. The normal production executable is not
replaced by this test binary.

Record per-method setup, selection, checked application, kernel, final
original-metric replay and total time. Record common file/constructor,
geometry, registry, registry serialization and cross-method comparison
separately, plus complete-process resources. Common work is not a hidden
end-to-end speed saving. Count resolutions, structural skips, cost stamps,
cost recomputations/hits and arc terms, current feasibility checks, grouped
recomputations/hits/trials and accepted moves. Report all six ratios against
both references; a favorable selected row is insufficient.

The native checker uses the exact admitted rounded symmetric metric. Root
also independently replays every accepted prefix from saved affected-row
transactions against the original canonical problem, including coverage,
capacity, original clocks and business/vehicle identities. This additional
canonical verification is outside component timings and is reported as such.
Check source/input/executable identity after completion and retain failures
and exact raw evidence. Observation timeout never authorizes a second solve;
wait for the same supervisor and require terminal state/absent owned work
before another native workload.

Integration is considered only if exact equivalence/admission passes AND the
cached component beats the actual grouped reference across both sizes with
setup and replay included. Otherwise keep it test-only and use the measured
resolution/invalidation costs to choose the next mechanism. Even a pass
requires a later matched cold quality screen; it does not prove FILO2 wins,
large dynamic routing or rich-policy support.
