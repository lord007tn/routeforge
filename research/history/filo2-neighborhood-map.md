# FILO2 neighborhood and work-scheduling map

Source review: 2026-10-18, pinned local `third_party/filo2` checkout and the
concurrent `engines/tour-search` sources. This is a source/math map, not a
profile, a common-start experiment or evidence that one replacement wins.
No native program, import, build or benchmark was run for this note.

The Rust comparison table describes the earlier bounded-path implementation.
Later dedicated blocks, route-native SWAP* and introduced-edge nominations are
mapped in [the current block note](introduced-edge-blocks.md); measured outcomes
are in the live status (`../../CURRENT_STATUS.md`). The pinned FILO2 source mapping
below remains separate from those later Rust experiments.

## Operators actually installed

main.cpp:127 (`../../third_party/filo2/main.cpp#L127`) installs the following **22**
operators in `rvnd0`; `rvnd1` then contains one `EjectionChain<25>` operator.
The enum/factory (`../../third_party/filo2/localsearch/LocalSearch.hpp#L36`) alone
would not establish which operators run.

| Installed tokens | Actual move family |
| --- | --- |
| E10, E11 | One-customer relocation; one-for-one exchange. E11's descriptor `(i,j)` exchanges `i` with `prev(j)`, so its sparse anchor is an introduced edge, not necessarily the pair of exchanged customers. |
| E20, E30 | Relocate a consecutive two-/three-customer string ending at `i`, preserving its order, before `j`. |
| E21, E22, E31, E32, E33 | Exchange consecutive strings of sizes 2/1, 2/2, 3/1, 3/2 and 3/3. The second normal string ends immediately before `j`. |
| RE20, RE30, RE21, RE31 | Corresponding relocation/string-versus-singleton exchanges with the moved first string reversed; reverse variants use the other side of the second anchor. |
| RE22B, RE22S, RE32B, RE32S, RE33B, RE33S | Reverse both strings (`B`) or only the first string (`S`). These are distinct installed templates, not six names for the normal exchanges. |
| TWOPT | Intra-route 2-opt reversal. |
| TAILS | Inter-route suffix exchange without reversing the exchanged suffixes. |
| SPLIT | Inter-route recombination joining two prefixes and the complementary suffixes with reversal. This token is not the giant-tour Split dynamic program. |
| EJCH, in the second tier | Capacity-directed chain of single-customer relocations, discussed below. |

Representative exact implementations are E20:18 (`../../third_party/filo2/localsearch/TwoZeroExchange.hpp#L18`),
E21:18 (`../../third_party/filo2/localsearch/TwoOneExchange.hpp#L18`),
E11:19 (`../../third_party/filo2/localsearch/OneOneExchange.hpp#L19`),
RE21:18 (`../../third_party/filo2/localsearch/RevTwoOneExchange.hpp#L18`),
RE22:7 (`../../third_party/filo2/localsearch/RevTwoTwoExchange.hpp#L7`),
2-opt:18 (`../../third_party/filo2/localsearch/TwoOptExchange.hpp#L18`),
tails:18 (`../../third_party/filo2/localsearch/TailsExchange.hpp#L18`) and
split:18 (`../../third_party/filo2/localsearch/SplitExchange.hpp#L18`).
Same-route overlap/adjacency tests are operator-specific; the generic
inter-route formulas must not be applied blindly to overlapping strings.

Each RVND call shuffles its operators and applies each **once**; it does not
restart all 22 after every success. Each individual operator can accept many
moves. The composer restarts the tiers if the later ejection tier improves:
LocalSearch.hpp:163 (`../../third_party/filo2/localsearch/LocalSearch.hpp#L163`) and
composer:194 (`../../third_party/filo2/localsearch/LocalSearch.hpp#L194`).

## Delta mathematics and feasibility

Let `A=(a1,...,ap)` be between `u,v`, and `B=(b1,...,bq)` between `r,s`, on
different routes. Forward string exchange cancels all internal edges:

```
Δ = c(u,b1)+c(bq,v)+c(r,a1)+c(ap,s)
  − c(u,a1)−c(ap,v)−c(r,b1)−c(bq,s).
L1' = L1 − demand(A) + demand(B)
L2' = L2 − demand(B) + demand(A).
```

A block relocation is the analogous three-boundary-edge change:

```
Δ = c(u,v)−c(u,a1)−c(ap,v)
  + c(r,a1)+c(ap,s)−c(r,s).
```

Reversing a string swaps its boundary endpoints; its internal cost still
cancels because this implementation's metric is symmetric. All lengths here
are at most three, so their demand and boundary tests use a constant number
of reads. Instance.hpp:68 (`../../third_party/filo2/instance/Instance.hpp#L68`)
computes rounded Euclidean distance on demand, with no dense cost matrix.
The implementation caches existing incident-edge costs and generator-edge
costs to avoid repeated distance calls. Their actual share of elapsed CPU
has not been measured in this review.

For 2-opt/split the boundary delta is
`c(i,j)+c(next(i),next(j))−c(i,next(i))−c(j,next(j))`.
For tails it is
`c(i,j)+c(prev(j),next(i))−c(i,next(i))−c(prev(j),j)`.
Prefix/suffix demand checks use lazy route-load summaries. A constant-time
boundary delta does **not** make applying a reversal or exchanging long
tails constant-time: their implementations traverse affected customers.

These reversal identities do not transfer unchanged to directed road costs,
time windows, pickups or time-dependent traffic. The present Rust profile
also deliberately limits itself to static geometric CVRP.

## Sparse descriptors, heaps and invalidation

1. Instance.cpp:28 (`../../third_party/filo2/instance/Instance.cpp#L28`) builds
   geometric neighbor rows using a KD tree. Defaults separately specify
   1500 precomputed neighbors, 25 granular neighbors, gamma=0.25 and SVC
   capacity50: Parameters.hpp:10 (`../../third_party/filo2/Parameters.hpp#L10`).
   These are source defaults, not a claim about every retained CLI invocation.
2. MoveGenerators.hpp:150 (`../../third_party/filo2/movegen/MoveGenerators.hpp#L150`)
   stores a union of nearest-neighbor edges, with consecutive directed twins
   `(i,j)`/`(j,i)` and one shared symmetric edge cost. An edge is active when
   either endpoint activates it. Gamma determines a rounded number of selected
   incident edges; set_active_percentage (`../../third_party/filo2/movegen/MoveGenerators.hpp#L265`)
   rebuilds affected active adjacency rows after changes. Incoming active
   edges mean an individual row need not have only `gamma*k` entries.
3. CommonOperator:70 (`../../third_party/filo2/localsearch/AbstractOperator.hpp#L70`)
   resets its shared heap and initializes descriptors involving SVC vertices.
   `prepare_cache12` computes an endpoint's partial terms once; paired
   asymmetric evaluation reuses them for both directions. Symmetric operators
   initialize one direction. Heap entries contain negative cost deltas even
   when capacity feasibility is currently false.
4. Search scans the heap's backing positions (`spy(index++)`), so this is
   explicitly **rough** best improvement, not sorted extraction of every
   candidate. Feasibility is checked when a candidate is considered. An
   infeasible negative-delta entry is retained; after any accepted move the
   scan restarts at index0. A later load change can therefore make an entry
   feasible without pretending its cost dependency changed.
5. Operator execution marks an `affected_vertices` sparse set plus two
   orientation-specific update bits. descriptors_update:380 (`../../third_party/filo2/localsearch/AbstractOperator.hpp#L380`)
   recomputes only incident active descriptors, inserts/removes/rekeys their
   heap entries, and uses vertex timestamps to avoid duplicate pair work.
   Asymmetric updates can refresh only `(i,j)` or `(j,i)` when appropriate.
   These cached deltas live within one operator application; this is not an
   assertion that every operator shares persistent valid costs forever.

With `E` stored generator edges and active degrees `d(v)`, descriptor storage
is `O(E)=O(n*k)` and one SVC initialization visits roughly
`Σ[v in SVC] d(v)` incident descriptors, plus heap work. Updating changed
vertices visits their incident descriptors, with logarithmic heap updates.
This is more precise than claiming every vertex has a strict degree25 bound.
Precomputed neighbor storage is separately `O(n*h)`, with `h` configured by
`neighbors-num`. Neither bound is an unconditional linear-memory claim if the
user scales `h` or `k` with `n`.

## Mutable solution and capacity-directed chain

Solution.hpp:958 (`../../third_party/filo2/solution/Solution.hpp#L958`) stores each
customer's previous/next customer, route ID and previous-edge cost. Each route
stores first/last customer, size, load and its final depot-edge cost. Ordinary
remove/insert edits update only local links, objective and route totals;
remove:202 (`../../third_party/filo2/solution/Solution.hpp#L202`) and
insert:345 (`../../third_party/filo2/solution/Solution.hpp#L345`) also record changed
vertices in a bounded LRU SVC (`../../third_party/filo2/base/LRUCache.hpp#L28`).
SVC is recent modified work, not an exhaustive dirty certificate: old entries
can be evicted.

Mutations mark route cumulative loads dirty. The first
prefix/suffix query:572 (`../../third_party/filo2/solution/Solution.hpp#L572`)
rebuilds that route's cumulative values in `O(route length)`;
subsequent queries reuse them until the next edit. Tail/split mutation and
reversal are linear in affected length. Undo/do action lists replay accepted
or rejected changes between working/best solutions instead of copying a full
solution each core iteration: main.cpp:251 (`../../third_party/filo2/main.cpp#L251`)
and Solution.hpp:793 (`../../third_party/filo2/solution/Solution.hpp#L793`).

EjectionChain.hpp:51 (`../../third_party/filo2/localsearch/EjectionChain.hpp#L51`)
starts from an improving relocation. If already feasible, it executes directly.
Otherwise it follows the overloaded destination, scans customers whose
removal fully repairs that load, and tries active sparse relocation descriptors
to other routes. Each cumulative delta must remain below negative tolerance;
an individual later relocation can cost more. A heap orders partial chains
by cumulative delta. Modified loads use a small flat map; forbidden endpoint
bitsets avoid editing dependencies already involved in the chain, allowing
base-adjacency deltas to remain usable. The first discovered complete feasible
chain terminates this feasibility search. The template parameter25 bounds
**generated relocation nodes**, not an independently guaranteed depth25
neighborhood. Touched EJCH cached flags are cleared after execution and in
post-processing.

## Comparison with the current Rust search

| Mechanism | FILO2 | `tour-search` comparison |
| --- | --- | --- |
| Singleton moves | E10/E11 with introduced-edge anchors and descriptor caches | `../../engines/tour-search/src/atomic.rs` explicitly relocates and nonadjacently swaps, using at most32 nearest customers and extra gaps/depot slots. Delta tests overlap in purpose; sparse anchor sets are not identical. |
| Short blocks and reversals | Dedicated E20..E33 and ten reversal variants | No dedicated block probe. Generic path search (`../../engines/tour-search/src/search.rs#L173`) can represent some block/tail reconnections but uses depth5/state12/branch2 and heuristic partial-gain pruning. Representability is not guaranteed enumeration. |
| Singleton versus block exchange | Explicit E21/E31 | A generic rooted path chain's removed edges form a vertex-disjoint matching because every new cut uses unused endpoints. A nondegenerate block-for-singleton exchange removes both old incident edges of the singleton, so that exact move is outside one such rooted chain. Atomic singleton moves or multiple ejections can sometimes reach an equivalent endpoint through other states; no blanket impossibility claim applies to the whole engine. |
| Capacity repair | Best-first, max25 generated nodes, endpoint-forbidden sets | `../../engines/tour-search/src/chain.rs` uses exact sparse successor/predecessor/owner/load overlays, max24 generated states, depth4, four starts/three continuing branches and eight eligible ejections by removal delta. It retains best feasible terminals separately before continuing branches and permits overlapping edited gaps. These are different neighborhoods/prunings. |
| Route work scheduling | SVC-local descriptor initialization and affected-vertex updates | Normal Rust descent shuffles full customer-root passes and recomputes probes from the current base. It has no equivalent persistent operator-descriptor heap/invalidation scheme. |
| Accepted mutation | Local linked-list edits and action logs | Rust reconstructs a fresh complete Tour (`../../engines/tour-search/src/model.rs#L192`), then independently checks predicted cost/capacity before acceptance. This has linear accepted-move work and stronger explicit replay at that boundary. Source alone does not establish its measured runtime share. |
| Escape/acceptance | Feasible ruin/recreate, local descent, outer simulated annealing; per-customer omega/gamma adaptation | Legacy Rust policy kicks a global three-edge block transposition only after a nonimproving full pass; it can enter an overloaded working tour. The concurrently wired `improve_iterated` policy is a new experiment, not measured FILO2 equivalence. |

FILO2's native route pool can create new routes during recreation; it does not
accept the same hard supplied-fleet parameter as our `k=min(vehicles,n)` model.
Any benchmark comparison still needs its independent common fleet/count guard.
Neither this map nor an accepted move count proves matched neighborhood quality.

## One next implementation

The next concrete hypothesis is an **independent bounded feasible
ruin-and-recreate escape**, followed by the existing verified descent, instead
of spending the next revision merely raising generic path depth. This changes
which route groupings descent sees. FILO2's
RuinAndRecreate.hpp:21 (`../../third_party/filo2/opt/RuinAndRecreate.hpp#L21`)
walks within routes or jumps to geometric neighbors, then greedily reinserts
removed customers into capacity-compatible nearby routes; main applies this
before every local-search call and decides outer acceptance afterwards.

For our fixed fleet, implement the original Rust version with a bounded
destruction set (at most64), capacity-feasible cheapest insertion over routes
suggested by at most32 remaining nearest customers, original-owner and spare
depot slots, then full original cost/load/coverage replay. An incomplete repair
or timeout returns no candidate and preserves the feasible baseline. It must
not silently create vehicles. Keep outer acceptance and the separately retained
global incumbent explicit. A wider E21 family is a real remaining operator
gap, but this note does not nominate a second simultaneous change.

This priority is a mechanism hypothesis, not an unprofiled speed assertion.
Register its acceptance policy, seeds and the unchanged total CPU/wall budget
before execution; retain every paired outcome and validate final routes under
the original metric/fleet. Instrument completed recreations and their accepted
basins separately from final-incumbent gains. A frozen same-constructor ablation
would be needed to attribute a result specifically to this escape mechanism.
