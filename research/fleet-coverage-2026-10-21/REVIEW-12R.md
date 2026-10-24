# Independent source and caller audit of 12r

21 October 2026. Read-only review of immutable `candidate-12r-source` against
12q and the independently reviewed scarcity-repack v3 prototype. Active matcher,
backbone and solver bytes matched the snapshot at review time. No native
execution, tests, builds, Git commands or large saved-result parsing were
performed by this reviewer. No production source was edited.

No material source-level conservation, custody, cache, coupling or caller-clock
defect was found. The detailed transaction and mathematical conservation review
is in `../../work/FLEET-SCARCITY-REPACK-REVIEW.md`.
This receipt establishes source scope only, not benchmark improvement.

The actual integration contains the v3 whole-job repacker, removes the early
event-order call after `Assignment::run`, and places the unused legacy
`event_proposals` and `repair_event_order` functions under `cfg(test)`. Their
existing regressions remain available in test builds. Shared event-merging,
preservation and affinity helpers remain in production for repacking. The new
wrapper's inactive-code allowance is removed because it has a real caller.
Formatting adds ordinary closure blocks/trailing commas and reorders imports;
the reviewed transaction guards and test cases remain intact.

The solver difference from 12q is one conditional call after the initial
ejection repair and before restoration of `repair_deadline`. It runs only for
an incomplete problem with advanced constraints, using the actual current state
after append, ordinary repair and transactional ejection. It cannot reconstruct
an obsolete backbone, forget earlier accepted work or reuse a stale assignment
cache. All affected routes are freshly scheduled and future ownership remains
subject only to genuine eligibility and observed facts.

Before ejection, the Search deadline is `construction_deadline`. Ejection restores
that deadline, which stays inside the original repair interval. Repacking takes
only one quarter of its remainder and restores it. The caller then restores
`repair_deadline`. If no construction time remains, the wrapper returns unchanged
state without scheduling. No external budget, CPU allocation or extra search
interval is introduced. Cloning, sorting and transfer verification retain coarse
clock sections, so actual CPU/time qualification remains mandatory.

The 12q pickup matcher is byte-identical. Its previously reviewed exact
lexicographic weights and owner-option score are unchanged. This integration
does not add the earlier whole-tour exchange, staged assignment, anchored
construction or event-beam prototypes. Rich scheduling and original-world/outer
transfer verification remain the admission authorities under the
[constraint contract](CONSTRAINT-CONTRACT.md).

| Reviewed artifact | SHA256 |
| --- | --- |
| Scarcity v3 prototype | `b1bcc4b3f68acacc66d064c2f464dea758937a98b3baccb06915d0248d8852b6` |
| 12r `SOURCE-MANIFEST.json` | `ed040d842ba1bb5659c9f7dab8434a8aeb64449ca68405679526601390580d1f` |
| 12r `src/coverage_backbone.rs` | `c4f25947c842b0850b9115e324f4677424691509cf3159c96793718c21eda5cf` |
| 12r `src/solver.rs` | `35ef0c6330f164082006cb6019678f3734dea1e5762a6f9fa42fe94c481cbeac` |
| Unchanged 12q `src/pickup_matching.rs` | `9450b7b0719e72e9925fe3238ee61c606163322c338fee9001fd5c16bbaf5265` |

Cleanup: no actionable slop found in the affected integration. No code changed.
Native focused tests, Clippy, build/source guards, original model equality,
complete required coverage, dispatchability, fresh original-world replay and
matched resource budgets are root-owned independent requirements. Unsupported
wider constraint families are not implemented or certified by this experiment.
