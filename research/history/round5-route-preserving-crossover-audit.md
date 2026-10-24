# Current PyVRP, our road search, and route-preserving large offspring

Source audit only, 2026-10-17. Only this document is authored. No project source
was imported, parsed, applied, compiled or executed; no test, solver, profiler,
benchmark, Git command, fetch or historical checkout was run. Existing v4,
quality controls/protocol, comparators, pure kernels and other authors' files
remain unchanged. The three concrete findings are: the pinned PyVRP reference
uses ILS, our road solver already has route inheritance/repair and extensive
descent, and the installed comparator starts its nominal timer after initial
education. None alone explains a measured quality gap.

## Identities: reference checkout versus actual installed comparator

SOURCES_ROUND5.json:7 (`research/SOURCES_ROUND5.json:7`)
records PyVRP commit `abe53138ca43bce75ed95c99e37c7452f14e53d2` and MIT
LICENSE.md SHA `282aa058a5364f8f99a8f9e1c06217c08008299587c263a7f07c36425f72720f`;
the same metadata records HGS-CVRP `1a927955cd2861a29d978f0d359d6e647db9319c`
and MIT LICENSE SHA `440756efc10a92165199949f6c7c984998b0888fbb124c66abd5664f3975ef32`.
Both notice hashes were refreshed by file reads and agree. These are retained
commit observations, not a new Git HEAD/cleanliness check. No competitor code
is copied. The current local PyVRP tree has no SREX/crossover implementation;
its solve path constructs IteratedLocalSearch. Historical SREX must not be
described as this pinned solver or as the source of its benchmark result.

The actual retained road comparator is separately identified. The three
`benchmark-lab/r5-road-first01-{1,2,3}/environment.json` records identify Python
3.14.4, CPU8 and PyVRP0.14.0 under `benchmarks/.venv`. Current read-only
METADATA (`benchmarks/.venv/lib/python3.14/site-packages/pyvrp-0.14.0.dist-info/METADATA:1`)
confirms version0.14.0 and MIT (SHA
`d6bfa48156d9382ce10a2220590314b8836cdbd91a1252c449d65cd61d616bb6`).
There is no `direct_url.json` in that installed dist-info directory, so it
does not establish a Git-build commit. All five currently installed hashes
below agree exactly with the retained
PYVRP_IDENTITY.json (`results/competition-round4/road-search/PYVRP_IDENTITY.json:1`).
The three road rows report version/path, not a complete per-process native load
map. This five-hash bridge is a current-file versus retained-identity check;
it does not manufacture missing historical native build provenance.

Installed root is
`benchmarks/.venv/lib/python3.14/site-packages/pyvrp/`:

| Installed file | Refreshed/retained SHA256 |
|---|---|
|IteratedLocalSearch.py|f7ad6008fb6b7e8df8373a2053fdc955103e7ea72dcf6d9ffed6391e81bc52bb|
|solve.py|a179ebdac214422a8861a8da972fe3b6bf1a5e48ac8e29c8840c15d87a1daeb3|
|PenaltyManager.py|2f691640bb5a785920df1077653d2bf406bc0350594913f9fe8378c127a3e6d1|
|_pyvrp.cpython-314-x86_64-linux-gnu.so|b5a87ed15ef8869dc6e1a1dbf4eabe8deb04bc97d9285ef09b77b636fd18ae8d|
|search/_search.cpython-314-x86_64-linux-gnu.so|86d7671972bc79c6b1131a1e38a15b796f1d1873ab8dbc2a0260c68b58c6c12e|

Installed Python ILS/control flow can therefore be inspected directly and bound
to that retained identity. Its C++ extension is identity-bound, but no inspected
build provenance proves it was compiled from the reference checkout. In fact,
reference IteratedLocalSearch.py SHA is
`4c9e2864fdebe044be6241a4f37551995000fb38983948f12aeae1350a3c7191`,
different from the installed Python file. The reference uses TOL in comparisons;
installed0.14 uses literal comparisons. Reference solve starts with the random
solution, whereas installed solve first educates it. Do not silently transfer
every reference C++ detail to the actual wheel or attribute wins to that detail.

## What current ILS actually supplies

Installed IteratedLocalSearch.py:88 (`benchmarks/.venv/lib/python3.14/site-packages/pyvrp/IteratedLocalSearch.py:88`)
defaults to history300, restart after150000 nonimproving iterations, and
exhaustive_on_best=true. Its loop at227–279 searches the current solution,
registers adaptive penalties, runs an extra exhaustive search on a new best,
accepts when penalized candidate improves current OR the old history entry,
and only replaces a history entry when current improves it. Restart clears
history and returns current to protected best. This verifies the installed
outer ILS family; it does not isolate which component produced its score.
Installed search/LocalSearch.py:119 (`benchmarks/.venv/lib/python3.14/site-packages/pyvrp/search/LocalSearch.py:119`)
shuffles the native local-search object before every call. Installed
`search/__init__.py:35` lists Relocate1/2, Swap11/21/22 and SwapTails among
defaults, plus rich-model operators filtered by supports(data). Listing
Relocate3/Swap33 imports does not make them default operators. Its native
`.pyi` advertises perturbations1..25 and50 neighbors; these are interface
defaults, not a native-source reconstruction.

The following are specifically **reference-C++** observations:

| Primary source | Mechanism and qualification |
|---|---|
|PerturbationManager.cpp:34 (`third_party/PyVRP/pyvrp/cpp/search/PerturbationManager.cpp:34`)|Shuffle draws a fresh uniform perturbation count in the configured inclusive range; header31 defaults1..25. This is not a stagnation-strength ramp.|
|PerturbationManager.cpp:43 (`third_party/PyVRP/pyvrp/cpp/search/PerturbationManager.cpp:43`)|Clear promising marks; process shuffled activities plus their neighbors grouped by current route, touch each client/pickup at most once, remove planned activities/insert unplanned, and stop after the chosen count. Removal/insertion mark affected activities and neighbors. Paired shipments/groups have explicit handling.|
|LocalSearch.cpp:19 (`third_party/PyVRP/pyvrp/cpp/search/LocalSearch.cpp:19`)|Load private solution; reset route timestamps; exhaustive marks every activity, otherwise perturb; then run the same search body.|
|LocalSearch.cpp:55 (`third_party/PyVRP/pyvrp/cpp/search/LocalSearch.cpp:55`)|Passes continue while accepted updates set searchCompleted=false. Visits all activity-order entries, but binary work is limited to promising activities and neighbors whose routes changed since that activity's last test. This is not all-pairs exhaustive optimality.|
|LocalSearch.cpp:315 (`third_party/PyVRP/pyvrp/cpp/search/LocalSearch.cpp:315`)|An accepted update refreshes affected route(s), timestamps them and updates operator caches.|
|SearchSpace.cpp:92 (`third_party/PyVRP/pyvrp/cpp/search/SearchSpace.cpp:92`)|Promising marks cover an activity and its immediate route neighbors. Shuffle randomizes activity/vehicle-type order; neighborhood header defaults50.|

Refreshed reference hashes: LocalSearch.cpp
`5e3d28c6cc33b4a47c197513c7e60aa8e91c49d704b8d598eac1c10ebfb77a46`,
PerturbationManager.cpp
`b7459189688a6e32ada76f5358aa7d0e0f7e3accf88364396a27f563f4eeb7f3`,
SearchSpace.cpp
`6c918ae33721231331f16036329f8cd27cfc88d27c54a1d6c9047dab07563caf`.

## Existing road search: the concrete weaknesses are narrower

Our immutable source is
road_memetic.rs (`baselines/baseline-release-4409/source/src/road_memetic.rs:1`),
SHA `b4114f1e61aa9ab9a08c7a93b71ef1518aa3daad257a17682812752dfb6a8909`.
Baseline manifest records source commit17640b36a20797a5cadbb672962245d170d47208;
source Cargo/license declare MIT. This is source-snapshot provenance, not a new
Git assertion. Production solver2136 passes Config::default: neighbors32,
population8, STAR/crossover true, penalty_scale1, late_acceptance=false.

- Road descent369–565 already visits **all N anchors**, shuffles each pass,
  runs up to200 passes or a no-change pass/deadline, and uses route-version
  timestamps. It has no large-localized kernel's256 active cap. It chooses the
  best negative penalized descriptor per anchor across its inspected operators.
  Relocate1..3, directed reversal, swap, small block exchanges, nonreversing
  tails and optional SWAP* already exist. Missing a population, route exchange,
  multi-pass local search, or SWAP* is not a valid diagnosis of this road path.
- A concrete implementation work liability is
  commit:318–366 (`baselines/baseline-release-4409/source/src/road_memetic.rs:318`):
  refresh affected routes and whole-S totals; descent543–560 then rebuilds
  owner/position across **every route/job after each accepted move**. Thus M
  commits add an O(MN) reindex term beyond constant/bounded move deltas. The
  reference PyVRP update above is affected-route based. This is a concrete
  complexity difference worth measuring, not a measured bottleneck or a proven
  wheel implementation difference. Present Stats do not retain phase CPU or
  reindex work, so a causal speed conclusion is unavailable.
- STAR622–673 is one shuffled sweep of all route pairs, at most one best move
  per pair, followed by another descent871–890. It is not repeated until no
  STAR move exists, nor is there a special new-best exhaustive trigger. This
  leaves a precise possible opportunity after later pairs modify earlier ones;
  an actual surviving improving move has not been demonstrated in these runs.
- Shake707–761 already adapts to stagnation: nominal
  `min(N,8+pick(25)+min(stagnation/10,25))`; its whole-route branch can exceed
  that nominal57 maximum. It is inaccurate to diagnose an always-tiny fixed
  kick. More disruption is not automatically better. Default control936–950
  starts from best with probability1/3, otherwise a pool member, optionally
  crosses with a pool member, then shakes; sampled parents can coincide. Optional
  late acceptance exists but is off in production, and differs from installed
  PyVRP's default300-history trajectory. Scalar cost/excess dedup remains a
  separate previously audited limitation, not a license to revive stopped work.
- Dense (N+1)^2 Data construction84–164, global refresh/reindex and deadline
  poll granularity consume budget. Road improve815 receives an existing
  final_deadline and builds Data inside it; there is no numeric max_iterations
  limit in its offspring loop beyond frontend admission. No source fact here
  measures how much of the budget each cost consumes.

### Already-present route preservation and negative predecessors

Road crossover:764–809 (`baselines/baseline-release-4409/source/src/road_memetic.rs:764`)
shuffles A's physical slots, clones roughly one-third to two-thirds of those
slots, filters their job set U from B's routes, then fills remaining slots and
repairs overflow jobs. With F slots, t=floor(F/3), the selected count is
`t+pick(max(t,1))`; F1/2 select zero. Empty slots participate. Repair676–705
scans all routes/gaps with directed insertion delta plus overload penalty,
allows private overload, and may insert into the initially inherited routes.
It even consumes RNG per gap when noise=0. Hence intact route edges are
initially inherited, but not protected through repair. O(k(N+F)D) repair and
dense road Data cannot be transplanted unaltered to5k/10k.

Our observer_recombination.rs:951–1097 (`engines/routeforge-v3/src/observer_recombination.rs:951`)
already has aligned selective exchange: choose up to5 related A routes,
select equally many B routes minimizing |U symmetric-difference V|, filter
duplicates from untouched A, and regret3-repair missing U\V. Its SHA is
`e6a7a2a1126449b59b18a7b4072c31b89db25dff4986d2cae78c21ddb24664c5`.
The aligned variant lost confirmation by+0.29771% in
competitive-round5-dynamic.md:105 (`research/competitive-round5-dynamic.md:105`).
That outcome is not a large5k/10k trial, but route exchange/repair is already an
own primitive. The proposed large port below must not be marketed as new math.
Route_pool's exact canonical-column cover459–505 is separately limited to
exactly3 vehicles/60 jobs; road-route-archive's three Loggi saved-pair censuses
had zero unchanged-column gain and STOPPED. Mixed/block-assignment Ghent
negatives also remain negative. None establishes that a filtered/repaired
large child will help.

## Actual timer contract and retained road consumption

Installed solve.py:170 (`benchmarks/.venv/lib/python3.14/site-packages/pyvrp/solve.py:170`)
constructs neighborhoods/operators/penalties, creates a random solution, and
educates it with `ls(random,pm.max_cost_evaluator(),exhaustive=True)` before
calling algo.run. Installed
MaxRuntime.py:16 (`benchmarks/.venv/lib/python3.14/site-packages/pyvrp/stop/MaxRuntime.py:16`)
starts its timer only on its first call, at the ILS loop's first stop check.
Initial education/setup therefore precede that nominal timer. MaxRuntime SHA is
`f7c9427eb2519fcca726646c035bee8ea538bf6d3a0007f79180512edb9f0dc4`.
In contrast our solver.rs:2301 (`baselines/baseline-release-4409/source/src/solver.rs:2301`)
sets a common deadline before construction/decomposition, later passed to road.
The retained adapter competitor.py:98 times the whole `m.solve(...)` call.

The following records are already retained, not newly measured. CPU is GNU
user+system, not sampled_tree_cpu. Wall columns differ deliberately: parent
wall_s versus GNU elapsed_s. Last column is recorded whole native solve-call
wall for PyVRP, or native elapsed_ms/search_elapsed_ms converted to seconds for
our two binaries; these are not identical instrumentation. Times shown to9
decimals where available; original records retain full precision.

| Jobs/role | Parent wall_s | GNU user/system s | GNU CPU sum s | GNU elapsed_s | Recorded solve / search s |
|---|---:|---:|---:|---:|---:|
|400 release|30.175366825|29.68 /0.03|29.71|30.11|30.050 /30.049|
|400 first-improving|30.177058409|29.70 /0.02|29.72|30.11|30.047 /30.046|
|400 PyVRP0.14|31.531430441|29.98 /0.10|30.08|31.44|30.061804859 /unrecorded|
|600 release|30.171532525|29.69 /0.04|29.73|30.14|30.044 /30.042|
|600 first-improving|30.260286916|29.67 /0.05|29.72|30.15|30.044 /30.042|
|600 PyVRP0.14|31.453447285|30.13 /0.14|30.27|31.39|30.137762129 /unrecorded|
|1000 release|30.439486765|29.73 /0.06|29.79|30.35|30.034 /30.029|
|1000 first-improving|30.379419841|29.74 /0.06|29.80|30.33|30.044 /30.038|
|1000 PyVRP0.14|32.221875846|30.84 /0.23|31.07|32.17|30.321534097 /unrecorded|

Exact row sources are `result.json` and `time.txt` under these three suites:
400 (`results/competition-round5/benchmark-lab/r5-road-first01-1/summary.json`),
600 (`results/competition-round5/benchmark-lab/r5-road-first01-2/summary.json`),
1000 (`results/competition-round5/benchmark-lab/r5-road-first01-3/summary.json`).
Their unchanged contract is30 nominal,40 external wall/CPU, CPU8, one thread,
8GiB. The isolated initialization duration and ILS-only CPU are **unrecorded**;
neither total excess wall nor solve-call excess over30 can be assigned entirely
to initialization. Import/model construction, serialization, scheduling and
terminal-call overshoot also contribute. These records establish different
consumed resources, not why any route score wins. The retained first-improving
aggregate was+0.030026% versus PyVRP despite more completed offspring/moves.

A future road protocol can explicitly charge a common whole-solve start before
setup/initial education and record whole-child CPU/wall plus solver-call time,
without retroactively changing these results. No such runner is implemented
here. The current frozen static FILO2/v4 campaign's30 nominal/40 external
contract and its quality controls remain untouched; retain its actual resource
records rather than silently changing its comparator allocation.

## V4: observed initial damage versus its possible mechanism

The independently checked
OCCURRENCE-DECISION.json (`results/competition-round5/large-global-order/convergent-occurrence01/OCCURRENCE-DECISION.json`)
SHA is `6317b1bdb80a427c29204b56b868a2cd402fc284ddc5ad8920fb89985b3b5025`.
All14 decoded children initially cost more than pretransaction current. The
actual range is2.82–11.49% at5k and4.38–11.62% at10k, rather than an exact
5–11% interval. Percent means100*(decoded/current−1); costs below are exact.

| Jobs /attempt | Current | Decoded | Initial damage % approx | Educated | Outer result |
|---|---:|---:|---:|---:|---|
|5000 /1|148654|157976|6.27|147638|commit|
|5000 /2|147947|161108|8.90|147715|commit|
|5000 /3|147554|158325|7.30|145223|commit|
|5000 /4|145481|157445|8.22|146729|rollback|
|5000 /5|145524|159492|9.60|144317|commit|
|5000 /6|144451|148530|2.82|144525|rollback|
|5000 /7|144592|161200|11.49|147000|rollback|
|10000 /1|273725|285708|4.38|264404|commit|
|10000 /2|264248|293568|11.10|266335|rollback|
|10000 /3|264981|289870|9.39|264573|commit|
|10000 /4|263046|277971|5.67|262517|commit|
|10000 /5|261867|285771|9.13|264550|rollback|
|10000 /6|261911|290674|10.98|267178|rollback|
|10000 /7|261571|291959|11.62|264187|rollback|

There were no fleet/decode refusals. Four5k and three10k children improve current
after education and commit. The
FIRST-INSTALL-COMPARISON.json (`results/competition-round5/large-global-order/convergent-occurrence01/FIRST-INSTALL-COMPARISON.json`)
SHA `424d22b85ffbce6bf47b3242725995f250657ef2dfef33879e5b84c7e297d393`
binds exact mating/decoded/admitted/installed events for first preselected
attempt1 to the earlier geographic trial at both sizes. Earlier fixed-two-pass
children rolled back; v4 children with extra passes commit. The old rejected
educated states were not recorded. This supports a difference in education for
those exact first children, not a matched-budget quality effect, a cause for
all subsequent attempts, or an OX-vs-route-exchange comparison. No giant raw
native trace was opened or re-parsed for this audit.

### Edge preservation explains a risk, not the measured percentage

Actual accepted v4 source is the167-file convergent-education-finite01 package,
manifest `f2c88e049ce43c488f55ce4b586e4edfafe00de7dd758a4c1e50df3aa893e5c8`.
adapter:410–438 (`results/competition-round5/large-global-order/convergent-education-finite01/package/src/large_global_order_adapter.rs:410`)
stores a geographic route-block giant order while retaining physical routes.
adapter:483–535 (`results/competition-round5/large-global-order/convergent-education-finite01/package/src/large_global_order_adapter.rs:483`)
selects distinct FIFO parents, draws two positions, applies OX, and independently
Splits the resulting order. The OX kernel:63–90 (`results/competition-round5/large-global-order/convergent-education-finite01/package/src/large_global_order_split.rs:63`)
keeps an A interval in place and fills its complement by filtered B order.
This preserves relative order, not route groups or all directed adjacencies.

For a retained interval of length L, its L−1 giant-tour adjacencies survive OX;
some are artificial concatenation seams, not physical route arcs. Among B jobs,
deleting selected A jobs preserves a B adjacency only if both endpoints remain
consecutive. Inserting the A block into the fixed positions can split one
filtered-B adjacency. Split can cut any such adjacency, replacing it with
depot-return/out arcs, and can retain an artificial seam as a new within-route
edge. It only finds the best feasible segmentation of that fixed order; it
cannot restore a missing adjacency or permute a misplaced block. Thus O(n)
physical parent edges can change even though an interval is inherited. With
F decoded routes, objective is `sum internal directed arcs + sum depot arcs +
F*fixed_cost`; changes in any of these terms can create initial damage. Actual
parent-edge survival counts or cost decomposition for these14 children were
not computed here; assigning their entire damage to broken groups is unmeasured.

Pinned HGS Genetic.cpp:43–77 (`third_party/HGS-CVRP/Program/Genetic.cpp:43`)
also uses OX+Split, with cyclic cuts and parent-route-count Split, not this exact
linear OX. Its run:14–22 (`third_party/HGS-CVRP/Program/Genetic.cpp:14`)
educates each child and sometimes repairs infeasible children at10x penalties.
LocalSearch.cpp:17–105 (`third_party/HGS-CVRP/Program/LocalSearch.cpp:17`)
continues passes on accepted moves, checks all clients with granular/timestamp
skipping and optional sector-limited SWAP*. Our v4 localized local:944–978
continues only for a pending global child until a pass accepts no move, with
its unchanged sampled operator visits/deadline; ordinary local stays two-pass.
Neither comparison supports a claim of HGS equivalence or exhaustive optimality.

## One future large policy: one protected donor route plus missing-job repair

Only after the current v4 quality decision is complete, of either outcome,
root may choose a separate source/finite proposal. A negative v4 would remain
negative; this is no automatic continuation, gate change or promotion. This
is a bounded adaptation of our existing selective-route primitive, not current
PyVRP SREX and not a second implementation now.

Fix this one prospective policy before code: retain the same certified own
FIFO parents/cadence and ordered distinct parent selection. Choose one nonempty
donor B route uniformly from its canonical route view. Choose one nonempty A
recipient minimizing `(size(U symmetric-difference T), minimum_job_in_U)`, where
T is donor jobs and U recipient jobs. This is an intentional new crossover and
sampling policy, not unchanged OX RNG behavior. Require both selected routes
have at most128 jobs; one failed guard refuses that attempt with no resampling.

Start a private copy of A's full physical F slots. Put B's donor sequence in the
recipient slot and **freeze that donor route during repair**. Remove all T jobs
from other A routes, preserving survivor order. Missing jobs are exactly U\T;
repair them in ascending original job index into unlocked existing slots only.
For each job enumerate every gap and choose the feasible minimum
`(exact insertion delta, physical slot, shortened gap)`, including fixed cost
when opening an empty slot. No regret rescanning, extra route, penalty overload,
reversal, Split, alternate order/orientation, fallback decoder or second attempt.
If any missing job has no hard-feasible insertion, refuse the whole private
child. This greedy repair is deliberately incomplete for finite-fleet packing.

Coverage identity is exact: untouched A contributes all jobs outside U and T;
donor contributes T; repair contributes U\T. These sets are disjoint and their
union is all jobs. Fixed slots ensure at most F routes; nonnegative1..4 demands
make deletions capacity safe and each insertion checks every dimension. This
does not guarantee repair success, even when a different rearrangement fits.
The donor retains every directed internal arc and both depot endpoints through
construction. Other A edges survive only when both endpoints remain adjacent
after filtering; insertion breaks one unlocked edge. Subsequent unchanged v4
education may change all those routes, so final parent-edge retention is not
promised. Clones remain observable rather than acquiring a rejection rule.

Use only the existing homogeneous integral profile, geometry/Network and strict
canonical validation boundary. No dense road Data, new matrix, constructor or
saved/competitor plan is allowed. Check signed integer deltas, vector loads,
fixed costs and the original certificate's whole-objective/intermediate bound;
do not promise arbitrary-f64 exact ranking. For k<=128 missing jobs, each repair
scan has at most N+F gaps, so at most128(N+F) gap evaluations plus linear
clone/filter/replay, O(N+F) additional storage and no persistent proposal cache.
These are prospective work bounds, not a throughput measurement.

Poll the original final_deadline before allocation/staging, every bounded
copy/filter chunk and every64 scanned gaps, then before/after whole canonical
replay and before atomic install. A private expiry/refusal leaves physical
arrays, snapshots and pending transaction values unchanged; successful parent
capture retention follows the existing separate lifecycle. A later native
implementation must stage complete active/mark arrays, retain original RNG
consumption, use original commit/rollback and protected-best publication, and
declare the different work/controller explicitly. No time extension is implied.

Before any native occurrence, require independent literal finite tests for:

- Complete unique coverage under disjoint/overlapping U/T, U=T clones, empty
  physical slots, donor endpoints and unchanged directed order; exact donor
  edge protection during all repairs.
- A concrete hand matrix witness: separate depot D, all depot arcs0, unit
  demands, Q=2, F=3, fixed cost100. Customer arcs cost10 except zero arcs
  `0->1,2->3,4->5,4->0,5->2,1->3,1->5`. Parents
  A=`[[0,1],[2,3],[4,5]]`, B=`[[4,0],[5,2],[1,3]]` both cost300.
  OX retaining A[0,1) gives `[0,4,5,2,1,3]`; its best capacity segmentation
  costs310. Choose donor B `[4,0]`; the stated symmetric-difference/min-job tie
  selects A `[0,1]`. Filter/repair yields `[[4,0],[2,3],[1,5]]`, cost300.
  Independently enumerate literal cuts/repair positions before relying on it.
  This directed nonmetric toy lies outside the geographic native certificate;
  it distinguishes mechanisms, not native reachability or a whole-solver trap.
- Zero demand, all four load dimensions, fixed-route charges, singleton/empty
  insertion, deterministic ties, and refusal despite sufficient total capacity.
  For example repair-stage residual capacities3/3 and missing demands4/2 cannot
  place the4; no hidden overload or new vehicle may rescue it. A separate exact
  enumeration distinguishes greedy failure from model infeasibility.
- Exactly128/129 selected-route guards, work-count bounds without a dense
  matrix, cancellation at every declared poll, original snapshot restoration,
  and canonical refusal before transaction publication.

No code or executable test is written for that policy here. First establish the
math, then isolated native correctness/complete occurrence, and only then a
separately frozen fair-budget quality comparison. The directly useful present
findings are verified package identity, timer semantics, and road's actual
refresh/control costs; more crossover novelty is not an evidence-based shortcut.
