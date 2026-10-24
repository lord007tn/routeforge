# Independent source audit of candidate 12e

Date: 21 October 2026. Scope: read-only comparison of the current
`coverage_backbone.rs`, `backbone_repair.rs` and their `solver.rs` callers against
the immutable `work/fleet-coverage/candidate-12d-source` copies. This review
follows the [constraint contract](CONSTRAINT-CONTRACT.md). No solver source was
edited, and no native build, test, optimizer, Git command or large result parse
was run by this reviewer.

## Result

No material correctness or constraint-preservation regression was found in the
12d-to-12e source changes. This is a source-level finding, not evidence of full
coverage, optimality, matched-budget completion or runtime replay success.

| Concern | Source evidence and conclusion |
| --- | --- |
| Global missing-work accounting | `pending_neighborhood` temporarily selects only missing jobs sharing an eligible owner with the root, with the original root retained. `repair` saves the full original missing set, adds all lifted whole jobs to the local trial, and restores every excluded original missing record before comparing the result. `strict_subset` requires a duplicate-free proper subset of the complete original missing set. A previously served lifted job left missing therefore prevents commitment. |
| Required jobs and complete activities | Root diversity is restricted to the same protected/priority tier before any lower tier. It changes at most four selected roots, not the protected set or objective. Whole-job suffix lifting removes every stop of a selected job, and construction forms complete job blocks. The shared scheduler rejects duplicate activities, precedence violations and any partial job. No required-job or activity definitions are removed. |
| Custody and accepted history | `Search.frozen` marks every already-onboard job and every job named in any accepted prefix. Such jobs are never lifted; a missing frozen job causes local repair to decline. The retained route prefix is rescheduled intact. These changes do not mutate observations, loading clocks, odometers, completed work, driver history or the canonical problem. |
| Free assignments | The changed nomination order puts a root's directly eligible vehicles first but retains indirect nominations sharing possible owners. The changed assignment order sorts the existing path owner list by retained anchor length, then distance fit and estimates; it does not truncate that list or introduce owner allowlists. The immutable shared eligibility lists remain sorted/deduplicated by the unchanged eligibility builder. |
| Full physical scheduling | Every cleared retained sequence and every assigned or merged backbone sequence still enters `coverage_candidate`, which calls the existing rich `schedule` with the unchanged problem/network and shared deadline. Cargo/passenger occupancy, capacity, eligibility, precedence, places/windows, service, travel/conditions, shifts, distance/stop/duration bounds, fuel, drivers/handovers and exposure are not replaced by the construction proxies. Proxy rejection may miss a feasible route; it does not certify infeasibility or admit a violation. |
| Coupled transfers | The public solver still routes coupled requests through the unchanged transfer coordinator, and that coordinator's final result is verified against the original problem. The inner uncoupled construction does not establish cross-route validity by itself. Fresh original-world replay remains required for every measured arm. |
| Cache validity | The assignment cache remains local to one construction with immutable initial routes, problem/network and append-only path IDs. Owner ranking changes neither the cached sequence nor its route context. A failed or expired admission is never interpreted as global infeasibility. Subsequent constructions create a fresh cache. |
| Transaction and clock safety | Local changes stay in a cloned trial until strict-subset and full-objective improvement checks pass. Failure, expiry or unsuccessful reconstruction leaves the incumbent untouched. Repair uses the caller's existing clock and retains four roots, three lifted routes and the existing job/activity caps. It does not extend a deadline. The unchanged caller restores its ejection and overall deadlines after the repair slice. |

The added regressions are meaningful source checks: distinct eligible-owner
pools within one priority tier, preservation of higher-priority tiers, an
expired selection clock, and explicit restoration of an unrelated unavailable
cargo job while improving another job. Their execution is owned and reported by
the root agent; this reviewer did not run them.

## Source identities

All three current files matched their immutable `candidate-12e-source` copies at
the time of inspection. SHA256 values below bind this review to the exact bytes.
Any subsequent source or relevant caller/contract change invalidates the
affected part of this receipt.

| File under `engines/routeforge-v3/src` | Candidate 12e SHA256 | Immutable 12d SHA256 |
| --- | --- | --- |
| `coverage_backbone.rs` | `48c3efb111dbacdd5bf9405ba4e0ff7cd98d775b8057af8df86f161474e5cf8d` | `c5cb2272c82f6ed63338a1675e6d04b05e4bc0463e24da1e0231cd844c96e565` |
| `backbone_repair.rs` | `98b869403557d3422e7712b3ff0355783de72f4af9a46e2c56befcd5d1340b55` | `2637b1df1d531e8f02e40e02beea25bb9c505bad76de781d9ea5ebe6accd495d` |
| `solver.rs` | `e2579636ed82eae53b4f79f55c01d62f09b33c1fc29ac28099eb6e77db277734` | `e2579636ed82eae53b4f79f55c01d62f09b33c1fc29ac28099eb6e77db277734` |

## Additional build-helper inspection

The small `work/build-fleet-coverage.sh` validation-source capture change was
also inspected without execution. Helper SHA256:
`10b8908f0cab61387cc396f37b20a1b724091a7808fedd0aa4d1af48f9472737`.

Before validation it copies every `.rs` file recursively under the integration
test directory into the immutable candidate snapshot, checks copied bytes, and
records `VALIDATION-TEST-SOURCES.json`. After tests and Clippy it requires the
entire current test file set and hashes to match that initial inventory, in
addition to the existing compiled-source and selected-target checks. A change,
addition or deletion causes failure before the release build. The release build
continues to use the captured source tree. The separate test manifest is not
added to the unchanged compiled-source identity map, so validation provenance
does not silently redefine the existing baseline identity convention. The helper
also records a hash of that validation-test manifest in its receipt. No material
issue was found in this change. This establishes source-file retention guards;
it does not by itself attest all external fixtures, dependencies or test runs.

## Cleanup result and limits

Found: no actionable slop in the changed hunks after checking the existing
callers, eligibility ordering, scheduler admission, transfer verification and
new regression assertions. Changed: none. Checked: source diff, caller traces
and file hashes only. Root-owned focused/full tests, unchanged-model audits,
native original-world replay and the matched-resource runs must supply runtime
evidence separately. The broader unsupported/unmeasured requirements in the
constraint contract remain explicit; this review does not turn omitted fuel or
business terms in a benchmark into exercised constraints.
