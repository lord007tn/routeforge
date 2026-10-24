# Independent caller audit of late event-order repair

21 October 2026. Source-only review of the active 12p-late proposal against
immutable `candidate-12p-source`. This receipt extends [REVIEW-12P.md](REVIEW-12P.md)
only for the changed invocation. No native execution, tests, builds, Git commands
or large result parsing were performed by this reviewer. Production sources were
not edited.

No material caller-level state, accounting, cache or deadline defect was found.
The complete source difference consists of removing the call after
`Assignment::run` inside `construct` and adding one call after the initial
`ejection_repair`, conditional on advanced constraints and remaining unassigned
work. The event-order helper body and its tests are unchanged.

- The new caller passes the actual current state after append, ordinary repair
  and transactional ejection repair. It does not reconstruct the earlier
  backbone or operational seed. Accepted earlier work, observed custody and
  actual prefixes therefore form the insertion context. Each helper trial uses
  that current route, filters newly served jobs from pending proposals, preserves
  every old job's complete ordered activity vector, and commits only a strict
  subset reduction of missing work with an improved existing state objective.
- `ejection_repair` restores its incoming deadline on every normal completion.
  Immediately before ejection that deadline is `construction_deadline`, which
  lies inside the original repair interval. The new helper receives this same
  construction deadline and takes only one quarter of the remaining interval.
  It restores that deadline before the caller restores `repair_deadline`.
  No extra optimization time or separate global allowance is introduced.
- If ejection consumes the construction interval, the helper's expired entry
  path returns the unchanged state without scheduling. Fresh route scheduling
  and the final pre-commit expiry check remain inside the inherited subdeadline.
  Existing coarse sections, such as cloning and sorting, still require measured
  wall-time verification; this source review is not a universal hard-deadline
  certificate.
- `fast_mode` is reset before ejection and remains false for the helper. Its
  `coverage_candidate` performs a fresh complete rich schedule and increments
  `Search.evaluations`; it does not consume an earlier assignment cache. Moving
  the call cannot reuse a stale owner/prefix cache or impose a new owner lock.
- The new location reaches incomplete rich cases even when the earlier
  temporal-backbone branch was not selected. It remains bounded by the helper's
  existing lane, cohort and trial caps. This broader caller coverage changes
  search behavior and must be measured; it establishes no route-quality gain.
- Inner route scheduling retains its route-local scope. Cross-route transfers
  and original observations continue to require the unchanged outer coordinator
  and fresh original-world verification. This caller change does not implement
  additional unsupported constraint families.

Reviewed active SHA256 values (before root-owned build/freeze):

| Artifact | SHA256 |
| --- | --- |
| `engines/routeforge-v3/src/solver.rs` | `9b8a3d903317331c2aef6afca949623217bc85830a697e184f199a51a4c5b8ea` |
| `engines/routeforge-v3/src/coverage_backbone.rs` | `197461a208f924f7acfb7528a695cc63ac57cb0004b23baa608f73fd22ef7b38` |
| Frozen 12p solver before new call | `d67e06b83945d00d3ff5d9a70530d0a3d8e7e2c90c9a30d7fe973cb1cc0865b0` |
| Frozen 12p backbone before removal | `40c873ceb0bb43fb30f7b49b687fa5251362e8eb9d31a883c60227d01855a886` |

Cleanup: no actionable slop found in the two changed call sites. No code changed.
Full coverage, model equality, original-world replay, source/build identity and
matched CPU/time qualification remain root-owned independent checks.
