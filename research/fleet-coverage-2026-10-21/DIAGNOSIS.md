# Mixed cold coverage diagnosis — 21 October 2026

The frozen 10b cold outputs leave 673 required jobs unassigned at 5k and 1,285 at
10k. Complete warm outputs exist for the **exact same saved residual models**.
The evidence supports an assignment and ordering search failure, rather than an
infeasibility claim. A new cold constructor must discover useful structure from
the request itself; the warm orders and owners below are diagnostic comparisons
and must not become optimizer inputs.

## Evidence and scope

The artifacts are the candidate arms of the 20 October run
`matched10b-all14` (`../../results/fleet-quality-2026-10-19/runs/matched10b-all14/plan.json`).
The recorded contract is Linux CPU4, one worker, a configured 20,000 ms search
allocation and a 30,000 ms inclusive pipeline qualification limit. This document
adds no solver run, test, build or constraint change. It analyzes saved JSON and
the generator's documented calibration rules. Prior fresh native replay receipts
for all four arms have exit code 0; that does not make either partial cold output
dispatchable.

| Scale | Cold candidate result | Warm candidate result | Cold coverage | Warm coverage |
|---|---|---|---:|---:|
| 5k activities | case-00 (`../../results/fleet-quality-2026-10-19/runs/matched10b-all14/case-00/candidate/result.json`) | case-03 (`../../results/fleet-quality-2026-10-19/runs/matched10b-all14/case-03/candidate/result.json`) | 1,755 / 2,428 jobs | 2,428 / 2,428 jobs |
| 10k activities | case-01 (`../../results/fleet-quality-2026-10-19/runs/matched10b-all14/case-01/candidate/result.json`) | case-02 (`../../results/fleet-quality-2026-10-19/runs/matched10b-all14/case-02/candidate/result.json`) | 3,568 / 4,853 jobs | 4,853 / 4,853 jobs |

Each cold/warm pair's parsed `residual_problem` objects compare equal, including
the matrix, vehicles, jobs, policies, observed carry, accepted prefix and limits.
The saved complete solution therefore concerns the actual residual model, not
merely an earlier full-world witness that started unobserved vehicles at time 0.
No cold-missing job is already onboard or has an owner allowlist in this residual.

| Candidate result | SHA256 of saved result bytes |
|---|---|
| case-00, 5k cold | `6292c14dd9b7ba90f45d2e3449f48b60978e01bdbe83c597ecb4b8d64c75f085` |
| case-01, 10k cold | `341f7bc7292f606cfe5a7dbb589e1785e083f46fe265c293e0bf06b095a04dcf` |
| case-02, 10k warm | `77f6a435b6f859b347c1ff7921889f1e0c1a01e8a376e9f61c62a00769b79e6c` |
| case-03, 5k warm | `d102b67a916de33cb89eccad775c0cc0dbc057076db679ce6f3ccca1ff5b4993` |

## Missing work is broad, with parcels disproportionately affected

Types below come from cargo class or passenger group in the residual model.
Each cell is missing / total jobs of that type.

| Type | 5k cold | 10k cold |
|---|---:|---:|
| Chilled food | 125 / 468 | 245 / 935 |
| Chemical | 114 / 512 | 143 / 1,029 |
| Parcel | 114 / 182 | 269 / 374 |
| Male passengers | 166 / 644 | 313 / 1,277 |
| Female passengers | 154 / 622 | 315 / 1,238 |

Parcels are missing at 62.6% and 71.9%, although every parcel has 75 and 150
statically compatible cargo owners respectively. Chilled-food jobs have a median
25 / 50 owners because many require a dedicated cold compartment; chemical and
each passenger group generally have 50 / 100. Static compatibility here uses the
skill, group, equipment, temperature and owner facts present in these fixtures;
it does not establish availability during an appointment or permission to mix
currently loaded cargo. The most flexible job class being the most frequently
missed argues against static owner scarcity as the sole explanation.

Four-activity complexity is not the dominant missing-work category. At 5k,
15 / 73 four-activity jobs are missing, alongside 658 two-activity jobs. At 10k,
34 / 148 four-activity jobs are missing, alongside 1,251 two-activity jobs. Neither
case omits one of its two one-activity residual custody jobs.

The first nominal appointment hour also matters. This is the minimum window
start over a job's remaining activities, divided into one-hour bins; it is not
the actual emitted service time.

| First nominal appointment hour | 5k missing / total | 10k missing / total |
|---|---:|---:|
| 0 | 106 / 936 | 234 / 1,784 |
| 1 | 350 / 938 | 684 / 1,900 |
| 2 | 154 / 408 | 266 / 879 |
| 3 | 58 / 134 | 96 / 255 |
| 4 | 5 / 12 | 5 / 35 |

Standard generated appointments offer two 600-second windows with their starts
1,800 seconds apart. Ride/exposure clocks and driver breaks can make an early
pickup followed by a late delivery invalid. This is a reason to construct timed
paths and keep later pickup alternatives; the histogram alone does not identify
the rejecting constraint for an individual job.

## Distance consumption interacts with temporal fragmentation

For each emitted cold route, distance utilization is the sum of its saved visit
leg distances divided by that vehicle's **residual** `max_distance_m`. Unused
shift is residual shift end minus the saved route's final departure time.

| Measure | 5k cold | 10k cold |
|---|---:|---:|
| Emitted routes | 149 | 299 |
| Median distance-cap utilization | 91.58% | 94.44% |
| Routes using at least 90% of distance cap | 79 / 149 | 185 / 299 |
| Minimum remaining route distance allowance | 31 m | 3 m |
| Median unused shift time | 18,459.56 s | 16,969.18 s |
| Cold total distance, with partial coverage | 11,905,350 m | 27,302,250 m |
| Warm total distance, with complete coverage | 13,131,590 m | 27,294,830 m |

The 10k partial output already travels slightly farther than the complete output.
Cold routes combine jobs belonging to a median 3 / 5 different warm routes
(maximum 9 / 11). This warm-owner statistic diagnoses fragmentation only; a
different owner is legitimate and must remain allowed. Warm route distance-cap
utilization is typically about 86.5%, consistent with the generator's calibrated
15% distance allowance. There is substantial clock time remaining in cold routes,
but many consume most of the physical travel allowance.

Distance alone is not a sufficient explanation. An optimistic insertion screen
kept each existing route's activity order, considered every unlocked pickup and
delivery gap on every statically compatible owner, and calculated the exact
matrix-distance delta for adding a missing two-activity job. For gaps `i < j`,
the pickup and delivery replace separate existing edges; for `i == j`, one edge
is replaced by `from → pickup → delivery → to`. The screen includes residual
route distance caps, but **ignores appointment times, driver calendars, load,
cargo occupancy, ride/exposure limits, service timing and transfer coupling**.
It is an optimistic geometric screen, not physical feasibility verification.

| Optimistic current-order insertion screen | 5k | 10k |
|---|---:|---:|
| Missing two-activity jobs screened | 658 | 1,251 |
| No distance-fitting compatible owner, even under this relaxation | 2 | 20 |
| Median number of distance-fitting owners | 11 | 15 |
| Median minimum distance delta | 1,590 m | 0 m |

Thus distance alone blocks only a small fraction of missing pairs. The larger
problem is finding a joint temporal, occupancy and distance fit after earlier
assignments. The zero median geometric delta at 10k also exposes the danger of
ranking by repeated locations without a time label.

A separate direct-leg lower-bound screen found positive ride/exposure time slack
for all missing two-activity jobs. Passenger slack subtracts direct travel from
the ride limit; cargo slack subtracts pickup service, direct travel and delivery
service from maximum exposure. Direct travel uses the fixture's road matrix,
12 m/s speed and multiplicative 1.15 traffic / 1.10 weather factors. Waiting,
closures and driver breaks are omitted. Missing parcels have median optimistic
time slack about 323 / 331 seconds, versus about 277 seconds for served parcels.
These bounds do not prove a feasible insertion, but they do not support a claim
that the missing jobs are intrinsically too tight in isolation.

## A cold-input backbone exists, but it is not a hard partition

An inexpensive diagnostic graph used only residual job fields. Connect an
activity of job A to the first remaining activity of a different job B when
their locations match and A's first-window start plus service equals B's
first-window start, after rounding times to 0.00001 seconds. Exclude depot
location 0. These are nominal continuity nominations, not scheduled transitions.

| Cold-input continuity graph | 5k | 10k |
|---|---:|---:|
| Non-depot continuity edges | 2,154 | 4,497 |
| Edges originating at a pickup | 973 | 2,046 |
| Edges originating at a delivery | 1,181 | 2,451 |
| Jobs in non-singleton undirected components | 2,277 | 4,552 |
| Total components, including singletons | 300 | 596 |
| Largest component | 29 jobs | 31 jobs |
| Edges whose endpoints share a warm owner, diagnostic only | 2,115 | 4,218 |
| Components spanning more than one warm owner, diagnostic only | 5 | 19 |

Most non-singleton components contain 14–16 jobs, so the cold input contains
useful pickup bundles and onward location/time continuity without any seed order.
The exceptions matter: location/time crosslinks can merge candidate paths.
Including depot equality creates 13,035 / 48,753 edges and giant components of
over 1,100 / 2,300 jobs, because unrelated routes start at the same depot and
nominal times. Depot equality cannot safely bind an entire bundle or route.

A safe constructor can nominate compatible pickup bundles and timed whole-job
paths from this structure, retain bounded competing paths, and assign them to
free heterogeneous vehicles jointly. Each commitment must pass the full rich
scheduler. A failed path needs a split/fallback, not a permanent owner or
component restriction. Cargo and passenger fleets are disjoint in these fixtures,
but male/female work shares nonmixed buses, and chilled/chemical/parcel work shares
flex trucks. Those classes are not independent assignment problems. Candidate
paths also share eligible owners, so selecting one path per vehicle requires
global matching or equivalent joint accounting.

Observed custody and accepted-prefix routes remain obligations. The synchronized
transfer endpoints `mixed-000000` / `mixed-000001` are a coupled component; both
are missing in 10k cold with `transfer_component_not_synchronized`. Single-route
timing cannot certify their cross-vehicle custody chain. Keep whole-job and
transfer accounting explicit while assigning all other future owners freely.

## What the saved run cannot establish

Both cold runs record only two optimization iterations and roughly 352k / 354k
candidate evaluations before their search time limit. Their saved stderr logs
are empty. Most missing records say `no_feasible_insertion_found` and explicitly
disclaim mathematical infeasibility; they contain no per-job attempt count or
last rejecting constraint. Final 10b artifacts therefore cannot distinguish a
never-attempted job from a job that exhausted a bounded neighborhood. A diagnostic
run with phase-level counters is separate evidence and must retain the same
budget and immutable request.

These statistics justify testing a joint timed-path and owner-assignment
constructor. They do not prove that a particular new constructor will complete
both cold requests within budget, identify a unique causal contribution for each
constraint, or authorize relaxing the model. Native original-world replay and
complete required-work accounting remain the acceptance checks.

## Separate 21 October diagnostic reruns

Root ran the same frozen 10b executable and unchanged cold requests serially with
`ROUTEFORGE_DIAGNOSTICS=1`, CPU4, one worker and the same 20,000 / 30,000 ms
contract. These profiling runs are separate observations, not replacements for
the qualified round's 1,755 / 3,568 assigned-job counts. Diagnostic logging and
fixed wall-clock search can change the explored work. No quality-improvement
percentage is inferred from these reruns.

Evidence: 5k trace (`../../results/fleet-coverage-2026-10-21/checks/diagnostic-baseline10b-5000.stderr.log`),
10k trace (`../../results/fleet-coverage-2026-10-21/checks/diagnostic-baseline10b-10000.stderr.log`),
5k metrics (`../../results/fleet-coverage-2026-10-21/runs/diagnostic-baseline10b-5000/metrics.json`)
and 10k metrics (`../../results/fleet-coverage-2026-10-21/runs/diagnostic-baseline10b-10000/metrics.json`).
Both run receipts and fresh replay receipts record exit 0, no outer timeout and
absence of their owned process groups after completion. Both metrics remain
partial and comparison-unqualified, with zero physical replay violations.

| Final saved diagnostic output | 5k | 10k |
|---|---:|---:|
| Assigned / required jobs | 1,746 / 2,428 | 3,256 / 4,853 |
| Missing required jobs | 682 | 1,597 |
| Inclusive pipeline time | 21.547 s | 22.155 s |

The 10k trace's later `worker_completed` event reports 3,257 served jobs for seed
42020. That is an internal phase count; the final saved metrics and runner stdout
report **3,256**. The final output, rather than the intermediate event, is the
coverage result recorded here.

Constructor counters reveal both failed bounded placements and budget starvation.
`Started-unassigned` means the pass began a job but did not admit it; it is not a
local or global infeasibility certificate. `Never-started` means that pass did not
begin it before its deadline. Initial pending counts concern the constructor's
backlog, not the entire residual model including already assigned obligations.

| Scale / serial seed pass / order | Pending | Started | Accepted | Started-unassigned | Never-started |
|---|---:|---:|---:|---:|---:|
| 5k, 42019, marginal | 2,427 | 2,427 | 1,643 | 784 | 0 |
| 5k, 42019, earliest finish, clean restart | 2,427 | 2,427 | 1,605 | 822 | 0 |
| 5k, 42020, marginal | 771 | 336 | 35 | 301 | 435 |
| 5k, 42020, earliest finish, continuation | 736 | 380 | 53 | 327 | 356 |
| 10k, 42019, marginal | 4,852 | 4,175 | 2,874 | 1,301 | 677 |
| 10k, 42019, earliest finish, continuation | 1,978 | 1,336 | 371 | 965 | 642 |
| 10k, 42020, marginal | 1,597 | 200 | 1 | 199 | 1,397 |
| 10k, 42020, earliest finish, continuation | 1,596 | 202 | 0 | 202 | 1,394 |

At 5k the first two complete passes attempted their entire backlogs, yet 784 and
822 jobs were not admitted. Therefore the initial 5k gap is not explained solely
by jobs never being visited. At 10k the first marginal pass additionally left 677
jobs untouched, while its continuation still failed 965 started jobs. Later 10k
passes spent their allocations retrying mostly unsuccessful work and left about
87% of each backlog unstarted. Seven of the eight constructor passes identify
`mixed-000877` as their first started-unassigned job; the clean 5k earliest-finish
restart names `mixed-001274`. That repetition identifies revisited bounded
failure, but does not reveal its exact rejecting constraint.

Focused repair also retains explicit deferred work: the 5k trace records active /
deferred counts 102 / 703 and 105 / 612; the 10k trace records 105 / 1,531 and
48 / 1,564. Those are focused neighborhoods after ruin, so they must not be added
to unrelated constructor counts. The trace supports preserving budget for broad
discovery and avoiding repeated expensive local failures, alongside improving
the initial joint timed assignment. It still does not establish the attempt
history of any particular missing job in the separate final 10b quality run.

Trace SHA256s: 5k
`3c968e2224ec14b03eb70859119140957b658aa54a18b2d22204ed91445833ef`;
10k `b217ac6ed7a5689c87dde4cc3afe47f6b782cb88d30e2888b468c332abe3a846`.
Saved diagnostic result hashes recorded in metrics: 5k
`23796207f6f39d4b8313bee25deab6b3a98dcdc707a798fd7b6e5dc7652ab0f2`;
10k `119c01361ecbdce251df598c90d9d2681d205853e67d8a0e8a8c0cfdf1d4b45c`.

## 12a residual profile: 42 / 40 jobs remain

The separate 12a pilot (`../../results/fleet-coverage-2026-10-21/runs/pilot12a/plan.json`)
candidate outputs cover 2,386 / 2,428 jobs at 5k and 4,813 / 4,853 at 10k.
Their measured pipelines are 21.806 / 25.527 seconds; fresh native replay exits
0 with zero scheduled physical violations. Both remain partial and distance-
comparison-unqualified. Candidate source-map digest:
`9dc3d384f91b8fb64711f242f4d95a9c6235bb5a43df2a98a4bf16c8bd468fae`.
Saved result hashes recorded in metrics are 5k
`1800984b3d79f8d4e4cade4562b36b4c13672473e3bc367a0b263bfe44fe835f`
and 10k `8f05b5260554fbdb1b1ebcb5a64b209f9115d8fe2c410c1b212ddb2de43925a0`.

This profile reads only the current cold residual models and emitted solutions.
It uses no warm/reference owner or sequence. Evidence is in 5k result (`../../results/fleet-coverage-2026-10-21/runs/pilot12a/case-00/candidate/result.json`),
10k result (`../../results/fleet-coverage-2026-10-21/runs/pilot12a/case-01/candidate/result.json`)
and their adjacent `metrics.json` / candidate stderr files.

| Remaining category | 5k | 10k |
|---|---:|---:|
| Male passengers | 18 | 15 |
| Female passengers | 18 | 2 |
| Chilled food | 6 | 17 |
| Chemical | 0 | 4 |
| Parcel | 0 | 2 |
| Four-activity jobs | 1 | 1 |
| Jobs whose first remaining activity is at depot 0 | 9 | 12 |

Every missing record is `no_feasible_insertion_found`; no transfer or observed
custody job is omitted. All six missing chilled jobs at 5k and 16 of 17 at 10k
require `dedicated-cold-compartment`. The four-activity jobs are
`mixed-000681` and `mixed-004482` respectively. Only three missing IDs overlap
between scales: `mixed-000877`, `mixed-002108`, `mixed-002112`. An overlapping ID
does not generally imply identical surrounding jobs or vehicle availability.

The same optimistic all-gap distance screen described above finds at least one
compatible, distance-fitting current owner for **all 41 / 39 missing two-activity
jobs**. The minimum / median fitting-owner counts are 2 / 15 at 5k and 3 / 22 at
10k. These are not physically feasible insertion counts: timing, occupancy,
driver calendars, exposure and simultaneous assignment remain unchecked. For
example, depot-origin chilled job 877 has only 2 / 3 fitting current owners,
despite 25 / 50 static dedicated-cold owners.

Several holes are short, identifiable nominal chains. At 5k, jobs 2391 / 2392
share pickup node 971 with starts 25 seconds apart. Job 2390 ends nominally at
that pickup, and job 2393 begins nominally at the later drop; both boundary jobs
are served on vehicle 33. However, the emitted order visits 2393 before 2390 and
leaves only 460 m of that vehicle's distance allowance. Similarly, missing jobs
1326–1329 lie nominally between served 1325 / 1330 on vehicle 118, whose emitted
route has only 289 m left. These are order/assignment repair candidates, not
proofs that inserting the hole into the present route is feasible.

At 10k, missing 2997–3004 form a nominal tail after served 2996 on vehicle 233.
That vehicle has a driver break at 3,489.47–4,089.47 seconds; its emitted route
serves 2996 before 2995 and waits until the break ends before picking up 2995.
This exhibits an actual calendar interaction, without proving that the same
owner must serve the missing tail. There are also legitimate request-field
ambiguities: missing 2108 has nominal predecessors 2107 and 3993 and successors
2109 and 3995 at the same locations/times. Selecting only one such edge cannot
be treated as a physical or ownership constraint.

Depot pairing has many competing compatible candidates. A request-only emulation
of the greedy depot nomination stage suggests long leftover pairs, but these
are **not an emitted bundle trace** and tie ordering can matter. One contemplated
pair, 877 / 680 at 5k, illustrates an ordered-window rejection independently of
that emulation. Both load at depot 0 with 45-second service. In nominal drop
order, 0 → 485 is 40,360 m and 485 → 210 is 72,270 m. Even optimistically starting
at time 0, applying the fixture's duration factors, the drops are reached at
4,344.62 and 12,053.08 seconds after accounting for services. Job 680's last
window ends at 8,412.70. The ordered joint block is therefore window-infeasible
under this optimistic bound, although this says nothing adverse about either
job in isolation or a different mate.

The same joint block's closed distance is 165,170 m and fits three dedicated
owners; it is **not** a demonstrated zero-owner bundle. Likewise the contemplated
10k pairs 877 / 2561 and 2758 / 4496 have closed distances 172,330 / 166,290 m and
fit 4 / 7 dedicated owners. Initial suspicion that these examples were discarded
solely by the distance-owner screen was disproved by exact cap arithmetic.

There is a separate source-confirmed fallback gap in 12a: a selected joint block
whose singleton `path()` has no proxy-fitting owner is removed by `chains()`
before assignment, so assignment's later split/unbundle fallback never sees it.
Its jobs remain explicitly unassigned. No specific remaining 12a bundle was
confirmed to take that branch during this profile. A regression and generic
fallback repair are justified independently; any measured change must not be
attributed entirely to global matching if both matching and fallback change.

The 12a trace leaves 75 / 74 jobs after backbone construction, then reduces them
to 42 / 40 through subsequent repair. At 10k, the initial marginal constructor
starts none of its 74 jobs after backbone consumes that slice; earliest-finish
continuation starts 57 and accepts 31. The later seed starts only 11 of 40 and
accepts none. Better initial pairing, owner reassignment and joint whole-job hole
repair are supported directions, while repeated single-job retries still consume
limited discovery time. All candidate repairs require full scheduling and
original-world replay; no feasibility or full-coverage claim is made for them.

## Later saved-result diagnosis: 12k through 12q

12k's five 10k misses consist of two dedicated refrigerated depot pickups and
three male passenger jobs. The verified saved solution assigns 99 early depot
pickup jobs to the 50 dedicated-compartment vehicles. One of those 99 requires
only ordinary refrigeration; there are 100 dedicated early depot jobs in the
request, two of which are missing. This demonstrates a flexible job occupying
a scarce early slot. It does not prove that a single relocation solves the
fleet, and future assignment changes must still obey all actual eligibility.
Solution routes must be joined to vehicles by `vehicle_id`; output vector order
is not vehicle index order.

12q's owner-option-aware matching serves both of the originally missed
dedicated jobs, with net coverage increasing to 4,849/4,853. Three male jobs and
one different ordinary refrigerated depot job remain. The 5k pilot stays full.
These are diagnostic pilots with identical models/budgets and zero physical
replay violations, not nondiagnostic confirmation or general superiority.

An independent extra-budget tool then enumerated all preserved-old-global-order
pickup/drop gap insertions for the four 12q misses across all genuinely eligible
owners. It ranked and rich-scheduled 251,549 sequences in 7,649 ms of analysis,
with no nomination truncation, unknown probe or local success. Failures were
160,300 capacity, 24,281 cargo mixing, 45,480 passenger mixing, 20,972 combined
timing/fuel/place, 262 cargo exposure, 253 ride-time and one return/shift.
The fixture has no fuel model, so the combined code is not evidence of fuel
failure. The result is retained in
`results/fleet-coverage-2026-10-21/published/diagnostic-pair-12q-10k.json`.

This exhausts those canonical gap sequences under the existing bounded rich
scheduler; it is not a complete mathematical infeasibility proof. It does show
that merely widening the old-order insertion nomination cannot discover a
positive sequence in this particular neighborhood. The next search must alter
some existing job order or future owner. Diagnostic witnesses/reports are never
fed back as cold-route input. Model, input, source-manifest and executable hashes
are retained, with caller-bound cold provenance and local-only feasibility
limits explicit. The diagnostic's separate time is not part of any optimizer
arm and cannot count toward matched performance.

A second separate diagnostic tested moving one whole free old job to the only
actually empty vehicle, followed by a pending pair insertion into the released
source route. Its complete bound report found no recovery after 72,326 native
schedules, including 71,434 pending gap trials. Of the 1,546 movable-job cases,
137 cases on 18 source owners exhausted those gaps; 618 relocations failed and
791 cases had no compatible supported pending job. There was no clock expiry
or unknown schedule. Cargo-mixing failures account for 58,075 of the gap trials.
Full definitions, failed diagnostic attempts, build/input/source bindings and
limits are in [DIAGNOSTIC-EMPTY-OWNER.md](DIAGNOSTIC-EMPTY-OWNER.md). This narrows
the simple one-job release hypothesis; larger ownership cycles and whole cargo
conflict groups remain to be searched.

Matched column experiments through 13d did not recover any of the four 10k
misses. Buffered diagnostics removed an earlier selection-time bottleneck.
Small exact conflict sets and trigger-preserving probe order subsequently
generated deeper native incoming combinations, but still no root-containing
route column in that measured neighborhood. The master cannot repair that
missing-generation support merely by visiting more selection nodes.

The [source map](CONSTRUCTION-ORDER-MAP.md) identifies an independent search-space
restriction: whole-path assignment can revise owners, but previously admitted
bundles retain their interjob event order. Ordinary whole-job insertion also
preserves old global order. This motivates rebuilding complete small owner
components from factual/fixed-only native bases, inserting the root before
reconstructing all movable old jobs. Every final route still needs unchanged
native scheduling and complete-fleet coupling/accounting admission. This is a
hypothesis-driven search change, not a proven cause of the four actual misses.

Existing recorded certificates do establish a complete solution for the exact
observed residual; see [the evidence chain](EXACT-COLD-FEASIBILITY.md). The
updated full-world witness alone would not prove that residual claim. The cold
optimizer receives neither reference routes nor reference assignments. Failure
of a bounded cold search must remain distinct from physical infeasibility.
