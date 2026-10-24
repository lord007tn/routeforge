# Independent source audit of candidate 12j

Date: 21 October 2026. Source-only comparison of immutable 12j against immutable
12i2, following the [constraint contract](CONSTRAINT-CONTRACT.md). Scope:
internal operational source vertices, actual-anchor availability, spatial
alternating proposals, bounded graph expansion and their regressions. No solver
source edits, native execution, tests, builds, Git commands or large result
parses were performed by this reviewer.

## Result

No material source-level job/accounting, physical-constraint, cache or expiry
transaction defect was found. The new source vertices are an algorithmic search
device; their one-owner path affiliation must not be described as a new
business eligibility restriction or as evidence that all free assignments were
exhaustively searched.

- One internal seed is added per retained operational anchor. It contains no
  job, activity, service or quantity and never becomes an input stop or synthetic
  hard time window. Availability comes from the actual last emitted activity
  departure, or the residual vehicle shift start when no activity exists. The
  retained route is still supplied separately, exactly once, to rich scheduling.
- Each source belongs to its actual vehicle. Linking future work to it
  nominates a route from that vehicle's real observed/prefix context. This
  narrows that proposed path's owner list through intersection, but does not
  modify original future job allowlists or physical eligibility. Failed paths
  can still split into future blocks and ordinary repair can reconsider missing
  work. This is a heuristic affiliation, not a global free-assignment guarantee.
- Sources precede future vertices in rank. They cannot become later targets:
  ordinary start buckets exclude sources, spatial targets require a real first
  activity, and all new edges point to a strictly later rank. Seed-to-seed or
  backward arcs cannot form. Complete-cover visited checks retain every source
  and real block exactly once. Empty-source distance-cap exemption admits no
  real travel; actual nonempty routes still pass the complete scheduler.
- Spatial expansion starts from complete-cover tails and follows predecessor
  alternatives. It uses immutable genuine owner intersections, supplied travel
  and real place-window unions only to nominate new edges. Each visited row
  accepts at most 16 new edges after examining at most 64 ranked proposals.
  The row scan itself is clock-bounded; these are not exhaustive feasibility
  searches or lower-bound certificates under time-dependent conditions.
- The expanded graph is a clone. Both baseline and trial decompositions require
  complete covers. Trial adoption requires a known full owner matching and a
  smaller relaxed deficiency, or equal deficiency with an improved complete
  cover. Unknown or expired trials cannot replace the baseline. Added graph
  work uses a fraction of the existing remaining deadline and adds no runtime
  allocation.
- Internal sources emit no stops, so assignment/cache keys still refer to
  immutable paths against unchanged initial routes. In fallback block ordering,
  sources sort before real activity blocks. Every final assigned or merged
  sequence goes through the existing rich scheduler. Frozen custody/history,
  prefix, cargo/passenger mixing, exposure, driver/fuel/travel constraints and
  outer original-world transfer coordination remain unchanged.

The new source regressions inspect a physical short-vehicle/custody anchor,
independently verified complete output with unchanged future allowlists and
problem bytes; a cross-location alternating rewire preserving every vertex;
and physical Hall repair while path count equals fleet count. The reserve
vehicle can remain unused. Actual test execution is root-owned and is not
asserted by this source receipt.

## Source-confirmed quality limitation in the existing assignment stage

`Assignment::run` still splits a multi-block path immediately when augmenting
owner assignment fails. An occupied-owner/Hall failure does not prove that the
intact path is physically infeasible. Only unsplittable leaves enter the final
merge-with-assigned-route fallback; the intact parent is forgotten. Splitting
can increase owner demand and scatter children before that whole path gets a
chance to share an assigned route. A staged whole-path matching, whole-unmatched
merge, then split repair is a concrete alternative for the next experiment.
This is an algorithmic quality hypothesis, not a constraint-preservation defect
or an established runtime fix. No production edit was made here.

## Source identities and cleanup

Current active backbone matched immutable 12j at inspection. Frozen file hashes:

| File under `engines/routeforge-v3/src` | SHA256 |
| --- | --- |
| `coverage_backbone.rs` | `e9402b5da7b650003658cbd396263cce7792b052c74534710fa03656279c2976` |
| `pickup_matching.rs` | `0521b3709ab8105c700c0734046641de8326760ae3e856d7054108859810cc4c` |
| `solver.rs` | `d67e06b83945d00d3ff5d9a70530d0a3d8e7e2c90c9a30d7fe973cb1cc0865b0` |

Matcher and solver are unchanged from 12i2. Cleanup: no actionable slop found
in the added source; no code changed. Checked: source diff, callers, index and
state transitions, tests by inspection and hashes only. Original-model
equality, fresh native replay, complete required coverage and measured resource
budgets remain independent runtime evidence. Wider unsupported/unmeasured
constraint-contract capabilities remain explicit.
