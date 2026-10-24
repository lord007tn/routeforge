# Feasible route-native kernel

This maps the separately selected `routes` and opt-in `routes-pairs` modes in
`../../engines/tour-search/src/route_descent.rs`. It is an
independent implementation of established routing moves, not a copied FILO2
implementation or a claim of algorithmic novelty. Performance and superiority
are evaluated by the frozen matched-budget screen in the
verification protocol (`../../engines/tour-search/verification/protocol.md`).
Their completed seed60/seed61 outcomes are appended below, separately from the
source facts.
Unqualified `route_descent.rs:line` and `main.rs:line` anchors in the v1 map
refer to the immutable seed60 source snapshot (`../../results/competition-round5/tour-search/route-native-ghent2-60/source/engines/tour-search/src/route_descent.rs`).
The separately labeled v2 section refers to the
immutable seed61 source snapshot (`../../results/competition-round5/tour-search/route-pairs-ghent2-61/source/engines/tour-search/src/route_descent.rs`);
new source lines must not silently change the meaning of the v1 map.

The model remains static, symmetric, integer rounded-Euclidean CVRP: every
customer appears once, every supplied physical route starts and ends at the
same depot, and every route load is at most `Q`. Time windows, pickup precedence,
traffic, weather and moving vehicles are outside this kernel's model.

## Route state and transaction proof

Every physical depot copy has a stable route row, including empty rows. Each
row caches its customers, demand prefixes, load, exact cost and monotonically
advancing version; each customer has a current `(route,position)`. Initialization
parses every depot copy rather than using `Tour::routes()`, which drops empty
slots. See `route_descent.rs:89`, `:204` and `:380`.

A move first constructs only its one or two replacement rows. Before commit,
`checked_rows` verifies distinct physical owners, unique valid replacement
customers, membership in the old affected owners, unchanged aggregate customer
count, capacity and exact replayed cost difference. Membership and uniqueness
make the new customers a subset of the old local set; equal cardinality proves
equality. The rows therefore cannot omit, duplicate or borrow a customer from
an unaffected route. A final clock check precedes commit. A timeout or rejected
transaction leaves the last complete working state intact. See
`route_descent.rs:317`.

Accepted local moves strictly decrease working cost. They update only affected
rows, job locations and the total; there is no whole-fleet `Tour::new` per move.
Their replay work is proportional to affected row sizes, not the whole fleet.
This does not imply constant total search time: route scans, cache misses,
queue activity and repeated epochs still cost work.

## Exact SWAP* insertion from three cached gaps

For inserting customer `x` into a route gap `(a,b)`, define

```
I(x;a,b) = c(a,x) + c(x,b) - c(a,b).
```

For fixed customers `u` in route A and `v` in route B, remove both. Their
replacement capacities are `L_A-q_u+q_v <= Q` and `L_B-q_v+q_u <= Q`.
The removal delta on each route is the negative of that customer's insertion
cost between its current predecessor and successor. The two incoming
customers then choose their minimum insertion costs independently.

Removing `v` destroys at most two old gap positions: immediately before and
after `v`. Every other old gap and its insertion cost for `u` survives. Among
the three cheapest distinct original gaps, at least one survives if an old gap
survives; the cheapest surviving cached gap is therefore the cheapest surviving
old gap. Compare it with the one newly created bridge
`(pred(v),succ(v))`. This gives the exact best insertion after removal. A
singleton target has no surviving old gap, but its new depot-to-depot bridge
still supplies the complete answer. Ties are ordered by gap position, so three
entries always mean three distinct positions. See `route_descent.rs:142`,
`:160` and `:706`.

Each customer caches at most 32 destination rows, keyed by physical owner and
route version. A miss scans the target row; a valid hit and partner-removal
adjustment inspect at most three gaps and one bridge. There is no dense
customer-by-fleet or customer-by-customer matrix. This is exact reinsertion for
each enumerated pair, not exhaustive SWAP* over every pair: roots use at most
32 nearest customer candidates. See `route_descent.rs:263` and `:900`.

## Both 2-opt* reconnections

Write the cut routes as `A=P_A+T_A` and `B=P_B+T_B`. Let `a,b` be the last
prefix customers and `a',b'` the first tail customers, using the depot for an
empty side. Let prefix loads be `p_A,p_B`, and original loads `L_A,L_B`.
Remove edges `(a,a')` and `(b,b')`.

| New routes | Added edges | New loads |
| --- | --- | --- |
| `P_A+T_B`, `P_B+T_A` | `(a,b')`, `(b,a')` | `p_A+L_B-p_B`, `p_B+L_A-p_A` |
| `P_A+reverse(P_B)`, `reverse(T_A)+T_B` | `(a,b)`, `(a',b')` | `p_A+p_B`, `L_A-p_A+L_B-p_B` |

Each delta is added-edge cost minus removed-edge cost, and both new loads must
fit. Reversed internal edges have equal cost under this symmetric model.
Cuts include route boundaries and real empty physical slots. Sparse anchors
select the cut positions; the code does not scan all route-pair cut products.
See `route_descent.rs:437` and `:756`.

Cross-route relocation/exchange also tries strings of one to three customers
in both orientations. The fixed-position singleton exchange is skipped because
SWAP* already dominates it. Relocations are probed in both source directions
even if a nearest-neighbor relation is asymmetric. Boundary edges determine the
combined delta; internal costs cancel under symmetry. Same-route 2-opt reverses
a contiguous customer segment with its four-edge delta. See
`route_descent.rs:799`, `:815` and `:900`.

## Sparse reactivation and incumbent snapshots

The queue initially contains every customer. An accepted edit reactivates all
customers on its changed rows, their outgoing nearest candidates, and customers
whose candidate rows point into the changed rows. Reverse incidence is stored
explicitly because nearest-neighbor rows need not be symmetric. If the queue
drains after any accepted edits, another full sweep runs. Only a full sweep
without an accepted edit establishes a local optimum in the implemented sparse
neighborhood. Selective invalidation alone is not treated as that certificate.
See `route_descent.rs:596`, `:650` and `:1191`.

The protected best is separate from the working state. Dirty owners accumulate
every change since the last best snapshot. On a strict global improvement,
only those dirty rows are copied into the saved best, yielding one coherent
complete incumbent even after several worse working edits. Accepted basin
snapshots are separate and may copy route rows once per epoch; this is not a
per-move full-state copy. Restoring a rejected basin replays its changed rows
and advances current versions instead of recycling saved versions, so old
insertion caches cannot become valid again. See `route_descent.rs:513`, `:537`
and `:577`.

## Localized recreation and after-descent acceptance

At a sparse local optimum, recreation selects a random root and up to six
nearby occupied owners, then at most two distinct real empty owners: at most
eight total rows. Its target removed count cycles through 8, 16, 24 and 32,
bounded by available customers. Removed jobs come only from those copied rows,
so their original owners remain eligible. No synthetic vehicle is introduced.
See `route_descent.rs:986`.

Reinsertion scans all capacity-compatible gaps in that local region. It chooses
the pending job with highest regret between its two cheapest feasible gap
costs, then larger demand, then a seeded random tie break. A job with only one
feasible gap receives high priority. This is regret over gaps, not over two
distinct destination routes. A failed greedy repair can occur even though the
original assignment was feasible; every partial edit is discarded. Only a
complete, capacity-feasible region passing transaction replay becomes a new
working seed.

The perturbed seed is allowed to descend before its basin is judged. After the
queue reaches another full no-edit sparse sweep, admit completed basin `S` if

```
C(S) <= C(best) + max(1, floor(C(best)/300)).
```

This is a disclosed record-to-record threshold, not an annealing temperature
or a post-benchmark tuned value. Worse completed basins may be admitted. A
rejected basin restores the last accepted complete basin and restarts a full
queue. Partial descent can improve the protected best, but a timeout does not
count as a completed basin. Nontrivial instances continue attempts to their
deadline rather than stopping after 64 unsuccessful recreations. See
`route_descent.rs:1147` and `:1209`.

## Publication, telemetry and evidence boundary

The kernel reserves 10ms before its caller-supplied search deadline for its one
final whole-fleet `Tour::new` replay. It verifies saved cost, zero excess and
nondegradation against construction. An already-expired call preserves the
exact initial order after replay. The CLI performs its own separate final
`Tour::new` replay before publication; the kernel's `full_tour_rebuilds=1`
counter does not include that caller replay. Neither reserve guarantees
arbitrary host scheduling or filesystem latency. See `route_descent.rs:1147`,
`:1257` and `main.rs:104`.

`accepted_moves` counts improving local moves, with separate operator accepts.
`affected_route_replays` counts complete affected-row validations, including
proposals later declined. `ruin_completed` means a complete feasible recreation,
whereas `completed_basins` and basin acceptance counters require subsequent
descent completion. Cache hits, misses, peak entries, queue activity, full
sweeps and deadline exits are separately recorded. They describe search work;
they do not prove an individual operator caused the published quality gain.

Eight inline invariant tests and the independent
route-kernel integration tests (`../../engines/tour-search/tests/route_kernel.rs`)
cover exact insertion, both tail orientations, coverage, capacity, stale
versions, rollback, failed recreation, physical empties and protected floors.
Execution logs and any matched comparator results belong in the
verification results (`../../engines/tour-search/verification/RESULTS.md`).
Static source correctness, measured throughput, competitor quality and rich
dynamic-constraint capability remain distinct claims.

## Completed first matched screen, seed60

The frozen six-outcome receipt (`../../results/competition-round5/tour-search/route-native-ghent2-60/summary.json`)
is complete: all six results validate within their common 30s aggregate wall/CPU,
CPU 4, one-worker and 8GiB caps, and source/input/executable postflight passes.
Both Rust policies receive exactly identical ordered constructor assignments
with full original-model replay. No competitor-produced plan seeds the candidate.

| Stops | Common Rust start | Route-native | Global diagnostic | Fresh FILO2 |
| ---: | ---: | ---: | ---: | ---: |
| 5000 | 150501 | 141571 | 141954 | 134270 |
| 10000 | 265303 | 259129 | 261136 | 242451 |

The whole route-native policy gains 383/2007 against its same-start global
diagnostic and 8930/6174 against construction. It still loses to FILO2 by
7301 (+5.438%) and 16678 (+6.879%), so the preregistered decision is
`stop_no_quality_win`, without expansion. At 10k route-native uses 102 vehicles
versus 101 in the controls, within the common 110 supplied vehicles. All plans
cover every customer with zero hard violations or unassigned jobs.

The new kernel accepts 6989/3096 improving local moves, validates 14842/6282
affected rows and performs one final whole-Tour kernel replay at each size.
The CLI and original-model/canonical replays remain separately charged. The
global diagnostics record 4820/5728 whole-Tour kernel rebuilds; that count
difference demonstrates the implemented architecture, not measured CPU savings
or an isolated cause of better quality.

Localized recreation completes 414/188 feasible repairs; 413/187 subsequent
descent basins complete, 411/187 are admitted, and 118/57 admitted basins are
worse than the prior accepted basin. At each size one more recreation completes
than descent basins; the counters do not distinguish unfinished descent from
a final repair cut off before seed commit. No extra completed basin is claimed.
The search deadline preserves the feasible best. The 5k final working
cost is 141932, above the saved 141571 best; both final working excess values
are zero. This supplies observed diversification beyond a rare generic kick,
but does not establish that diversification caused the quality gain.

Resources, all work counters, charged timers and the passed 78 Rust / 14 bridge
QA plus Clippy/release evidence are in the
full result report (`../../engines/tour-search/verification/RESULTS.md#route-native-feasible-kernel-seed60`).
The two initial lint failures are preserved. Through nine static screens,
42 outcomes are declared, 39 valid and three failed; 16 designated
candidate/FILO2 pairs have both outputs valid and none wins. The v6 failed
controlled-screen gate remains failed. These static development outcomes do
not establish general superiority, dynamic performance or richer constraint
support, and different seeds do not isolate a cross-screen causal improvement.

## Opt-in v2: nominate routes, then examine every customer pair

`improve()` retains the v1 sparse customer-pair path. The new
`improve_route_pairs()` (`../../engines/tour-search/src/route_descent.rs#L1266`)
selects `routes-pairs`: after ordinary sparse descent reaches its no-gain
fixed point, it expands candidate coverage inside nominated physical route
pairs. This changes the search neighborhood, without changing the exact
SWAP* delta, capacity test or transaction guard.

Let `E_32` contain the stored directed nearest-customer edges and `r(u)` the
current physical route of customer `u`. Nominate the deduplicated set

```
P = { unordered(r(u),r(v)) : (u,v) in E_32, r(u) != r(v) }.
```

For each `(A,B)` in this set, examine **every** `u in A, v in B`, rather than
only endpoint pairs present in `E_32`. The three-gap proof above still supplies
the exact independent best reinsertion after removal. A best strict improving
swap within one expanded route pair commits through the existing local replay,
updates the protected best and reactivates the ordinary queue. Descent resumes
before any basin decision. A complete nominated-pair scan without gain is now
also required before completing a basin. See
`nominate` (`../../engines/tour-search/src/route_descent.rs#L699`),
`route_pairs` (`../../engines/tour-search/src/route_descent.rs#L1043`) and the
conditional controller stage (`../../engines/tour-search/src/route_descent.rs#L1341`).

A completed no-gain route-pair evaluation is stamped with both current row
versions. It can be skipped only while both are unchanged. Accepted changes,
recreation and rollback advance versions, so changed loads, positions or rows
cannot inherit an old no-gain certificate. Interrupted pairs and pairs with a
pending improving move are never stamped. Historical pair IDs are pruned to
the current graph; storage is `O(|E_32|)`, at most `O(32n)` pair IDs, not a dense
fleet-pair table. Hash iteration does not choose scan order. This storage bound
is not a work bound: one expanded pair costs `|A|*|B|` SWAP* attempts, and fresh
insertion-cache rows also scan their destination routes. Inner probes check
the deadline. Broader coverage can consume more time per completed basin.

`route_pair_trials` counts those customer-pair probes and is also included in
`swap_star_trials`; `route_pair_swaps` is a subset of SWAP* accepts. Pass calls,
completed no-gain passes, expanded route pairs and unchanged-pair skips have
separate counters. The old path emits `route_pair_search=false` and zero pair
counters; it allocates no pair registry and makes no additional RNG draws.

### Exact private coverage witness

Put the depot at 0 on a line, set every demand to 1 and capacity to 2:

| Customer | Coordinate | Initial route | Stored candidate row |
| ---: | ---: | --- | --- |
| 1 | +10 | A | 4, 2 |
| 2 | -10 | A | 3 |
| 3 | -11 | B | 2 |
| 4 | +11 | B | 1 |

Initial rows `A=[1,2]`, `B=[3,4]` cost `40+44=84`. The stored cross-route
customer swaps exchange same-side customers and cannot strictly improve that
cost; edge `1->2` initially stays within A. However the nominated physical pair
`(A,B)` contains the unstored far swap `1<->3`, also absent in the reverse row.
Its independently reinserted rows `[3,2]` and `[1,4]` each cost 22: total 44.
Both loads remain 2. The
private test (`../../engines/tour-search/src/route_descent.rs#L1790`) checks sparse
SWAP* failure, all four expanded customer-pair probes and full state replay.
Version/rollback and expired-phase tests follow it. Tail exchange can also
solve this instance: the witness establishes missing pair-phase coverage, not
exclusive whole-engine causality or a comparator win.

### Comparison with the actual pinned FILO2 implementation

The source reference remains FILO2 commit
`17b8f844b4779832d673b59d6ba28aedee1cba52`, mapped in
[the loop note](filo2-loop-map.md) and
[the neighborhood note](filo2-neighborhood-map.md). Its installed E11 exchanges
`i` with `prev(j)` at their positions; `(i,j)` is an introduced-edge anchor.
It is not this independent arbitrary-pair best-reinsertion SWAP*. See
`OneOneExchange.hpp:19` (`../../third_party/filo2/localsearch/OneOneExchange.hpp#L19`).
Broader SWAP* coverage within our nominated pair does not establish a globally
broader or better neighborhood than FILO2's complete portfolio.

| Mechanism | Pinned FILO2 source | Route-native v2 |
| --- | --- | --- |
| Installed moves | 22 ordinary RVND variants plus an ejection-chain tier, installed at `main.cpp:127`; tails and split are separate reconnections | SWAP*, both tail reconnections, short blocks and intra 2-opt; no EJCH tier in this mode |
| Sparse work | SVC incident descriptors, affected-descriptor heap updates and adaptive active-neighbor fractions (`AbstractOperator.hpp:69,168,380`; `main.cpp:149,344,363`) | Changed-row incoming/outgoing queue, full no-edit sweeps, versioned insertion gaps and opt-in nominated route-pair Cartesian expansion |
| Perturbation | Route/spatial walk with per-customer adaptive omega, followed by one of four greedy reinsertion orders (`RuinAndRecreate.hpp:22,105`; `main.cpp:375`) | At most 32 removals and eight total rows, regret over feasible gaps, fixed disclosed intensity cycle |
| Basin acceptance | After local search, annealing accepts positive delta with probability `exp(-delta/T)`; best remains separate (`main.cpp:329,403`; `SimulatedAnnealing.hpp:26`) | After ordinary and expanded no-gain phases, record-to-record threshold `best+max(1,best/300)`; best remains separate |
| State edits | Linked route edits and do/undo logs, including recent-change SVC (`Solution.hpp:202,345,731,793`) | Affected-row replay on each commit; dirty best snapshots and accepted-basin row snapshots |

These are source-observed differences. Work counters, adaptive breadth and
local optimum definitions are not equivalent between implementations. Missing
one feature does not prove it causes the whole measured quality gap; adding
one does not prove parity. The seed61 six-outcome `routes-v2` screen is separately
preregistered in the protocol. Its completed outcome follows below; the changed
seed prevents an isolated v1/v2 causal comparison.

### Scalar capacity does not encode passenger policies

The static benchmark cannot attribute a loss to male/female or nonmixing
enforcement: its native Problem (`../../engines/tour-search/src/model.rs#L12`)
contains only coordinates, scalar demands, common capacity and supplied vehicle
count. The adapter explicitly rejects passenger policy fields and seat-resource
models in static_reasons (`../../benchmarks/common.py#L39`), before its pure-CVRP
projection. Passenger-policy checks are outside this kernel's search work.

For a rich bus model, vehicle eligibility requires
`assigned(v,j) => group(j) in allowed_groups(v)`. Onboard nonmixing instead
requires at most one positive onboard group at **every activity boundary**.
A bus whose whitelist permits both groups can serve male pickup/drop followed
by female pickup/drop under a no-mix policy, while overlapping their rides is
forbidden even when scalar seat capacity fits. A female-only whitelist also
rejects male or unspecified riders. The separate
[rich-constraint map](../rich-constraint-search-map.md#what-is-implemented)
records implemented RouteForge eligibility and occupancy checks; it does not
grant those capabilities or their performance to this static kernel.

## Completed expanded-pair screen, seed61

The frozen routes-v2 six-outcome receipt (`../../results/competition-round5/tour-search/route-pairs-ghent2-61/summary.json`)
is complete: all six results validate inside CPU 4, one-worker, 30s aggregate
wall/CPU and 8GiB caps, and source/input/executable postflight passes. Actual
ordered Rust constructor rows match exactly at both sizes and independently
replay at the same original-model costs.

| Stops | Common Rust start | Route-pairs candidate | Global diagnostic | Fresh FILO2 |
| ---: | ---: | ---: | ---: | ---: |
| 5000 | 150501 | 142434 | 144215 | 133816 |
| 10000 | 265303 | 258156 | 259077 | 242783 |

The whole candidate policy gains 1781/921 against global and 8067/7147 against
construction. It still loses to FILO2 by 8618 (+6.440%) and 15373 (+6.332%). The
preregistered decision is `stop_no_quality_win`, without expansion. All plans
serve every customer with zero hard violations or unassigned jobs. Used fleet
sizes are 51 at 5k; at 10k the candidate uses 102 and controls 101, within the
same 110 supplied vehicles and distance-only objective.

Expanded route pairs are actually exercised: 8184/3691 physical pairs generate
80099948/36563581 customer-pair probes and 377/306 accepted SWAP* moves.
Unchanged versions skip 59240/60056 nominated pairs. The 516/366 phase calls
contain 139/60 completed no-gain passes; the remaining returns improve the
working state. These counters demonstrate broader enumeration, not its
isolated causal contribution to final quality. Expanded accepts/trials are
already included in total SWAP* counts.

The candidate performs one final whole-Tour kernel replay, with 5470/4055
affected-route validations and 2717/2270 accepted local moves. Separate CLI,
original-model and canonical replays remain charged outside that kernel
counter. It completes 138/59 descent basins and accepts all of them, including
40/10 worse basins; 139/60 checked repairs complete. The one-repair difference
does not establish whether the final interruption was before seed commit or
during descent. Both final working excess values are zero.

Full resources, charged timers and counters plus the passed 81 Rust / 14 bridge
QA, strict Clippy and release build are in the
v2 result report (`../../engines/tour-search/verification/RESULTS.md#expanded-route-pair-swap-seed61`).
No v1 route-only arm runs under this same seed61 screen, so changing seeds
prevents an isolated v1/v2 comparison. Ten static screens now retain 48
declared outcomes, 45 valid and three failed, with 18 designated candidate/FILO2
output pairs valid and zero wins. The v6 failed whole-screen gate remains
failed. Static, road-matrix, rich-constraint and dynamic superiority remain
unestablished.
