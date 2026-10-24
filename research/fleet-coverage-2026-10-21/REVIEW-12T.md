# Independent source and integration audit of 12t

21 October 2026. Read-only comparison of immutable `candidate-12t-source` against
12r and the reviewed scarcity insertion v4. Active solver, matcher and backbone
bytes matched the snapshot at review time. No native execution, tests, builds,
Git commands or large result parsing were performed by this reviewer. No
production source was edited.

No material source-level conservation, custody, nested deadline, cache, counter
or coupling defect was found. The detailed v4 helper audit is appended to
`../../work/FLEET-SCARCITY-REPACK-REVIEW.md`.
This receipt establishes source scope, not runtime or coverage improvement.

The actual composition uses 12r's greedy helper, not the event-beam experiment.
Its greedy/event helper region, fixed-job/global expected-map region and
nomination/wrapper region are byte-identical to 12r, except the diagnostic field
rename to `search_schedule_calls`. Solver bytes are exactly 12r and pickup
matcher bytes exactly 12q. The affected source changes are the retained-order
insertion helper, insertion-first route admission, all-exit counter delta and
the six source regression groups. No owner definition or model field changes.

`insert_repack_route` first richly reschedules only the old jobs that remain on
the actual owner, retaining their complete global order. The original incoming
job order and its reverse are tried with the existing bounded rich insertion
routine. Root adds an independent order guard beyond v4: after insertion,
filtering emitted stops to IDs from the actual retained vector must reproduce
that vector exactly. The filter is correctly derived from `retained`, not from
the template, whose IDs include incoming jobs. The complete per-job template map
and accepted prefix must also pass before a route returns.

The insertion helper's half-interval deadline is restored after its closure on
every normal success, failure and `?` exit. A candidate obtained only as the
private interval expires is discarded; the original greedy fallback can use
the restored remaining interval. This is conservative and can discard useful
bounded search work, a quality limitation rather than an admission defect.
The helper cannot grant extra time. The unchanged late caller still receives
the construction deadline after ejection, uses the repack quarter interval,
then restores the overall repair deadline. Coarse sequence generation, copying
and sorting still require measured wall-time qualification.

All affected routes remain local replacements until the exact global activity,
within-job order and expected-owner map, strict missing subset, full state
objective, declared Search-world transfer verification and final clock pass.
Observed onboard/carry work and every accepted-prefix job remain fixed on their
actual owner. Original-world replay and the outer transfer coordinator retain
authority over history and derived synchronization; inner route success cannot
replace them. No partial insertion route or failed second/third route can leak
into the original state.

The full transaction now executes inside a closure and adds its Search
evaluation delta after every normal return. Failed retained-base, intermediate
insertion and fallback schedules are included. In this greedy-only composition
there are no separate direct beam probes; all rich schedule calls attributable
to this transaction pass through Search counter increments. The new diagnostic
field is therefore more accurate than the former one-call-per-route count.
However, sequence ranking, cloning, travel-label work and transfer checking are
not represented by a schedule-call count. Insertion can try many candidates, so
the earlier v3 maximum of three native admissions per transaction no longer
applies. The existing shared CPU/time budget remains authoritative.

Source regressions retain the original valid three-route cold repack, headroom
and nomination checks, single-blocker destination diversity, custody/capacity/
activity/expiry rollback and declared-transfer veto. The sixth adds a real
preserved-global-order insertion case where greedy reconstruction fails and
native insertion verifies a 12-metre route with unchanged model and prefix.
Counter assertions compare actual deltas rather than assumed route counts;
the test Search helper sizes frozen flags to the actual job count. Execution is
root-owned and is not claimed by this source receipt.

| Reviewed artifact | SHA256 |
| --- | --- |
| Frozen insertion v4 prototype | `f08a1a86b045c39e277b56df3b12be06e689f59a0e14638211ee20064b7da3a6` |
| 12t `SOURCE-MANIFEST.json` | `5b3ed217e523d7977e8d25e871fe06688461bd480d413bec23c077f9fbc07395` |
| 12t `src/coverage_backbone.rs` | `fdcd2ebdd6be3b407c5a3aff212fb85fed2ab43b87b203f225848e9e8e03dd25` |
| Unchanged 12r `src/solver.rs` | `35ef0c6330f164082006cb6019678f3734dea1e5762a6f9fa42fe94c481cbeac` |
| Unchanged 12q `src/pickup_matching.rs` | `9450b7b0719e72e9925fe3238ee61c606163322c338fee9001fd5c16bbaf5265` |

Cleanup: no actionable slop found in the affected integration. The closure
boundaries serve concrete deadline restoration and complete failure accounting.
No code changed. Root owns native tests, Clippy, source/build guards, benchmark
execution and fresh original-world verification. Complete required coverage,
dispatchability, exact model identity and matched resource budgets remain
independent requirements under the [constraint contract](CONSTRAINT-CONTRACT.md).
