# Exact live proposal owner ranking component

This standalone crate changes no engine source, selector or production binary.
It tests only the owner shortlist in `solver.rs::Search::proposal` (lines870–958
at the source checkpoint). It neither inserts a job nor optimizes a route.
Full rich scheduling remains outside this component. No quality, HGS,300ms
planning or3s submission result is claimed.

## Exact expression and finite domain

For an explicitly supplied sorted unique eligible owner list, first apply the
original per-activity existential place/window/vehicle-compatibility test,
stop-count test and first-visit initial-load test. This is a necessary coarse
filter, not complete route feasibility. Multiple windows and alternative places
are retained; scoring still uses the **first place** of each activity, exactly
as the current heuristic does, even if a different place made the filter pass.

For surviving owner v and queried first activity location q:

```
r(v)=min(distance(start(v),q), distance(first_place(s),q) for s in row(v))
     + (fixed_vehicle_cost if row(v) is empty else 0)
L=max(candidate_vehicles,min(4*candidate_vehicles,64))
```

Keep the L smallest `(rank.total_cmp,vehicle_index)` values. Preserve the best
eligible empty owner, adding it with a displayed rank of zero if it was outside
the L; then move its record to index `min(candidate_vehicles,remaining_length)`.
That unusual zero/reposition behavior is part of the existing contract.

The index admits only finite nonnegative SyntheticEuclidean arc costs with
optional finite positive rounding and nonnegative fixed charges. It refuses
matrix travel and overflow-prone geometry rather than substituting planar
distances. The full model still holds traffic, fuel, onboard loads, gender,
precedence and locks; these fields are not deleted. Ranking itself only uses
the same static geometric distance that Network::distance uses. Actual route
feasibility is never inferred from the rank.

## Index and stopping proof

The engine's existing public `spatial::KdTree` indexes immutable physical
coordinates. Each location has a sorted current owner membership set containing
vehicle starts and first-place locations of all current stops. Route replacement
updates removed/added membership and current stop/load metadata; position shifts
need no geometric cache invalidation. Duplicate visits to one location are
deduplicated because a minimum is unaffected by multiplicity.

The query applies current owner filters and separately calculates the best
eligible empty owner. It requests32 physical neighbors, then doubles that count
until complete or proved sufficient. Earlier prefixes are stable under the
tree's distance/location-ID ordering. If the last returned rounded distance is
**strictly greater** than the current Lth best owner score, every unseen point
has no smaller raw distance, no smaller rounded distance, and a nonnegative
empty-owner surcharge. None can enter the retained set. Equality must continue:
rounding can tie farther locations belonging to a lower owner ID. This argument
also covers owners seen already whose closer point has yet to be visited.

All eligible owner metadata is still checked per query. This is not a
sublinear guarantee: the worst query visits every physical location, and cold
index setup/storage plus per-location memberships can dominate a small batch.
Nearest-tree calls have no inner cancellation callback. The component checks
before/after each bounded expansion and before publication, and returns no
partial shortlist on observed expiry. It makes no hard OS deadline claim.

`full_scan` independently reads original route rows and Network distances and
uses the current bounded owner heap, without building membership metadata. Its
Network is constructed once as common setup, not once per query.

## Extraction and run

The extractor reads one archived request AND its actual archived result, invokes
the public `verify_replan`, and uses the original published residual/route rows.
It does not call solve or reproduce private seeded-state fallbacks. Every
actually unassigned residual job is retained, including zero-eligible queries.
Zero pending jobs yield explicit `not_exercised_zero_pending`, not a success.
These are published-state ranking snapshots, not actual next Search proposals.

The existing bus-5k/10k labels refer to activity-scale inputs. Both declare10000
vehicles; the wave01 requests have2512/5012 jobs before residual compilation.
They must not be described as5000/10000 pending requests. The current archived
published solutions each have five unassigned jobs, per root's metadata check.

Root owns all compilation and execution. From this folder:

```
cargo test --release
cargo build --release
target/release/live-owner-index extract REQUEST RESULT FRESH_FIXTURE.json
target/release/live-owner-index run FIXTURE.json FRESH_RESULT.json
```

See [the fixed-work protocol](protocol.md) for exact inputs, timing scope and
failure retention. Nine authored unit tests include hand-known ties/forced
empty placement, actual early stopping versus complete rounded-tie expansion,
membership/owner/index changes, load-only revival, stop/window/place filters,
empty/subset eligibility, explicit cancellation and tiny grid equivalence.
They remain unexecuted until root QA.
