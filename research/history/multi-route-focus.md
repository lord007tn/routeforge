# Multi-route assignments and focused search

2026-10-18. The independent tiny-instance precheck, 107 regular Rust tests,
14 bridge tests, strict Clippy and the release build pass. All 12 registered
seed 65 outcomes validate. Focused chains improve the matched cached base at
both sizes, while FILO2 still wins. The final section distinguishes that
measured result from the source and mathematical guarantees below.

## Two-route descent can miss a better assignment

There are feasible geometric CVRP assignments where no change confined to two
physical routes improves cost, but a three-route exchange does. This is stronger
than showing that one sparse candidate edge fails to nominate one move.

The independent precheck log (`../../engines/tour-search/verification/route-chain-witness-precheck.log`)
retains two exact nearest-integer Euclidean fixtures. Each enumeration checks
every partition and order of the customers from each pair of routes, including
empty slots where capacity permits. The other route stays fixed. Every pair's
minimum equals the original whole-plan cost in both fixtures.

The unit-demand fixture has depot `(0,0)`, capacity 2 and three supplied routes:

| Customer | Coordinate | Initial route |
| ---: | --- | --- |
| 1 | `(100,-49)` | A |
| 2 | `(-16,99)` | B |
| 3 | `(-84,17)` | C |
| 4 | `(28,39)` | B |
| 5 | `(-71,-44)` | A |
| 6 | `(-86,58)` | C |

Start with `A=[1,5]`, `B=[2,4]`, `C=[3,6]`, cost 819. With four unit customers
and two routes of capacity 2, each two-route repartition reduces to one of three
perfect matchings; reversing a two-customer route leaves symmetric cost
unchanged. Including the untouched route, the alternatives cost
`819/891/841` for A+B, `819/905/884` for A+C and `819/927/899` for B+C.

Yet this ordered chain improves the complete plan:

| Step | A / B / C | Cost | Loads | Step delta |
| --- | --- | ---: | --- | ---: |
| Initial | `[1,5]` / `[2,4]` / `[3,6]` | 819 | `2,2,2` | — |
| Move 5 before 3 | `[1]` / `[2,4]` / `[5,3,6]` | 735 | `1,2,3` | -84 |
| Move 6 before 2 | `[1]` / `[6,2,4]` / `[5,3]` | 761 | `1,3,2` | +26 |
| Move 4 after 1 | `[1,4]` / `[6,2]` / `[5,3]` | 790 | `2,2,2` | +29 |

The second and third relocations cost more individually. Each repairs the
currently overloaded route, and every cumulative cost remains below 819.
Accepting only individually improving repair steps would miss this chain.

The second fixture uses depot `(0,0)`, capacity 10 and coordinates
`[(100,0),(17,98),(-50,87),(-94,-34),(-50,-87),(77,-64)]` for customers 1..6.
Demands are `[9,1,9,1,9,1]`. Initial rows `[1,2] / [3,4] / [5,6]` cost 985;
all three exact two-route minima remain 985. Moving 2 before 3, then 4 before 5,
then 6 after 1 gives costs `925 → 865 → 804`, with loads
`9,11,10 → 9,10,11 → 10,10,10`. Its step deltas are `-60,-60,-61`.

These are barriers for all feasible two-route edits of the given assignments,
so they cover the existing SWAP*, tails, short blocks and intra-route moves.
They are not barriers for the whole previous engine: its multi-route regret
recreation can also change these memberships. They establish a missing direct
descent neighborhood, not the frequency of such barriers at 5k/10k stops. With
six customers, the nearest 32 include every other customer; no sparse-edge omission
is needed for these examples.

## Route-local ejection with private overload

The new ejection child (`../../engines/tour-search/src/route_descent/ejection.rs#L499`)
runs after ordinary queue descent and any scheduled expanded SWAP* work,
before basin admission or recreation. A call checks at most 64 consecutive
cyclic customer roots, advancing a persistent cursor. Its `Exhausted` result
means that bounded batch completed, not that all chains are exhausted.

For each root, keep at most four strictly improving relocations whose target
would overload. A tiny best-first frontier generates at most 24 overlay states,
with at most four relocations per chain. Scan the overloaded row for unmoved
customers with demand at least its deficit. The next ejection must completely
repair that row. Its destination may become the sole overloaded row, or may
close a fully feasible chain. Keep the best feasible closure separately from
the three continuing branches, so it cannot be displaced by cheaper
unrepairable continuations.

For a job `x` removed from live gap `p–x–q` and inserted into another live gap
`a–b`, the exact change is

```
delta = d(p,q) - d(p,x) - d(x,q)
      + d(a,x) + d(x,b) - d(a,b).
```

All endpoints come from the edited overlay. Previous insertions and deletions
cannot inherit stale base-route gap costs. The destination gaps come from both
sides of the existing nominations among 32 nearest customers, the original source's
end gaps while it remains occupied, and at most two actual current empty
physical slots. Overload exists only in the private sparse transaction. Each
physical route has its own depot cycle, even though every depot has the same
travel coordinate. Emptying one route therefore cannot splice two fleet slots
together.

Every prefix delta must be strictly negative relative to the unchanged base;
an individual repair can be positive. No customer moves twice. The 32-neighbor
nominations, four starts, three continuing branches, state/depth bounds and
single-customer deficit repair are real pruning rules. The method does not
enumerate every improving assignment, chains with temporarily positive
cumulative cost, or repairs requiring several smaller ejections from the same
overloaded route.

Only a complete terminal is materialized, copying its affected rows rather
than rebuilding a full Tour. Each touched physical owner retains its first
base version. Materialization (`../../engines/tour-search/src/route_descent/ejection.rs#L236`)
rejects changed versions and broken reciprocal/owner cycles. Sparse loads and
the predicted delta then pass the existing independent coverage, capacity and
cost replay before one atomic commit. Deadline expiry preserves the working
routes and protected best. Accepted chains count once in `accepted_moves`;
their relocation count and immediate positive cost reduction are separate
telemetry, not causal shares of final best-plan gain.

The six child test definitions (`../../engines/tour-search/src/route_descent/ejection.rs#L654`)
cover both exhaustive pair barriers, ordered positive-cost repairs, every tiny
two-move overlay with edited gaps, return to an old source, actual spare slots,
stale/corrupt-cost rejection, expiry without a partial commit and the 64-root
cursor. The independent precheck and all six child tests pass in the
complete Rust QA log (`../../engines/tour-search/verification/rust-test-focused-chains-v6.log`).

## Focused scheduling changes where effort is spent

The previous seed 64 receipt supplies a concrete enqueue observation. Its
immutable full-queue routine (`../../results/competition-round5/tour-search/route-edgecache-ghent2-64/source/engines/tour-search/src/route_descent.rs#L785`)
enqueues all `n` customers at each recorded full sweep; those call sites begin
with a drained queue. The edge-cache candidate recorded 591/334 sweeps and
3305608/3542093 total enqueue events at 5k/10k. Thus full sweeps account for
`2955000/3305608 ≈ 89.4%` and `3340000/3542093 ≈ 94.3%` of enqueues. The
retained counters (`../../engines/tour-search/verification/RESULTS.md#complete-no-gain-edge-stamps-seed64`)
are operation counts, not a CPU profile. They include customers still queued
when the deadline arrives. They do not establish that 89/94% of CPU time is
wasted or that suppressing those enqueues will improve route quality.

The focused controller (`../../engines/tour-search/src/route_descent/focus.rs#L7`)
starts local probes at width 8. After recreation or rollback it seeds the
conservative changed-route queue through existing outgoing and incoming
dependencies. Those dependencies still use the 32-neighbor graph; processing
changes can spread further. This is not a bounded owner region. Narrow queue
completion supplies no full-fleet local-optimum certificate.

Every eighth completed pending proposal is intensified at width 32, with full
resweeps and the existing expanded route-pair phase before its basin decision.
It then returns to 8, whether that proposal is accepted or rejected. Initial
and rollback descent do not advance the completed-proposal cycle. Chain
nominations remain 32-wide in both scheduling modes. The original constructor,
regret repair and record-to-record band remain unchanged.

Fewer full queue restarts also consume fewer rotations from the shared RNG,
so later repair selections are not held to identical random draws. These are
complete-policy comparisons. Likewise, our completed basin counter and FILO2's
printed core iteration counter (`../../third_party/filo2/main.cpp#L248`) count
different events with different work boundaries. Their ratio is not an
iteration-speed multiplier or a count of equivalent explored assignments.

## Registered seed 65 screen

The pre-execution protocol (`../../engines/tour-search/verification/protocol.md#focused-scheduling-and-multi-route-ejection--seed65`)
declares four factorial arms: cached base, focused only, chains only, and
focused+chains. It also retains the latest edge-cache control and fresh FILO2.
All 12 outcomes must be retained, including failures:

| Stops | Seed | Declared order |
| ---: | ---: | --- |
| 5000 | 65 | focused+chains, cached base, FILO2, chains, focused, edge-cache |
| 10000 | 65 | edge-cache, focused, chains, FILO2, cached base, focused+chains |

Only `routes-focused-chains` is the designated quality candidate; diagnostic
wins cannot pass its FILO2 gate. The four factorial policies use start-anchored
blocks; the separate edge-cache control retains introduced-edge nomination.
Every Rust constructor must match in actual customer order and physical owner,
with independent replay. Each arm gets CPU 4, one worker, 30 s whole wall/CPU and
8 GiB. Rust retains pipe publication, 2 s outer/350 ms supervision/150 ms native
reserves and 10 ms final replay. All preparation, search, verification, hashing
and publication count. Source/input/binary postflight and the registered
invalid/no-quality-win/no-own-gain stop rules remain mandatory.

The complete screen (`../../results/competition-round5/tour-search/route-focused-chains-ghent2-65/summary.json`)
passes all identities and all eight diagnostic constructor comparisons. Costs
are:

| Stops | Cached base | Focused only | Chains only | Focused + chains | FILO2 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 5000 | 142323 | 141023 | 142450 | 140884 | 133736 |
| 10000 | 257121 | 257275 | 258411 | 255554 | 242034 |

The designated combination saves 1439/1567 against the cached base, but loses
7148/13520 to FILO2. Chains alone are worse than the base at both sizes;
focused scheduling alone improves only the 5k outcome. This single timed seed
does not establish a repeatable interaction effect or isolate speed from the
different RNG trajectory. No diagnostic result replaces the failed candidate
gate, `stop_no_quality_win`. The full result (`../../engines/tour-search/verification/RESULTS.md`)
retains all six arms per size, resources and work counters.

These are reused geometric development instances with 110 supplied vehicles.
The new scalar-capacity kernel does not
implement pickup/drop occupancy, time windows, passenger or cargo nonmixing,
fuel, traffic or weather; see the [rich-constraint map](../rich-constraint-search-map.md).
The note and independent fixture proof do not establish dynamic, rich-policy,
10k-vehicle, or general superiority.
