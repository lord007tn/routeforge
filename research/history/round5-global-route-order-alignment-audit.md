# Global parent route-order alignment: source audit

Status: **source-only prospective policy; execution HOLD**. This audit writes
this document only. Root reported the education occurrence terminal/reaped
NEGATIVE while this audit was being written: separately at each original size,
8 captures,7 novel installs,0 accepts,7 rollbacks and0 refusals, with35000/70000
full activated jobs at5k/10k. Root reports20 checker tests passed and3352 watched
files unchanged; decision SHA256 is
`0c9f27cc698c2ee4596fb2a51997a4e67d8fbeb79ce6902e09716c3d20418a26`.
These are root-reported runtime facts, not a run or raw-trace inspection by this
audit. Full activation alone did not produce useful accepted occurrence in
that scope. The older v1's separate0/14 accepted attempts remain its own
negative evidence; the two scopes are not combined into a changed gate.
No raw giant
JSON trace, compiler, helper/import/parser, test, optimizer or Git command was
used. Accepted sources, current gates/budgets/settings, old negatives and raw
traces remain untouched. There is no implementation or execution GO.

The source supports one precise representation difference: our structural
parent identity ignores physical route-slot permutations, but our giant-order
encoding does not. Pinned HGS geographically orders route blocks before export.
A minimal next hypothesis, requiring a new root decision after that unsuccessful
gate, is to canonicalize **parent giant-order route blocks only**.
This is neither a quality prediction nor a claim that HGS is route-label
invariant in all cases or that this reproduces its crossover/search.

## Exact inspected source and mapping

Reuse the prior pin from
the offspring education audit (`research/round5-global-offspring-education-audit.md`):
HGS-CVRP commit `1a927955cd2861a29d978f0d359d6e647db9319c`, MIT notice SHA256
`440756efc10a92165199949f6c7c984998b0888fbb124c66abd5664f3975ef32`.
File-only SHA refreshes agree with its audited sources:

| Local primary source | SHA256 |
|---|---|
|third_party/HGS-CVRP/Program/Genetic.cpp|bc8cdeae82e9d60b4c833ffda12ad749ad08677ad88d5cd7a36755beeb32f23f|
|third_party/HGS-CVRP/Program/LocalSearch.cpp|bdf68f7a7e78cc14f535d638f00fcd2e8cda2588170f044524a4e2a26982d187|

The pin/notice observations are retained prior evidence; no new Git HEAD or
cleanliness assertion is made. No competitor implementation or plan is copied.
The equations and proposed integer ordering below are an original derivation.

| Source reference | Exact field behavior |
|---|---|
|[HGS LocalSearch.cpp:662–716](https://github.com/vidalt/HGS-CVRP/blob/1a927955cd2861a29d978f0d359d6e647db9319c/Program/LocalSearch.cpp#L662-L716)|updateRouteData sums cli[customer].coordX/Y for each nondepot customer, sets nbCustomers=myplace−1, then sets polarAngleBarycenter to atan2(sumY/nbCustomers−cli[0].coordY, sumX/nbCustomers−cli[0].coordX). This is an arithmetic customer-count centroid, not demand weighting. Empty routes receive1e30.|
|[HGS LocalSearch.cpp:762–783](https://github.com/vidalt/HGS-CVRP/blob/1a927955cd2861a29d978f0d359d6e647db9319c/Program/LocalSearch.cpp#L762-L783)|exportIndividual sorts pairs (polarAngleBarycenter, original route index), clears/rebuilds chromR in that sorted order, and concatenates actual linked visit order into chromT. It reevaluates complete cost afterward. It does not reverse routes here.|
|[HGS Individual.h:43–46](https://github.com/vidalt/HGS-CVRP/blob/1a927955cd2861a29d978f0d359d6e647db9319c/Program/Individual.h#L43-L46)|chromT is the giant tour, chromR holds routed delivery sequences, and successors/predecessors are separately stored. Customer index0 denotes the depot in the inspected local-search code.|
|Our frozen adapter:186–197 (`results/competition-round5/large-global-order/integration-v1/adapter.rs.in:186`)|go_key builds per-job directed pred/succ arrays, with NONE at each route endpoint. It requires complete unique coverage and does not put physical vehicle slot/ID in the key.|
|Our adapter:413–424 (`results/competition-round5/large-global-order/integration-v1/adapter.rs.in:413`)|retain first deduplicates by that key, then stores physical routes and order=captured.routes.iter().flatten().copied().collect(). Duplicate captures do not replace the first retained order.|
|Our adapter:470–525 (`results/competition-round5/large-global-order/integration-v1/adapter.rs.in:470`)|The selected stored orders feed inclusive-min/max OX; the unlimited decoder's segments are padded with empty routes to the original physical fleet length and independently replayed in physical vehicle slots before installation.|
|Our original localized source:997–1029 (`baselines/baseline-release-4409/source/src/localized_cvrp.rs:997`)|loc[j] is jobs[j].activities[0].places[0].location; points[j] is coordinates_m[loc[j]]. points[n] is the common vehicle0 start/depot coordinate. The integer-geometry guard checks integral coordinates, magnitude≤1000000 and bounded squared diameter.|

Our inspected adapter source SHA256 is
`48ffa45f2e6f7ce24aaa3b1d6373b1867b2ee778258bb8b6b23a687a7ebefc21`.
Education-v2 changes only activation and its caller, so the retained-parent
flattening/key statements above remain exact in that policy. Original localized
source identity is
`31ec7cb6f2c2db808ccb0ed03525d8cce87ed3346065bca6e8622e002dfd3fec`.

HGS's equal finite-angle ties are resolved by original route index because it
sorts std::pair<double,int>. Consequently, swapping two same-angle route slots
can still change exported chromT. Empty routes are last and tied by index,
but contribute no customers. Zero-demand customers count in a nonempty route's
centroid. A nonempty centroid exactly at the depot has no explicit branch: its
computed zeros go directly to atan2. Exact libm/signed-zero results are not
established by this source audit. Floating summation can also perturb nominal
ties. HGS export is therefore geographic ordering with explicit source limits,
not a proof of unconditional permutation invariance.

## Why arbitrary physical slots affect our OX

For complete physical route array R=(r0,…,r[V−1]), let K(R) be its directed
pred/succ key, and G(R)=r0 concatenated with … with r[V−1], omitting no jobs
and naturally contributing nothing for an empty route. For a route-slot
permutation π that preserves each route's internal sequence:

    K(πR) = K(R),           but generally G(πR) ≠ G(R).

The identical key captures the same ordered route set. Owner/position arrays
and vehicle-labelled snapshots can differ between the two physical states;
this equality does not say those physical arrays are identical. Our FIFO
dedup keeps whichever physical representative first supplied that structural
key, so its arbitrary slot order can persist in a retained parent.

OX sees positions in G, not route delimiters. A retained interval can cross
artificial inter-route concatenation boundaries, retain different jobs, or
leave a different B complement when only physical slots change. The subsequent
Split can then create different route memberships. Even the A-job retention
marginal depends on its position i in the current inclusive-min/max rule:

    P(position i retained) = 1 − (i/n)^2 − ((n−1−i)/n)^2.

The independent cuts can coincide. Endpoint jobs thus have a different retained
probability from central jobs. Canonical sorting does not remove this positional
bias; it ties that linearization to one declared geographic convention rather
than physical slot history. No improved crossover probability follows.

A literal six-job witness needs no optimized plan or quality score. Take unit
demands, capacity2, at least3 identical vehicles, zero arcs, fixed route cost1,
and all job/depot coordinates equal. Set:

    A  = [[0,1],[2,3],[4,5]]
    A' = [[2,3],[0,1],[4,5]]     (only A's physical slots changed)
    B  = [[4,0],[5,2],[1,3]]

Hold B and the actual OX interval [0,1) fixed. G(A) produces child
[0,4,5,2,1,3], while G(A') produces [2,4,0,5,1,3]. With that capacity the
minimum-route decoder partition is respectively
[[0,4],[5,2],[1,3]] and [[2,4],[0,5],[1,3]]. These differ in route membership
despite K(A)=K(A'). Both cost3; this proves representation dependence, not harm,
an objective improvement, native reachability or a whole-ILS barrier.

The inspected HGS OX is different too. [Genetic.cpp:49–77](https://github.com/vidalt/HGS-CVRP/blob/1a927955cd2861a29d978f0d359d6e647db9319c/Program/Genetic.cpp#L49-L77)
redraws equal cut positions, traverses the A retained interval cyclically,
scans B cyclically from end+1, and calls Split with parent1.eval.nbRoutes.
Its literal while condition retains zero positions when end is immediately
before start modulo n. Our kernel:63–90 (`results/competition-round5/large-global-order/order_split.rs:63`)
keeps the min/max interval in place and scans B in ordinary order; singleton
and complete intervals are valid. The candidate below changes none of these
OX/cut/decoder/fleet conventions and therefore does not claim HGS equivalence.

## One conditional next candidate: canonical parent route-block order

Root may choose a separate source/finite proposal whose **only search-policy
change** is the giant-order view created for a newly
retained parent. Keep physical routes/snapshot/key/canonical score untouched.
Keep FIFO8, key dedup, parent selection, cut sampling, the unlimited decoder
and explicit fleet refusal, full-job education, original settings, all moves,
acceptance, deadline and publication unchanged. No route reversal, boundary
rotation, parent matching, new shuffle, extra draw or alternate order is added.

The precise prospective source base is the accepted164-file
`results/competition-round5/large-global-order/education-finite01/package`,
not a raw occurrence trace, the unfinished fleet decoder, or an old candidate.
Its accepted APPLIED-PACKAGE.json SHA256 is
`3c54082b4faadace37dbc6a521afc2912fdd02400d4e8eaf081c5902a50c6a27`.
That manifest and the actual25-source library were bound by root's education
finite gate; a future source fork must pin the manifest again and reverse to
it exactly. The live-observation seed field/module are separately versioned
diagnostic overlays, not undeclared production changes.

Use the already certified job-index-to-point mapping above. For each nonempty
route r with m jobs, form exact signed integers:

    Sx(r) = Σ[j in r] (points[j].x − points[n].x)
    Sy(r) = Σ[j in r] (points[j].y − points[n].y)
    t(r)  = min original job index in r.

The arithmetic centroid displacement is (Sx/m,Sy/m). Its angle equals that of
(Sx,Sy), since m>0, so no division or atan2 is necessary. This counts every
job once, including zero-demand jobs and distinct jobs at identical locations;
it is not demand/capacity weighting and is independent of the1..4 demand
dimensions. It does not use a physical vehicle ID, location index as job ID,
customer demand, depot-as-customer, or sorted order within a route.

Fix one deterministic polar ordering, not a threshold fitted to cases:

1. For exactly (Sx,Sy)=(0,0), use direction (1,0) **for this sort key only**.
   A depot-coincident or balanced-centroid route is thus assigned angle0. Its
   actual coordinates, travel, loads and physical route stay unchanged.
2. For direction (x,y), define h=0 when y<0 or (y=0 and x<0), otherwise h=1.
   This fixes angular origin at the negative x axis, ordering [−π,π).
3. Compare h first. Within one half-plane, A precedes B when
   xA*yB−yA*xB>0. A zero cross product in one half-plane means the same ray;
   tie by t(r) ascending, with no physical-slot fallback.
4. Concatenate complete existing route sequences in that order. Empty routes
   supply no order block and no centroid; retain them exactly in the physical
   V-slot parent snapshot. Never add/remove a vehicle to simplify sorting.

Every route has at least one unique job, so t is unique across nonempty routes
in a complete partition. It breaks all same-ray/zero-vector ties independently
of physical slots, including the all-coincident witness. This tie convention
and exact-integer angle comparator are original prospective policy details;
HGS's route-index tie and floating atan2 are not reproduced.

The comparator is transitive. Map each route to its nonzero effective direction
and its mathematical angle θ in [−π,π). h partitions this interval into
[−π,0) and [0,π). Within either interval two angles differ by strictly less
than π, so the cross-product sign agrees with their angle order. Cross=0 in
one such half means equal angle, since opposite rays lie in different halves.
The comparator is therefore exactly lexicographic (θ,t); t is unique for
disjoint complete nonempty routes. This gives a strict total order, including
every zero-vector substitution, rather than an epsilon-based comparison that
could break transitivity. Integer conversion treats coordinate signed zero as
zero for this key only; original coordinate and physical-state bits stay intact.

For the two original scopes n≤10000 and coordinate magnitude≤1000000,
|Sx|,|Sy|≤2·10^10, and a cross-product difference has magnitude≤8·10^20.
Checked signed i128 sums/products/comparisons suffice. Do not cast those
products through i64 or binary64. All exact coordinates come from the existing
eligible profile; unsupported/nonfinite/fractional/missing/overflow inputs
refuse this proposed operator before mutation. There is no silent fallback
to a different representation. The current profile is not widened.

The proposed pure helper independently imposes n,V≤10000 as an explicit new
bounded API domain, narrower than the adapter's full accepted domain. In the
actual accepted adapter, n already references MAX_JOBS=10000; its fleet guard
is m≤MAX_EXACT, not V≤10000 (education-finite01/package/src/
large_global_order_adapter.rs:246–249 and large_global_order_split.rs:8).
The new joint helper domain is therefore stricter through its fleet bound.
No broader engine support, altered native eligibility or implicit conversion
is claimed, and neither helper bound is expanded to avoid a refusal.

This defines C(R) with C(πR)=C(R). It is idempotent as an ordering view. The same
two structural parents and same cuts then produce the same OX permutation and
same pure decoded partition under slot permutations. This is an encoding-level
statement only: the entire ILS still has physical owner/route-index operations,
and no whole-solver trajectory equivalence is inferred. A fixed angular origin
also means arbitrary coordinate rotations are not a promised invariance.

Implementation would need one explicit private interface change: retain now
receives only GlobalOrderPrepared, not geometry. Supply its existing shared
immutable points/depot reference, or compute this one order in the capture
caller, only when retaining a new distinct key. Do not construct another
Network, dense matrix, KD/tree, solver or model converter. The geographic
order field would replace the stored parent order; physical routes remain the
authority for its key/score/transaction. Metadata must bind the sorted
route-slot index list and exact vectors/min-job keys so a checker reconstructs
the new order from those physical routes. The current checker assumption
order==physical flatten is intentionally false under this candidate and must
be separately versioned rather than weakened silently.

Concretely, the future fork would target the accepted adapter's retain method
and its capture caller corresponding to frozen lines413–424/461, plus one pure
order-view helper and its own finite tests. Compute the view only after an
existing duplicate-key check and before eviction/parent insertion. A duplicate
still does not refresh the FIFO. Preserve complete parent routes and key while
changing only parent.order and declared representation metadata. Do not sort
Search.routes, owner/pos, per-route costs, saved/snapshot arrays or publication
routes, and do not map geographic route rank to a replacement physical ID.

Poll the existing passed deadline (the Search.deadline budget) before building
descriptors, at each job/route
boundary, before and after sorting, and during final concatenation. All
intermediate buffers stay private until complete, with another check before
retaining the new parent. Expiry or guard failure records a refusal/partial
work witness and leaves the live physical assignment and retained ring values
unchanged (ordinary attempt/refusal counters may advance). Never rescue with
physical-order flattening. The deterministic comparator cannot change its
ordering midway through a sort after an expiry flag; finish that bounded
private sort and check expiry afterward, then discard it if necessary. With
k≤min(V,n)≤10000 nonempty routes, its O(k log k) interval is bounded but not a
hard real-time latency promise. Existing outer deadline/ruin semantics and
the full original process cap remain authoritative.

Computing sums/minima costs O(n), sorting k≤V nonempty route descriptors costs
O(k log k), and concatenation O(n), with O(n+V) temporary storage and O(V)
descriptor metadata per retained parent if preserved. No new distance queries
are needed. All this capture/serialization work and subsequent changed-child
education count in the unchanged continuous original budget; no throughput or
headroom claim is made.

## Required independent finite metamorphic checks, before any implementation GO

These are written proposals, not executed tests or authorized launches:

* Enumerate every physical route-slot permutation of small complete parent
  arrays, including multiple empty slots at a fixed V. Require unchanged
  directed key, canonical parent order, exact load/cost feasibility and coverage.
  Within each individual state, assert the order-view function leaves every
  physical route/owner/position/load/cost/saved/snapshot value bit-identical;
  do not assert differently labelled states have equal owner arrays.
* With both parent slot permutations enumerated, test every valid tiny OX range
  using the unchanged own OX. Require the same child permutation and independent
  literal-cut optimum/fleet refusal for that canonical input. Include the
  six-job example and keep its equal-cost/no-quality meaning.
* Check all angular sectors/axes, the fixed negative-axis cut, opposite rays,
  collinear same-ray routes at different radii and cardinalities, centroid-zero
  routes with nonzero constituent points, all-depot points, empty routes,
  coincident job locations and zero loads in each of1..4 resources. Require the
  stated (1,0) convention and minimum-original-job-index ties, with no slot tie.
* Compare the small integer polar order to a separate literal exact quadrant/
  rational-slope oracle; test comparator antisymmetry/transitivity and total
  order at ties. Verify translation of all points and depot preserves the view
  inside the guarded domain. Do not demand arbitrary rotational invariance.
* Reverse or permute jobs inside one route: centroid/minimum and its block
  position may stay the same, but the actual concatenated sequence must retain
  that changed directed order and go_key must continue distinguishing a true
  reversal. No directed-route equivalence is collapsed into a geometric tie.
* Demand-only changes that remain supported/feasible must not alter this
  unweighted ordering; canonical objective/load checks remain independent and
  reject actual capacity violations. Reject invalid coverage, uncertified
  geometry and numeric bounds without mutating the live assignment.
* Exercise maximum-domain integer sums/cross products and deterministic
  O(n+V log V) operation counts without interpreting a10k count test as quality.
  Future private-expiry/rollback tests must retain exact original physical
  values; no extra time or alternate representation may rescue a refusal.

The inspected supported mapping does not fail for the narrow certified profile:
atomic jobs have exactly one place, points use that place, all vehicles share
common endpoints/capacities/shifts, and vehicle-specific job constraints are
excluded by static_search supports:944–960 (`baselines/baseline-release-4409/source/src/static_search.rs:944`),
savings supports:9–34 (`baselines/baseline-release-4409/source/src/savings.rs:9`)
and the existing exact delivery/geometry certificate. Native canonical replay
and the physical vehicle-ID publication remain authoritative. These assumptions
do fail for heterogeneous/vehicle-bound, multi-place, paired/rich or arbitrary
road-coordinate models; this candidate provides no converter or extension for
them. It does not make those physical assignments interchangeable.

The present gate failed; this document makes only that one prospective source
plan reviewable. A separately frozen pure finite proposal is the next possible
step if root chooses it. The report authorizes neither code nor a new
occurrence, changes no advancement gate, and claims no benefit for angular
ordering. All current STOP conditions, budgets, sources and evidence boundaries
remain.
