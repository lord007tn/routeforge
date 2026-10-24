# Accepted-route cache reuse: unexecuted next hypothesis

This is a source-derived proposal, not an implementation, benchmark, speedup
or authorization to change the published engine. The completed frontier,
boundary and two-path decisions remain negative. No policy is selected from
their favorable individual days or sizes.

The exact fc716d4f constrained kernel already has stack Fragment descriptors.
Its accepted attempt instead materializes jobs and calls CachedRoute::new for
each affected route. That constructor initializes two square label arrays and
computes every interval with the original recurrences:

```
f = f.then(next_node)       // left-associated physical forward sequence
r = next_node.then(r)      // right-associated reversed physical sequence
```

For an interval wholly within one unchanged FORWARD fragment of an old route,
both cached labels are already the exact results of those same operations on
the same job-index sequence. Data.nodes and arc lookups are immutable during
attempt; stamp, owner, position and current penalty weights are not inputs to
these labels. Such cells could be copied bit-for-bit, respecting different old
and new array strides. Empty and lower-triangular cells must retain original
Label::EMPTY initialization.

For a row starting inside that forward fragment, copy its complete contained
prefix cells, then resume BOTH original per-node recurrences after the fragment
ends. Never replace the next fragment with one aggregate concatenation: that
would reassociate floating-point operations. Never map old reversed cache to
new forward cache for a physically reversed fragment: the associations differ
once three or more nodes are involved. Conservatively recompute those rows
using the exact original loop. Do not compact or alter the descriptors used
for rejection or private score evaluation.

The hypothesis is narrower than a new tree/rope label representation or inverse
time-warp arithmetic. It preserves the same complete label arrays and queries.
For a row beginning in a forward span, its copied accumulator equals the
original loop at that boundary; applying identical next-node operations then
gives identical remaining cells by induction. The reverse accumulator uses its
own original right-associated recurrence, not an assumed associative monoid.

Both accepted new routes must stage against the immutable OLD State before
either old route is overwritten, because either output can refer to both old
caches. Install with original moves/stamps/positions/counters/order afterward.
This can increase peak memory by retaining an old cache longer; the bounded
extra footprint and actual RSS require measurement. Initialization, crossover
and other constructors with no proven matching old fragment provenance keep
the full original construction. Never reuse across Data/world/traffic changes.

The work saved is the number of contained intervals whose original Label::then
calls can be replaced by copies. Square allocations/initialization still occur.
Neither source call counts nor a toy interval ratio establish a CPU benefit.
Prior fused arithmetic, zero-warp shadow and static predicate cache gates all
failed; those results cannot be used as evidence for this different delta.

Before any performance work, an isolated exact-fc source would need full cache
field/float-bit equality against original complete rebuilding for every real
operator family, reversed/empty/singleton fragments, changed route sizes and
strict canonical publication. Full raw histories, RNG, penalties, positions,
stamps, nomination/cache counters and feasible-best state must match on the
established complete fixed-prefix cohort. No new internal tolerance applies.

Only after source/correctness/build/pins/review could a separately frozen CPU
protocol use the existing complete 68-unit/36-offspring workload, its one
warmup and three alternating pairs. A proposed advancement rule is BOTH median
search and whole-process CPU ratios <=0.95, no size aggregate slowdown, complete
exact semantic checks and measured memory. Fix that rule before any timing;
if it fails, stop without native quality. A passing CPU gate would still need
fresh equal-budget dynamic controls and the complete eligibility/quality gates.
This kernel remains a small cold static-wave profile; no 5k/10k active-fleet
replanning or universal superiority follows.
