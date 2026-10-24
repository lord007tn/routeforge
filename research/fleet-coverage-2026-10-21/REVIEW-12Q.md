# Independent source and mathematics audit of 12q

21 October 2026. Source-only comparison of immutable `candidate-12q-source`
against immutable 12k. Active matcher, backbone and solver bytes matched the 12q
snapshot at review time. No native execution, tests, builds, Git commands or
large result parsing were performed by this reviewer. No production sources were
edited. The [constraint contract](CONSTRAINT-CONTRACT.md) remains binding.

No material source-level eligibility, accounting, constraint, cost-priority or
expiry transaction defect was found in this experiment. The only engine source
change from 12k is the additive owner-flexibility criterion, its sparse-edge
ordering, checked cost weights and two regressions in `pickup_matching.rs`.
The backbone and solver are restored exactly to 12k; no event-order late call or
future-exchange experiment is present.

## Meaning of owner-option loss

Let A and B be the two original block owner sets and J the joined block's owner
set. Existing joining starts from their intersection, then filters only genuine
joint cargo/passenger, peak-capacity and stop-limit restrictions. Consequently
J is a subset of both A and B. The new score is

`s = |A| + |B| - 2|J| = |A \ J| + |B \ J| >= 0`.

It counts individual job-owner options lost by committing both blocks to one
common vehicle. If joining requires no further filters, it equals the symmetric
difference cardinality of A and B. If joint constraints remove shared owners,
each such removed shared option contributes twice. A broad job paired with a
scarce job is therefore penalized relative to compatible same-capability pairs.

This score changes nomination and matching preferences only. The actual owner
sets, hard restriction tests, whole-job child references, fallback accounting
and full rich schedule admission remain unchanged. It does not impose an owner
lock, modify observed custody, or exclude an owner from a retained joined block.

The score is a useful surrogate, not an exact vehicle-capacity opportunity cost.
Equal-cardinality owner sets can have very different remaining workload,
location, calendar, exposure or physical slack. It does not compute Hall
deficiency or prove that an option is available in the final fleet assignment.
Maximum pair cardinality also remains ahead of this cost optimization.

## Exact integer priority proof

For one component let K be its target matched-pair count, D the maximum
millimetre-quantized edge distance, and S the maximum edge flexibility loss.
The implementation uses checked signed 128-bit arithmetic for

`T = KD + 1`, `F = (K + 1)T`, `L = (KS + 1)F`,

and edge cost

`lost_continuations * L + s * F + missing_terminal * T + distance_mm`.

For any matching of exactly K edges:

- Total quantized distance is at most KD = T - 1.
- Missing-terminal cost plus distance is at most KT + T - 1 = F - 1.
- Flexibility cost plus all lower terms is at most KSF + F - 1 = L - 1.

Thus one fewer lost continuation strictly dominates every possible lower-cost
difference; with that total tied, one fewer lost owner option dominates all
terminal/distance differences; terminal count then dominates distance. The
implemented order is exactly total continuation loss, total owner-option loss,
missing terminal continuations, then total distance quantized per edge to the
nearest millimetre. It makes no exact-order claim about raw unquantized distance.

Conversions, weight multiplication/addition, edge cost assembly, reduced-cost
arithmetic and potentials are checked. An overflow, invalid distance, expired
clock or incomplete cost trial returns unknown. The trial graph is local and
does not mutate the completed ordinary matching. Only a complete replacement
with the same target cardinality, returned and published before the existing
cost subdeadline, can replace that matching. Existing whole-job fallback remains
available for odd, unmatched, unsupported or interrupted components.

## Scope, tests and limitations

The new criterion is also used before the top-32 sparse edge cutoff. Therefore
the nominated graph itself can differ from 12k, and its achievable matching
cardinality can differ too. Fixed-cardinality preservation is a guarantee within
the current component's completed matching, not a guarantee that 12q retains
12k's graph or global route coverage. Sparse screening remains bounded at 1,024
scanned mates and 32 nominations per vertex. Omitted nominations are not declared
infeasible and original work remains explicitly accounted.

The two new source tests demonstrate that owner-option preservation can override
cheaper distance/better terminal options, and that continuation loss still
dominates even a large flexibility difference. Existing cardinality, distance,
terminal and interrupted-cost tests remain in place. The new tests exercise the
weighted graph objective using manually assigned flexibility values; they do not
independently exercise real owner-set generation or establish a large-instance
coverage gain. Native execution is root-owned and is not claimed here.

Continuation-first versus flexibility-first is an empirical search choice.
The present weights prove the selected order, not that it is globally superior
for every constrained fleet. Source inspection supports benchmarking this
generic criterion; complete required coverage, dispatchability, fresh
original-world replay, exact model/source identity and matched CPU/time remain
separate acceptance requirements. Unsupported wider constraint families and
unrepresented fuel/business policies are not certified by this change.

| Reviewed artifact | SHA256 |
| --- | --- |
| 12q `SOURCE-MANIFEST.json` | `d059fb2e650d8f86cf6cd582d61fadb91a9c9d579e6da0ddbb1a1ecadc0f61ae` |
| 12q `src/pickup_matching.rs` | `9450b7b0719e72e9925fe3238ee61c606163322c338fee9001fd5c16bbaf5265` |
| Unchanged 12k `src/coverage_backbone.rs` | `4febf7505e3baa5348558e5bd615b56d9692205544f8e45123e19f2be7022dc4` |
| Unchanged 12k `src/solver.rs` | `d67e06b83945d00d3ff5d9a70530d0a3d8e7e2c90c9a30d7fe973cb1cc0865b0` |

Cleanup: no actionable slop found in the task-owned source diff. No code changed.
The comments correctly label the score as an additive nomination proxy and do
not introduce a research novelty or performance claim.
