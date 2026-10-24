# 13g3 test adaptation and source binding

21 October 2026. **Source-only PASS** for the test-only correction after increasing the component-attempt cap. No native execution, tests, build, optimizer or result parsing was performed by this reviewer. The production limits-only analysis remains in `work/fleet-coverage/COMPONENT-REBUILD-LIMITS-REVIEW.md`; the initial 13g source binding remains separate.

Snapshot: `work/fleet-coverage/candidate-13g3-source`.

| Source | SHA256 |
|---|---|
| `SOURCE-MANIFEST.json` | `baf114261a8931d5c126805bd1b38c7b4668c4972f61f3942157670fec7b9bc1` |
| `engines/routeforge-v3/src/component_rebuild.rs` | `73b2f882e844b201a456038ac206b5ad0ec361df3ee92d070c738085d219c6e7` |
| `engines/routeforge-v3/src/coverage_backbone.rs` | `051bb6c758566c20604e0caa80d3439154ae7ead42848a844da06ab19c34fe1f` |
| `engines/routeforge-v3/src/solver.rs` | `0ba2f806e35a022e40d4b058e23ae0038d2e84cf9944e4c0f82d25ef32bfbf01` |
| `engines/routeforge-v3/src/pickup_matching.rs` | `9450b7b0719e72e9925fe3238ee61c606163322c338fee9001fd5c16bbaf5265` |

I read the complete formatted diff against immutable 13g. It changes only assertions in `persistent_root_rotation_avoids_restarting_a_failed_root_after_each_success`:

- The recorded attempts must begin `[0,1,2,3]`; every subsequent attempt must target the sole remaining unreachable root 0; total attempts must remain within `MAX_COMPONENTS`.
- The persistent next-primary rank for root 0 must equal its actual frequency in `attempted_roots`, replacing the old hard-coded one-attempt expectation.

This follows the controller exactly: rank increments occur before primary nomination, including attempts whose higher primary rank has no candidate. The ordered-prefix assertion ensures the following `[4..]` test slice is reached only after at least four attempts have been established. Full physical missing output, independent public verification, actual native-delta equality, API/native caps and the second full-wrapper verification remain unchanged. The source does not relax the unreachable root's geometry/time window, remove any old obligation or change a runtime branch to force the test through.

Production code and all other test logic remain byte-identical to 13g; carrier, solver and matcher retain their existing hashes. Therefore the only algorithm delta from v2 remains the same three internal constants: 60 free jobs, 16 attempts and 384 API calls, with the native cap/phase/physics/publication unchanged.

Root reports 13g failed the prior exact-four-total-attempt assertion and retained that failed source/log. The intermediate 13g2 changed the sequence assertion but still carried the old one-primary-rank expectation; it is separately retained. Neither source-only PASS nor a partial failed test run is a release/pilot pass. Root owns 13g3 native validation and any later measurement.

The historical `[0,1,0,2]` starvation counterexample concerns the original four-attempt budget. Under the new sixteen-attempt budget, this fixture proves fair first-four ordering and preservation of unreachable work; it does not prove that the earlier restarting policy would necessarily miss root 3 after sixteen attempts. Likewise the unchanged historical 32/33-job fixture now exercises avoidance of unnecessary work, since both counts fit the new 60-job cap. These scope distinctions must remain in reports and paper material.

No active, frozen or author-owned source was edited by this reviewer. All original-world constraint, resource and full-coverage acceptance conditions remain unchanged; no runtime outcome is asserted here.
