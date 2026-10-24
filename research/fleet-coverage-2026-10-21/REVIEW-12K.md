# Minimum-cost pickup matching and strict Hall gate: source review

Reviewed scratch sources:

- `pickup_matching_mincost.rs`, SHA-256
  `488526C3106F32934469FDA9BE9A2E3680EE284549EEB577E9D5E806A0D23534`.
- `coverage_backbone_12k.rs`, SHA-256
  `4FEBF7505E3BAA5348558E5BD615B56D9692205544F8E45123E19F2BE7022DC4`.

Source-only review; no build, execution, benchmark or large input parsing.
No known matching/cardinality/constraint correctness blocker remains in this
reviewed scope. Native compilation and matched-budget validation remain pending.

## Earlier expiry finding resolved

The cost solver now rechecks exact cardinality and expiry after residual-pair
extraction and sorting, before returning `Some`. The caller independently checks
its cost deadline immediately before clearing/replacing component mate entries.
The earlier P2 expiry-publication gap is resolved. A replacement remains atomic:
its complete valid pair list exists before baseline entries are cleared, and
there is no interruptible half-commit. Completing that bounded atomic write does
not establish a hard wall-clock bound for the surrounding backend pipeline.
## Mathematical checks

For fixed cardinality K and maximum nominated quantized distance D:

- terminal weight T = K*D + 1;
- lost-continuation weight L = (K+1)*T;
- edge cost = lost*L + missing_terminal*T + distance_mm.

The maximum total distance is K*D < T. All lower-priority terms together are at
most K*T + K*D = L-1. The checked i128 weights therefore implement the documented
lexicographic total objective exactly. The distance objective is millimetre
quantized proposal distance, not an unrounded whole-fleet routing objective.
All weights and arc costs are nonnegative. Reverse negation cannot encounter
i128::MIN because forward costs are nonnegative checked values.

The residual network has unit source-left, left-right and right-sink capacity.
Each completed augmentation increases cardinality by one. Extraction from used
original left-right arcs therefore describes a matching, and exact `target`
cardinality is checked before replacement. The baseline component matching is
itself feasible for that target, so a completed minimum-cost solution cannot
worsen its encoded objective.

Zero initial potentials are valid because initially available costs are
nonnegative. Successive reduced-cost shortest paths and reachable-node potential
updates follow the standard primal-dual invariant. Queue ordering implements a
minimum queue. Checked arithmetic, an unexpected negative reduced cost, missing
sink path, invalid local index/color, or unrepresentable distance aborts the
private trial with `None`; none mutates the original matching.

## Atomicity, components and retained guards

The ordinary component matching is committed before the cost trial. A trial
works only in its private residual graph. Only a complete exact-cardinality
result clears/replaces that component's mate entries. Components are disjoint;
previous and later components cannot be overwritten. Odd components retain the
existing ordinary fallback; this makes no general-graph/blossom claim.

Source-span comparison against the active pickup matcher found exact equality
for `join`, `windows_reachable`, ordinary `augment`, and `select`. Cargo and
passenger compatibility, common eligible owners, multidimensional peak loads,
complete block reconstruction, unmatched fallback and full rich route admission
are retained. New cost arcs do not add candidates or relax any input policy.

The cost deadline is one eighth of remaining overall nomination time, shared
across components. Heavy ordinary matching may consume that window before any
cost trial starts. Equal cardinality is guaranteed per completed replacement;
this is not a claim that spending cost time cannot reduce the total ordinary
matching reached before the overall deadline. Matched-budget measurements must
check total coverage and runtime, and outer replay remains required.

## Focused validation still needed

Existing scratch tests cover total distance, lost and terminal priorities, and
already-expired input. Add a rejected arithmetic/distance case preserving the
baseline (for example infinite distance), and a fixed nonperfect cardinality
case if convenient. Native build, retained matching tests, full constraint
regressions and matched cold road runs remain the root agent's responsibility.
## 12k strict Hall-deficit gate

An exact source-text comparison confirms 12k equals frozen 12i2
`coverage_backbone.rs` (SHA-256
`6781D2DD04C060D1A770810C167AAD370B5CD2E54FC1F7EA0CCB819EB7F68C6F`)
plus the explanatory comment and a single `>` to `>=` guard change. It includes
no source-anchor/spatial-graph prototype changes.

Let d(P) = number of paths - maximum matching cardinality in the relaxed
path-owner graph. The completed matching count is never larger than the path
count, so this subtraction is well-defined. 12k commits a rich-scheduled whole
path bridge only when d(trial) < d(current); equal-deficit geometric progress is
rejected. Unknown/expired matching retains the previous complete path list and
known matching. Every committed step decreases a nonnegative integer deficit;
it cannot repeatedly consume paths without improving that measured deficiency.

The guard retains the existing common-owner/cumulative-distance proposal checks,
rich whole-route scheduling before the trial, cloned whole-path replacement,
original required-job accounting and restoration of the original deadline.
Final Assignment scheduling and independent coupled replay remain necessary:
a full relaxed matching is not a certificate for traffic, windows, calendars,
exposure, fuel or synchronized transfers across the complete fleet.

This is an intentional neighborhood restriction. Some useful sequences could
require an equal-deficit intermediate merge before a later strict improvement;
12k declines those. Rejected nominations still consume the same shared search
budget. Improved coverage or speed cannot be inferred from this monotonicity
proof and must be measured against the same inputs, CPU and time limits.