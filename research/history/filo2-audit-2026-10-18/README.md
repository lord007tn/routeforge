# FILO2: current implementation, remaining gap, and rich-constraint mathematics

The [latest algorithm follow-up](algorithm-map-followup.md) supersedes the
controller descriptions below where the newer descriptor experiment now
implements post-chain education. It includes the completed negative
primitive-cache diagnostic. The [constraint follow-up](constraint-map-followup.md)
maps current rich support and the reproduced passenger mixing replay repair.
The [actual-parent proposal diagnostic](../proposal-capture-findings.md) checks
32 reconstruction states; the [new conflict-graph mathematics](compatibility-algebra.md)
gives a separately tested exact integer occupancy composition, still outside
production. The source checkout and upstream HEAD were rechecked at the same
pinned revision on2026-10-18; tracked upstream files remain clean.
This original dated audit retains its earlier experiment status for context.

Reviewed 2026-10-18. The local checkout and a fresh `git ls-remote origin HEAD`
both identify **17b8f844b4779832d673b59d6ba28aedee1cba52**; the checkout has no
tracked modifications. [Pinned upstream source](https://github.com/acco93/filo2/tree/17b8f844b4779832d673b59d6ba28aedee1cba52).
This is a fresh source audit and a finite mathematical diagnostic, **not a new
solver benchmark or an improvement claim**. Source hashes and saved-result
identities are in [audit.json](audit.json).

The important finding is a difference in *search scheduling and trajectory*,
not simply a missing list of operator names. Our current specialized static
kernel has many of the same move families. Its richer sibling also enforces
passenger constraints, but those checks are not active in the capacity-only
kernel used for the 5k/10k FILO2 comparisons. Extra constraints cannot explain
those losses.

## Code execution map

```mermaid
flowchart TD
    I[Coordinates, demands, common capacity] --> K[K-d tree: bounded nearest lists]
    K --> S[Clarke-Wright endpoint savings]
    S --> M[Optional route minimization]
    M --> B[Accepted feasible solution]
    B --> R[Localized route-walk ruin and greedy recreate]
    R --> C[Recently accessed or changed vertices]
    C --> O[Shuffle 22 ordinary operator variants]
    O --> H[Per operator: initialize improving descriptors in heap]
    H --> U[Feasibility check, execute, update affected descriptors]
    U --> E[Capacity-directed ejection chains]
    E --> Q{Chain tier improved?}
    Q -->|Yes| O
    Q -->|No| F[Observe feasible best, adapt activation and destruction]
    F --> A[Annealing: accept basin or undo]
    A --> B
```

This is a simplified control map. In particular, each ordinary tier shuffles
and applies operators once; it does not restart all earlier ordinary operators
after every ordinary move. A later-tier improvement restarts the tier composer.

| Layer | Actual FILO2 implementation | Current Rust comparison and implication |
| --- | --- | --- |
| Problem and geometry | Instance.hpp:67 (`../../../third_party/filo2/instance/Instance.hpp#L67`) computes rounded symmetric Euclidean costs. Instance.cpp:37 (`../../../third_party/filo2/instance/Instance.cpp#L37`) constructs nearest lists with a k-d tree. | tour-search model (`../../../engines/tour-search/src/model.rs`) also admits geometric scalar CVRP. This comparison does not measure road traffic, pickup/drop or passenger feasibility. |
| Construction | main.cpp:64 (`../../../third_party/filo2/main.cpp#L64`), `../../../third_party/filo2/solution/savings.hpp`: nearby endpoint joins ranked by savings; optional route minimization follows at main.cpp:107. | Rust already uses a savings constructor with a sweep floor. The seed67 Rust arms start from the same independently checked 150501/265303 tours. The historical claim that Rust still starts only from angular sweep is obsolete. |
| Sparse generators | Parameters.hpp:10 (`../../../third_party/filo2/Parameters.hpp#L10`): default instance neighbor list 1500, construction neighbors 100, generator parameter K=25, activation gamma=0.25, recent history 50. main.cpp:70 (`../../../third_party/filo2/main.cpp#L70`) passes K to the generators. | These numbers describe different structures. FILO2 does **not** examine 1500 active generator neighbors per vertex by default. Our ordinary width8/global width32 is not directly equivalent to its generator graph. |
| Descriptor meaning | E10:19 (`../../../third_party/filo2/localsearch/OneZeroExchange.hpp#L19`) means move i before j. E11:19 (`../../../third_party/filo2/localsearch/OneOneExchange.hpp#L19`) exchanges i with **prev(j)**. Other operators have their own edge meanings. | probe_scoped:1318 (`../../../engines/tour-search/src/route_descent.rs#L1318`) starts from neighboring customer roots, with ordinary short blocks anchored at those positions. Matching operator labels does not imply matching candidate moves. The introduced-edge experiment is a separate mode, not enabled in routes-local/long-cross. |
| Delta reuse | MoveGenerators.hpp:172 (`../../../third_party/filo2/movegen/MoveGenerators.hpp#L172`) stores twin descriptors and one nominated symmetric edge cost. AbstractOperator.hpp:70 (`../../../third_party/filo2/localsearch/AbstractOperator.hpp#L70`) **resets and initializes the heap each operator call**; :101 and :381 maintain affected descriptors after a move within that descent. | Rust already caches top-three insertion gaps by route version and removal partials (route_descent.rs:436 (`../../../engines/tour-search/src/route_descent.rs#L436`)). It nevertheless rescans candidate move families per reactivated root. Finer delta reuse is a concrete hypothesis; its CPU share has not been profiled. |
| Move priority | AbstractOperator.hpp:83 (`../../../third_party/filo2/localsearch/AbstractOperator.hpp#L83`) scans the improving heap, checks feasibility, and restarts from index0 after executing a move. This is rough best improvement, not exact global-best feasible selection. | Our FIFO root queue:804 (`../../../engines/tour-search/src/route_descent.rs#L804`) pops a customer, chooses its best nominated move across families, commits it, then reactivates roots. Different move order produces different local basins even with the same starting plan and operators. |
| Activation | MoveGenerators.hpp:265 (`../../../third_party/filo2/movegen/MoveGenerators.hpp#L265`) uses round(gamma_i*K); an edge may be active because of either endpoint. main.cpp:344 (`../../../third_party/filo2/main.cpp#L344`) resets touched gamma on best improvement; :363 doubles it on local stagnation, up to1. | localized.rs:9 (`../../../engines/tour-search/src/route_descent/localized.rs#L9`) fixes local limits at8 owners/256 roots/32 accepts; every eighth proposal permits width32/1024 roots/64 accepts. Rust already includes incoming and outgoing nearest-edge reactivation, so missing reverse activation is not the diagnosis. |
| Compound moves | EjectionChain.hpp:93 (`../../../third_party/filo2/localsearch/EjectionChain.hpp#L93`) can carry a capacity deficit through relocations, retaining negative accumulated gain. LocalSearch.hpp:194 (`../../../third_party/filo2/localsearch/LocalSearch.hpp#L194`) returns to ordinary education after a chain-tier improvement. | Rust already has repaired multi-route chains. localized.rs:217 (`../../../engines/tour-search/src/route_descent/localized.rs#L217`) executes one bounded chain batch and does not restart education afterward. Closure after a compound change is a distinct, testable difference. |
| Perturbation and acceptance | RuinAndRecreate.hpp:22 (`../../../third_party/filo2/opt/RuinAndRecreate.hpp#L22`) walks along routes and across neighbors; main.cpp:375 (`../../../third_party/filo2/main.cpp#L375`) adapts destruction by local response. `../../../third_party/filo2/opt/SimulatedAnnealing.hpp` uses temperature and incumbent-relative acceptance. | Current bounded Rust reconstruction chooses a root region with scheduled destruction intensity (route_descent.rs:1487 (`../../../engines/tour-search/src/route_descent.rs#L1487`)); its record threshold is best+max(1,best/300) (localized.rs:230 (`../../../engines/tour-search/src/route_descent/localized.rs#L230`)). This is not FILO2's adaptation or annealing. |
| State updates | Solution.hpp:15 (`../../../third_party/filo2/solution/Solution.hpp#L15`) uses indexed doubly linked customer lists; undo/do logs retain accepted and best states. | Rust uses route vectors, prefixes, versions and checked affected-route commits. Original-model replay is valuable, but a measured profile is needed before blaming it, square roots, or language choice for a percentage of the gap. |

## The mathematics behind those mechanisms

For FILO2's admitted problem, minimize total route edge cost
`C(R)=sum_r sum_(i,j in edges(r)) c(i,j)`, visit each customer once and require
`sum_(j in r) q_j <= Q`. Costs are symmetric, fixed and independent of departure
time; demands are deliveries represented by positive scalar quantities.

For distinct routes, moving customer i from `(a,i,b)` into gap `(p,j)` changes
cost by

```text
delta = c(a,b)-c(a,i)-c(i,b) + c(p,i)+c(i,j)-c(p,j).
```

This is the six-edge E10 expression in OneZeroExchange.hpp:32. Destination
capacity is `L_dest+q_i<=Q`; removing a positive demand does not overfill its
source. It is not a pickup/drop, time-window or no-mix proof. Adjacent and
same-route moves need their own legality handling.

Savings construction ranks endpoint merges by
`s(i,j)=c(i,0)+c(0,j)-lambda*c(i,j)` and admits capacity-compatible joins.
Negative-gain ejection search can start with an overloaded relocation and
propagate the deficit. Its branches keep accumulated driving delta below
`-tolerance`; they do not enumerate every possible improving compound move.

The annealing rule is equivalent, for a worse feasible neighbor with increase
`Delta>0`, to probability `exp(-Delta/T)`. In the time-limited build,
`T(t)=T0*(Tf/T0)^(t/period)`. These rules govern search trajectories, not hard
feasibility. They do not justify publishing an overloaded or mixed route.

FILO2's speed comes partly from restricting the examined graph: an operator
initializes descriptors incident to the recent-vertex cache, then updates
affected incidence. It does not repeatedly enumerate the entire combinatorial
neighborhood. This is still heuristic pruning; it is not a proof of optimality
or a worst-case subquadratic bound for every search phase.

## Our richer rules need different state

| Requirement | Current source-supported behavior |
| --- | --- |
| Female-only or male-only vehicle | [model.rs:124](../../../engines/routeforge-v3/src/model.rs#L124), [schedule.rs:24](../../../engines/routeforge-v3/src/schedule.rs#L24): a vehicle whitelist filters recognized passenger jobs. Unspecified is an explicit third group; it does not pass a female-only whitelist. |
| No mixed passengers | [schedule.rs:110](../../../engines/routeforge-v3/src/schedule.rs#L110) checks positive onboard group seats at departure and after every activity. Different groups may use one flexible bus sequentially after emptying. |
| Nonmixed freight/delivery classes | **Missing general feature.** The schema has no arbitrary cargo conflict graph, compartment allocation or route-wide class policy. Passenger labels on weight-only freight do not create this support. See [the full schema/search map](../../rich-constraint-search-map.md). |
| Multiple pickups and drops | Whole jobs contain multiple signed-load activities with same-owner, completeness and precedence checks. Aggregate vehicle load alone cannot certify that each job's own load stays nonnegative. Paired ride-time limits have a narrower one-pickup/one-drop contract. |
| Conditions and moving vehicles | The rich scheduler consumes supplied traffic/weather/closure data; dynamic compilation preserves actual onboard ownership, observed starts and commitments. These are not supplied by FILO2's instance model. |
| Search support | [rich_descent.rs:18](../../../engines/routeforge-v3/src/rich_descent.rs#L18) has an atomic-delivery guard; its fast exchanges are not a general multi-activity exchange engine. Specialized static adapters:40 (`../../../benchmarks/common.py#L40`) reject unsupported rich features. Dispatch trajectory estimation still has a1500-job/physical guard. |

For job j, initial resource vector I_j, signed activity changes delta_i and
activity prefix k, require

```text
q_j(k) = I_j + sum_(i<=k, job(i)=j) delta_i >= 0
L(k)   = sum_j q_j(k),                 0 <= L(k) <= vehicle_capacity
G_g(k) = sum_(j:group(j)=g) q_j,seats(k)
no_mixed_passengers => count(g: G_g(k)>EPS) <= 1 at EVERY boundary
```

All initially loaded deliveries count at departure, including late-route drops.
For a proposed cargo extension, an onboard conflict edge `{a,b}` requires
`not(G_a(k)>0 and G_b(k)>0)` for every k. A route-wide conflict instead forbids
assigning both classes anywhere on the route, even after unloading. These
policies must be explicit; one cannot be silently substituted for the other.

Time feasibility additionally requires service in an original window and
`arrival_next=departure+travel(i,next,departure,conditions)`. Directed reversals
change internal arc costs; departure changes may change the entire suffix.
Fuel has its own state transition and reserve bounds. Thus a symmetric edge
delta may nominate a rich move, but cannot admit it on its own.

## A checked acceleration for the passenger rule

This audit derives a small exact summary for the **ideal integer, three-group,
at-most-one-group-onboard** subproblem. It is a research result here, not an
integrated solver feature or a novelty claim.

Let a segment's prefix group-change vectors be p(k), including p(0)=0, and
total change D. A valid incoming group load lies on one of three axes:
`x*e_g`, `x>=0`. Fix g. Every other group h has load p_h(k), so its prefixes
must be nonnegative and at most one other group may be positive at each k.
For the incoming group and seat capacity Q, define

```text
lower = max(0, max_k(-p_g(k)))
upper = Q - max_k(sum_h p_h(k)).
```

Whenever another group is positive, no mixing forces `x=-p_g(k)`. If these
forced values disagree, the domain is empty. Otherwise they restrict x to one
singleton inside `[lower,upper]`. With no forced value, the domain is that
interval. Thus each incoming group needs only an empty domain, one interval,
or one singleton; a segment stores three such domains and D.

Composition is exact: admit incoming x in A, compute `y=x*e_g+D_A`, then test
y in B. Both summaries must use the same capacity and group semantics.
A valid boundary y has at most one positive group. If it stays on g's
axis, intersect A's interval with B's interval shifted by `-D_A,g`. If it
switches to another group, A's incoming interval must be a singleton, and B
checks that fixed output state. Totals add. This is function/relation
composition, so it is associative and can support a future segment tree.

[passenger_axis_check.py](passenger_axis_check.py) implements the summary and
composition, while a separate forward replay materializes boundary loads.
The [retained run](passenger-axis-result.json) passes:

- 46,655 segment/capacity cases, all six signed unit group events through length5;
- 2,099,475 comparisons with replay, including mixed invalid incoming loads;
- 270,605 concatenation comparisons and925,655 associativity checks;
- sequential male/female service accepted, overlap and mixed depot loads rejected.

These are **finite occupancy checks**, not5k/10k routing outcomes or solver speed
measurements. The equations supply the general argument under the assumptions;
the finite run is a falsification check, not a universal proof by enumeration.
Production uses f64 with EPS=1e-6 and accepts near-integral quantities. Tiny
positive groups can coexist under that tolerance, so literal axes are not exact
for every accepted production input. An exact-integer profile guard or an
EPS-consistent derivation is required before using this to reject production
moves. The diagnostic also deliberately accepts an aggregate example that
delivers job B using job A's seat: per-job conservation and precedence remain
separate mandatory checks. Arbitrary cargo graphs allow multiple compatible
incoming classes and do not inherit this three-axis proof.

## What the retained benchmarks establish

The latest completed seed67 six-outcome screen (`../../../results/competition-round5/tour-search/route-long-cross-ghent2-67/summary.json`)
has equal30s wall/CPU caps, one CPU4 worker and8GiB. All six final plans are
complete and feasible with zero replay violations and passing postflight:

| Stops | Rust long CROSS | Rust bounded parent | Fresh FILO2 | Long CROSS gap to FILO2 |
| ---: | ---: | ---: | ---: | ---: |
| 5000 | 137425 | 137778 | 134054 | +2.5147% |
| 10000 | 251064 | 250843 | 242730 | +3.4334% |

Both Rust arms already attain the capacity lower-bound route counts51/101;
route-count reduction cannot close this gap on these inputs. Long CROSS
improves its parent at5k and regresses at10k, so it remains an unpromoted
experiment. This audit reads existing receipts; it does not rerun their solvers
or independently repeat their original complete replay. The two sizes, same
family and single seed do not establish a general ranking.

The dynamic remaining-day policy's retained four-case confirmation improves
the due-neighbor control in4/4 cases, but actual executed routes still use HGS
and peak observed pools are200. It does not prove a standalone Rust routing
win,5k/10k dynamic scale, rich moving-fleet performance or10k vehicles.

## The next experiments justified by the map

1. **Search scheduling:** compare current FIFO-root education with per-operator
   descriptor descent, including fine affected-incidence invalidation. Retain
   current construction and move meanings. Cache validity must include route
   versions; a later rich version also needs policy, observed-state and
   conditions versions. Do not reuse feasible flags after a traffic change.
2. **Education closure:** separately test re-education after a repaired chain
   before changing activation, perturbation or acceptance. Record touched
   routes, accepted subsequent moves, CPU time and best-cost trajectory. Merely
   adding another bounded batch does not establish parity with FILO2's composer.
3. **Nomination:** measure introduced-edge versus customer-root candidate
   coverage on identical checked states. Widen by local stagnation or actual
   constraint bottlenecks, with an exploration path beyond the current region.
   More operators or wider blind caps have already failed to ensure a win.
4. **Rich transactions:** nominate whole jobs or precedence-safe patches;
   preserve onboard owners and commitments. Passenger summaries can screen
   occupancy cheaply on an admitted exact profile. A new cargo model needs
   declared onboard/route scope plus independent replay. Full current rich
   scheduling still admits the transaction before publication.
5. **Measurement:** first isolate mechanisms with fixed-start/fixed-work
   diagnostics, then fresh cold solves with identical total wall/CPU budgets.
   The official FILO2 CLI cannot import our initial routes; a patched
   common-start diagnostic must have its own identity and label. Retain all
   failures and both sizes; a static score after dropping rich policies is not
   a rich-quality comparison.

## Reproduced and repaired adapter defect

The source audit found that `static_reasons()` omitted
`depot_loading_allowed=false`. A complete capacity-feasible two-delivery
fixture could therefore pass `compact_problem()` even though its first
vehicle explicitly forbade acquiring those depot loads. The new focused
regression failed before the repair (`adapter-regression-before.log`) with
`AssertionError: ValueError not raised`. This is a reproduced admission defect,
not an inferred speed problem.

`../../../benchmarks/common.py` now conservatively rejects that policy
in the static adapter contract. `compact_problem()`, `check_orders()` and
integer-profile conversion all use this boundary; unsupported policies are
rejected before export/replay rather than discarded. Default and explicit
loading-allowed fleets retain their existing projection. This does not add
onboard semantics to static kernels or reject legal pickup work in the rich
engine. The frozen seed67 cases use the default loading-allowed policy and
their files remain unchanged.

Pipeline tests (`pipeline-tests.log`) pass15 tests, including both projection
and restored-order rejection. Adapter/rich replay tests (`adapter-tests.log`)
pass22 tests, including default loading, explicit loading permission,
onboard-delivery and zero-initial-load pickup/drop cases. These Windows Python
checks do not run native routing solvers. The initial focused test invocation
used an incorrect unittest class name and errored; the correctly addressed
regression then failed as stated, followed by the full passing suites.

Cleanup reviewed only this narrow guard/regression and the new diagnostic:
the guard reuses the existing unsupported-policy path, adds no new backend
or abstraction, and preserves default behavior. No further actionable cleanup
was found. Source/math peer review found no blocker in the map or summary.

These are hypotheses and concrete experiment requirements, not promises that
one change will win. The prior dynamic cache/harness edits remain unrun WIP;
the new dense metric module remains unreferenced WIP. Neither is used as
evidence in this audit. The only solver-facing repair here is the static
adapter rejection above. No search algorithm, upstream source or old benchmark
artifact was changed by this audit.
