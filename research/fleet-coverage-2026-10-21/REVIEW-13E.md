# 13e actual-source review

21 October 2026. **Source-only PASS** for the composed component-reconstruction experiment. This receipt binds the actual formatted snapshot to the independently reviewed prototype in `work/fleet-coverage/COMPONENT-REBUILD-REVIEW.md`. No native code, tests, build, optimizer, Git operation or large result parsing was executed by this reviewer.

## Actual snapshot identity

Snapshot: `work/fleet-coverage/candidate-13e-source`.

| Source | SHA256 |
|---|---|
| `SOURCE-MANIFEST.json` | `efaec547a642bffd26cdc60ea9bae4156cb1a7a6eca139e33d0ad18c79c71c81` |
| `engines/routeforge-v3/src/component_rebuild.rs` | `231953efb9367e914e5f07911ebe0789d1c3cef8de3b01c8890d16d31b575601` |
| `engines/routeforge-v3/src/coverage_backbone.rs` | `051bb6c758566c20604e0caa80d3439154ae7ead42848a844da06ab19c34fe1f` |
| `engines/routeforge-v3/src/solver.rs` | `0ba2f806e35a022e40d4b058e23ae0038d2e84cf9944e4c0f82d25ef32bfbf01` |
| `engines/routeforge-v3/src/pickup_matching.rs` | `9450b7b0719e72e9925fe3238ee61c606163322c338fee9001fd5c16bbaf5265` |

I compared the actual carrier and solver against immutable 12q. The carrier adds only the `component_rebuild.rs` child module and forwarding function. The solver adds only the guarded three-line call immediately before existing `rich_improve`, inside the unchanged `jobs > 16`, `max_iterations > 0`, live-clock condition. The call passes the already calculated absolute `rich_until`; no new phase, worker, CPU, configuration, owner or candidate budget is allocated. The matcher is byte-identical to frozen 12q.

I compared the formatted actual module against the frozen prototype (`d9f79582008a59c4dd7111eb72128751c49fe7ec92ee4a8df93c1c8550331b1d`). Token-level differences were read: rustfmt whitespace, trailing commas, closure-body braces and test import ordering. No behavior/constant/guard/test-logic change was found. The complete module's factual fixing, actual old activity vectors, whole-owner closure, native routes, independent global accounting, transfer veto, shared caps and final phase clock are covered in the companion review.

An archived unreferenced `oracle_columns.rs` file remains in the snapshot directory; the carrier's module graph does not reference it. This is not an active mixture with the prior column experiment. Root plans to move it outside the active engine during final cleanup and must retain its frozen prior source rather than delete that evidence. Source identity must be regenerated/revalidated for any such active-tree cleanup, even when the compiled module graph is unchanged.

The prototype provides no solution path that bypasses rich route scheduling and complete-old-job closure. Partial labels never publish. All canonical constraints remain in the unchanged model/scheduler; original-world residual replay remains the external coupled acceptance authority. Model-admission gaps and untested large-case capabilities remain as recorded in `CONSTRAINT-CONTRACT.md`.

Root reports focused native validation (61 library plus 159 integration tests), strict Clippy, source guards and release build passing, then a matched pilot with full 5k coverage, 4,849/4,853 at 10k, zero replay violations and exact model/accounting checks. Root reports no expiry but no completed reconstruction despite five native root insertions; eager 32-job closure rejected 1,337 owner-options. Those counts are root-owned execution evidence, not independently parsed here. This review neither claims full 10k coverage nor interprets bounded failure as infeasibility.

The final `candidate_ready` diagnostic precedes logging and the final phase-clock publication check. Use emitted optimizer results and replay receipts for actual acceptance. Frozen prototype, actual snapshot and prior experiments were preserved without source edits by this reviewer.
