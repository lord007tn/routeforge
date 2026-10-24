# Primitive cost caching: correct, but slower than the existing grouped cache

The registered component diagnostic (`../../engines/tour-search/verification/primitive-cache-protocol.md`)
completes on 2026-10-18. All six frontier fixtures have identical selected
moves, affected rows, physical route states and final costs across all three
methods. Independent original canonical replay passes every constructor and
accepted prefix. The local cost cache is **not integrated**: it loses against
the actual grouped implementation on every fixture.

These are six frontiers over two reused Ghent2 datasets, not six independent
instances or a new cold route-quality screen. Each has the same64 roots,
512 fixed edges, 22528 primitive slots and512 conservative SWAP* slots.
See the complete raw summary (`../../results/competition-round5/tour-search/primitive-cache-ghent2-01/summary.json`).

| Stops / frontier | Accepted moves | Full primitive total ms | Cached primitive total ms | Actual grouped total ms | Cached / grouped |
| --- | ---: | ---: | ---: | ---: | ---: |
| 5000 /17 | 3 | 2.559566 | 2.009181 | 0.358508 | 5.60 |
| 5000 /31 | 0 | 0.592484 | 0.846925 | 0.288157 | 2.94 |
| 5000 /47 | 0 | 0.594079 | 0.661152 | 0.378274 | 1.75 |
| 10000 /17 | 2 | 1.678071 | 1.322518 | 0.449833 | 2.94 |
| 10000 /31 | 0 | 0.819330 | 1.340760 | 0.483152 | 2.78 |
| 10000 /47 | 0 | 0.806741 | 0.922608 | 0.587508 | 1.57 |

Totals include each method's state/cache setup, selection, checked apply and
final original-metric replay. Common fixture/geometry/nomination/snapshot
serialization and cross-method comparison are separate retained fields.
These are short single-run measurements, not a stable production speedup
estimate. The complete native test process takes0.47s wall,0.10s user and
0.02s system CPU, with21360KiB reported peak RSS, pinned to CPU4/one worker.
Durable supervision terminates successfully after0.491272s; owned processes
are absent. The normal production executable remains byte-identical.

## Why the extra cache does not pay here

The cached path still resolves every primitive placement on every sweep.
It performs22528 resolutions even on a fixture with no accepted moves,
whereas the grouped path checks512 family entries and uses its existing
shared terms and early capacity filters. The three-move5k fixture has
90112 primitive resolutions despite16702 cost hits and only6286 cost
recomputations. Its grouped reference performs171 family recomputations.
Those counters have different units; their ratio is not a runtime estimate.
They expose the work organization that the timers test.

Caching saves cost work on the two fixtures with changes, but does not
remove repeated resolution, signature construction and feasibility visits.
Four fixtures drain immediately. There are only five accepted moves across
all six fixtures, so this does not test long descent trajectories or the full
controller's nomination/ruin/chain behavior. No improvement is inferred from
beating the deliberately exhaustive reference in the two active fixtures.

FILO2's fine delta reuse is coupled to affected-incidence updates and
priority selection. A promising next prototype would update only cost
descriptors whose local dependencies changed and retain a priority structure
of negative deltas. Current capacity must still be rechecked; an infeasible
candidate cannot be forgotten because a later remote load change may make
it feasible. That design is not implemented or measured here.

## Verification and limits

All methods preserve the same conservative whole-route SWAP* cache and its
work counters. Local stamps contain actual moved strings, orientations and
cut/join endpoints; positions, contiguity, owners and capacity are checked
afresh. Tiny tests independently replay all admitted lengths/orientations,
including remote position shifts, load-only feasibility changes, depot
boundaries, reversal, same-owner exclusion and tied costs.

QA passes137 regular Rust tests, formatting, strict Clippy and a release test
build. The separate test binary is `4d3cd9cd6d57ea14`; the production binary
stays `53e5f325491e749d`. All22 captured source files, inputs and executable
bytes pass postflight. Root independently replays11 canonical prefix states
outside component timings, with exact coverage, clocks, loads and cost.

The first preflight correctly stops an incorrect comparison of native
integer-ID arrays with the archived restored business-route hash. Before
any native timing, it is corrected by restoring business identities and
checking that exact archived representation; the failed preflight is retained.
No native solve or output is restarted or overwritten.

The decision is `stop_component_not_faster_than_actual_grouped`. No new
production mode, fresh FILO2 quality win, large dynamic capacity or rich-policy
performance claim follows from this component diagnostic.
