# Road audit: preserve complementary route columns across equal-fitness individuals

Status: source and mathematical audit only. No helper, compiler, test, profiler,
solver or benchmark was run for this audit. The construction below has not been
executed as a unit test. No default, comparator, frozen input or shared source was
changed. This is a candidate for a later pre-cost protocol, not authorization to
implement or measure it.

## The specific gap

The road kernel retains complete individuals in a small population, but at
`engines/routeforge-v3/src/road_memetic.rs:915` it deduplicates them solely by
total distance/fixed cost and normalized capacity excess. It does not compare
job ownership, route sets or arcs. Distinct feasible individuals of equal cost
therefore share one survivor. The crossover at lines764–809 can inherit whole
routes from only two surviving parents, then filters overlapping customer sets
and greedily inserts missing customers. It does not solve an exact-cover
selection over intact routes from multiple discarded individuals.

The isolated hypothesis is to retain a bounded archive of feasible complete
route columns **before that whole-individual fitness deduplication**, and solve
small exact-cover recombination subproblems from that archive. It changes the
assignment representation available to crossover; it is not an ordering change,
a wider nearest-neighbor list, a higher swap length, or a different numerical
implementation of an existing descriptor.

This mathematics is already present elsewhere in this repository. It is not a
claim to have invented set partitioning. `src/route_pool.rs:17–20,38–42` limits
its windowed backend to 60 jobs/eight vehicles; its retained-column recombination
starts at 459. Dynamic route archives and fleet-bounded exact cover also exist
in `src/dynamic_memetic.rs:1209` and later descendants, with the 256-job domain
described in `research/competitive-round4-dynamic.md`. The original road branch
in `src/solver.rs:2127–2142` calls `road_memetic` for 300–2500 jobs, and does not
harvest those road trajectories into either archive. The proposed gap is this
road-specific missing connection, not a previously untried algorithm throughout
the laboratory. Earlier static token/Hungarian experiments remain negative
evidence; merely moving that operator to the road kernel is not this proposal.

## Existing road capabilities and negative evidence

The source already provides:

- One-to-three consecutive-job relocation, exact directed reversal,
  one/two-job inter-route block exchange and nonreversing tail exchange in
  `road_memetic.rs:369–568`.
- Exact full-gap SWAP* over every customer pair of a visited route pair, using
  the exact top-three insertion cache, at 622–673.
- Private penalized capacity-infeasible states, adaptive penalties and 10x repair
  at 868–911; only a canonical feasible publication can replace the input at
  958–981.
- Related/whole-route ruin, all-gap greedy repair and route inheritance at
  676–809. These stochastic mechanisms can already cross many local barriers.

`research/competitive-round4-road.md:42` records zero improving bounded
three-route customer cycles on the inspected B/E incumbents. That does not
justify adding a short nearest-neighbor cycle as an explanation for the road
gap. The complete first-improving experiment retained one win/two losses versus
fresh PyVRP and +0.03003% aggregate cost; see
`ROUND5_RESEARCH.md:514–563` and
`results/competition-round5/benchmark-lab/r5-road-first01/REPORT.md`.
Neither observation establishes that useful complementary archived columns
actually occur in those Loggi runs. Establishing their occurrence is a required
future diagnostic, not a conclusion of this source audit.

## Restricted recombination problem

Retain the existing immutable homogeneous road-CVRP support/clock certificate
(`road_memetic.rs:84–164,168–201`). No time window, resource, vehicle, fuel,
traffic, state, or passenger restriction is stripped to enter this operator.
Unsupported inputs continue through the existing path.

A column is an ordered nonempty complete route, its exact job set S, freshly
verified resource vector, and its original directed distance plus fixed cost c.
Only route-feasible columns from our own feasible search states enter the
archive. It is bound to one immutable Data/problem identity. Identical job sets
can retain their least-cost sequence because vehicles are homogeneous and the
all-orders clock proof applies. Equal total individual cost is not a column
identity. Hash keys require exact job-set/sequence confirmation.

Choose at most m current nonempty routes and let U be their job union. Freeze all
other routes. Candidate columns must satisfy S subset U. Include all current
selected routes, so a feasible cover always exists. Solve

    minimize sum_R c_R x_R
    subject to sum_{R: j in S_R} x_R =1 for every j in U,
               sum_R x_R <=m,
               x_R in {0,1}.

The columns contain their original internal orders. Choosing disjoint columns
preserves every job exactly once; each column is capacity-feasible, and at most m
homogeneous physical vehicle slots are used. A route's fixed charge is already
in c_R. A cover may use fewer vehicles only when it really fits. Reconstruct
the original fleet-indexed routes, canonical-replay them, verify the complete
job multiset and compare the actual objective before accepting an improvement.

One conservative initial arithmetic domain is nonnegative integer weighted
arc/fixed costs with the maximum complete accumulated cost below 2^53. This
makes cover costs and comparisons exactly representable in f64 on the recorded
integer Loggi models, subject to checking those actual bounds. Other road
inputs retain ordinary search. A general finite-f64 implementation needs a
separate rounding-safe bound proof; an epsilon must not silently establish
exactness.

A direct independent implementation can branch on an uncovered job and try
each column containing it, rejecting overlap and excess route count. A later
protocol could fix caps such as |U|<=64, C<=128 columns and m<=8, plus a branch
limit and the existing deadline. Those are proposed engineering bounds, not
measured or frozen settings. Always include the current cover and preserve the
best complete feasible cover on interruption. A completed search is exact only
for the retained columns, chosen U and route limit; a truncated search has no
optimality certificate. A zero remaining-cost lower bound is sound in the
nonnegative integer domain; stronger dual bounds need their own proof.

The worst case is exponential: straightforward depth-m branching can require
O(C^(m+1)) column/bitset work, rather than a polynomial VRP solver. Storage
without an unbounded memo table is O(C*ceil(|U|/word_bits)+|U|+m), excluding
saved sequences. A bounded archive of A routes uses O(A*n) worst-case saved
sequence storage, alongside the existing O(n²) road matrix. Preparation,
harvesting, eviction, cover search, reconstruction and rollback all consume
the same budget and must be included in a later fixed-work CPU comparison.
No small-subproblem speed or full-fleet quality benefit follows from the bound.

## A finite metric local barrier and equal-fitness alias

This 28-job construction is within the road kernel's direct support domain;
the integrated CLI selects that kernel only from 300 jobs. It is a proposed
direct kernel oracle, not a native road benchmark or a padded300-job instance.

There are 14 groups L_i,R_i for i=0,...,6, with indices modulo 7. Each group has
two distinct unit-demand customers. There are seven identical capacity 4
vehicles, one depot, distance weight 1 and fixed charge 0. Set symmetric distances:

    depot to every customer:551
    two different customers in the same group:100
    L_i to R_i:1100
    L_i to R_(i+1) or R_(i+3):1101
    every other pair in different groups:1102
    diagonal:0.

These distances satisfy the triangle inequality: customer-to-customer maximum
1102 equals the two-depot path; adding a 100 intra-group edge to any inter-group
edge cannot shorten the alternative1100–1102 edge. The remaining triangles
have two large edges. They can therefore be shortest-path distances of a
weighted undirected graph. They are synthetic, not a downloaded road network.
Use matching static durations, zero service, full-shift windows and a shift
longer than 29*1102 to satisfy the conservative all-orders clock certificate.

Write (a,b) for a route visiting both customers of group a consecutively, then
both of group b. Its cost is 2402 for an 1100 group edge, 2403 for 1101, and 2404
otherwise. Define the permutation

    f=[0,4,3,6,5,1,2].

Parent P_k consists of the seven routes

    (L_i, R_(k+f[(i-k) mod7] mod7)), i=0,...,6.

Each P_k uses the 1100 edge (L_k,R_k) and six 1101 edges. It is feasible and costs
16820. The seven parents have different complete route sets but exactly the
same objective and zero excess. The current fitness-only population dedup
collapses this whole class to one individual; with no other classes, the
`pool.len()>1` crossover condition at 944 is false. A route archive harvested
before that dedup can retain all seven 1100 columns. Selecting them is a
complete feasible seven-route cover of cost 16814.

The parents are local optima for the original road education at every penalty
the native scale 1 policy uses, including its adaptive floor. Each customer's
nearest other customer is its group mate at 100, so `Data::penalty_base` is
100*(28/7)=400 and the floor is 80. The score uses normalized excess.

To see the local barrier, consider the bipartite group graph whose cheap edges
have offsets {0,1,3}. Two different L groups have at most one common cheap R
neighbor: the six nonzero ordered differences of {0,1,3} are exactly 1,...,6
modulo 7, without repetition. This graph has no four-cycle. Any alternative
matching of the four groups in two current routes therefore contains at least
one expensive 1102 edge. Its other edge costs at least 1100, so the pair costs
at least 2202, while the original pair costs at most 2202. No strictly improving
feasible two-route reassignment that keeps the groups intact exists.

Splitting a two-customer group in those two routes creates at least five group
runs across eight customers. With both routes nonempty, its distance is at
least 3*100+3*1100+4*551=5804, versus at most 4806 originally. With only one
route it is at least 3*100+4*1100+2*551=5802. Thus splitting cannot help.
The remaining intact-group capacity-infeasible outcomes use one/three groups
or zero/four groups. For one/three, the three-group path cannot use two 1100
edges because those edges form a matching; its distance saving is at most 1,
while normalized excess is 1/2 and costs at least 40. For zero/four, even the
loose bound of three 1100 inter-group edges saves at most 4, while normalized
excess 1 costs at least 80. Higher penalties and 10x repair only increase these
rejections. Single-route reordering cannot shorten an intact two-group route.

Consequently all original relocation, block exchange, reversal, tail exchange
and exact full-gap SWAP* moves fail to improve these parents. This proof covers
all two-route reorderings, a superset of the actually enumerated descriptors.
A nontrivial one-customer-per-route assignment cycle also splits a group;
its extra inter-group transition costs at least 1000 against at most seven
units of possible 1101-to-1100 savings. It cannot reproduce this improvement.

This is a local-education and population-alias oracle. It is **not a trap proof
for the entire stochastic algorithm**: ruin/reinsert can leave the basin, and
arbitrary candidate generation can discover the target directly. Earlier
two-job-token matching can also escape this construction if the right whole
groups are nominated. Its prior negative static screens are retained; this
oracle is not new quality evidence for that failed experiment. The point here
is that equal-fitness road individuals can contain complementary intact columns
that are discarded before the available crossover sees them.

## Comparator and next-evidence boundary

Pinned PyVRP checkout `abe53138ca43bce75ed95c99e37c7452f14e53d2` uses promising
activities and route-update skipping in `pyvrp/cpp/search/LocalSearch.cpp:21–118`,
neighborhood perturbation in `PerturbationManager.cpp:47–193`, and late
acceptance/exhaustive-on-best in `pyvrp/IteratedLocalSearch.py:237–277`. These
are source observations. They do not show a route-column archive in that code,
and they do not prove that its different architecture causes the timed gap.
No PyVRP implementation was copied.

The measured comparator is separately the installed PyVRP 0.14.0 wheel. The
actual latest road campaign identity is in
`results/competition-round5/benchmark-lab/r5-road-first01/PLAN.json:17–53`,
including `_pyvrp` SHA-256
`b5a87ed15ef8869dc6e1a1dbf4eabe8deb04bc97d9285ef09b77b636fd18ae8d`
and `_search` SHA-256
`86d7671972bc79c6b1131a1e38a15b796f1d1873ab8dbc2a0260c68b58c6c12e`.
The older identity receipt is
`results/competition-round4/road-search/PYVRP_IDENTITY.json`.
The checkout and wheel are not asserted byte-identical.

Before implementing this proposal, obtain root authorization outside any timing
hold and independently execute the finite oracle. An offline inspection of our
own retained road solutions can establish cross-run column complementarity,
but cannot prove that the running population discarded those columns. That
requires a separate fixed-work, test-only trace of pre-dedup road states, with
the original transitions and all legacy counters unchanged. Use no competitor
route seeding. If the retained own columns cannot improve the incumbent under
the restricted exact cover, record the negative diagnostic and stop. Even a
positive diagnostic does not establish a benefit after paying archive/search
CPU inside the original budget. This source audit alone does not justify CPU allocation,
an original-model change, a new benchmark, or any claim of beating PyVRP.
