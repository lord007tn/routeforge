# Independent source review of lazy selected-pair admission

21 October 2026. Read-only review of the scratch replacement
`pickup_matching_lazy.rs`, its helper and minimal parent hook against frozen
12k. No production edits, native execution, tests, builds, Git commands or large
result parsing were performed. The whole constraint contract remains binding.

## Finding

No material source-level accounting, physical-constraint, prefix-context, owner
freedom or expiry-transaction defect was found in the final reviewed scratch.
This is permission to evaluate the experiment, not evidence that its tests ran,
that it improves coverage, or that its bounded checks prove infeasibility.

- Witnesses append the full candidate pair to the **actual operational route**
  for each probed vehicle and call the unchanged rich scheduler against the
  original problem/network. Initial routes are neither replaced by empty-depot
  schedules nor mutated. The supplied prefix/custody/exposure/driver context
  therefore remains binding for every probe.
- At most eight diverse common owners are tried, ranked by different available
  physical budgets and calendars. A passing witness does not narrow the joined
  block's owner list or introduce a canonical job allowlist. `ProbesExhausted`
  means failure in those bounded contexts, not impossibility for all owners,
  alternative prefixes or longer routes. Graph deletion is local nomination
  selection only; individual jobs retain ordinary physical eligibility.
- A call gets one eighth of the existing remaining pairing allocation, shared
  across at most three checking/rematching rounds. The clock is checked before
  each probe, after each rich scheduling call, around rematching and after output
  sorting. An explicit scheduler deadline failure or expired clock is unknown.
  Unknown results are not cached as failures and restore the original complete
  baseline pairing with an empty forced-singleton mask.
- Pair-status caching is local to the immutable operational prefix/problem and
  original singleton IDs. Nominated matching returns each unordered pair once;
  the key normalizes its endpoints. No cached result crosses a construction or
  changed operational context.
- On a completed local rejection, each banned endpoint not paired elsewhere is
  emitted as an explicit original singleton with its original `used` bit set.
  A banned endpoint paired elsewhere is already used by that pair. Therefore
  the unchanged immediate greedy fallback cannot recreate a rejected pair.
  Original singleton IDs and appended joint-block IDs remain separate, with no
  appended index used against the original-sized bitmap.
- Singleton fallback retains the whole original job and all its activities.
  Unmatched vertices not incident to a rejected pair retain the existing
  fallback. Every final route is scheduled again during assignment and replayed
  in the original coupled world; a pair witness is not route admission or a
  transfer certificate. No unsupported capability is silently modeled here.

## Work-counter and quality limits

The new probes call `schedule` directly through an immutable `Search` reference.
They increment `pickup_pair_admission.scheduled`, **not** the existing
`Search.evaluations`/candidate-evaluation metric. Reporting must retain and label
these separately; the old metric cannot be described as all scheduler work.
External CPU, full pipeline wall time and process receipts remain authoritative
for the matched-resource comparison.

Atomic rollback on unknown can consume the nomination slice while retaining the
original pairing. Also, rejecting one bounded pair context can discard a useful
joint ordering that would succeed elsewhere. These are measured search-quality
tradeoffs, not physical infeasibility proofs. Full required coverage and matched
budget evidence must decide whether this prototype is retained.

## Regression inspection and cleanup

The four new source regressions check a long eligible owner despite an
incidental short owner, a pair violating the food exposure cap while its whole
singletons remain feasible, preservation of a real accepted prefix, and an
expired probe returning unknown without scheduling any owner. Actual native
execution remains root-owned.

Two test-quality issues found during review were corrected by the owner before
this final hash: the exposure comment now describes only the capped food
singleton, and the context helper excludes already assigned prefix jobs from
`initial.unassigned`. Production/helper behavior was unchanged. No remaining
actionable slop was found in this scoped source review; the reviewer made no
source edits.

## Reviewed byte identities

| Scratch artifact | SHA256 |
| --- | --- |
| `pickup_matching_lazy.rs` | `c7fd69635d270d24500321dcb085d9ac81b525c5a97089b9c989f8b70e7d4961` |
| `pickup-exchange-lazy-integration.patch` | `9bbf6b934d65372cfe212319a6ec30a2c09b52a324617bd99e3c9ca311b4b7d4` |
| `pickup-exchange-lazy-admission.rs` | `85890018c217496407ec7594fdb5297cf644e8c685caa0608cd24a5cb82db802` |

The parent hook only supplies `Some(initial)` to selection. Existing matcher
logic remains from 12k; old direct unit fixtures explicitly use `None` for that
new optional context. Any later change to these bytes or relevant callers and
contracts requires a refreshed affected-scope review.

## Corrected frozen 12n2 refresh

The root-owned initial 12n test run rejected the accepted-prefix fixture because
its locked `accepted-marker` job was absent from `required_job_ids`. The source
review above did not detect that fixture admission error; its source-only
finding was not a passing-test claim. The input validator correctly refused the
invalid fixture, and the failed 12n experiment is retained.

Reviewed the subsequent frozen
`candidate-12n2-source/engines/routeforge-v3/src/pickup_matching.rs`, SHA256
`d768462b2062831ce492abccddaa676494cca1c2421243ee0bd573ee6ce0f7f5`.
Relative to the final scratch, changes are scoped Rust formatting and the
test-only declaration
`required_job_ids = ["food", "parcel", "accepted-marker"]`. The required prefix
is now declared in the fixture instead of weakening validation. No production
admission, nomination, timeout, accounting or owner behavior changed; the
source-safety findings and separate-work-counter limitation remain applicable.
This refresh does not itself assert 12n2 test, build or benchmark success; those
native results remain root-owned.
