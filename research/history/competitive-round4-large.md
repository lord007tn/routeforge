# Round 4: localized CVRP search

This ledger records an original Rust implementation and all exploratory trials,
including failures. The frozen 0.3.2 release and third-party sources remain
unchanged. Final claims require the integrated executable's matched cohort,
not selection of the best prototype result per instance.

## Mechanisms inspected

The primary reference is Accorsi and Vigo, [Routing One Million Customers in a
Handful of Minutes](https://arxiv.org/html/2306.14205v1). I inspected the pinned
FILO2 repository `17b8f844b4779832d673b59d6ba28aedee1cba52`, particularly
`opt/RuinAndRecreate.hpp`, `main.cpp`, `localsearch/LocalSearch.hpp` and
`Parameters.hpp`. Its useful lesson is localized optimization: retain a small
set of changed vertices, update only affected routes, avoid complete solution
copies, and interleave many inexpensive perturbations with granular local
search. Adaptation of neighborhood breadth and shaking intensity helps avoid
stagnation. No FILO2 implementation was copied into this MIT engine; its GPL
source remains an external competitor.

## Diagnosis and original implementation

The preceding static backend completed only a few whole-instance perturbations
at 10k jobs. An initial localized replacement immediately completed about20k
iterations, but repeatedly polishing every pair of vertices in every touched
route was still wasteful. Tracking only changed vertices raised this to about
83k iterations. The remaining gap was structural: the independent exhaustive
diagnostic found no improving ordinary intraroute 2-opt cuts in the prototype,
while FILO2's narrower groups had substantially shorter customer arcs.

The new `src/localized_cvrp.rs` uses route arrays plus job-owner/position arrays.
A transaction saves only the first pre-change copy of each affected route;
rejection restores those routes. Capacity is checked in every resource
dimension. A separate complete best assignment remains the incumbent floor.

The local neighborhoods include relocate, singleton swap, independently
reinserted singleton exchange, short contiguous block exchanges of lengths
2/3 against0/1/2, intra-route segment reversal, and the two symmetric
inter-route tail reconnections. For blocks, internal symmetric arc costs cancel
between routes, leaving boundary deltas and exact changed-block loads. Tail
moves first reject non-improving boundary deltas, then allocate/check the
prospective routes; they do not eagerly build rejected route vectors.

Ruin/reinsert alternates spatial walks, entire-route perturbations, and optional
adjacent strings from nearby routes. String reinsertion can occasionally skip
an otherwise eligible position, retaining a complete feasible alternative.
Greedy insertion orders vary among random, decreasing demand, increasing depot
distance and decreasing depot distance. Feasible worsening working states may
be accepted under a time-cooled exponential rule; the published best remains
strictly non-degrading. Neighbor breadth, stronger strings, cooling scale and
the constructor are explicit experimental settings.

A second optional operator collects up to four nearby routes. It builds either
an angular or a nearest-neighbor giant order and solves its capacity-constrained
fixed-order partition exactly. For first`j` vertices and`k` routes,

    F[k,j] = min_i F[k-1,i] + d(0,v_i)
             + sum_{h=i}^{j-2} d(v_h,v_{h+1}) + d(v_{j-1},0) + fixed_cost,

subject to every dimension's load over`[i,j)` fitting capacity. The best result
over at most the selected number of vehicles is reconstructed and polished.
This is exact for that order, not an exact CVRP algorithm. It can change several
capacity-saturated route memberships at once.

## Distance arithmetic and profile guard

General geometry retains canonical `Network::distance`. A specialized path is
used only for integer coordinates bounded in magnitude, a squared bounding-box
diameter at most2^40, and exactly unit distance rounding. Coordinate differences
and squared sums are then exactly represented. A half-integer distance has a
square with fractional part1/4; the separation from an integer squared sum is
therefore at least1/4, giving a distance margin over1e-7 in this range. That
margin exceeds rounding error in square root and adding1/2 by several hundred
times. Positive conversion of`sqrt(dx²+dy²)+1/2` to an integer gives the same
nearest integer. Tests exercise near-half families`(m²,m)` and`(m²-1,m)`, as well
as250k bounded random pairs against the canonical hypot rounding.

The backend refuses directed matrices and rich operational constraints. It
requires homogeneous common-depot static single-place Delivery/Visit jobs,
full-shift windows, distance plus fixed vehicle cost, no fuel/conditions,
no locks/onboard work, and no binding stop/place/distance/duration bounds.
An all-customers upper bound on travel plus service proves temporal feasibility
for every internal route permutation. It checks complete coverage on entry,
canonically schedules every candidate publication and retains the original
incumbent when any publication check fails.

## Exploratory protocol and complete trial ledger

All own trials use CPU0 only, nominal30seconds including parsing/construction,
40second hard full-process wall/CPU caps and8GiB. Inputs keep the original
model/profile and set the same seed42 and max_iterations1000000. The dedicated
driver records exact input/output/executable SHA256, full original-model Python
verification, and validation by the frozen release. All data and receipts are
under `results/competition-round4/large-search/`.

These CPU0 prototype comparisons are an exploration cohort. Root's final
baseline/competitor/candidate cohort uses the same fixed CPU for all its engines;
historical competitor costs are not freshly measured timing evidence here.

| Variant | Ghent2 5k | Ghent2 10k | Decision |
|---|---:|---:|---|
|01 localized |139952|362/10000 served|Example allocated too little constructor time; retain failure|
|02 constructor fixed |139991|255103|Complete base local search|
|03 short blocks/lazy tails |139061|255206|Mixed incremental gain|
|04 mutation frontier |137083|250966|Strong throughput/quality gain|
|04 frontier, sparse savings start |139414|252772|Reject savings constructor|
|05 width32 |138776|251389|Reject wider default|
|05 cooling factor3 |136528|249269|Promising stronger diversification|
|06 integer path |135536|246917|Strong throughput gain|
|06 integer, cooling3 |134821|245650|Promising|
|06 strings/blink, cooling3 |135048|244223|Promising grouping improvement|
|07 four-route Split, cooling3 |135043|244967|Mixed incremental gain|
|07 Split+strings, cooling3 |134948|243893|Promising common configuration|

Every numeric complete row is independently validated with zero reported hard
violations. The partial first trial is not ranked by its misleading short
partial distance. Its problem was an example wrapper's quartered constructor
allocation, not an accepted infeasible route. Full construction now shares the
original total deadline.

One repeated parameter run captured later live research source after its binary
had already been built. The later observed source is preserved separately and
the corrected manifest links the byte-identical binary to its first pre-edit
source pin. `source-correction.json` records that correction; it is not an
independent clean rebuild claim. Subsequent parameter runs reuse the first
matching immutable binary's source snapshot by design.

## Validation

Meaningful oracles cover all short-block boundary operations and rollback
against canonical scheduling,5000 randomized local operations with explicit
restarts, every up-to-three-route cut on120 shuffled fixed orders, near-half
distance arithmetic, complete-capacity partition improvements under several
seeds, refusal/floor preservation, and fractional multidimensional capacities
with fixed vehicle costs. Seven tests and focused Clippy passed before variant08.

## Last screens and frozen handoff

| Variant | Ghent2 5k | Ghent2 10k | Decision |
|---|---:|---:|---|
|08 fewer allocations, strings+Split, cooling3 |134552|244482|Promising, mixed against07|
|08 stronger strings+Split, cooling3 |134666|245074|Reject stronger removal default|
|09 capacity-feasible three-route cycles, strings+Split, cooling3 |134460|243413|Selected common configuration for final cohort|

The cyclic operator simultaneously replaces one customer in each of three
distinct routes. Candidate outgoing customers are ranked by deletion saving,
and every final route's multidimensional load is checked before applying the
six boundary changes. This permits geographically useful flows across the far
side of a saturated route. Variant09 accepted91 improving cycles and performed
150208 localized iterations on5k. Its complete source module is frozen at
SHA256`31ec7cb6f2c2db808ccb0ed03525d8cce87ed3346065bca6e8622e002dfd3fec`.
The immutable example executable is
SHA256`e98a4d877d057e13ad20b58a74f1e110875528538ce8b10f76a9847b631189e5`.

One unchanged configuration is selected for all final large layouts:
neighbors12, initial cooling factor3, normal strings with blink, four-route
Split and three-route cycles; stronger strings remain disabled. This does not
choose the best historical run independently for each case. The frozen example
on secondary layouts produced407272/287routes for Antwerp5k and351713/342routes
for Brussels10k, both complete and independently valid. Those are secondary
CPU0 checks, not the final integrated CLI/competitor cohort.

Variant09 leaves only4 total units of disjoint ordinary intraroute2-opt
improvements at5k, and4 at10k. The remaining gap therefore concerns grouping
or higher-order moves. The read-only diagnostic never supplies a plan to an
optimizer. Eight meaningful tests and focused Clippy passed. Additional guards
refuse passenger profiles and zero iterations; preprocessing and large-route
polishing check the deadline, and entire-route destruction is bounded.

`large-search/INDEX.json` indexes32 exploratory outputs:31 complete/valid and
the documented original constructor partial result. Final integrated results
and fresh fixed controls are owned by the separate matched cohort report;
the prototype is not claimed to beat FILO2 from these screens alone.

Reproduction of the immutable common configuration (choose a new run name):

```sh
python3 results/competition-round4/large-search/run_localized.py \
  --binary results/competition-round4/large-search/localized09-cycle-split-strings-hot-seed42/variant-e98a4d877d057e13 \
  --temperature 3.0 --strings --split --cycles --seed 42 --name new-common-run
```
