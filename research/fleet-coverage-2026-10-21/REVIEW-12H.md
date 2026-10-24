# Independent source audit of candidate 12h

Date: 21 October 2026. Read-only comparison against immutable candidate 12g,
following the [constraint contract](CONSTRAINT-CONTRACT.md). Scope: the new
`bridge_fragments` operator, its construction hook, diagnostic and regression.
No solver source edits, tests, builds, optimizers, Git commands or large result
parsing were performed by this reviewer.

## Result

No material source-level constraint, accounting, ownership, cache or transaction
defect was found. Actual coverage and measured budget compliance remain open
until root-owned benchmarking and fresh replay complete.

- The operator consumes two distinct paths from the existing disjoint block
  cover and constructs their ordered whole-path union. Removing the higher
  index before the lower index with `swap_remove` removes the intended old
  entries; the first removal cannot move the lower entry. Appending the union
  preserves every old block exactly once. No job/activity definition or
  unassigned record is deleted by the operator.
- Shared-owner and temporal/distance calculations nominate possible bridges
  across spatial gaps. They are proxies. Acceptance requires at least one
  `coverage_candidate` result for the retained operational route prefix plus
  every activity in the combined path. This is the unchanged rich scheduler,
  including cargo/passenger occupancy, capacity, windows, service, route bounds,
  driver calendars/handovers, fuel and exposure as declared in the request.
  Incompatible cargo can reuse the same vehicle sequentially only when the
  scheduler accepts its occupancy timeline.
- A successful witness does not become an owner lock: the appended path retains
  every owner from the normal complete-path constructor. Final owner matching
  reschedules candidates against the unchanged initial route. Observed/frozen
  work and accepted prefixes remain in those initial routes; the operator does
  not seed new anchors or mutate canonical constraints, custody or history.
- Each path nominates at most 16 destination heads; each proposed merged path
  tries at most eight ranked owners for its witness. Other owners remain in the
  merged path's final candidate list. Failed nominations or witnesses are
  bounded-search outcomes, not infeasibility certificates.
- The operator temporarily uses one quarter of the remaining existing
  construction interval, checks that clock through proposal/witness loops, and
  passes it into rich scheduling. It restores the original deadline after every
  normal loop exit. Before entering the temporary slice, its early return
  changes neither the deadline nor the paths. It adds no new runtime budget.
- No partial candidate path replaces its parents: both parent entries change
  only after a complete union has a scheduled witness. The assignment cache is
  created after bridge selection, so none of the old path IDs or witness routes
  can leave stale cache entries. Existing original-world transfer coordination
  and native replay obligations are unchanged.

There is a search-quality limitation rather than a safety defect: one owner's
bridge witness does not prove that all other paths can still receive distinct
owners. The operator can restrict joint assignment opportunities by committing
to a combined block order. It therefore has no proven final-coverage floor
against 12f/12g, even though it preserves complete work accounting and physical
admission. Matched measured coverage must decide whether to retain it.

The new regression checks the concrete three-fragment-to-two-path physical-gap
case, an accepted prefix, refrigeration, incompatible cargo used sequentially,
free future allowlists, unchanged problem bytes, restored deadline and an
independent verifier with known total distance. The driver calendar is present
but its forbidden interval does not bind the successful route; the test alone
does not establish negative forbidden-hours handling. Existing separate rich
driver/transfer/exposure regressions and measured native replay remain required.
This reviewer inspected the assertions but did not execute them.

## Byte identities

Current files matched immutable `candidate-12h-source` copies at inspection:

| File under `engines/routeforge-v3/src` | SHA256 |
| --- | --- |
| `coverage_backbone.rs` | `41af9adbaaa66324c6739a7efd6566b30b88c374273a36a76543625a56c749d7` |
| `pickup_matching.rs` | `0521b3709ab8105c700c0734046641de8326760ae3e856d7054108859810cc4c` |
| `solver.rs` | `d67e06b83945d00d3ff5d9a70530d0a3d8e7e2c90c9a30d7fe973cb1cc0865b0` |

The matcher and solver are unchanged from 12g. The bridge, hook, diagnostic and
test are confined to the backbone. This receipt must be refreshed for affected
source or caller/contract changes.

Cleanup result: no actionable slop found; no code changed. Checks performed:
source diff, callers, accounting/index transitions and hashes only. Full cold
coverage, original-model equality, fresh replay and resource compliance remain
separate runtime evidence, and the wider contract's unsupported/unmeasured
capabilities remain explicit.
