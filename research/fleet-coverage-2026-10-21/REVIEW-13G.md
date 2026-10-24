# 13g actual-source review

21 October 2026. **Source-only PASS** for the limits-only component-reconstruction variant. See `work/fleet-coverage/COMPONENT-REBUILD-LIMITS-REVIEW.md` for mask/counter/early-return analysis and the unchanged hard-constraint contract. No native execution or result parsing was performed by this reviewer; no measured benefit is asserted.

Snapshot: `work/fleet-coverage/candidate-13g-source`.

| Source | SHA256 |
|---|---|
| `SOURCE-MANIFEST.json` | `220a61260b7ce6135add4dfb480d44a09d2d55a68b44a4e186395b8af1f80c07` |
| `engines/routeforge-v3/src/component_rebuild.rs` | `9b013ebe21f2f8b9fb2dd2ea17d28e5c46fddeb1d5d0e31b948b837c19e67e74` |
| `engines/routeforge-v3/src/coverage_backbone.rs` | `051bb6c758566c20604e0caa80d3439154ae7ead42848a844da06ab19c34fe1f` |
| `engines/routeforge-v3/src/solver.rs` | `0ba2f806e35a022e40d4b058e23ae0038d2e84cf9944e4c0f82d25ef32bfbf01` |
| `engines/routeforge-v3/src/pickup_matching.rs` | `9450b7b0719e72e9925fe3238ee61c606163322c338fee9001fd5c16bbaf5265` |

I compared complete formatted module bytes/text against actual frozen 13f: the diff is exactly free-job cap 32 to 60, attempt cap 4 to 16, and insertion-call cap 96 to 384. All tests and code below those constants are byte-identical. Carrier, solver and matcher are also byte-identical to 13f, preserving the exact 12q foundation and three-line existing-phase caller. The frozen prototype identity is `f24bb9902f1a3961de010b024d3fdd423936941db51adf3978168ec66c75d64c`.

The 60-job free set fits the existing `u64` mask with maximum shift 60/index 59. No storage or reuse logic assumes 32. Native-probe cap 8,192, four owners, discrepancy limits, model/eligibility, actual prefix/custody, exact old vectors, full-plan conservation, transfer veto and final clock remain unchanged. More internal calls/attempts consume the same original absolute phase and external one-CPU/one-worker budget; this is not an equal-API-count experiment. Cap/clock/shape failures remain unknown search outcomes and cannot become growth-triggering physical failures.

Root's validation/build was running when this receipt was prepared. Native validation, matched external resources, complete required coverage and fresh original-world replay must be established by root's source-bound receipts. Candidate-ready diagnostics remain pre-final-log metadata. All frozen and active sources were preserved by this reviewer.
