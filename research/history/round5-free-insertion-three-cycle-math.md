# Free-insertion three-route cycles: exact component argument

2026-10-17. Source-only mathematical audit. No implementation, imports, tests,
compiler, native run, timers or Git commands. This is a prospective extension
of an existing three-route cycle, not a claim of a new crossover or a missing
SWAP* primitive. Native integration and execution remain behind the completed
v4 matched-quality decision. A separate pure bounded-graph component may be
prepared as source without changing that native policy. Either outcome may inform a separately
frozen next proposal; a negative decision does not promote v4.

## Retained source and the precise distinction

All paths are relative to the development workspace.
Let `N` denote
`results/competition-round5/large-global-order/convergent-education-finite01/package/src/`.

- `N/localized_cvrp.rs:643–658` already scans the best insertion position after
  excluding one job. Its sampled two-route SWAP* use is at 854–864. Thus free
  insertion and sampled SWAP* already exist.
- `localized_cvrp.rs:667–676` selects up to three outgoing jobs by deletion
  saving. `680–739` considers the seed route, at most four other route owners
  from its first 48 neighbors, and at most four further owners from each selected
  outgoing job's first 48 neighbors. The final triple count is at most
  `4*3*4*3=144` for one seed, before capacity filtering. This counts final triple
  descriptors, not the repeated route scans and sorting in `outgoing`.
- The old cycle tests loads at 698–725 and replaces the three jobs at their
  original indices at 756–758: seed `j` goes into `k`'s slot, `k` into `h`'s slot,
  and `h` into `j`'s slot. It refreshes the three routes and increments one move
  and one cycle at 759–763. The call occurs after local education every eighth
  iteration when cycles are enabled, with a pre-call deadline check at 1161–1163.
  This is exact evaluation of that selected old-position exchange, not a search
  over all insertion gaps, triples, route triples or both cycle orientations.
- `results/competition-round5/large-swap-star-v1/swap_star.rs:166–194,197–241`
  already contains the independent one-removal/top-three-original-gaps/new-bridge
  geometry. Its two-route loop at 311–338 is not a three-cycle implementation.
  This audit reuses the fact, without changing that frozen helper.

File-only SHA256 observations for the source read here:

| File | SHA256 |
| --- | --- |
| `N/localized_cvrp.rs` | `d69f01b5a7ae81b5d1ab334d5627079a8983b6283e708032b0decbee042b2e40` |
| `N/large_global_order_adapter.rs` | `b2ff685def085be55aaa018a70480e5785a3c84c43f602bc06b6e94768607004` |
| `N/large_global_order_split.rs` | `8687b2b2d16dab7781496ead94d5d0203cd4d9250c8e22c1590f306559324a15` |
| `results/competition-round5/large-swap-star-v1/swap_star.rs` | `b54022ef7773f399c857af1434ecd3b524dd4556477a4c1e64cc8857cf42904e` |
| `results/competition-round5/large-swap-star-v1/math.md` | `1e38c9294e126e4ebf0ef0a9317433758f86b8a9c7ae4225329796ceb60ff508` |

## Domain and decomposition

Take three distinct nonempty ordered routes R,S,T with disjoint job IDs, a
separate depot sentinel D, stable directed nonnegative integer arc costs `c`,
and nonnegative delivery demands in `d=1..4` active dimensions. Loads and initial
feasibility are validated. Unused capacity/demand dimensions are zero. This is
the pure additive route-cost and total-delivery-load model; arbitrary time
windows, pickups, precedence, heterogeneous depots and cargo commitments are
outside this argument.

The A/I weights below account for arc cost. An additional fixed cost for each
nonempty route cancels over the complete replacement, because every route's
positive job count is preserved. Do not charge that fixed cost separately in
the artificial delete-then-insert intermediate states.

For outgoing jobs `x in R`, `y in S`, `z in T`, fix the orientation
`x→S, y→T, z→R`. Delete all three before inserting their incoming replacements.
Write `R−x` for R with x removed, preserving every other job's order. For a
non-singleton recipient route U, outgoing job v with neighbors p,q has deletion
delta

`A_U(v) = c(p,q) − c(p,v) − c(v,q)`.

For incoming job u, insertion into a gap with endpoints a,b of `U−v` has delta

`I_(U−v)(u;a,b) = c(a,u) + c(u,b) − c(a,b)`.

Define the recipient replacement weight, including its earliest minimum gap,

`W_U(u,v) = A_U(v) + min_gap I_(U−v)(u;gap)`.

Then the exact objective change for the free-insertion triple is

`Δ(x,y,z) = W_S(x,y) + W_T(y,z) + W_R(z,x)`.

Each weight changes only its own recipient route. Once x,y,z are fixed, the
three gap choices have no common constraint in this model, so minimizing each
term separately minimizes their sum. There is no product of insertion-gap
choices to enumerate. Setting an infeasible recipient replacement weight to
`+∞` gives an equivalent directed candidate graph: edge `u→v` means u replaces
outgoing v in v's route; the three edges `x→y→z→x` form the cycle. Negative
individual edges are allowed. Only the sum must be strictly negative.

For singleton U=[v], deletion leaves a temporary empty route with arc cost zero:
`A_U(v)=−c(D,v)−c(v,D)`, and its one insertion gap has cost
`c(D,u)+c(u,D)`. Do not query or subtract `c(D,D)` even if a caller would return
a nonzero value. Every final route still has its original positive job count,
so fixed nonempty-route costs cancel, even when a singleton is involved.
Initially empty routes have no outgoing job and are outside a three-cycle.

No symmetry or triangle inequality is used. Deletion may increase cost and
insertion may decrease cost. In particular, do not reject a deletion alone
because its shortened route is more expensive.

## Exact feasibility in four dimensions

With original loads `L_R,L_S,L_T`, demand vector q and capacities Q, the fixed
orientation is feasible exactly when, for every active dimension,

```text
L'_R = L_R − q_x + q_z <= Q_R
L'_S = L_S − q_y + q_x <= Q_S
L'_T = L_T − q_z + q_y <= Q_T
```

The shared-capacity case sets all Q values equal. Each subtraction is
nonnegative because the original validated load includes the outgoing job.
For u64 data, evaluate subtraction then addition in u128. Each result is at most
`2*(2^64−1)` before comparison; a feasible value fits the u64 capacity. Position
does not affect a nonnegative delivery route's maximum initial load. This is
why feasibility can be attached independently to each replacement edge.

The statement does not extend to arbitrary load-change sequences or temporal
feasibility. For those domains, minimum travel-cost insertion can be infeasible
while a more expensive insertion is feasible; top-three travel deltas would
then be insufficient. The current native certificate's all-orders temporal
bound is a separate required premise below.

## Why the existing top-three fact still applies

Number U's original gaps `0,...,len(U)`, including both depot ends. Removing outgoing index i invalidates
exactly gaps i and i+1 and introduces one bridge `(p,q)`. All other original
gaps keep their endpoints and incoming insertion delta. Retain the three
distinct original gap IDs with smallest `(insertion_delta,original_gap)` for
each incoming job. At most two can be invalidated, so the earliest best
surviving original gap is among those three. Fewer than three original gaps
means retaining all of them, including equal-cost gaps as separate IDs.

Map a survivor g to shortened gap g when `g<i`, and g−1 when `g>i+1`. This map
preserves order. Compare surviving cached candidates with the new bridge at
shortened gap i by `(delta,shortened_gap)`. For a singleton the two original
gaps both disappear and the zero-cost empty bridge supplies the only answer.

This proof depends on one deletion per recipient, not on there being two
routes. It therefore supplies each of the three replacement weights unchanged.
It does not justify retaining only three outgoing jobs: that is a separate
sampling restriction, as are the old four-route and 48-neighbor restrictions.

## Bounded planning without an N² table

A future proposal must freeze route/candidate selection and an interruption
policy separately. One simple bounded component is one selected ordered triple
of distinct routes, lengths m,n,p, with fixed outgoing candidate sets of sizes
`k_R,k_S,k_T<=K` and a route-length cap B. Its exact claim is only the best cycle
over those supplied candidates and that orientation.

Prepare original edges and removal records for the three routes. For incoming
candidate jobs, precompute only the cyclically needed top-three records:
T-candidates into R, R-candidates into S, S-candidates into T. This takes

`G = k_T*(m+1) + k_R*(n+1) + k_S*(p+1)` gap evaluations.

Stream outgoing triples. First test all three load replacements. For each
feasible triple, make three constant-size top-three-plus-bridge queries and
retain one winner; recompute repeated bridge-through-incoming arcs instead of
storing a candidate-pair matrix. Materialize the three winning routes only once.
For F feasible triples, the exact arc-request count under this organization is

`m+n+p+3 + b(m)+b(n)+b(p) + 2G + 6F`,

where `b(1)=0`, `b(l)=l` for l>1 and `F<=k_R*k_S*k_T`. Calls are counted, not
assumed to be free cache hits. With fixed `K=3,B=128`, this is at most 3255
requests and 27 final triples per selected route triple/orientation. Those are
illustrative component limits, not authorized settings or global work bounds.

Including deterministic BTreeSet uniqueness validation, work is
`O((m+n+p)log(m+n+p) + (m+n+p)d + G + k_R*k_S*k_T*d)`;
auxiliary memory is `O(m+n+p+k_R+k_S+k_T)` plus the one winning materialization.
There is no job-by-job or route-by-route N² allocation. Selecting outgoing
candidates by deletion saving can use a bounded top-K scan, but its exact tie
rule would need to be declared; it must not be presented as byte-identical to
the old unstable sort on saving alone. Every route triple/orientation evaluated
must be included in the outer work budget. These bounds do not imply a native
deadline guarantee: validation, scans, scoring, staging and commit all require
their own future cooperative interruption/atomicity design.

For supplied routes with physical IDs `r<s<t`, a deterministic full candidate
key can be `(Δ,r,s,t,orientation,i_R,i_S,i_T,g_R,g_S,g_T)`, all ascending, with
orientation 0 defined as R→S→T→R and orientation 1 as R→T→S→R. Evaluate only the
orientations explicitly included in the future domain. Shortened gap indices
are essential; old indices are not insertion positions after deletion.
Earliest minimum gap in each route minimizes this key's gap suffix independently.
Use exact `Δ<0`, with no random tie draws. This rule does not promise the old
cycle's tie behavior or unchanged subsequent RNG trajectories.

Let `M=2^64−1`. Each deletion lies in `[-2M,M]`, each insertion in `[-M,2M]`;
six terms therefore sum in `[-9M,9M]`, well within i128. Accumulate original
route totals and any fixed costs with checked u128 arithmetic and require the
combined before total to fit nonnegative i128 before adding a winning negative
delta. Nonnegative stable arcs then imply `0<=after<before`; check conversion
as well. Do not narrow intermediate replacement loads to u64 before capacity
comparison, or evaluate symbolic length products at native width for allocation.

## Hand-verifiable directed witness for the same outgoing triple

Use depot 0, unit demands, capacity 2, and
`R=[a,x], S=[b,y], T=[c,z]`. Self arcs are 0; every other directed arc is 100
except these explicitly listed arcs:

```text
0→a = 0→b = 0→c = 0→x = 0→y = 0→z = 0
a→0 = b→0 = c→0 = 0
x→b = y→c = z→a = 0
a→x = b→y = c→z = 10
x→0 = y→0 = z→0 = 10
```

Fix outgoing x,y,z and orientation `x→S,y→T,z→R`.

| Operation | Resulting R,S,T | Per-route costs | Total |
| --- | --- | --- | ---: |
| Original | `[a,x]`, `[b,y]`, `[c,z]` | 20,20,20 | 60 |
| Same triple at old positions | `[a,z]`, `[b,x]`, `[c,y]` | 110,110,110 | 330 |
| Same triple at best shortened gaps | `[z,a]`, `[x,b]`, `[y,c]` | 0,0,0 | 0 |

Deleting each outgoing tail saves 20. Its incoming replacement inserted before
the retained anchor costs 0; inserted after it costs 110. Thus shortened gap 0
is the unique minimum for each recipient, and total delta is −60. All three
final loads remain 2. The old-position triple has delta +270 and is rejected.

This directed matrix is a pure component fixture, not an eligible native
SyntheticEuclidean problem. It proves only that insertion position matters for
the same outgoing triple. It does not show that sampled SWAP*, other moves,
another triple, ruin/repair or the current solver cannot reach an equal/better
state, and it supplies no frequency, throughput or quality evidence.

## Native-geometry-compatible line witness

Root supplied this second fixture, independently checked here by hand. Put the
depot at coordinate 0 on a line, round Euclidean distance to integer units, use
unit distance weight, zero fixed cost, and unit demands with capacity 3:

```text
R = [a@2, x@8, b@4]
S = [y@1, c@22, d@24]
T = [e@6, z@7, f@8]
```

x and f are distinct jobs at the same coordinate. Fix outgoing x,y,z and the
same orientation `x→S,y→T,z→R`.

| Operation | Resulting coordinate sequences R,S,T | Per-route costs | Total |
| --- | --- | --- | ---: |
| Original | `[2,8,4]`, `[1,22,24]`, `[6,7,8]` | 16,48,16 | 80 |
| Same triple at old positions | `[2,7,4]`, `[8,22,24]`, `[6,1,8]` | 14,48,26 | 88 |
| Same triple at earliest best gaps | `[2,7,4]`, `[8,22,24]`, `[1,6,8]` | 14,48,16 | 78 |

After deletion the routes are `[2,4]`, `[22,24]`, `[6,8]`. Their incoming-job
insertion delta arrays, in shortened gap order 0,1,2, are respectively
`[10,6,6]`, `[0,28,0]`, `[0,10,0]`. Thus the earliest minimum gaps are 1,0,0.
The shortened route costs are 8,48,16, so the six delta terms sum to −2, while
the old-position cycle increases cost by 8. All final loads remain 3. Each
original route individually attains the positive-line lower bound twice its
own maximum coordinate; that statement concerns its original assigned jobs.

The coordinates, rounded arcs, weights and demands satisfy the native integer
algebraic premises below: raw diameter/L1 bound 24, squared diameter 576,
`8*(9+3+1)*24=2496` and load bound `8*(9+3+1)=104`, all below `2^53−1`.
With unit speed, zero service and broad `[0,1000]` windows/shift, the ordinary
all-orders duration bound is also nonbinding. This is a compatible geometric
math fixture, not an executed full-model/canonical fixture or evidence of the
large global-child admission/call path on nine jobs. Other exchanges may
improve this state; no whole-current-operator local optimum is claimed.

## Exact integer native certificate boundary

`localized_cvrp.rs:46–99` restricts native fast algebra to homogeneous symmetric
SyntheticEuclidean delivery problems and proves an all-customers duration bound
for any permutation. This ordinary `supports` check alone does not certify
integer objective weights, demands or capacities. The `integer_geometry` flag
at 1042–1047 certifies rounded raw geometry only; `edge` at 162–184 still multiplies
by the objective weight.

The stronger existing `GlobalOrderProfile` certificate is at
`N/large_global_order_adapter.rs:248–321`: it additionally requires 1–4 resources,
up to 10000 jobs, integer positive distance weight, integer nonnegative fixed
cost, identical positive integer capacities, exact singleton delivery load
cancellation and no job precedence. With `E=2^53−1` from
`large_global_order_split.rs:7`, it checks for each dimension
`8*(total_demand+capacity+1)<=E`, and, using the L1 raw-arc bound H and
`A=max(H*weight,fixed)`, checks `8*(n+fleet+1)*A<=E` and the corresponding raw
bound. Integer coordinates and the squared-diameter guard come from the native
geometry restrictions. Arc validation at 324–339 compares used integer arcs
bit-for-bit with Network and Search::edge. Replay at 342–394 also checks complete
coverage, capacity, original route_cost and canonical scheduler results.

A future exact native adapter must reuse that established profile and used-arc
agreement, or explicitly prove a new certificate; silently casting ordinary
f64 state is insufficient. In this three-route domain `n>=3,fleet>=3`, so its
existing objective bound dominates the nine-atom delta bound. The load bound
also covers the replacement expressions. Exact integer planning need not rely
on cancellation of rounded f64 expressions; agree with existing native words
through the original replay/transaction boundary. The symmetric native subset
does not invalidate the directed proof, but it does exclude the directed
witness from native occurrence testing.

Math eligibility is not a state-install proof. Any future adapter still needs
complete route/owner/position/load/active/snapshot consistency, original rollback
semantics, a deadline-safe publication boundary, canonical replay, incumbent
protection and separately scoped counters. No edits to the existing settings,
cycle, sampled SWAP*, acceptance rule or observer are made here. There is no
composition with cache/deferred-tail/other candidate policies in this audit.

## Independent finite obligations, all unexecuted

Use a literal oracle that deletes each outgoing job into explicit vectors,
enumerates every shortened insertion gap, reconstructs all three complete
routes and sums their directed arcs independently. It should not call the
top-three cache, deletion-delta code or graph-weight recurrence. Compare the
minimum full tuple, not only a scalar delta.

The smallest meaningful cases include both the 60/330/0 directed and 80/88/78
line witnesses; all three singleton routes and mixed singleton/non-singleton
routes with Depot→Depot deliberately
unavailable; boundary and interior deletions; earliest-gap ties and three tied
original gaps with two invalidated; both declared orientations; arbitrary/full-
width distinct job IDs; zero demands/costs; each dimension 1–4 just feasible and
one-unit infeasible at each of the three recipients; replacement arithmetic
temporarily above u64; nonmetric deletion increases; missing directed arcs and
domain refusals; and independent full-cost checks of before/after and fixed-cost
cancellation. A future native fixture must be eligible rounded geometry with
the actual certificate and transaction, separately from the pure directed case.

These are requirements, not passes. Any implementation and actual occurrence
would require a new frozen proposal after the completed v4 quality decision;
neither finite equality nor a negative cycle establishes a matched-quality win.
