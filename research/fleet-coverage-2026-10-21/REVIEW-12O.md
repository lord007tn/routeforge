# Independent source review: complete-cover bundle exchange

Reviewed 21 October 2026. Final source SHA256, read and verified:
`1FBFDD9E03A819CDC19615A155E780AA7CBABAE2D0A56D0CE1CBD90D1FA96C31`.
Target: `coverage_backbone_pair_exchange.rs`, candidate 12o based on 12k.
This is a source-only review. No native optimizer, compiler, tests, Git commands
or large result parsing were run by this reviewer.

## Decision: source review passed

No outstanding job-accounting, model-mutation, custody, owner-locking, cache or
proposal-publication expiry issue was found in the final source. This approves
its source safety for the root's native validation and matched benchmarks; it
does not establish that those tests passed or that route coverage improved.

One bounded-phase issue in initial SHA
`D9B59705E4A35A791EA8CB8C4BDF434A2C83EEC59DEB3938FE54675867E72440`
was reported to the root and author: after relaxed owner
matching, `complete_cover_score` can return a score without rechecking its phase
deadline; the caller can then commit that improving proposal without a final
clock gate. The final source now checks the deadline after relaxed matching,
before returning its score, and immediately before committing an improving
proposal. An expired trial remains unknown and leaves the previously selected
complete cover intact. Both gates were re-read in the final hash. This finding
was not evidence of a physical constraint violation or measured timeout.

The final boxed `BundleEdit::Exchange` payload is constructed with `Box::new`
and consumed with `zip(*joined)`. This reduces enum payload size while retaining
the same two block values, slot assignments and append-only block identifiers.

## Accounting and immutability checked

- A scored candidate must contain exactly the original expected future job set.
  Repeated jobs, foreign jobs, duplicate activities, out-of-range activities,
  omitted activities and activity-count overflow reject the proposal score.
  Expected-job duplicates also prevent entering exchange search.
- Unpairing substitutes the two original whole-job children for their bundle.
  Four-cycle exchange requires four distinct children and passes every new pair
  through the existing join guards. No required activity is deleted or made
  optional. Children, original blocks and canonical problem data are unchanged.
- Rejected trial bundles append to `blocks`; existing block indices never change.
  The 32-trial cap bounds this metadata growth. Accepted `selected` and `paths`
  change together; stale edits are discarded immediately after an acceptance.
- Final `Assignment` starts with a new empty cache after all exchange edits.
  Its route keys therefore cannot reuse a cached old-bundle sequence. Later
  assignment splits append new path IDs as before.
- No request, vehicle, cargo rule, passenger rule, observation, accepted prefix,
  required-job list or genuine owner allowlist is mutated. The exchange stage
  handles only future blocks; final scheduling still prefixes each actual
  operational route. An owner in a relaxed path graph is not a locked assignment.

## Objective and deadlines checked

The proposal comparison is lexicographic relaxed owner deficit, path count, then
minimum-owner closed static distance. Pair count is not its objective. Signature
round-robin pools use original bundle owner lists rather than distance-pruned path
owner lists. This improves nomination diversity without adding an eligibility
rule. Geometry/time continuity still enters through rebuilding `chains`.

The stage takes one quarter of the remaining construction allocation, with at
most 32 trials; it restores the original deadline on its return paths. It adds
no external CPU/time allocation. It can consume discovery time that final rich
assignment would otherwise use; whether this improves coverage is a benchmark
question. A later interrupted trial retains the last complete improving proposal,
which can be different from the original baseline. No partial cover may win.

These are search proxies. Lower owner deficit or a complete static matching
does not certify windows, exposure, fuel, driver calendars, service, traffic or
coupled transfers. Final rich assignment and original-world replay remain the
acceptance authorities. Missing or proxy-filtered jobs remain explicitly in the
outer unassigned accounting; bounded discovery is not infeasibility evidence.

## Test-source assessment

The new tests are meaningful rather than implementation mirrors:

- Two individually schedulable mixed bundles share only the refrigerator. A
  four-job mate exchange restores refrigerator/plain ownership, full physical
  verification, free future owners and the unchanged canonical request.
- Unpairing restores a refrigerated temporal continuation despite increasing
  the selected block count; final assignment is physically replayed.
- An omitted whole-job cover cannot obtain a score. Expiry at entry retains
  the exact original paths and block count.

Existing prefix/cargo/driver bridge tests remain in the file. The new tests do
not themselves establish dynamic large-case coverage, every constraint at
scale, mid-evaluation expiry behavior or measured runtime. Their execution is
the root's responsibility. No novel algorithm or optimal rich routing claim
follows from this review.
