# Independent source and integration audit of 12s

21 October 2026. Read-only comparison of immutable `candidate-12s-source` against
12r and the reviewed event-beam v2. Active solver, matcher and backbone bytes
matched the 12s snapshot at review time. No native execution, tests, builds, Git
commands or large result parsing were performed by this reviewer. No production
source was edited.

No material source-level conservation, custody, cache, coupling or expiry
transaction defect was found. Detailed helper analysis is in
`../../work/EVENT-BEAM-REVIEW.md`; scarcity transaction and
caller invariants remain covered by [REVIEW-12R.md](REVIEW-12R.md).

The actual source difference is confined to renaming the old greedy sequence
helper, its extra inner clock checks, insertion of the reviewed beam/helper
wrapper, and replacement of the event-order regression module. The entire
scarcity helper region is byte-identical to 12r, including fixed-job detection,
exact expected global owner/activity maps, pending-set accounting, rich
admission of every affected route, declared-transfer veto and final expiry
checks. Construction and other tests before the event-order module are also
byte-identical. Existing repack regression source remains intact.

The complete event-order regression module includes dynamic frozen-vector sizing,
the updated nonmixed assertion allowing direct helper rejection, direct expired
merge assertion and both new beam regressions. No invalid native nomination is
required to escape the helper merely to satisfy an old test assumption.

Solver bytes are exactly 12r, so the same incomplete-rich-problem call remains
after initial ejection and before restoration of `repair_deadline`. The inherited
construction deadline, repack quarter-slice and subsequent deadline restoration
are unchanged. The beam receives a smaller nomination interval and all direct
leaf probes use the existing Search deadline. Global actual-state validation
still occurs after all local routes are scheduled; helper template conservation
cannot substitute for it. Empty-additions routes retain their complete queues
and prefixes just like the target route.

The pickup matcher is exactly 12q; eligibility definitions and checked
lexicographic weights are unchanged. New helper probes do not increment the old
Search evaluation counter and are explicitly diagnosed separately. With at most
64 repack transactions and three affected routes, production can perform up to
1,536 direct helper probes plus up to 192 repeated outer route admissions before
expiry. These are structural upper bounds, not predicted runtime. Actual CPU,
wall time and coverage can improve or worsen; old evaluation counts are not an
equal-work benchmark. No external budget or CPU allocation is changed here.

| Reviewed artifact | SHA256 |
| --- | --- |
| Event-beam v2 prototype | `a88df221fdc770db51b82f153882ef259d34a51e79b8b5b549cb7dc705cf2ce4` |
| 12s `SOURCE-MANIFEST.json` | `c88131897adef47d9a31dda8dcf83de6e200f6b88350f96fa741a750440f60b3` |
| 12s `src/coverage_backbone.rs` | `141cabe258792aa23437af8f72103c2e79e21ae242f1a7f5c93e187eae2c88df` |
| Unchanged 12r `src/solver.rs` | `35ef0c6330f164082006cb6019678f3734dea1e5762a6f9fa42fe94c481cbeac` |
| Unchanged 12q `src/pickup_matching.rs` | `9450b7b0719e72e9925fe3238ee61c606163322c338fee9001fd5c16bbaf5265` |

Cleanup: no actionable slop found in the affected integration. No code changed.
Root owns native tests, Clippy, source/build guards and all benchmark executions.
Complete required coverage, dispatchability, exact original model equality,
fresh original-world replay and matched CPU/time qualification remain separate
requirements under the [constraint contract](CONSTRAINT-CONTRACT.md).
