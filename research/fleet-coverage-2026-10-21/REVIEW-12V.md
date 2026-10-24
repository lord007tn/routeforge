# Independent source and mathematics audit of isolated 12v

21 October 2026. Read-only review of immutable `candidate-12v-source` against
12q and the frozen owner-DAG v2 prototype. Active solver, matcher and backbone
matched the snapshot at review time. No native execution, tests, builds, Git
commands or large result parsing were performed by this reviewer. No production
source was edited.

No material algorithm-level copy-graph, complete-cover, Hall-gate, owner,
constraint or expiry transaction defect was found. A diagnostic unknown-count
limitation is explicitly retained below. Detailed mathematics and API analysis
is in `../../work/fleet-coverage/OWNER-PATHCOVER-REVIEW.md`.

## Actual isolated composition

The solver is byte-identical to frozen 12q. Backbone code before the new optional
owner stage is byte-identical to 12q, as is the entire tail beginning with
`proxy_owner_matching`, including bridges, assignment and its existing tests.
Only new owner-cost helpers, the chains selection hook and five graph tests are
added. The prototype sidecar path is correctly retargeted to `pickup_matching.rs`.
There is no late repacker, insertion-first route repair, event beam, staged
assignment or other later experiment in this variant.

The matcher differs from 12q only by internal visibility of Edge and
min_cost_component plus the associated owner-cost constructor. Its private
fields, pickup ordering policy, checked cost construction and SSAP body remain
unchanged. The constructor fixes lost-continuation and missing-terminal terms
to zero; only nonnegative owner-option loss and quantized closed distance vary
for the new graph. Existing 12q pickup behavior is therefore not replaced by a
new domain model.

## Verified acceptance invariants

All edge bounds, strict forward ranks and shared endpoints are checked before
ordinary matching can index successors. Left/right copies are distinct, so an
interior DAG vertex may have both predecessor and successor. Matching separates
exactly by endpoint location because copy capacities do not cross buckets.
Completed ordinary cardinalities are retained per bucket; all min-cost component
replacements stay private until the complete graph and total target validate.

Decoded paths may need owner/cap cuts, so raw matching cardinality is not treated
as the final path count. The actual candidate must contain precisely all selected
block IDs once, with no empty or ownerless path, and no more actual paths than
the immutable decoded baseline. Both global relaxed owner matchings must finish.
Only a strictly lower known deficiency `paths - maximum_owner_matching` can
replace baseline, with final expiry checks. Equal, unknown, malformed, overflowed
or interrupted proposals retain baseline. No partial component or shortened
decomposition can appear to improve coverage by omitting work.

The complete selected cover remains whole immutable blocks; unselected or
unsupported work remains in existing global unassigned accounting. Actual
prefix/custody anchors, job definitions, original eligibility and assignment
caches are unchanged. A relaxed matching returns a count, not an owner lock.
Full rich scheduling and unchanged original-world/outer transfer verification
remain mandatory after path nomination under the
[constraint contract](CONSTRAINT-CONTRACT.md).

The new optional stage receives one eighth of the existing remaining construction
interval and performs zero direct native schedule probes. It does not alter the
Search deadline, CPU allocation or workers. Graph, cost, flow, decoding and Hall
passes have cooperative clocks; coarse allocations/sorts and existing path
screens still require measured resource qualification. The final post-diagnostic
clock gate can discard a Hall-passing proposal if its interval has expired.

Strict relaxed deficiency is a search policy, not a rich coverage theorem.
Zero-deficit baselines skip the stage, even when actual scheduling later fails.
Equal-deficit alternatives that might schedule better are rejected, and a lower
proxy deficit can still have worse actual routing. Native benchmarks must report
those outcomes without upgrading a graph improvement into full feasibility.

## Diagnostic caveat and execution boundary

Frozen 12v initializes `raw_target_links` and `endpoint_components` to zero and
updates them only after a completed flow. When a stage is skipped or returns
unknown, those defaults are **unknown counts**, not measured zero links or
components. They must not be reported as actual counts unless completed flow is
established, for example by present `trial_paths`. Presence of a Hall-pass flag
also does not by itself mean the final clock permitted the cover to be returned.
Root was informed and explicitly retained frozen source during its build; no
metadata patch was made by this reviewer. Optimizer coverage, actual solution,
model equality, fresh replay and resource fields are independent evidence.

Five source regressions exercise copy-graph triangle/interior behavior,
fixed-cardinality strict owner matching recovery, independent endpoint buckets
and an isolated vertex, incomplete/duplicate-cover rejection, expired unknowns
and malformed graph rejection before cost callbacks. These are meaningful graph
fixtures, not large routing or binding fuel/driver/transfer tests. Execution is
root-owned and is not claimed by this receipt.

| Reviewed artifact | SHA256 |
| --- | --- |
| Owner-DAG v2 prototype backbone | `3c4f43a64bfd149924913a49f27f138f3aca56d8f5bdaa4932e71220e8f3f375` |
| Owner-DAG v2 matcher prototype | `9b15fb24015927234e44ed18bd12f3adf08a7e5a24dab5deeb0971c8bdf86b83` |
| 12v `SOURCE-MANIFEST.json` | `8ddf208c3303eb11a0c2a29d08b652279b9acc7ad3a3354238566b5018f02969` |
| 12v `src/coverage_backbone.rs` | `13002a2c0263c273bc735deaa4b32b56a5fa17e17cd0f0dc1c90cb99335c33da` |
| 12v `src/pickup_matching.rs` | `4c0a3834ca1ec2a84c9e6e842d8c54bd6c583b881d0612620d421fd4e6ed86a9` |
| Unchanged 12q solver | `d67e06b83945d00d3ff5d9a70530d0a3d8e7e2c90c9a30d7fe973cb1cc0865b0` |

Cleanup: no actionable slop found in the algorithm/API integration. Existing SSAP
is reused rather than duplicated. The diagnostic zero-default limitation is
documented, not silently certified as correct metadata. No code changed. Native
tests, Clippy, source/build guards, complete required coverage, dispatchability,
original model identity, fresh replay and matched CPU/time remain independent
root-owned requirements; no benchmark or SOTA claim is made here.
