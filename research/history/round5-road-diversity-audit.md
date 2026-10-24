# Road population diversity: a distinct, conditional experiment

Status on 2026-10-17: source and mathematical audit only. No solver, test,
compiler, formatter, profiler, benchmark, Python import or diagnostic helper was
run. Only source/receipt reads and file hashes were used. This file is the only
owned change. The default engine and frozen campaigns remain untouched.

There is a real representation gap in the road kernel: equal scalar fitness can
erase different complete route structures before subsequent parent selection.
An exact structural-clone policy is a bounded candidate; its useful occurrence
in our running road populations is **unknown**. Diversity-ranked survival is a
second behavior change, not a demonstrated remedy for the PyVRP gap. A new
fixed-work occurrence trace and independent finite tests are required before
native integration or a quality campaign.

The earlier route-column proposal is stopped. The three fixed own terminal-plan
pairs in `results/competition-round5/road-route-archive/CENSUS-RESULT.md` have
zero restricted-cover gain. This audit neither changes that result nor resumes
that archive source. It examines retaining whole search individuals and their
existing stochastic descendants, without columns or exact-cover search.

## Source-confirmed current road behavior

`engines/routeforge-v3/src/road_memetic.rs` has SHA-256
`b4114f1e61aa9ab9a08c7a93b71ef1518aa3daad257a17682812752dfb6a8909`
at this read. Relevant boundaries are:

- `supports`, lines168–201, accepts only its static homogeneous matrix-delivery
  domain and delegates the rich-profile exclusions to
  `static_search.rs:944–960`. Vehicle depots/capacities/shifts agree; loading is
  allowed; locks, onboard requests, fuel, eligibility/skills, conditions and
  passenger mixing restrictions are excluded. `Data::build:84–164` additionally
  proves that every simple ordering fits the route clocks. Direct support is
  2–2500 jobs; the normal solver enters this branch only for 300–2500 jobs with
  a complete incumbent, positive iterations and at least5000ms configured
  (`solver.rs:2127–2142`). This is not a 5k/10k or active-warm mechanism.
- `S::refresh/score/feasible:252–260` stores sum of route costs and sum of
  normalized capacity excess. Penalized fitness is `cost + penalty*excess`;
  feasibility is excess below1e-9. Each nonempty route pays the fixed charge in
  `R::refresh:212–235`.
- `improve:861–911` starts with one own feasible individual, educates a current
  state, sometimes performs10x-penalty repair, tracks a separate best feasible
  incumbent, and updates the penalty every eight offspring. There is one mixed
  feasible/infeasible population. Penalty reweighting can reorder that pool.
- Lines913–916 push a clone, sort by current penalized score, deduplicate
  **adjacent** states when their cost difference is below1e-6 and excess
  difference below1e-9, then truncate to `population.max(2)` (default8). No route
  or arc comparison appears in that dedup predicate. It is not a general
  equivalence relation because the tolerance predicate is not transitive, and
  nonadjacent near-equal states need not be removed. Exact equal-cost,
  equal-excess states all have identical scores, so a homogeneous run of such
  states collapses regardless of their customer structure. Unstable score
  sorting provides no source guarantee about which equal-score encoding wins.
- With late acceptance disabled (the normal default), lines936–941 restart
  current from best with probability1/3 or uniformly from the surviving pool
  otherwise. This is not a binary quality/diversity tournament. Lines944–950
  attempt crossover with probability1/4 only if more than one pool state
  survives; the second parent is uniform and can equal current. Late acceptance
  has a separate current/history path at919–935. Population changes can affect
  both ancestry and subsequent RNG-dependent state trajectories.
- `crossover:764–809` inherits some complete first-parent routes, filters their
  customers out of second-parent sequences, and greedily repairs overflow.
  `shake:707–763` already supplies related/whole-route ruin and repair.
  `descent:369–568` and exact full-gap SWAP* at622–673 already permit strong
  inter-route changes. Retaining a nonclone does not establish that these
  operators find a better descendant.
- `improve:956–981` publishes only a strictly cheaper complete canonical replay.
  Preserving this publication contract is necessary but does not prove that a
  new population policy is useful or that its private states are valid.

## Comparator identity and the correct inspiration

The inspected PyVRP checkout has `refs/heads/main` at
`abe53138ca43bce75ed95c99e37c7452f14e53d2`; its `pyproject.toml` says1.0.0a0.
Its current `pyvrp/solve.py` constructs `IteratedLocalSearch`, and
`pyvrp/IteratedLocalSearch.py:220–280` uses a current trajectory, adaptive
penalties, late acceptance, restarts and exhaustive-on-best search. A source
search of its Python/native tree found no current Population/SubPopulation,
broken-pair survivor or population tournament implementation. Therefore it
cannot support a claim that current PyVRP wins by the proposed population rule.

The timed road comparator is the separately installed **0.14.0** wheel, whose
identity is recorded in
`results/competition-round5/benchmark-lab/r5-road-first01/PLAN.json:17–66` and
`results/competition-round4/road-search/PYVRP_IDENTITY.json`. For this audit the
actual installed `IteratedLocalSearch.py` was read without importing it; its
SHA-256 is `f7ad6008fb6b7e8df8373a2053fdc955103e7ea72dcf6d9ffed6391e81bc52bb`,
matching the retained timed receipt. Its loop also uses late acceptance,
restarts and exhaustive-on-best. Unlike the checkout loop, its comparisons in
this inspected portion do not subtract the checkout's `TOL`. This is a direct
observation about that Python source, not proof of the native wheel's complete
search implementation or byte equivalence to the checkout. Recorded native
identities remain `_pyvrp` SHA-256
`b5a87ed15ef8869dc6e1a1dbf4eabe8deb04bc97d9285ef09b77b636fd18ae8d`
and `_search` SHA-256
`86d7671972bc79c6b1131a1e38a15b796f1d1873ab8dbc2a0260c68b58c6c12e`;
those extensions were not executed, rehashed or reverse engineered here.

The relevant population inspiration is instead the inspected HGS-CVRP checkout
`1a927955cd2861a29d978f0d359d6e647db9319c`. Its
`Program/Population.cpp` (SHA-256
`5b25d118af56b83db0e537ae9e10db72387eb35833b4671cda60973039acad2a`)
maintains distinct feasible/infeasible subpopulations at21–64, nearest-neighbor
diversity/biased fitness at67–89, clone-preferred removal with cost-best
protection at92–125, and binary tournaments at176–189. Each subpopulation can
grow to mu+lambda before reducing to mu. This is source inspiration, not an
attribution to the separately timed dynamic HGS executable or evidence of its
causal advantage. No competitor implementation or solution is copied.

HGS's distance at229–237 treats a first individual's customer successor as
matching either the second individual's successor **or predecessor**, with a
depot-boundary correction. That orientation tolerance is unsuitable as an exact
clone predicate on our directed matrices. The next section gives an independent
directed definition.

## Directed structure, clones and invariances

Fix one immutable supported problem, n uniquely served job IDs and a fixed
number of homogeneous vehicle slots. For each complete partition into directed
nonempty depot-returning paths, define for every job j:

    pred_S[j] = preceding job, or DEPOT if j starts its route;
    succ_S[j] = following job, or DEPOT if j ends its route.

The pair of arrays is an exact structural key for the **unordered collection of
directed nonempty routes**. To prove this, start at each job whose predecessor
is DEPOT and follow successors until DEPOT. Valid complete paths partition the
jobs, so this reconstructs exactly the original nonempty paths, up to route
permutation. The fixed fleet size determines the remaining empty-slot count.
In fact successors alone suffice on this domain: route starts are jobs with no
incoming customer successor, and every end has sentinel successor. This is why
our existing successor-only keys below are meaningful; a depot node with only
one stored successor would instead lose information when many routes depart.

Use the following independent directed broken-pair distance if both incident
arcs are desired in the diversity measure:

    h(S,T) = sum_j ([pred_S[j] != pred_T[j]] +
                    [succ_S[j] != succ_T[j]]),
    d(S,T) = h(S,T)/(2n).

This is normalized Hamming distance on fixed-length arrays, hence symmetric,
nonnegative and satisfies the triangle inequality. Its zero classes are exactly
the directed route collections just proved. Integer h is sufficient for ranking
and exact clone detection; no floating distance threshold or hash collision can
declare a clone. Maximum h is2n. A future implementation must validate unique
complete coverage and path consistency before relying on that characterization.

Route permutation and the position of empty homogeneous slots do not change
this key. Reversal generally does: with depot0 and jobs1,2, let arcs
0->1,1->2,2->0 cost1 and reverse arcs0->2,2->1,1->0 cost10. The two routes
[1,2] and [2,1] have costs3 and30 and d=1. HGS's inspected orientation-tolerant
distance evaluates to zero for them. It would erase a meaningful directed
distinction if used as a clone predicate. Even a symmetric cost matrix is not a
reason to normalize reversal in a general rich model with clocks or loads.

This quotient is mathematical, not an assertion of identical execution. The
current implementation sums route costs/excess in fleet order; permuting routes
can change floating association. Crossover, insertion ties and indexed route
enumeration can also produce different RNG-dependent continuations for two
mathematically identical collections. A candidate should compute keys without
sorting or rewriting the actual route vectors, retain an existing representative
under an explicitly declared numerical/tie policy, and leave the separate best
feasible incumbent and canonical publication intact. Exact bitwise equivalence
of a changed selection trajectory is neither expected nor claimed. Nonfinite
cached totals/fitness and inconsistent caches need an explicit refusal/fallback
policy; hashing or an epsilon must not conceal them.

Vehicle ID permutation is only an admissible equivalence because this road
domain excludes heterogeneous capacities/depots, eligibility, locks and onboard
ownership. This key must not be transplanted to the warm/rich engines without
including those distinctions. A partial solution would also require a served
mask; that case is excluded here.

## Finite counterexamples and their limits

These are hand-derived proposed test oracles, not executed test results.

First, take four unit-demand jobs, two capacity2 vehicles, zero fixed fee and
unit cost on every off-diagonal arc including the depot. Let A=[1,2];[3,4] and
B=[1,3];[2,4]. Both are feasible, cost6, and have different directed keys:

    succ_A = [2,DEPOT,4,DEPOT]
    succ_B = [3,4,DEPOT,DEPOT].

Their predecessor mismatch count is3 and successor mismatch count3, so h=6 and
d=3/4. A homogeneous pool containing only A and B is reduced to one state by
the existing scalar predicate, although its structural distance is positive.
The `pool.len()>1` condition then forbids the existing crossover. Every feasible
two-route solution in this unit matrix has cost6: this establishes information
loss and lost crossover eligibility, **not** an improvement or a search trap.
Route permutation of A, with the same fixed empty-slot count, must instead give
h=0 and one structural class.

A second six-job oracle illustrates an existing crossover opportunity, without
inventing an archive. Use three capacity2 vehicles, unit demand, zero fixed fee,
depot arcs of cost5, and customer arcs of cost10 except:

    c(1,2)=1; c(3,4)=5; c(5,6)=5;
    c(1,3)=3; c(2,4)=3; c(3,5)=1; c(4,6)=1.

Diagonal costs are0. This is a synthetic directed matrix inside the kernel's
nonmetric-matrix allowance; it is not a real road metric. Give all windows and
shifts enough slack to satisfy the all-orders certificate. Parents

    A=[1,2];[3,4];[5,6]
    B=[1,3];[2,4];[5,6]

both have cost41 and zero excess. Conditional on crossover retaining A's first
route [1,2], its existing code keeps B's filtered singleton routes [3] and [4]
and overflows [5,6] into repair. At penalty20, inserting5 after3 or6 after4
costs1 each and causes no excess. Putting either in the already full route
[1,2] has capacity penalty10 plus nonnegative distance delta; after the first
repair, putting the other in its now-full route costs at least10 more than the
feasible singleton choice. Both missing-job orders therefore yield

    C=[1,2];[3,5];[4,6], cost33.

Penalty20 is a proposed direct crossover-test input, not a claim that the
default adaptive trajectory reaches those exact parents/penalty/route choice.
The conditional route choice, repair arithmetic and complete coverage must be
tested independently before relying on this oracle. The parents are not
local optima: swapping jobs4 and5 between A's final two routes already gives C,
so existing ordinary inter-route education can escape A before pool insertion.
This deliberately weak oracle must never be presented as evidence about actual
post-education survivors. Scalar dedup can remove an opportunity for the
existing crossover, but this construction does not demonstrate a whole-solver
quality gain, a probability increase under actual seeds, or road occurrence.
Unlike the stopped archive proposal, it requires no retained route columns,
exact-cover search or post-hoc recombination of saved comparator plans.

## Existing own implementations and negative evidence

The relevant mathematics is already in this codebase; a road experiment would
reuse concepts, not invent a new population algorithm:

| Own source | Existing behavior | Difference from the current road pool |
| --- | --- | --- |
| `penalized_population.rs:330–338,854–890` | Directed customer-successor exact dedup; nearest-signature distance; cost-rank+0.7*diversity-rank deletion excluding the cost-best member | Road dedup compares scalars and simply truncates |
| `split_population.rs:327–350,436–476` | Stored successor key, nearest structural distance, best-protected rank survival | Different giant-tour/Split backend; no road-specific occurrence evidence |
| `dynamic_memetic.rs:380–388,1005–1073` | Successor exact dedup, sum of up to three closest distances, cost/diversity survival and optional feasible/infeasible balancing | Richer cached-label backend with a distinct support/budget domain |
| `parent_selection.rs:1060–1119,1511–1517` | Quality-rank+0.8*diversity-rank mating fitness using three closest signatures | An already tested distinct dynamic parent-selection experiment |

`results/competition-round5/parent-selection/REPORT.md` records that last
dynamic experiment's completed eleven-day aggregate losses against both HGS
and release. Its recorded6/11 HGS day wins do not make it a positive result.
That negative result does not mathematically refute road-specific structural
dedup, but it prevents claiming that adding diversity is already proven to
close the gap. Its parameters must not be retuned here from those scores.

The existing archive census inspected two final own solutions per road model,
not the pre-dedup evolving pool. It therefore cannot answer whether scalar
aliases occurred during search. Conversely, finding scalar aliases would not
reverse the census's exact zero-cover-gain observation for its frozen inputs.

## Bounded mechanism and cost

The smallest independent candidate is **structural dedup only**. Starting from
an immutable copy of the road parent, retain existing population limit8, mixed
feasibility, penalty schedule, score sorting, uniform mating, crossover,
education, ruin, deadlines and publication. Replace scalar-alias dedup with an
all-pool exact-key comparison, keeping the first representative in the declared
current score order. Checking all pairs avoids adjacency assumptions and
hash-only identities. Do not add an archive, larger pool, new neighborhood,
late acceptance, pair-selection change or feasibility quota in the same source.
Representative/tie and nonfinite policies must be frozen before any cost is
read. This changes an intentional search policy; it is not a numerical
optimization that preserves the old trajectory.

For a separately declared diversity-survivor candidate, a bounded existing-own
rule is available: at a full pool of K+1 states, compute each state's nearest
other directed-signature distance, rank descending diversity, protect the
current score-best member, and remove the member with largest

    10*quality_rank + 7*diversity_rank.

The7/10 weight is the existing own penalized/Split survivor rule expressed with
integers, not a new value selected from road scores. All rank/distance ties need
an explicit deterministic existing-order tie rule. The directed distance above
counts both predecessor and successor differences; the existing own rule counts
successors only. These are distinct metrics, so the metric must be frozen and
independently tested rather than silently called identical. There is no reason
from this audit alone to prefer this survivor rule over structural dedup only;
it requires its own observable precondition and its own native source/protocol.

With signatures cached only for admitted complete individuals, computing a new
key costs O(n+v), and comparing it with K survivors costs O(Kn). Exact structural
keys add O(Kn) storage. Full recomputation of all K+1 pair distances costs
O(K²n), and nearest-distance ranking adds O(K²+KlogK) work if only the minimum is
needed. Retaining a pairwise distance matrix instead makes new-state distance
work O(Kn), with O(K²) additional storage and O(K²+KlogK) simple rank refresh.
Either choice is bounded because K remains the declared population limit, but
neither is free. Existing route/prefix/reversal clones already require
O(K(n+v)) storage, alongside the separate unchanged O(n²) road matrix. These
bounds do not turn this road backend into a 10k-matrix solver. Signature
construction, cloning, distance/rank work and allocation all count against the
same future native budget; no timing is inferred here.

The mixed pool currently admits infeasible states solely by current penalized
fitness. Exact nonclone retention can increase or decrease feasible occupancy;
it does not reserve any repair boundary or improve adaptive penalties by
itself. A class-separated HGS-style pool would be another source change and,
if it silently allowed8+8 states, would double the previous population bound.
It must not be bundled under a diversity label. Any later class-balancing
experiment must preserve an explicit total bound, define empty-class behavior,
protect the external best feasible incumbent, and demonstrate actual starvation
first. No recommendation to implement such balancing follows from this audit.

## Required occurrence diagnostic before native policy implementation

Neither retained final plans nor source plausibility establishes the proposed
mechanism in operation. A later root-owned protocol should freeze one
test-only **observation fork of the original road policy**, complete source/input
hashes, all seeds, fixed offspring count, CPU/outer limits and output schema
before execution. A practical declared scope would be the same original
Loggi400/600/1000 inputs and seed42, with one fixed256-offspring diagnostic per
model and no alternate file/seed/subset chosen after results. This is a proposed
engineering bound for observation, not a selected native parameter or current
authorization. If completion is not possible within its declared nonbinding
diagnostic clock and process limits, retain the incomplete result and stop;
do not quietly shorten the work or rank it as a completed census.

Observe the unchanged original sorted pre-dedup pool, actual dedup comparisons
and survivors, pre-truncate survivors, actual truncated pool, penalty and
original RNG/Stats at each offspring. Collect at least:

1. Total scalar removals, exact structural-clone removals, and scalar removals
   for which retained/removed directed keys differ. Retain their complete own
   route witnesses, cached float words and independently recomputed cost/load;
   report cost/excess near-aliases separately from exact scalar equality.
2. Pool occupancy, number of distinct directed structures, feasible/infeasible
   counts and exact nearest-distance distribution before and after each stage.
   Record how often positive-distance scalar removal leaves one survivor, which
   makes crossover ineligible. Count all original crossover attempts/parents,
   including self-pairs, without injecting or selecting any parent.
3. At actual cost truncation, compare removed nonclones' nearest distances to
   retained nonelite distances in that same pre-truncate pool. This can identify
   the separate precondition for a diversity-survivor proposal. It is not a
   counterfactual claim that a changed population would keep producing those
   same states or that a novel member would create a better child.
4. Independently reconstruct each witnessed directed key and compare every
   observed old-policy transition against the frozen unobserved reference under
   identical **fixed work**: full route vectors/caches/physical state, legacy
   Stats, RNG words and terminal outputs. The observer must not mutate routes,
   cache contents, selection, RNG consumption, deadlines or legacy counters.
   Test-only fixed-work clock plumbing needs an explicit source proof; a trace
   with extra work under a wall clock cannot claim an unchanged trajectory.
   Diagnostic CPU is not a native quality or speed measurement.

Observation can be streamed with bounded working memory O(K(n+v)+K²). Keeping
every full witness on disk has O(TK(n+v)) worst-case output for T offspring;
the original models, fixed T and a predeclared file-size bound must make that
explicit. No observer may silently sample away removals or report an incomplete
trace as complete. IDs/hashes alone are insufficient without exact collision
confirmation and enough retained material for the independent witness check.
Use only own generated populations. PyVRP/HGS/FILO routes, objective solutions
or tuned nomination lists are never inputs.

Before that diagnostic, independent finite tests should establish the four-job
alias, route-permutation/empty-slot equivalence, directed reversal distinction,
different route starts/ends, singleton routes, unique complete coverage and
invalid-path rejection. For the six-job oracle, independently recompute both
parents and the conditional crossover intermediate/repair in both missing-job
orders at penalty20. Include scalar tolerance-chain and nonadjacent-sort cases,
equal-score deterministic representative handling, all-pairs versus direct
signature clone checks, and independent full-sort rank/removal cases for every
pool size2..9. Deliberately corrupt cached cost/load and nonfinite totals to
exercise the frozen refusal policy. These are proposed tests, not passed checks.

Decision rule: zero positive-distance scalar-removal witnesses in the complete
fixed scope stops the structural-alias hypothesis **before native policy
integration**. Positive witnesses only establish occurrence and permit a
separate proposal for the smallest structural-dedup candidate. The survivor
policy needs its separate truncation/diversity witness; merely having a scalar
alias does not establish its usefulness. No retrospective thresholds, new
seeds or alternative matrices may rescue a negative first diagnostic. A
positive occurrence trace is not a win over PyVRP. Only a subsequent unchanged
original-model, fresh matched-control CPU/time/coverage/constraint campaign and
untouched confirmation could establish quality or speed, while counting all
population overhead inside the same budget.

## Decision and source-only cleanup

Actionable **conditional** hypothesis: exact directed structural dedup can
retain whole own individuals currently removed by scalar aliases; it is
bounded at the existing pool size and separate from the stopped column archive.
Do not implement it yet. The required occurrence evidence is absent. Current
PyVRP ILS provides a competing architecture, not evidence for a missing PyVRP
population mechanism. Existing own diversity code and the negative dynamic
parent-selection result prevent claiming novelty or guaranteed benefit.

Found: the road scalar predicate can collapse nonclones, while exact structural
dedup/rank survival already exist in other own kernels. HGS's inspected
orientation-tolerant distance cannot be reused as a directed clone predicate.
The source-to-wheel distinction and route-permutation numerical/trajectory
limits are material. Changed: this owned audit only; no code, settings,
benchmark, prior result or frozen evidence. Checked: source/receipt reads,
matching installed ILS Python hash, manual finite arithmetic and source-only
review of this document against its caller/support invariants. No tests,
diagnostic, native run or quality/CPU evidence was produced. No further
actionable cleanup is identified in the owned document.
