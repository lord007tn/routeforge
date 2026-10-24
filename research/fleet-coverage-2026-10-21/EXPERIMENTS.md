# Retained experiments

The [acceptance contract](CONSTRAINT-CONTRACT.md) governs every experiment.
The old 10b source/executable and original requests remain immutable. Failed,
partial and diagnostic runs are evidence, not successful production results.

## 12a: balanced blocks, joint pickups and timed chains

The constructor changes the search unit from independent whole-job insertion to
compatible joint pickups and balanced timed chains, followed by augmenting
vehicle assignment. Its existing append deadline and the original rich scheduler
remain in force. See [the mathematics](MATHEMATICS.md) for the bounded search
and verification obligations.

The focused Rust scope passed 188 tests in the library plus 19 integration
targets, with zero failures. Clippy passed for the library and the new backbone
target. Eighteen historical source-adapter targets were explicitly excluded;
this is not an unrestricted all-targets result. The scope, hashes and exact
command are retained in `checks/test-scope-12a.json`.

Root ran a serial four-arm diagnostic pilot, both versions with
`ROUTEFORGE_DIAGNOSTICS=1`, Linux CPU4, one worker, unchanged requests and the
registered 20,000ms optimization / 30,000ms inclusive pipeline budgets.

| Cold request | 10b jobs served | 12a jobs served | Required jobs | 12a pipeline | 12a replay violations |
|---|---:|---:|---:|---:|---:|
| 5,000 residual activities | 1,798 | 2,386 | 2,428 | 21.806 s | 0 |
| 10,000 residual activities | 2,951 | 4,813 | 4,853 | 25.527 s | 0 |

Both cases remain partial and nondispatchable. No distance improvement qualifies.
This diagnostic pilot is separate from the previous round's final results and
from any later non-diagnostic confirmation. Logging and wall-clock search may
change the explored work. Source snapshots, binaries, inputs, raw results,
resource/cleanup and fresh replay receipts are retained under
`results/fleet-coverage-2026-10-21/runs/pilot12a`; the machine-readable joined
summary is `published/metrics-pilot12a.json` under that result root.

## Residual hypotheses under investigation

The first 12a construction left 75 and 74 jobs unassigned; later passes reduced
those counts to 42 and 40. The initial proposed chains numbered 159 and 325,
against 150 and 300 vehicles. These counts motivate global link reassignment,
but do not prove the minimum feasible fleet size or identify every cause.

Source inspection also found a specific search-access bug: an ownerless paired
singleton could be discarded by the chain distance screen before it reached
the assignment phase's child unbundling. The input jobs remained explicitly
unassigned, so this did not fabricate feasible coverage. Nevertheless, it could
hide individually usable jobs from chain construction. Generic child expansion
before linking is a separate change from augmenting the links; a combined trial
cannot attribute its entire gain to either change alone.

Later experiments and final acceptance must retain full required job/activity
accounting, the exact residual model, fresh original-world replay and the same
resources. A physically valid partial plan is still a failure of the current
full-coverage target.

## 12b: augmenting links and pre-link child fallback

Two changes were tested together: sparse layered augmenting link matching with
acyclic rank and common-owner path cuts, and recursive expansion of ownerless
paired blocks before adjacency construction. Pairing rank stayed unchanged.
The full current core scope passed **523 tests**, library plus 57 integration
targets, with zero failures; Clippy passed. The same 18 historical adapters were
excluded. Release compilation used an immutable snapshot. The builder's later
pre/post validation hash enforcement was not present for this exploratory build;
the coordinated source freeze and captured binary identity remain separate
evidence, and no observed source mismatch was reported.

| Cold request | 10b jobs served | 12b jobs served | Required jobs | 12b pipeline | 12b replay violations |
|---|---:|---:|---:|---:|---:|
| 5,000 residual activities | 1,748 | 2,389 | 2,428 | 21.443 s | 0 |
| 10,000 residual activities | 3,494 | 4,800 | 4,853 | 21.710 s | 0 |

This was another serial diagnostic pilot with both arms' logging enabled, the
same exact requests and resource contract. Both cases remain partial. Relative
to the separate 12a diagnostic run, 5k serves three more jobs and 10k thirteen
fewer; this is not a qualifying route-cost win or a statistical causal estimate.
Global link reassignment by itself has not resolved poor pickup grouping.
Keep `runs/pilot12b`, its frozen sources and fresh replay/resource receipts.

## 12c: window-reachable pairing and continuation nominations

The next source trial checks a proposed joint pickup/drop order against the
entire window union using FIFO network travel and positive service, considers
both drop orders, and ranks nondepot continuation nominations before the earlier
local ties. A failed proposal leaves the individual jobs available. The full
scheduler still decides owner, custody, driver, fuel, ride/exposure and coupled
feasibility. It also adds expiry checks to fitting/decomposition loops.
The focused scope passed 193 tests and Clippy; pre/post source/test identity
checks passed. The serial diagnostic pilot nevertheless regressed:

| Cold request | 10b jobs served | 12c jobs served | Required jobs | 12c pipeline | 12c replay violations |
|---|---:|---:|---:|---:|---:|
| 5,000 residual activities | 1,748 | 2,007 | 2,428 | 21.487 s | 0 |
| 10,000 residual activities | 3,520 | 3,977 | 4,853 | 21.782 s | 0 |

Whole residual-model and artifact accounting audits passed for both rows. No
constraint relaxation or physically invalid admission explains the regression.
At 5k, initial chains increased from 159 to 244 and initial backbone omissions
from 75 to 504. The revision is rejected as a coverage improvement. One likely
design error was prioritizing continuation ahead of nominal pickup adjacency;
another was replacing nominal chain labels with an actual later-window finish
while successors still used first-window labels. The next isolated correction
restores coherent nominal labels and prioritizes pickup timing before
continuation, while retaining the proposal screen and deadline checks. This is
a hypothesis under test, not a proven attribution of every omission.

## 12c2: coherent pickup rank and nominal chain labels

This correction restored pickup adjacency ahead of continuation and kept
first-window chain labels while using proposal timing only as a screen. Its
focused scope passed 194 tests and Clippy; pre/post source/test checks passed.
The unchanged-request diagnostic pilot still failed full coverage:

| Cold request | 10b jobs served | 12c2 jobs served | Required jobs | 12c2 pipeline | 12c2 replay violations |
|---|---:|---:|---:|---:|---:|
| 5,000 residual activities | 1,708 | 2,386 | 2,428 | 23.334 s | 0 |
| 10,000 residual activities | 3,439 | 4,758 | 4,853 | 22.508 s | 0 |

Both rows remain partial, with no distance-win claim. The corrected rank
recovered much of 12c's regression but did not outperform the earlier
construction consistently. Its raw evidence and frozen sources remain in
`runs/pilot12c2` and the matching source snapshots.

## 12d: reconstruct bounded existing-route neighborhoods

The next trial restores the 12b constructor and retains the later expiry guards.
It adds a different operator: lift whole nonfrozen future jobs from up to three
routes, jointly rebuild them with a bounded pool of missing work, restore all
deferred missing records, and commit only a strict improvement in the complete
global unassigned set. This can move future owners and change already planned
orders without losing previously served work. It consumes half the existing
ejection slice, adding no time. See [the transaction mathematics](MATHEMATICS.md).

The public window-aware scenario remains in the test target even though the
experimental pairing heuristic is removed. The focused scope passed 196 tests,
Clippy and source guards. Its diagnostic pilot served 2,385/2,428 and
4,794/4,853 jobs in 21.492/21.775 seconds, with zero replay violations. Repair
attempts committed zero moves. A typical rebuild failed to restore six formerly
served jobs, and the strict-subset guard correctly rolled it back. This did not
meet the target or improve on the retained earlier construction.

## 12e: focused pools, diverse roots and cleared-route preference

An unexecuted intermediate 12d2 draft diversified the four roots by exact
eligible-owner signature within each protected/priority tier. The executed 12e
also limits active missing jobs to those sharing an eligible owner with the
root, prioritizes directly eligible neighborhood vehicles, and tries shorter
retained anchors before the earlier owner distance fit. All excluded missing
records return before acceptance; every original candidate owner remains
available. No resource allocation or constraint changed.

The focused scope passed 198 tests, Clippy and source guards. The diagnostic
pilot served 2,385/2,428 and 4,797/4,853 jobs in 21.434/21.708 seconds, with zero
replay violations. It still committed no rebuilds. Whole-model and artifact
audits passed. The attempt is retained, but the no-gain reconstruction module
and its invocation were removed from the active 12f candidate. Its immutable
source, embedded positive/rollback regressions and raw failures remain archived
as experimental evidence, not claims about the selected implementation.

## 12f: global pickup pairing

This trial returns to the 12b construction foundation plus later expiry guards.
It nominates same-location, nominally consecutive pickup pairs globally before
greedy fallback. Bipartite components use atomic augmenting matching; odd,
unsupported, unmatched and expired parts retain the previous fallback. The graph
has bounded candidate scans/nominations, common-owner/cargo/passenger/capacity
checks and a proposal-only baseline-window screen. Full rich scheduling and
original-world replay remain authoritative.

The focused scope passed 198 tests, Clippy and full source/test-byte guards.
The six new matcher regressions cover scarce mates, alternating reassignment,
odd components, expiry, original-job accounting and compatible cargo policies.

| Cold request | 10b jobs served | 12f jobs served | Required jobs | 12f pipeline | 12f replay violations |
|---|---:|---:|---:|---:|---:|
| 5,000 residual activities | 1,724 | 2,402 | 2,428 | 21.476 s | 0 |
| 10,000 residual activities | 3,207 | 4,817 | 4,853 | 21.975 s | 0 |

Both rows pass exact residual-model/artifact accounting checks but remain
partial and nondispatchable. No route-cost gain qualifies. Proposed chain counts
fell to 153/310, versus 150/300 vehicles. The next experiment tests feedback when
pairwise-compatible links form a whole chain with no common proxy-fitting owner.
This is a heuristic hypothesis; fresh diagnostics must separate raw graph paths,
whole-chain cuts and scheduler failures rather than treating all excess roots
as one proven cause.

## 12g: bounded whole-chain link feedback

Up to four complete matching covers may be compared after cutting alternative
proposal edges at an owner/cumulative-cap conflict. Interrupted decompositions
cannot compete. The focused scope passed 201 tests, Clippy and source guards.
The diagnostic pilot served 2,402/2,428 and 4,819/4,853 jobs in 23.159/21.725 s,
with zero replay violations and unchanged residual models. Both remain partial.
The new diagnostics disproved the motivating explanation on these requests:
the original sparse graph had 153/310 paths and **zero whole-chain cuts**.
The two-job difference from 12f is not attributed to the inactive feedback.

## 12h: scheduler-admitted fragment bridges

Whole disjoint paths can join across different locations. Candidate bridges
use every first-activity window, common free owners and cumulative distance/stop
screens. Acceptance requires rich scheduling of the entire path plus that
vehicle's operational prefix. The witness owner does not lock later assignment.
The bridge pass uses one quarter of the remaining existing construction slice;
it adds no time allowance. The focused scope passed 202 tests, Clippy and source
guards; independent source review is in `REVIEW-12H.md`.

| Cold request | 10b jobs served | 12h jobs served | Required jobs | 12h pipeline | 12h replay violations |
|---|---:|---:|---:|---:|---:|
| 5,000 residual activities | 1,716 | 2,416 | 2,428 | 21.671 s | 0 |
| 10,000 residual activities | 3,584 | 4,826 | 4,853 | 21.768 s | 0 |

At 5k the pass reduced 153 paths to 150 with three scheduling calls, but the
following assignment still left 28 jobs before ordinary repair reduced this to
12. At 10k it reduced 310 paths to 301 with 384 scheduling calls; assignment
left 52 and later repair reduced this to 27. Cardinality alone does not ensure
that all paths can obtain distinct feasible owners. Both arms pass independent
replay and exact model/accounting audits but fail full coverage and remain
nondispatchable. These are diagnostic development runs, not confirmation runs;
no distance gain qualifies.

## 12i / 12i2: relaxed Hall-deficit bridge feedback

The initial 12i source failed compilation with E0282 in an unconstrained
`Option` vector; it has no runtime result. The corrected 12i2 explicitly types
both matching maps and passed 206 focused tests, Clippy and all source guards.
It computes exact maximum matching on the relaxed path-owner graph, returning
unknown on expiry. A rich-admitted bridge is committed only after a complete
trial matching shows no increase in owner deficit. The existing time slice is
unchanged. This is a search proxy, not a rich schedulability certificate.

The diagnostic pilot served 2,416/2,428 and 4,826/4,853 jobs in
21.539/21.760 seconds, with zero replay violations; exact residual-model and
accounting audits passed. Coverage remains incomplete. At 5k, the relaxed
matching changed from 149 owners for 153 paths to 148 owners for 150 paths;
at 10k, from 297/310 to 295/302. Allowing an equal-deficit merge can consume
owner flexibility without reducing the immediate ownership shortage. These
counters motivate strict-deficit experiments and internal rewiring; they do
not prove those changes will recover full coverage under the fixed budget.

## 12j: anchored source roots and alternating spatial proposals (rejected)

This isolated trial adds an empty source vertex for each actual vehicle state.
Only the search proposal affiliates a root path with its source vehicle; input
eligibility stays free. Additional sparse cross-location arcs can take an
internal successor and release its previous predecessor. Complete-cover proxy
deficit selects the expanded-graph trial. All new nomination/matching work uses
the existing construction deadline. The focused scope passed 209 tests, Clippy
and source guards.

The diagnostic pilot regressed to 2,204/2,428 and 4,153/4,853 jobs in
21.454/21.609 seconds. Replay reported zero violations and exact model/accounting
audits passed, but both outputs remain partial and nondispatchable. The selected
rooted covers had 54/115 proxy cuts versus zero in the earlier unanchored graph.
Their path counts were 208/427 before bridging and 179/371 afterward. Root owner
affiliation thus created substantial whole-path consistency conflicts on these
requests. Added spatial edges did not obtain a better selected cover. This
source and its positive synthetic regressions remain retained as a rejected
experiment; 12k returns to unanchored 12i2 paths.

## 12k: fixed-cardinality minimum-cost pairing and strict bridge progress

At the existing pair cardinality, a separate atomic flow trial minimizes total
lost nominal continuations, then missing terminal continuations, then quantized
distance across each bipartite component. Failed, expired and nonrepresentable
trials retain the completed baseline matching; original rich guards and odd
component fallback remain. Fragment bridges now require strictly decreasing
relaxed owner deficit. Thus the result is a combined heuristic experiment,
not an isolated attribution to either change. Its 210 focused tests, Clippy
and source guards passed. Independent source review is retained in
`work/fleet-coverage/MINCOST-REVIEW.md`.

| Cold request | 10b jobs served | 12k jobs served | Required jobs | 12k pipeline | Replay violations |
|---|---:|---:|---:|---:|---:|
| 5,000 residual activities | 1,733 | 2,428 | 2,428 | 21.528 s | 0 |
| 10,000 residual activities | 3,587 | 4,848 | 4,853 | 21.609 s | 0 |

Exact residual-model/accounting audits passed. The 5k diagnostic cold arm is
complete and dispatchable; this is not yet a nondiagnostic confirmation. The
10k arm still misses five jobs and remains nondispatchable. Those are two
dedicated refrigerated depot jobs and three male passenger jobs, including one
internal pickup. All have two activities; none is observed onboard work or a
transfer endpoint. Job IDs are diagnostic records, never search rules. Partial
10k distance remains unqualified, and full confirmation/control runs are pending.

## 12l: bounded unanchored internal rewiring (not selected)

This returns to flexible unanchored paths and keeps 12k's pairing/strict bridge
gate. A sparse expansion nominates up to four cross-location successors per
reached row, examines at most 64 ranked proposals per row and adds at most
128–1,024 edges globally. Warm-started trials perform one alternating
augmentation at a time, comparing only complete fitted covers with known
relaxed owner matching; at most 32 trials share one quarter of the remaining
construction time. The focused scope passed 211 tests, Clippy and source guards;
the independent source review is `REVIEW-12L.md`.

The diagnostic pilot remained full at 5k (2,428/2,428, 21.446 s), but served
4,847/4,853 at 10k (21.686 s), with zero replay violations and unchanged exact
models. The 10k proposal accepted five augmentations, reducing 307 paths/298
matched owners to 302/296; bridges then reduced this to 300/296. Lower proxy
deficit did not produce better rich coverage. This adds no measured coverage
gain over 12k and is not selected. Its source, positive graph regression and raw
failures remain retained; 12m isolates staged assignment on the 12k foundation.

## 12m: intact matching/sharing before split (no large-case gain)

Intact original paths are matched first, followed by rich-scheduled attempts
to share each failed path with an assigned route. Successful unions get fresh
immutable path IDs and route-cache entries, retaining the ability to move to
other genuine common owners. Only residual failures split into children; the
same missing-job accounting and shared deadline apply. Three new regressions
exercise a positive whole-parent recovery, failed-share rollback and movable
compound with a real accepted prefix. The focused scope passed 213 tests,
Clippy and source guards; source review is `REVIEW-12M.md`.

The diagnostic pilot served 2,428/2,428 and 4,848/4,853 in
21.413/21.571 seconds, with zero replay violations and exact model/accounting
checks passing. Intact sharing committed zero moves at both scales; later
split sharing committed 12/42 moves. Final emitted distances match 12k at both
scales. This gives useful positive synthetic behavior but no observed large-case
coverage gain; timing differences are not attributed as speed improvements.
12n returns to the 12k assignment foundation to isolate lazy pickup checks.

## 12n / 12n2: lazy selected-pair scheduling (no coverage gain)

Selected pairs are probed with the full scheduler after each nominated owner's
actual operational prefix. Up to eight diverse common owners, three rounds and
one eighth of the remaining pairing deadline are shared. A witness does not
lock its owner. Failed bounded append/return contexts ban only that nomination;
they are not mathematical infeasibility proofs. Rematching retains every whole
job, with explicit singleton nominations preventing immediate recreation by
greedy fallback. Expiry/unknown restores the original complete pairing.

Initial 12n correctly failed its new prefix regression's input validation:
the locked marker was not declared required. The test fixture was corrected;
production behavior did not change. 12n2 passed 214 focused tests, Clippy and
source guards. Independent review is `REVIEW-12N.md`.

The diagnostic pilot served 2,428/2,428 in 23.024 s and 4,848/4,853 in
24.275 s, with zero replay violations and exact model/accounting audits passing.
Both remained inside the registered 30 s inclusive limit. At 5k, two checking
rounds checked 1,110 pairs, performed 1,118 rich probes and banned one nomination.
At 10k, three rounds checked 2,239 pairs, performed 2,282 probes, banned six
nominations and retained four explicit singleton vertices. Neither phase expired.
These direct probe calls are counted separately from `Search.evaluations`;
existing candidate counts alone would omit this work. Wall/CPU capture includes it.

The 10k misses changed: the two refrigerated depot jobs remain, while three
different male jobs are missing. Repairing nomination feasibility moved the
passenger holes without eliminating them. Full 5k distance changed slightly,
but no comparison against a partial baseline qualifies as a distance win.
This adds no large-case coverage gain over 12k and is not selected for 12o.

## 12o: complete-cover-scored pair/unpair neighborhood (no gain)

The 12k foundation can unbundle a joint pickup or exchange mates between two
same-entry bundles. Nominations rotate across genuine bundle-owner signatures,
then use scarcity and route-distance pressure within each pool. At most 12
sources, 64 partner candidates, two crossings per source and 32 complete-cover
trials share one quarter of remaining construction time. Every scored cover
must contain exactly the expected future jobs and each canonical activity once;
unknown/expired scores cannot replace the baseline. Only a lower lexicographic
relaxed owner deficit, path count or closed-distance estimate can commit.
Append-only block IDs and a fresh later Assignment cache preserve ownership and
context. The focused scope passed 213 tests, Clippy and source guards; review is
`REVIEW-12O.md`.

The diagnostic pilot again served 2,428/2,428 and 4,848/4,853 jobs in
21.603/21.957 s, with zero replay violations and exact model/accounting audits
passing. Both scales tried 18 covers, accepted no exchanges/unpairs and reported
no unknown scores. The tested sparse nominations therefore supplied no lower
proxy score; this does not establish that every re-pairing or a neutral
intermediate is unhelpful. Full 10k coverage remains unmet. The next experiment
tests actual rich-scheduled activity interleavings instead of another proxy-only
change. The 12o source/tests/raw results remain retained as experimental evidence.

## 12p: whole-job event interleaving (10k still partial)

The 12k foundation now proposes different interleavings of complete per-job
activity queues, retaining the exact accepted prefix and every old activity.
Capacity-aware list scheduling uses all nominated windows to propose a sequence;
the full rich scheduler alone admits it. Endpoint affinity sums the distance to
each pending activity, so a shared depot cannot conceal a distant delivery.
Up to 16 vehicle lanes and 64 proposals share one quarter of the existing
remaining construction allocation. Accepted moves must strictly reduce the
missing set without losing any old job. No eligibility or input field changes.

The focused scope passed 213 tests, Clippy and source guards; independent source
review is `REVIEW-12P.md`. The diagnostic cold pilot served 2,428/2,428 and
4,848/4,853 jobs in 21.512/22.015 seconds inclusive, with zero replay violations
and exact model/accounting checks passing. The event repair accepted two moves
at 5k (seven to five construction misses before later ordinary repair), and no
move at 10k (11 misses before later ordinary repair leaves five). The tested
greedy interleavings do not solve the 10k residual.

An extra-budget, standalone diagnostic subsequently checked the saved 12k 10k
result, retaining all genuinely compatible owners. Its 800 single-job append
or earliest-window per-job merge probes found zero local successes: 364
capacity, 18 passenger-mixing, one ride-time and 417 combined timing/fuel/place
failures. Its 300 same-owner cohort probes likewise found zero local successes
(149 capacity, one mixing and 150 combined timing/fuel/place failures). No probe
was unknown. These are failures of bounded sequences, not infeasibility proofs;
the combined scheduler error does not identify fuel as the cause, and this
large fixture has no fuel model. The diagnostic received separate extra time,
is not a matched optimizer arm, and its output is never supplied as a cold hint.
The saved request/output binding is supplied by the original verified pilot;
the standalone result itself explicitly does not certify cold provenance.

The next isolated experiment moves the same event repair after ordinary
append/ejection repair, using the remaining original construction deadline.
Its source-only caller review is `REVIEW-12P-LATE.md`; results must be recorded
after the matched pilot completes.

The completed late pilot also served 2,428/2,428 and 4,848/4,853 in
21.521/21.609 seconds, with zero replay violations and exact residual-model and
accounting audits passing. Moving the seam alone did not improve 10k coverage.

## 12q: preserve vehicle flexibility when bundling (net one job recovered)

Saved-result analysis identifies a structural use of a scarce fleet slot: a
future chilled-food job requiring ordinary refrigeration is bundled onto a
dedicated-compartment vehicle alongside restricted work. The dedicated fleet
has 99 early depot pickups assigned while two restricted early pickups remain
missing; one of those 99 is the flexible refrigeration job. There are 100
restricted early depot pickups in the residual request. This is an observed
resource-allocation pressure, not proof that this single bundle causes every
missing job or that relocating it alone completes the fleet.

12q returns to the frozen 12k foundation and adds a generic loss of vehicle
flexibility to pickup matching. An edge loses |owners(a)| + |owners(b)| minus
twice |owners(joined)| owner options. The additive nomination objective keeps
lost continuations first, then minimizes this flexibility loss, then missing
terminal continuations and millimetre-quantized distance. Maximum matching
cardinality, genuine owner lists, rich admission, accounting and deadlines are
unchanged. This is a soft proposal preference; it imposes no new vehicle lock.
Compilation, source review and matched-budget results must qualify this trial.

The focused scope passed 212 tests, Clippy and frozen source guards. Independent
review and scoped cleanup are recorded in `REVIEW-12Q.md`. The completed
diagnostic pilot served 2,428/2,428 and 4,849/4,853 in 21.288/21.680 seconds
inclusive, with zero replay violations and exact model/accounting audits passing.
Both original restricted-cold misses are served. The remaining work consists of
three male jobs and one different ordinary refrigerated depot job. Thus the
scarcity preference improves net coverage by one on this observed 10k pilot;
it does not yet achieve the full-coverage acceptance target. Timing variation
is not claimed as a speed improvement, and partial baseline arms cannot support
a distance-win comparison. Cold requests receive no witness or warm hints.

Source-bound cross-layer checks on the same active 12q source also passed:
12 business regressions, 20 saved-ingestion/Google decoder regressions and
12 Python helper regressions. `checks/cross-layer-12q.json` binds their logs
and verifies the active core still matched the frozen 12q source after testing.
These validate their executed scope, including required work, projected fleet
rewards, strict units, traffic-overlay and weather-provenance rejection. They
do not certify later variants, live provider acquisition or production use.

## 12r: relocate whole future jobs to release scarce slots (no large-case gain)

Keep the exact 12q pickup matching and invoke a new repair after ordinary
ejection, before restoring the original construction deadline. A transaction
relocates one or two whole free jobs across at most three affected vehicles,
then adds a pending job/cohort. Genuine alternative owners outside the pending
owner set, positive-load window overlap, nominal headroom and endpoint affinity
nominate blockers and destinations. Both event orders receive adjacent trials;
single-blocker rounds cannot permanently exclude half the destination ranks.
Up to eight source lanes, four blockers, eight alternative nominations and
64 transactions remain bounded/incomplete search.

All actual fixed/custody/prefix jobs retain their owners, every old ordered
activity vector survives globally, and the missing set must shrink by exactly
the proposed additions. All affected full rich schedules, explicit conservation,
state improvement, declared-current-world transfer and deadline gates must pass
before the cloned plan can commit. Failures/expiry preserve the prior plan.
The existing original-world coupled verifier remains the final authority.
The repair shares one quarter of the remaining construction allocation and
creates no new time budget or input restriction. Earlier event-repair wrappers
remain test-only comparisons; the greedy merger and affinity helpers are reused.

The focused scope passed 220 tests, Clippy and source guards. Five new regression
groups include positive three-route cold repacking with factual custody/prefix,
capacity/corruption/expiry rollback, destination nomination, singleton-blocker
rank fairness and a genuine transfer veto after successful local scheduling.
Independent actual-source/caller review and cleanup are `REVIEW-12R.md`.
The matched diagnostic cold pilot served 2,428/2,428 and 4,849/4,853 in
21.390/21.591 seconds inclusive, with zero replay violations and exact
model/accounting audits passing. At 10k, each of the two sequential search seeds
tried 64 repack transactions, reached27 rich schedule calls, accepted none and
reported no repair-clock expiry. Many proposals therefore failed during greedy
sequence construction before rich admission. The bounded toy recovery did not
translate to larger-case coverage gain; widening budgets is not justified by
this nonexpired trace. A stronger activity-order proposal and an insertion-first
destination repair are the next distinct experiments. 10k remains partial.

## 12s: bounded activity-order beam inside repacking (no gain; not selected)

Retain 12r's caller, repacking/global conservation gates and exact 12q matcher.
Replace only its greedy event proposer with a bounded beam over per-job queues,
window choices, downstream slack and load pressure. Up to 16 labels, eight
branches, 128 events and 16,384 expansions share a per-invocation nomination cap
of 12 ms and one eighth of the then-remaining operator time. At most six canonical
beam leaves and two greedy fallback sequences receive direct native scheduling;
an accepted sequence still receives ordinary outer admission. Direct helper
probes are recorded separately from `Search.evaluations`. Both kinds of work
remain inside measured CPU/wall time. Exact bounded window traces avoid treating
a hash collision as identical history; these remain proposal labels, not complete
rich feasibility states or exhaustive dominance proofs.

The focused scope passed 222 tests, Clippy and source guards. The updated five
event tests include a native positive case where both previous greedy policies
fail and an exact-window-trace regression. Source/caller review and cleanup are
`REVIEW-12S.md`. The matched diagnostic pilot served 2,428/2,428 and 4,849/4,853
in 21.706/21.764 seconds inclusive, with zero replay violations and exact
model/accounting audits passing. The 10k repair exhausted its existing slice
after fewer transactions than 12r, without a coverage improvement. Its separately
counted native helper probes and clock events are retained in
`published/diagnostic-phase-12s.json`. The beam is not selected for 12t: a tiny
positive case does not justify a slower unsuccessful large-case search.

## 12t: preserve valid destination order before reconstruction (no gain)

Return to 12r's greedy fallback to isolate insertion-first repair. Freshly rich
schedule the retained old global order after whole moved-out jobs are removed,
then reuse `Search.on_route` for incoming jobs in at most two insertion orders.
Explicitly filter the final sequence to retained job IDs and require exact
equality with the retained old global activity vector. Per-job, actual prefix,
global owner/activity/missing-set, state-improvement and transfer guards remain.
Only if insertion fails does greedy reconstruction receive the remaining slice.
The nested half of the existing allowance is restored on every normal exit;
expired partial insertions cannot publish. No extra budget is allocated.

Every Search-attributed native attempt in a repack transaction is counted by an
evaluation delta on all exits, including failed base schedules and every bounded
insertion probe. With the greedy 12r fallback, this variant introduces no separate
beam-native count. The old upper bound of three schedule calls per transaction
does not apply to this stronger insertion search. The source includes a native
positive regression where reconstructing the old queues greedily fails, but
retaining their already valid order allows the incoming job. The focused scope
passed 221 tests, Clippy and source guards; actual-source review and cleanup are
`REVIEW-12T.md`.

The diagnostic matched pilot served 2,428/2,428 and 4,849/4,853 in
21.552/21.726 seconds inclusive, with zero replay violations and exact
model/accounting checks passing. First-seed repacking tried 64 transactions and
1,947 native schedules, accepting none without operator-clock expiry. The second
seed tried 47 transactions and 1,367 native schedules, accepting none before
operator-clock expiry. More authoritative insertion checks therefore did not
improve this measured fleet. The four missing jobs remain an unmet target.

## 12u / 12u2: paired recipient diversity (validation in progress)

Keep 12t's insertion kernel, explicit retained-global-order guard, full accounting,
native counter, deadline/caller and exact 12q matcher. Change only destination
pair nomination: expose rank pairs (0,0),(0,1),(1,0) before later diagonals,
deduplicate equivalent owner maps, and emit both ordering policies together.
Same-best recipients remain eligible when their joint load fits; distinct
recipients are also visible under the unchanged 64-transaction cap. These are
rank proposals and do not certify joint capacity, time or cargo feasibility.

The initial frozen 12u correctly failed its new physical regression's expected
distance: one crossed owner map has 20 m total distance, while the reverse map
has 22 m. The test incorrectly asserted 22 m for both. Its immutable source and
62-pass/one-fail library receipt are retained; no benchmark binary/run was
produced for that failed attempt. 12u2 changes only that test's direction-specific
expectation and reruns the complete focused scope. Production nomination is
unchanged. The new test also requires full independent replay, exact native
counts, both orderings and rejection of a jointly overloaded same-best recipient.

12u2 passed 222 focused tests, Clippy and source guards. Actual composition and
cleanup are recorded in `REVIEW-12U.md`. Its diagnostic matched pilot served
2,428/2,428 and 4,849/4,853 in 21.713/21.692 seconds inclusive, with zero replay
violations and exact model/accounting checks passing. Repacking accepted no move:
the first seed tried 64 transactions/1,812 native schedules without clock expiry;
the second tried 48/1,378 before expiry. Paired-recipient diversity adds useful
tested nominations but supplies no observed large-case coverage gain.

## 12v: owner-aware DAG path-cover construction (validation in progress)

Return to the frozen 12q constructor and solver, without later event/repair code,
to isolate a global construction change. Each DAG block gets separate outgoing
and incoming copies. Equal-endpoint location buckets form independent bipartite
matching subproblems, so a block can retain both a predecessor and successor.
The existing SSAP primitive reconstructs the exact original link cardinality in
each completed bucket. Its additive owner-loss score uses anchored singleton and
two-block path owner options, followed by a nonnegative closed-distance proxy.
This is not minimum-cost rich routing or a new eligibility restriction.

Every proposed matching must decode all selected blocks exactly once, have no
more actual paths than the baseline, and strictly decrease a fully evaluated
global relaxed path-to-vehicle Hall deficit. Unknown, malformed, expired,
overflowed or incompletely scored proposals retain the original cover atomically.
The stage shares one eighth of the existing remaining construction time and
performs no direct native schedule probes; later rich assignment and original-world
replay remain mandatory. Separate graph regressions cover an interior vertex/DAG
triangle, Hall recovery, multiple endpoint buckets/isolated vertices, expiry and
malformed edges rejected before matching. Source review precedes root-owned
compilation and matched measurements; large-case results are still pending.

12v passed 217 focused tests, Clippy and source guards. The diagnostic matched
pilot served 2,428/2,428 and 4,849/4,853 in 22.634/21.565 seconds inclusive, with
zero replay violations and exact original-model/accounting checks passing.
The optional flows completed without expiry in 13/41 ms. At 5k, both covers had
152 paths and 149 matched owners; at 10k, both had 307 paths and 298 matched
owners. The completed flows retained 1,165/2,313 target links across 809/971
endpoint buckets. Neither alternative decreased the relaxed deficiency, so the
original cover remained. This is no coverage gain and does not establish a
speed improvement. Four required 10k jobs remain missing.

## 12w: actual-distance owner scoring before pickup pairing

Return to exact 12q and change only pickup-pair owner-option scoring. Compute
the existing operational anchors from the initial routes; cache singleton
projected owner sets using prefix distance, actual activity tail, block path,
return distance and existing future-stop proxy. Rank joins by explicit child
set differences against the joined projection. Genuine owner sets remain
untouched. Explicit differences avoid negative loss when a directed nonmetric
matrix gives a joined path an owner absent from both singleton projections.
All fixed-cardinality SSAP mechanics, priorities, deadlines, later rich admission
and original-world replay remain unchanged. Four source regressions exercise
short/long owner competition, actual-prefix distance, nonmetric option gains,
and expiry with full accounting. Native validation and matched results pending.

12w passed 216 focused tests, Clippy and source guards. Its matched pilot
regressed to 2,414/2,428 and 4,843/4,853 in 21.546/21.603 seconds inclusive.
Original-world replay found zero physical violations and the exact original
model/accounting audits passed. Partial coverage is nondispatchable. Root rejected
this variant and restored the immutable 12q core as the next experiment's base.
The source and binary remain archived for reproduction. Actual-distance scoring
alone is therefore not a demonstrated fix; replacing genuine owner-option loss
also changes sparse nominations and sacrifices useful specialization pressure.
That explanation is a source-based hypothesis rather than a proven attribution
of every changed job assignment.

## 12x: bounded native-column exact-cover repair

Keep the 12q constructor, pickup matcher and all original inputs. Before ALNS,
use the existing absolute `rich_until` interval for an optional coverage phase.
Nominate up to eight routes, closing over genuine alternative owners of flexible
old work even when those recipients cannot serve a pending root. Every old job
on each admitted route is retained in a complete at-most-120-job universe.
Original columns remain; changed columns are generated only by existing rich
scheduling and whole-job insertion. A restricted exact-cover search selects
one column per owner and every old obligation exactly once, adding at least one
previously missing job. Independent whole-fleet activity/owner accounting,
prefix/custody preservation, declared-transfer checks, `State::compare` and the
final absolute phase clock gate all precede atomic publication.

The source-only v1 proposal nested direct-original-base insertions and second
insertions before removal contexts. Both root and the author identified a
call-cap starvation path that could hide the intended cycles. V1 is retained
without native measurement. V2 interleaves first insertions across owners and
removal contexts, and queues second insertions into a later fair wave. It retains
the same 96 insertion calls, 8,192 native probes, 192 columns and 100,000 cover
nodes. Six source regression groups include a full native eight-owner cyclic
witness under incoming-candidate pressure. The existing total optimizer/CPU and
pipeline budgets remain unchanged; the phase consumes time otherwise available
to ALNS. Native validation and matched results are pending.

12x passed 218 focused tests, Clippy and source guards. Its diagnostic matched
pilot served 2,428/2,428 and 4,849/4,853 in 21.310/21.760 seconds inclusive,
with zero physical replay violations and exact model/accounting audits passing.
Both 10k column phases generated 99 columns over eight owners and 120 jobs,
using 95 insertions (64 first and 31 second) and 1,647 native schedules. The
master visited 98 nodes and found no complete cover. Neither phase expired;
nomination/generation caps remained incomplete, explicitly marked truncated.
This is no coverage gain, and the node count does not support a claim that
the 100,000-node selection cap blocked recovery. Root retained 12q as the base
for a separate pending-centric nomination experiment.

## 12y: pending-centric endpoint and loaded-interval ruin

Use exact 12q backbone/matcher and replace only the solver's nomination helpers,
`nearby_routes` and existing pending-related destroy branch. Every pending
activity and permitted place contributes endpoint affinity; common depot
pickups cannot erase the drop endpoint. Actual emitted load intervals rank
old work occupying the pending job's possible loaded interval. Genuine blocker
receivers outside the pending owner's set contribute flexibility, allowing a
female-only vehicle to receive work that frees a shared bus for male work,
without changing eligibility or forcing that assignment. Existing nearby
callers, including ejection, receive the changed shortlist; transaction and
insertion authorities remain unchanged.

An explicit factual mask retains onboard/carry/prefix whole jobs even when a
caller supplied incomplete frozen bits. Expired or failed pending ruins retain
the whole original state. Construction, other destroy operators, original caps,
deadlines and rich scheduling stay unchanged. Five regression groups exercise
nonfirst-place/full-drop geometry, actual loaded overlap and a verified
gender-receiver recovery, factual work, expiry and failed-removal rollback.
Independent source review and root-owned native validation precede measurement.

12y passed 217 focused tests, Clippy and source guards. Its matched diagnostic
pilot retained 2,428/2,428 and 4,849/4,853 in 21.486/21.826 seconds inclusive,
with zero physical replay violations and exact original-model/accounting audits
passing. Better endpoint/load nomination therefore has no demonstrated coverage
gain on this pilot. The candidate remains distinct from subsequent experiments.

## 12z: missing-root insertion before ordinary recreation

Keep 12y's nomination changes and try a bounded original backlog first on the
already ruined candidate, before existing focused regret repair. This targets a
different mechanism: refilling cheap or high-priority old blockers can recreate
the same occupied slots before the missing root is tried. The new helper uses
only existing `proposal`/`on_route`, leaves all displaced old work explicitly
unassigned, keeps existing priority/coverage acceptance and original-world
replay, and introduces no new clock, CPU or worker allocation. Intermediate
root counts are not final coverage. Two source regression groups compare actual
ordinary versus pending-first recreation and check failed/expired accounting.
Source audit, native validation and matched results are pending.

12z passed 219 focused tests, Clippy and source guards. Its matched diagnostic
pilot retained 2,428/2,428 and 4,849/4,853 in 21.591/21.579 seconds inclusive,
with zero physical replay violations and exact model/accounting audits passing.
Both 10k seeds reported zero original pending roots inserted before recreation.
The local positive regression therefore did not translate into a large-case
recovery. The unchanged roulette operator choice was not logged, so this run
does not establish whether its pending-related ruin branch was chosen.

## 12z2: explicitly exercise pending-related ruin near completion

Retain all 12z code and caps. On even ALNS iterations with one to eight missing
jobs, select the existing pending-related ruin operator explicitly; odd iterations
retain the original weighted choice. The original roulette draw still occurs,
and reward attribution follows the actually selected operator. This adds no new
ruin size, worker, scheduling API, time slice or acceptance exception. The trace
now records the actual operator and forced-selection flag alongside intermediate
root counts. Existing physical tests and source guards are rerun before matched
measurement. This is a search policy experiment, not a constraint relaxation.

12z2 passed 219 focused tests, Clippy and source guards. Its matched diagnostic
pilot retained 2,428/2,428 and 4,849/4,853 in 21.432/21.405 seconds inclusive,
with zero physical replay violations and exact model/accounting audits passing.
The actual targeted operator ran and inserted one previously missing root before
ordinary recreation in each 10k seed. Final coverage did not improve: displaced
old obligations could not all be restored. Intermediate root insertion therefore
must not be reported as a recovered required job. The older 12q coverage floor
remains the best established result.

## 13a: conflict-cohort and extracted-job native columns

Use exact 12q construction/matcher and the existing isolated 12x solver seam.
Replace only its column module with frozen v3. Alongside ordinary one/two-job
removal bases, nominate bounded whole conflict cohorts from actual old loaded
intervals and incoming window envelopes. Reuse canonical cargo occupancy and
passenger-group rules; capacity peak summaries remain nomination only. Keep
three-to-eight-job cohorts whole, follow each member's genuine receivers and
never truncate old obligations to fit the eight-owner/120-job universe.

Explicit validated extraction metadata also permits a free whole job to return
to its original owner at a different future position. Other retained events
keep their global order; every old per-job activity vector, factual owner and
accepted prefix remains exact. This removes an unnecessary search restriction,
not a hard input constraint. Every generated column still passes native rich
scheduling, and the master/publication still require complete original-job
closure, declared transfers, objective comparison and the absolute clock.

The 96 insertion, 8,192 native, 192-column and 100,000-node caps are unchanged.
New bounded diagnostics describe root/owner/removal/incoming/job-set signatures,
not seedable event routes. Nine source regression groups include full master
recovery after three simultaneous blockers under four canonical policies,
oversized/fixed/expired cohorts and same-owner resequencing where direct
old-order insertion fails. Native validation and matched results are pending.

13a subsequently passed 221 focused tests, Clippy and frozen-source guards.
Its matched diagnostic pilot retained 2,428/2,428 and 4,849/4,853 required jobs
in 21.409/22.706 seconds inclusive. Original replay found zero violations and
the exact model/accounting audit passed. It did not improve coverage. In the
first 10k column phase 109 columns were generated, but the master visited zero
nodes because the phase clock had expired after detailed diagnostics. Formatting
JSON values directly to file-backed stderr produced many small writes. This
is an observability bottleneck, not evidence that the generated pool contains
a complete cover. The empty vehicle was present in that phase's eight-owner
neighborhood; an earlier inference that it was omitted was incorrect.

## 13a2: buffer diagnostics before assessing column selection

Keep 13a's complete model, input bytes, nomination/generation/master budgets,
placement and absolute clocks. Serialize each diagnostic record to one owned
String before writing it, including the final stats record. JSON fields and
logging locations remain unchanged, and serialization/output still consume the
same phase budget. The source-only independent review passed; 221 focused tests,
Clippy, source guards and the frozen release build passed. Matched results are
pending. No coverage benefit follows from passing those checks alone.

13a2's matched diagnostic pilot retained 2,428/2,428 and 4,849/4,853 in
21.384/21.543 seconds inclusive. Exact model/accounting audits passed and both
original replays reported zero violations. Both 10k column phases ran without
expiry: each generated 87 columns over seven owners/120 jobs, made 96 first
insertion calls and zero second calls, used 2,106 native probes, and visited 88
master nodes without a complete cover. No generated column contained a missing
root; the empty owner's sole column was its original empty route. Buffering
made the earlier selection-time bottleneck avoidable, but did not repair route
generation. More DFS nodes or greater incoming depth alone cannot explain or
resolve this particular observed zero-root-column pool.

## 13b: fair incoming depth through four jobs

Replace only the oracle-column module with independently reviewed buffered v4.
Up to four incoming jobs may be explored through fair owner/context/depth
queues, under the same 96 insertion, 8,192 native-probe, 192-column,
100,000-master-node caps and absolute phase clock. All prior v3 gates remain.
Source tests include a full three-blocker closure, and a separate depth-four
generated-column witness; the latter does not establish master discovery.
Native validation and matched measurement are pending. In particular, deeper
queues cannot help an instance where no first incoming insertion succeeds.

13b passed 224 focused tests, Clippy and source guards. Its matched diagnostic
pilot retained 2,428/2,428 and 4,849/4,853 in 21.641/21.507 seconds inclusive,
with original replay violations zero and exact model/accounting audits passing.
Both 10k column phases repeated the 13a2 pool signatures: 87 columns, 96 first
calls, zero deeper calls, 2,106 native probes, 88 master nodes, no complete
cover and no phase expiry. The increased depth was never exercised there.

## 13c / 13c2: exact small conflict cohorts

V5 admits complete nonempty one/two-job temporal conflict cohorts as well as
the previous three-to-eight-job sets, under the existing four-set cap. It
canonicalizes/deduplicates equivalent removal sets before native generation.
A physical regression places two actually loaded cargo blockers behind four
broad-window flexible decoys; full generation/master/replay recovers all work.

13c failed the existing eight-owner generated-column witness (65 library tests
passed, one failed). No release binary or benchmark was accepted. Small-cohort
tags promoted same-owner jobs ahead of foreign obligations in the bounded
incoming list. Preserve that failed freeze and log. The isolated v5b/13c2
correction gives the cohort tag only to foreign obligations. Same-owner
reinsertion remains eligible; all hard constraints, caps, clocks and other
ordering ties stay unchanged. Native validation and matched results are
recorded separately rather than treating source review as passing execution.

13c2 passed 225 focused tests, Clippy and source guards. Its matched diagnostic
pilot retained 2,428/2,428 and 4,849/4,853 in 21.454/21.743 seconds inclusive,
with zero original replay violations and passing exact model/accounting audits.
The small cohorts increased each 10k pool to 90 columns, but still used 96 first
calls, no deeper calls and 2,112 native probes; 91 master nodes found no cover,
without expiry. The eight-owner regression correction is necessary, but the
large-case coverage result is unchanged.

## 13d: preserve removal-base trigger associations

V6 keeps each examined conflict cohort's triggering incoming jobs and uses a
stable permutation of the same top-eight incoming list for that removal base.
This addresses the dropped association between the job that nominated removal
and the job tried first on the resulting native base. Duplicate examined
cohorts retain the union of observed triggers; the existing four-group early
return still limits examination. No candidates, calls, native/column/master
caps, physical predicates or deadlines are added. A physical first-probe
counterexample and complete old-job closure admission are written separately
from full generator/discovery claims. Native validation and matched results
remain pending.

13d passed 226 focused tests, Clippy and frozen-source guards. Its matched
diagnostic pilot retained 2,428/2,428 and 4,849/4,853 in 21.444/21.548 seconds
inclusive, with zero original replay violations and passing exact model and
accounting audits. Both 10k phases generated 115 columns over eight owners,
used 96 insertions split by incoming depth as 64/20/8/4, used 1,814 native
probes and visited 666 master nodes without a complete cover or expiry. Unlike
13c2, the deeper queues now ran. However no generated column contained a
missing root; coverage is unchanged. Correcting trigger provenance improves
the tested search allocation, not the required large-case recovery.

## 13e: native whole-job component reconstruction

Replace the column module/seam with an isolated exact-12q carrier and a bounded
component reconstruction module. Select up to four genuine owners, include all
their movable old work (up to 32 jobs), retain every fixed whole job on its
actual owner and richly schedule those fixed-only bases. Insert a missing root
first, then reconstruct old whole jobs through the existing native insertion
oracle. Up to four limited-discrepancy labels may change old job/receiver
choices; all partial labels are internal. This can change global interjob order
that earlier incumbent-order insertion preserved.

The invocation shares its initial 96 insertion/8,192 native-probe engineering
caps across components, roots and successful improvements. It keeps the same
absolute rich_until and worker clocks, one CPU and one worker. These internal
caps can later be tuned within the same external time/CPU budget; they are not
physical request constraints. Complete-owner closure exclusions are reported,
never silently trimmed. Native validation and matched measurement are pending.

13e passed 220 focused tests, Clippy, frozen-source guards and release build.
Its matched diagnostic pilot retained 2,428/2,428 and 4,849/4,853 in
21.457/21.572 seconds inclusive, with zero original replay violations and
passing exact model/accounting audits. Both 10k phases attempted four
components, reaching four owners/32 movable old jobs; each used 16 base probes,
79 insertion calls and 518 native probes. Five internal root insertions and
16 started labels produced zero complete old-job reconstructions, without
clock expiry. None was published. Native root insertion is an intermediate
milestone only; it is not a recovered required job.

Nomination reported 1,337 rejected complete-owner options, with largest
considered closure 54 jobs. These are options, not distinct rejected vehicles.
Source inspection confirms eager expansion fills toward four owners before
trying a smaller native component. The next isolated version will retain
root/primary attempt progress across successes and expand whole-owner closure
only after a live old-obligation reconstruction failure. The internal cap is
an explicit search limitation; the evidence is not an infeasibility proof.

The same13e active source also passed 12 fleet-business, 20 live-ingestion and
12 Python regressions. `checks/cross-layer-13e.json` binds the logs and confirms
the core exactly matches the frozen source after those checks. Integration
source hashes were recorded after execution, not claimed as a separate prior
freeze. This is current13e regression evidence, not certification of later
variants, all wider fleet requirements, provider truth or production behavior.

## 13f: lazy native closure and persistent attempts

The isolated component v2 starts with one primary owner's complete inventory.
It adds one complete receiver only after an actual live old-obligation rebuild
failure, rather than filling four owners before any native test. Clock,
engineering-cap and shape failures cannot masquerade as physical old-job
failures. Reused fixed/root contexts contain unchanged whole jobs under the
same model and owner rows; enlarged closure discards old rollout queues and
recomputes free-job bit indices.

A persistent root/primary attempt ledger survives successful improvements.
Unvisited roots receive attempts before earlier failed primary choices repeat.
Protected/scarcity/priority nomination and explicit skip of zero-eligible or
factual pending jobs preserve accounting; skipped jobs stay unassigned. Up to
32 buffered trace records expose failed obligations and bounded outcomes,
inside the unchanged phase clock. Eleven source groups retain earlier physical
cases and add automatic starvation, irrelevant-occupied-owner and priority
counterexamples. Focused native tests, Clippy, source guards and release build
passed. The internal96/8192/32/4 bounds and original external budgets remain.
Matched coverage and original replay results are pending.

13f passed223 focused tests. Its matched diagnostic pilot retained2,428/2,428
and4,849/4,853 in21.297/21.721 seconds inclusive, with zero original replay
violations and exact model/accounting audits passing. Both10k phases used81
API calls/531 native probes without clock expiry, with all four missing roots
attempted. Five root insertions and23 started labels still completed no old-job
closure. Eight lazy growth steps and1,792 rejected complete-owner options
(largest considered closure53) were recorded. Later roots hit shared call
reservation/cap exits; these are engineering search stops. `native_old_failure`
means a live bounded `on_route` failure, possibly after an exact safe pre-screen;
it does not prove a native schedule ran or mathematical infeasibility.

## 13g / 13g2 / 13g3: larger internal limits, same external budget

Keep exactv2 production logic except three engineering constants: complete
movable closure32->60 jobs, root/primary attempts4->16, insertion calls96->384.
The u64 remaining mask supports60 jobs. Native-probe cap8192, four owners,
label/discrepancy bounds, immutable problem, absolute rich/worker deadlines,
configured20,000ms optimizer,30,000ms pipeline, pinned CPU4 and one worker stay
unchanged. This changes API-call allowance inside the same time allocation;
it must not be described as an equal-API-call comparison.

13g failed one cap-specific fixture assertion (63 library tests passed): the
first pass correctly attempted0/1/2/3 and served the three feasible roots, then
the larger attempt allowance retried the sole impossible root0.13g2 corrected
the total-sequence assertion but failed the second old next-primary==1
expectation with13 observed attempts. Preserve both failed freezes/logs.13g3
requires the fair first-four prefix, only impossible-root retries afterward,
total<=the configured cap and a next-primary cursor equal to actual attempted
frequency. All physical recovery/output, public verification, counter and
publication assertions remain. The production algorithm is identical across
these three limits freezes.13g3 passed223 focused tests, Clippy, source guards
and release build; its matched measurement is pending.

13g3 retained2,428/2,428 and4,849/4,853 in21.419/21.544 seconds inclusive,
with zero original replay violations and passing exact model/accounting audits.
Both10k phases used374 insertion calls/2,906 native probes,35 expansions,
99 started labels and20 internal root insertions, without expiry. The larger
closure cap removed the prior complete-owner exclusions (zero reported), but
no complete old-job reconstruction was found. Seven cap/reservation stops
remain. Extra allowance alone did not recover a required job; partial route
distance is not compared as a coverage-qualified quality improvement.

## 13h: policy-aware primary nomination with lazy reconstruction

Combine the reviewed canonical cargo/passenger pressure helper with limits_v3.
Primary rank compares soft unknown/fixed-conflict/movable-conflict pressure,
then retains the original affinity/free-count/id ties. All genuine candidates
inside the unchanged engineering inventory bound remain available; unknown
pressure does not become a physical rejection. Actual incumbent load intervals
and a broad compatible root activity-window hull provide nomination evidence;
the hull can overcount alternative windows and movable timing. Cargo class
rules reuse canonical Occupancy, passenger rules reuse passenger_group/seats.
No new scheduler or hard policy is introduced.

The lazy growth/native reconstruction/admission/deadline body equals limits_v3.
Fifteen source groups retain all eleven limits cases and add physical
first-primary/passenger/cargo, sequential reuse, hull false-positive and
unsupported-inventory tests. Independent source review,227 focused native
tests, Clippy, source guards and release build passed. Matched results remain
pending. This is an explicitly measured composition, not a standalone runtime
ablation of the earlier policy-only v1 source.
