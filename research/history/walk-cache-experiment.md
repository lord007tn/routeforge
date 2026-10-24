# Removal partials and successive-customer recreation

Source and verification note, 2026-10-18. This extends the
[route-native map](route-native-kernel.md) with two opt-in changes. The seed62
eight-outcome screen has completed; its adverse execution receipt is appended
below, separately from QA and the fixed-work measurement. Original route and route-pair modes
retain their direct calculations and root-based recreation selection.

## Exact removal partials

For customer `u` on route `R`, with predecessor `a` and successor `b`, define

```
incident_u = c(a,u) + c(u,b)
bridge_u   = c(a,b)
rho_u      = bridge_u - incident_u.
```

`rho_u` is the exact removal delta. If incoming customer `v` is inserted into
the new bridge, its insertion delta is
`c(a,v)+c(v,b)-bridge_u`. Other surviving insertion gaps retain their original
costs. The same three-gap proof in the route-native map therefore applies;
caching these terms changes neither the minimum-gap comparison nor its tie
break. The stored bridge is reused instead of recomputed for each partner.
See Removal (`../../engines/tour-search/src/route_descent.rs#L167`) and
cached insertion (`../../engines/tour-search/src/route_descent.rs#L255`).

The lazy cache has at most one slot per customer, keyed by its current physical
owner **and** that route's version. A move can transfer a customer between two
owners with the same numeric version, so version alone is insufficient. Every
changed or restored row advances its current version; rollback does not revive
an old key. Invalid entries are overwritten in their existing slots. Storage
is `O(n)` in addition to the existing sparse insertion caches, with no dense
customer or fleet matrix. This key is sufficient for the current static cost
oracle; a future changing travel oracle requires its own invalidation contract.
See removal_partial (`../../engines/tour-search/src/route_descent.rs#L402`).

Only `improve_cached_route_pairs` and `improve_walk_route_pairs` allocate the
removal slots. Existing `improve` and `improve_route_pairs` allocate none and
make no additional RNG draws. `swap_star_capacity_passed` counts pair attempts
passing both current route-load tests, before insertion setup. Partial hit/miss
counters count requested customer terms after that setup. Consequently requests
are at most twice capacity-passed pairs; a deadline can interrupt setup before
either request. Peak entries count populated customer slots, not allocations
per version. See the wrappers (`../../engines/tour-search/src/route_descent.rs#L1451`).

## Grow a region along the removed customers

The separately owned walk selector (`../../engines/tour-search/src/route_descent/walk.rs`)
returns owners and removed customers without mutating the working solution.
The parent keeps its existing random-root draw and its 8/16/24/32 removal
intensity cycle. The selector alternates:

- A spatial step from the **current** customer through its first 32 stored
  neighbors, preferring an unvisited owner when another owner fits the bound.
- An actual-route step from that customer, with randomized forward/backward
  preference, skipping already selected customers.

If those steps stall, bounded recovery examines the removed frontier before
stopping short of the requested intensity. This can discover owners absent
from the original root's neighbor-derived owner set. It still admits at most
six occupied owners and adds at most the first and last real empty physical
owners: at most eight total rows and 32 unique removed customers. It does not
expand the neighbor width, create vehicles or cross a depot implicitly during
an adjacency step. See select (`../../engines/tour-search/src/route_descent/walk.rs#L76`).

The parent then uses exactly the existing capacity-feasible regret-over-gaps
repair, affected-row transaction replay, local descent, protected best and
after-descent record-to-record acceptance. Failed or expired selection/repair
leaves the last complete working state intact. Walk RNG draws also advance
the stream later used by repair tie breaks, so this comparison changes the
selection policy and its downstream random history; it does not hold repair
draws fixed. See shared recreation (`../../engines/tour-search/src/route_descent.rs#L1220`).

Walk counters describe successful selections: `walk_regions`, newly reached
occupied owners after each root (`walk_owner_expansions`), removed customers
whose owner lies outside the original root-based occupied-owner region
(`walk_outside_initial_root_region`), and `walk_removed`. The outside counter
counts customers, not regions or owners. Empty slots do not count as occupied
owner expansions. These counters do not claim a successful repair or better
route cost; those retain their separate completion and quality guards.

## Executed correctness checks

The regular Rust log (`../../engines/tour-search/verification/rust-test-walk-cache-v3.log`)
passes 88 tests: 72 unit, 12 actual-CLI and four independent route-kernel
integration tests. The manual timing test is ignored in that regular count.
Bridge tests (`../../engines/tour-search/verification/python-test-walk-cache-v3.log`)
pass 14; strict all-target Clippy (`../../engines/tour-search/verification/clippy-walk-cache-v3.log`)
and the offline locked release build (`../../engines/tour-search/verification/build-walk-cache-v3.log`)
pass.

Fixed-work assertions compare every chosen direct/cached proposal, delta and
accepted route sequence across mutations, owner/version collisions, rollback,
singletons and coincident ties. Repair RNG and returned local rows match when
selection is unchanged. Walk tests establish the growing three-owner chain,
bounded unique selections, actual empty slots, reproducibility, expired-entry
behavior and exclusion of a new owner appearing only beyond neighbor 32.
These are correctness checks, not large-instance performance evidence.

## One retained release fixed-work measurement

The separately executed ignored test
`fixed_work_removal_cache_equivalence_and_timing` passes; its
raw log (`../../engines/tour-search/verification/fixed-work-cache-v3.log`) retains
the exact JSON. Each arm performs 300,000 capacity-feasible SWAP* pair probes
on the same deterministic 80-customer, two-route workload, with three chosen
moves, rollback and five recorded states. Per-probe proposal checksum,
chosen moves and route/version/cost sequences match exactly. The shared
checksum is `15582205837852412221`.

| Internally timed work | Direct | Cached |
| --- | ---: | ---: |
| Complete work interval ns | 18077198 | 11106464 |
| State/cache setup ns, included above | 219198 | 4582 |
| Capacity-passed probes | 300000 | 300000 |
| Removal partial hits | 0 | 599760 |
| Removal partial misses | 0 | 240 |
| Peak populated partial slots | 0 | 80 |

The measured interval includes State/cache initialization, insertion and
partial warmup, checksum work, accepted-row replay and rollback checks.
Problem/start-Tour preparation and process startup/compilation are outside
these internal intervals. Direct runs first and cached second in this single
invocation; their setup times differ markedly. No reverse-order repetitions,
variance estimate or timing threshold are present. The cached interval is
lower in this observation, with exact output equivalence. This does not
establish an end-to-end solver speedup, production throughput or better
time-limited route quality.

## Preregistered seed62 comparison

The frozen design (`../../engines/tour-search/verification/protocol.md#cached-partials-and-growing-recreation-regions--seed62`)
declares three Rust policies and one fresh official FILO2 control per size:

| Stops | Seed | Declared order |
| ---: | ---: | --- |
| 5000 | 62 | routes-walk, routes-pairs, FILO2, routes-cached |
| 10000 | 62 | routes-cached, FILO2, routes-pairs, routes-walk |

All three actual ordered Rust constructors must match, including vehicle and
customer assignments, and independently replay in the original model. Only
`routes-walk` is the designated FILO2 quality candidate. `routes-pairs` versus
`routes-cached` compares direct and cached execution; `routes-cached` versus
`routes-walk` compares the changed recreation policy. A diagnostic win does
not pass the designated gate.

Every arm has CPU 4, one worker, 30s whole-process wall/CPU and 8GiB. Rust keeps
pipe output, 2s outer publication, 350ms supervision, 150ms native publication
and the kernel's 10ms replay interval. Nomination, selection, cache setup,
construction, search, replay, admission and publication all count inside the
cap. Actual native allocations, resource use, source/input/binary freezes,
postflight checks and every failed outcome must remain retained.

The complete eight-outcome execution is recorded below; the preregistered
design remains retained in its frozen receipt. The reused geometric cases
supply 110 vehicles; this design
does not establish 10k-vehicle, road-matrix, passenger-policy or dynamic
reoptimization performance. Previous seeds cannot isolate a v2/v3 causal
improvement.

## Completed eight-outcome execution, seed62

The frozen routes-v3 receipt (`../../results/competition-round5/tour-search/route-walk-cache-ghent2-62/summary.json`)
retains all eight outcomes valid, complete and within their common aggregate
budgets, with passed source/input/executable postflight. All four comparisons
of actual ordered constructors pass: raw against cached and walk at each size,
including physical vehicle/customer assignments and full original-model replay.

| Stops | Common Rust start | Raw pairs | Cached pairs | Cached walk candidate | FILO2 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 5000 | 150501 | 142378 | 142378 | 142537 | 133639 |
| 10000 | 265303 | 256745 | 256680 | 256788 | 242757 |

Walk costs 159/43 more than raw and 159/108 more than cached. Its gap to FILO2
is 8898 (+6.658%) at 5k and 14031 (+5.780%) at 10k. Cached ties raw at 5k and
costs 65 less at 10k. None wins against FILO2, and the designated decision is
`stop_no_quality_win`, without expansion. The hypothesis that this particular
walk policy improves route quality is adverse on both declared cases; it is
not promoted from these results.

Every plan serves every customer with zero hard violations or unassigned jobs.
Used fleet size is 51 in all 5k arms; at 10k cached uses 102 and the others 101,
within the same 110 supplied vehicles and distance-only objective. Actual
native time differs inside the common 30s cap: 10k raw gets 26462ms, cached
27398ms and walk 27361ms. Full-solve count differences therefore cannot isolate
cache speed, and the one retained fixed-work sample above remains a separate,
limited observation.

Both cached modes populate exactly 5000/10000 removal slots, with disabled raw
counters zero. Walk records 89/30 regions, 328/120 new occupied-owner expansions
and 827/220 removed customers outside the initial root-derived owner region,
among 1736/600 removals. The intended broader region mechanism is exercised,
but broader selection and more search work do not imply better saved quality.
Walk completes and accepts 88/29 descent basins, including 19/2 worse basins;
all final working excess values are zero. Each Rust kernel performs its one
final whole-Tour replay, with the separate caller and original-model replays
still charged to the solve.

The full result report (`../../engines/tour-search/verification/RESULTS.md#cached-removal-partials-and-growing-recreation-seed62`)
retains all eight resources, native allocations, charged timers and exact work
counters, plus 88 regular Rust tests, the separately passed ignored measurement,
14 bridge tests and Clippy/release evidence. This is same-seed policy evidence;
walk also changes downstream RNG history, and earlier seeds do not isolate a
v2/v3 causal change. Through eleven static screens, 56 outcomes are declared,
53 valid and three failed; 20 designated candidate/FILO2 pairs have both outputs
valid and none wins. The failed v6 whole-screen gate remains failed, and the
full static, dynamic and rich-constraint superiority goal remains unmet.
