# Independent source cleanup receipt — 21 October 2026

Scope: read-only review of the frozen 12c backbone against the immutable 12b
snapshot, its solver admission boundary and checked-in regressions, plus the new
build/package helpers and model auditor/tests. No material 12c blocker remains
in the reviewed scope. This is source evidence, not a full-coverage, performance
or new-core test-pass claim.

## Findings and disposition

| Finding or review area | Disposition |
|---|---|
| Build validation originally preceded source capture, allowing tested and compiled bytes to differ. | Root fixed the helper: capture the candidate before tests; recapture after tests/Clippy; require full core/harness/tool-map equality and unchanged selected test hashes; write an exclusive validation receipt; compile the initial snapshot. Read-only re-review passed. |
| 12b expiry checks were missing in block fitting and matched-path materialization. | The queued concern is addressed in 12c with cooperative expiry checks. Untouched work remains explicitly unassigned. This does not establish a hard 20-second wall deadline. |
| 12c timing, drop order and continuation ranking | Earliest usable union windows and FIFO network/closure timing screen proposed orders under the largest common-owner shift end. Both drop orders and bounded continuation candidates remain heuristics; they do not admit routes or prove infeasibility. |
| Constraint admission, cache and fallback accounting | Committed sequences still pass the full rich scheduler. Frozen operational anchors remain. Rejected bundles retain whole-job children/pending work. The cache uses immutable path/vehicle/initial-route inputs; later merged routes are scheduled afresh. No constraint relaxation, lost-job accounting or stale-cache reuse found. |
| Package wrapper | Reuses the existing exclusive archive creation, nonempty-root checks, per-root counts and full SHA256/byte readback verification. No material issue found. |
| Model auditor and tests | Whole nested residual-model equality, request/result/summary bindings and job/activity accounting remain separate from native replay, coverage and budget flags. Missing evidence retains unknown physical values; gains remain null and wider capability certification remains false. No material issue found. |

Changed by this reviewer: no production, helper or test source. Only this receipt
was added. No optimizer, native build, test, Git operation or large artifact parse
was executed by this reviewer. Inspection used small source reads and file hashes.

Root separately reported nine tiny model-auditor tests passing and both pilot12a
indexed comparisons verified with no audit errors; see the
runtime test log (`../../results/fleet-coverage-2026-10-21/checks/model-audit-tests.log`).
Those are root's runtime checks, not execution performed by this source review.
Final native validation and measured results belong in root's final report.

## Reviewed bytes

Hashes below were recorded after the 12c source freeze. The solver review covered
the backbone integration and `coverage_candidate` admission boundary, not every
solver implementation. Checked-in tests were inspected, not executed.

| File | SHA256 |
|---|---|
| `engines/routeforge-v3/src/coverage_backbone.rs` (12c) | `00814521dc2cba2069a219b903f5f0af96ed6fb5bdba9600d7898a39c9ffb37e` |
| `engines/routeforge-v3/tests/coverage_backbone.rs` | `63b577443a869a9a64c9d5500feb093b01093dd52a234b2b82932b331fdc4373` |
| `engines/routeforge-v3/src/solver.rs` | `d67e06b83945d00d3ff5d9a70530d0a3d8e7e2c90c9a30d7fe973cb1cc0865b0` |
| `work/fleet-coverage/candidate-12b-source/engines/routeforge-v3/src/coverage_backbone.rs` (comparison source) | `f40a44976dd92d3f0e77fa341f5f590de594e965030bb56ce3b2f708f44d57ce` |
| `work/build-fleet-coverage.sh` (fixed guard) | `3ee56c24338c1c33cc5ff1ce634ace0677153cfcc3ca92e39c6727d97e265377` |
| `work/package-fleet-coverage.py` | `d5119461d2c517395e5cacbc8fefef899fbe44fb90b908de363ed571461d1075` |
| `research/fleet-coverage-2026-10-21/benchmark/check_models.py` | `e3dbc54a9eab4d7cbe50e6e2f241a0ac81635efab5cdc7783a5342fed7e4c16a` |
| `research/fleet-coverage-2026-10-21/benchmark/test_check_models.py` | `ca031cf9e23e19207eeab68a3b03319c3867135efcc940915bd661b3edbc20ba` |

The following five prior helpers were not edited. Each current byte hash matches
`work/fleet-quality/reproducibility-tools/manifest.json`:

| Frozen helper | Matching SHA256 |
|---|---|
| `work/run-fleet-quality.py` | `e8d3d44ee6ba70b9a52e53f6c2e7d10d6b9d09ebabeed8470529a1741d06f3a1` |
| `work/summarize-fleet-quality.py` | `b12be2007f628705dca6d2788bb2809c47de41b7660bdf32522370ee457c81a9` |
| `work/package-fleet-quality.py` | `01bce13dfae505b75c9c49bd2816eb3559039475cc3547b6c44cf93480954e39` |
| `work/prove-fleet-residual.py` | `c0c729ff6854a05da3aede0a79f13ee1d12627f38750997518af0d75aaf63c01` |
| `work/build-fleet-quality.sh` | `0cc0fbab48525c830c90fc6e0710de14362e73fb1c0e0cd6ff2587a91a3d3d50` |

Reuse this cleanup only while the reviewed bytes and admission contracts remain
unchanged. Later variants need a scoped follow-up review. This receipt does not
cover draft 12d work, every historical adapter, live provider truth, unsupported
fleet capabilities or a guarantee that bounded search discovers every feasible plan.

## Scoped 12c2 follow-up — 21 October 2026

Read-only comparison against
`work/fleet-coverage/candidate-12c-source/engines/routeforge-v3/src/coverage_backbone.rs`
found no material blocker. Production changes are limited to pickup-gap-first
mate ranking, retaining nominal finish labels, using the timing proposal as a
boolean order screen, and one private cohort regression.

Pickup cohort proximity now precedes continuation proximity. A later-window
screening completion no longer replaces a block's nominal finish, keeping its
linking label in the same coordinate system as untouched blocks. These labels
remain heuristic: a nominal continuation need not be physically feasible. Full
route scheduling, immutable operational anchors, cache inputs, whole-job
fallback accounting and expiry checks are unchanged. No new feasibility claim
or relaxed admission follows from the ranking correction.

| Follow-up source | SHA256 |
|---|---|
| Current `engines/routeforge-v3/src/coverage_backbone.rs` (12c2) | `a5d940fbcd0d97424aad31ccb7fad4eff6853d9a2a2dafc9f604a19c209c84c0` |
| Immutable `work/fleet-coverage/candidate-12c-source/engines/routeforge-v3/src/coverage_backbone.rs` | `00814521dc2cba2069a219b903f5f0af96ed6fb5bdba9600d7898a39c9ffb37e` |

The current solver and public backbone-test hashes still match the earlier
table. That table's backbone hash records the prior 12c review; the current-file
entry above supersedes it for this scoped 12c2 follow-up. Other unchanged cleanup
results remain reusable. No production file was edited by this reviewer.

The 12c2 timed outcome was pending during this review. Root retains the earlier
physically valid 12c coverage regression; this source correction does not erase
or improve that historical result. No runtime full-coverage or new-core test-pass
claim is made here. No native execution, tests, Git or heavy artifact parsing
was performed by this reviewer.

## Scoped 12d follow-up — 21 October 2026

Independent source review found no material blocker in the promoted whole-job
repair transaction, its solver call boundary or the helper formatting change.
This section extends the receipt to 12d; the earlier exclusion of draft 12d work
does not apply to the specific bytes below. It does not select the rejected
12c/12c2 pairing heuristics or revise their retained measured outcomes.
The three production source hashes below were checked against
`work/fleet-coverage/candidate-12d-source/` and match that immutable capture.
Later mutable repair-module work is outside this review.

The backbone is restored from the immutable 12b snapshot with three cooperative
expiry checks added in block fitting and matched-path head/node materialization.
After removing matching expiry-check statements, the files compare identically.
The public backbone integration test, including its earlier scenario, is unchanged.

| Review area | Source finding |
|---|---|
| Global missing-job accounting | Missing jobs outside the bounded local pool are restored before acceptance. The complete missing set must be a strict subset of the incumbent's set, with no duplicate entries, and the existing state comparison must improve. A successful local rebuild cannot replace a previously served job with different missing work. |
| Whole-job transaction and custody | At most three nominated routes contribute nonfrozen whole jobs, bounded by job/activity counts. Every job touching a locked prefix and every already-onboard job is frozen. Removal uses the complete lifted-job set; retained operational routes pass the rich scheduler. Failure or expiry discards the trial without changing the incumbent. |
| Route admission and cache | Rebuilt sequences still use `coverage_candidate` and the full scheduler. Each backbone construction starts a new path/vehicle cache against its immutable trial routes; a successful repair clears neighborhood signatures. No cache is carried across changed route contexts. |
| Coupled transfer authority | The repair does not bypass the existing transfer coordinator. Derived inner route scheduling remains subject to normalization and final verification against the original coupled problem; the new module supplies no independent transfer-feasibility certificate. |
| Allocation | The caller lends the repair half of the already capped ejection slice, then restores the ejection deadline and finally the caller's deadline. It does not create a fresh optimization allocation. Checks are cooperative and do not establish a hard 20-second backend wall limit. |
| Build helper | The formatting array conditionally includes `backbone_repair.rs`. Initial capture, post-validation full-map comparison, selected-test hash checks and compilation from the initial snapshot remain intact. |

Four private repair regressions were inspected for strict-subset rejection,
whole-job/frozen closure, a successful verified rebuild and failed/expired
rollback. They were not executed by this reviewer. Native validation and timed
12d outcomes were pending during source inspection. Root subsequently reported
focused tests, Clippy and the source guard passing; timed outcomes remain outside
this source review. This receipt makes no runtime coverage, performance or
independently executed new-core test-pass claim.

| Follow-up source | SHA256 |
|---|---|
| `engines/routeforge-v3/src/backbone_repair.rs` | `2637b1df1d531e8f02e40e02beea25bb9c505bad76de781d9ea5ebe6accd495d` |
| `engines/routeforge-v3/src/coverage_backbone.rs` | `c5cb2272c82f6ed63338a1675e6d04b05e4bc0463e24da1e0231cd844c96e565` |
| `engines/routeforge-v3/src/solver.rs` | `e2579636ed82eae53b4f79f55c01d62f09b33c1fc29ac28099eb6e77db277734` |
| `engines/routeforge-v3/tests/coverage_backbone.rs` | `63b577443a869a9a64c9d5500feb093b01093dd52a234b2b82932b331fdc4373` |
| `work/build-fleet-coverage.sh` | `9394ff8dd53c84c0c030340af56009a42465784d87fe3c0739f651f554bea31a` |

Only this receipt was edited. No production/helper/test source, native execution,
build, test, Git operation or heavy artifact parsing was performed by this reviewer.
