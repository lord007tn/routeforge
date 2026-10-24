# Why cold rich construction traveled too far

Investigation date: 2026-10-19; source review updated 2026-10-20. Scope: the
streaming constructor introduced for rich fleet coverage and its subsequent
marginal-cost correction. This is a source-based
diagnosis backed by preserved results, not a claim that the correction wins on
every workload. Mathematics and restrictions are recorded in
[MATHEMATICS.md](MATHEMATICS.md).

## Saved evidence

The preserved
`full-5000-attempt02/run/summary.json` (`../../results/fleet-operations-2026-10-19/full-5000-attempt02/run/summary.json`)
contains the following earlier complete results:

| Revision | Jobs served, each arm | Routes, each arm | Warm distance, m | Cold distance, m | Cold / warm | Warm full wall, s | Cold full wall, s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2 | 2,525 | 150 | 13,752,100 | 36,914,040 | 2.684 | 21.168 | 20.943 |
| 3 | 2,550 | 150 | 14,305,480 | 36,218,310 | 2.532 | 21.026 | 21.013 |

Both arms' saved replay reports zero violations at both revisions. The summary
declares one worker, CPU affinity 4, a 20,000ms backend budget and 30,000ms full
budget. These are observations from this saved case; they are not population
averages, multi-seed confidence intervals or competitor comparisons.

The workload uses published Loggi road distances with 1,001 road nodes and 1,000
unique customer locations. Its 5,000 initial activity visits include repeated
orders. Fleet definitions, service, baseline speed, event forecasts and observed
execution checkpoints are synthetic. The warm arm receives prior future route
order; both arms preserve the same actual observations and constraints. The
initial warm witness uses a public reference route order, so it is not a cold
optimization result. See the
[operational workload description](../fleet-operations-2026-10-19/README.md) and
initial saved metrics (`../../results/fleet-operations-2026-10-19/full-5000-attempt02/run/initial-metrics.json`).

Route-level inspection of the saved revision-2
cold result (`../../results/fleet-operations-2026-10-19/full-5000-attempt02/run/revision-2/cold/result.json`)
and warm result (`../../results/fleet-operations-2026-10-19/full-5000-attempt02/run/revision-2/warm/result.json`)
found:

| Arm | Route | Distance, m | Activity stops | Depot pickups after an earlier drop |
| --- | --- | ---: | ---: | ---: |
| Cold | vehicle-149 | 375,340 | 14 | 5 |
| Cold | vehicle-9 | 336,280 | 52 | 0 |
| Cold | vehicle-135 | 310,520 | 52 | 0 |
| Warm | vehicle-102 | 198,300 | 32 | 0 |
| Warm | vehicle-106 | 168,080 | 32 | 0 |
| Warm | vehicle-104 | 165,710 | 32 | 0 |

Across all routes, these post-drop depot pickups numbered 11 cold versus 2 warm.
Repeated depot trips were one avoidable cost, but they do not explain every long
route. Long cold tours without such returns support the broader diagnosis of
geographically dispersed assignments. Equal route counts rule out simply
activating more vehicles as the explanation for this particular distance gap.
This is descriptive evidence, not a causal ablation isolating each code change.

## Source-level mechanism

The earlier `append_construct` ranked eligible owners using approximately

    old tail completion time + baseline time to the new candidate location.

Route length and owner index broke ties. It then accepted the first fully
scheduled sequence on the first feasible owner. That was useful for rapid
coverage, but it balanced clocks rather than minimizing the configured marginal
route objective. A vehicle with an early clock could receive another distant
customer even when another route already passed the same customer on its return.

A second defect amplified the effect: the cheap coalescing rank assumed that a
new depot pickup could join all old depot pickups. Saturated capacity, incompatible
cargo or an accepted prefix could make that coalescing candidate illegal. The
same owner's expensive whole-block append could nevertheless succeed and was
accepted immediately, before trying another owner's cheaper feasible coalescing.
The scheduler correctly rejected invalid load/mixing/timing; the defect was in
which valid candidate was chosen next.

The rich insertion fallback and ALNS retain broad neighborhoods, but cannot be
expected to rebuild thousands of poor assignments within the remaining budget.
The saved revision-2 runs recorded eight iterations per arm and about 92k cold
versus 98k warm candidate evaluations. Iteration count alone therefore does not
establish comparable search quality or repair the construction objective.

## Small counterexample behind the correction

There are two trucks with old depot-return routes on a line:

- Near truck: depot 0 to customer 10 and back; capacity one, its original job
  consumes one unit when loaded.
- Far truck: depot 0 to customer 100 and back; capacity two, one original unit.
- New job: pick up one unit at depot 0 and deliver at customer 11.

The earlier clock ranking prefers the near truck. Coalescing exceeds its
capacity, but returning to the depot after its original drop and then serving
the new job is legal. It adds 22 distance units. The far truck can instead load
both units initially and deliver the new one on its existing return, adding zero
distance. Total fleet distance is 242 versus 220. No constraint waiver or changed
capacity is necessary to obtain the cheaper result.

A related food/chemical counterexample makes cheap coalescing fail because of
mixing rather than capacity. Another owner offers a legal two-unit-distance
increment instead of an expensive 22-unit append. A time-only directed-matrix
counterexample makes a one-metre alternative take 100 seconds while a ten-metre
alternative takes one second. These are explicit regression fixtures, not real
deliveries or benchmark results.

## Implemented correction

`coverage_route` caches the actual last activity and time. Its private pair index
caches actual activity locations, departure times, load boundaries and
location-to-adjacent-gap lists. An interval capacity screen tests the added
quantity against every capacity dimension while the new cargo is onboard. It
never replaces cargo, passenger, driver, fuel, exposure, place or time feasibility
checks.

`coverage_delta` replaces absolute completion-time ranking with incremental
distance, baseline elapsed/service, approximate fuel and activation weights.
Alternative places use the declared weighted local estimate, not distance alone.
In marginal-cost construction, every owner ranks by the minimum of its
constructed append/coalescing estimates, and its sequences are tried in their own
estimate order. Absolute finish includes the old route's existing clock; marginal
insertion subtracts the old route objective. An earlier finish can help tight
appointments, but it does not by itself mean less added distance or cost.

For general simple pairs, cheap window/location hints nominate up to four owners
by estimated cost and four by temporal proximity before full pair planning refines
the final shortlist to at most four, retaining an eligible empty owner within
that limit. The depot shortcut can retain an extra empty owner separately.
Marginal construction retains the best actual scheduled delta among the
candidates it evaluates. The 10% estimate screen is explicitly
heuristic. A restricted distance-only shortcut avoids unnecessary owner schedules
only when the corresponding bound argument applies; it does not assert metricity of an
arbitrary road matrix.

The whole job remains atomic and precedence-valid. Coalescing cannot insert
inside accepted prefixes. Existing onboard/frozen work is retained. Failed
appends remain pending for broader insertion repair. Cooperative expiry checks
cover owner, activity and alternative-place scans. Earliest-finish construction
accepts the first feasible sequence under its different owner ranking; it is
deliberate temporal diversity rather than a marginal-cost claim.

The 07 allocation source reserves half the append budget for that temporal
attempt only when at least 10% of jobs have a narrow activity: every alternative
place of that activity must have summed window lengths below half the shortest
eligible vehicle shift. Overlapping windows are conservatively summed. Broad
fleets keep the original marginal append allocation. Ordinary rich repair uses
at most two thirds of its remaining construction allocation, preserving the last
third for ejection under the same construction deadline.

The 08 source distinguishes a clean partial constructor return from timeout.
After timeout, earliest-finish construction continues from the current partial
state so its reserve is not spent rebuilding already assigned work. A clean
partial pass retains the independent restart from the same operational initial
state needed for the small temporal ownership trap. The solver keeps the
lexicographically better state without a fresh budget. Focused large-instance
repair retains its active neighborhood and frozen custody work; other required
future backlog is deferred unchanged and remains explicitly unassigned, rather
than being silently dropped or retried globally on every local move. The retained
07/08/09 pilots and their regressions are recorded separately in the ledger. The
completed 10b matched comparison is linked below; these source choices still do
not guarantee coverage.

The transfer coordinator distinguishes fixed rendezvous inputs from a time-search
problem. For supported transfers whose positive handling and single exact endpoint
windows fix the same rendezvous time, the initial uncoupled search receives up to
three quarters of the original budget with at most one ownership retry. General
rendezvous inputs retain quarter-budget initial search and up to four attempts.
All attempts share the original deadline, retain any independently verified
current-world incumbent, and require final original coupled-world verification.

## Structural coverage limitation and extension

The original streaming candidate could split a pickup/drop pair only when its
pickup was at the vehicle start. Suppose two parcels share a warehouse pickup
with a short morning appointment and have deliveries a long drive away. Once the
first route contains pickup_1,delivery_1, ordinary append can only produce
pickup_1,delivery_1,pickup_2,delivery_2. The second warehouse visit misses its
appointment. The feasible pickup_1,pickup_2,delivery_1,delivery_2 order is absent
from streaming construction, leaving the expensive broader repair to discover
it. This is a missing construction pattern, not a capacity or time-window waiver.

The first extension indexed matching actual pickup locations anywhere along the
route and inserted the new pickup adjacent to a matching run before appending
its drop. This still omitted two useful patterns: a pickup after an existing
unload, and a new delivery before the old tail's later appointment. The current
bounded pair index therefore matches any actual activity location and chooses
pickup and delivery gaps independently, preserving precedence and the whole old
activity order. Detailed mode combines a cheapest gap with a distinct temporal
choice for each declared window, at both pickup and subsequent delivery. The
coarse large-backlog mode described below retains two choices per activity and
can omit such a later appointment. No gap may be inside
an accepted prefix. The old visit time is a heuristic hint rather than a temporal
rejection rule. Full scheduling still checks the altered route's service times,
lifetime, custody, driver and mixing constraints.

Focused regressions require both shared nondepot pickups to precede the distant
drops, and require a second vehicle when capacity or incompatible cargo prevents
sharing. Separate repair regressions cover a new pickup that must precede the
old pickup's service and rejection of insertion inside an accepted prefix.
Further pair regressions require unloading before a new pickup and completing
its short delivery before a later appointment. A later unrelated refill reaches
full capacity only after that short delivery; this distinguishes a correct
onboard-interval bound from an overly strict suffix bound. These are synthetic
fixtures. Their passes do not establish workload-wide coverage.

Owner nomination is also bounded. `owner_hint` samples window boundaries and
nearby matching-location gaps instead of fully planning every owner's pair.
Its activity-wise cost and timing hints ignore pair coupling, so they are neither
feasibility checks nor certified lower bounds. Cost and temporal nominations are
combined before the refined shortlist is chosen. If no initial owner succeeds,
the failure-only fallback can reach generic owners omitted by either nomination
or refinement, under the same deadline. For a job with more than two activities,
a shortlisted owner's failed whole-block append also enables bounded interior
block positions selected by geometry, endpoints and first-activity window times.
The job stays on one owner with its precedence-valid block order; the full
scheduler still rejects any lock or operational violation.

The final 10b source adapts general pair detail to unresolved work: earlier
failures plus the current and untried jobs. At or below the configured
`max(candidate_vehicles,1) * max(regret_batch,1)` threshold it retains per-window
gap diversity and all untried generic fallback owners under the same deadline.
Above it, it keeps at most two gap choices per activity and tries at most four
extra generic fallback owners after initial failure. Earlier misses stay counted,
so reaching the end of a large failed pass does not falsely appear to be a small
remaining batch. The broad-depot path is unchanged. The completed 10b comparison
measures the combined implementation, not the isolated effect of this allocation
policy; see the [results](RESULTS-2026-10-20.md).

## Guarded depot neighborhood

Broad-window depot pairs need not build the general gap index for every owner.
The current shortcut applies per vehicle only to a remaining pickup/delivery
pair with one place per activity and zero initial job load, whose pickup is at
that vehicle's current start and for which each activity has a window spanning
the full vehicle shift.
It keeps the leading depot pickups together and appends the new delivery. The
cached boundary must follow at least one leading start-location pickup, precede
some later activity, match emitted activity visits to old stops, and lie outside
the accepted prefix. A multidimensional suffix-load screen must also pass.

On an empty route there is only one pair ordering. On a nonempty route without a
usable cached boundary, the initial shortcut offers whole-block append alone.
If no initial owner accepts the job, a separate rescue ranks eligible occupied
wide-depot owners by their existing cheap estimate, then can reach untried generic
owners and empty-owner fallbacks. It builds any missing pair index only when
reached, tries bounded interior-gap plans and ordinary append under the same
deadline and full scheduler, and stops at the first feasible result.
This is a failure-only coverage fallback; it does not compare every feasible
insertion for minimum cost and does not run after a fast owner succeeds.

Simple pairs with narrower customer windows or nondepot pickups use the bounded
general gap index during initial ranking. All proposed sequences still require
the full scheduler; broad windows do not remove ride, exposure, driver, fuel,
mixing or route limits. Cache construction, rescue scans and full scheduling
retain their actual costs, so the small initial candidate set is not a
constant-time claim for the full pipeline.

Matrix validation requires every distance and duration diagonal to exist and
equal zero. A positive or missing diagonal is invalid input, rather than an
accepted case with a disabled shortcut. This matches the scheduler's zero
distance/time for an admitted same-node leg and keeps baseline edge arithmetic
consistent with physical replay. The redundant solver-side diagonal scan has
been removed; the exact-distance early exit still has its separate objective,
fuel, handover and single-place restrictions. General rich ranking remains
heuristic.

## Pickup waiting and bounded scheduling

Owner choice and activity order are not the only causes of incomplete coverage.
A pickup may need to wait before loading so that a later delivery satisfies a
ride-time or cargo-lifetime limit. The scheduler now generates a separate pickup
service-start floor from each compatible delivery place and unloading window for
supported two-activity jobs. It also intersects those windows with declared driver
work intervals, including potential later handover drivers, to suggest later
loading when a broad customer window straddles a break. The actual driver and
handover path still require normal scheduling admission. It uses those floors both for initial departure
candidates and for pickup service branches later along a route. Keeping only the
first unloading window can miss a later valid appointment when the first is
unreachable under the driver calendar. These branches preserve declared windows,
ride limits and exposure limits; their derivation is in [MATHEMATICS.md](MATHEMATICS.md).

The scheduler still retains a bounded set of labels, ranked by prefix cost, time
and fuel. When pruning a beam with spare replacement capacity, it can reserve one
label with the latest minimum absolute expiry. Earlier 06b behavior considered
active ride-limited jobs only. The 08 source also includes each
positively loaded FIFO cargo batch's `loaded_at + max_time`, using the minimum
across active cargo and ride clocks. The best-score label and any fuel-rich
reservation keep priority, and the beam size is unchanged. This is not a
remaining-slack rank or exact dominance. Pickup-floor suggestions are also
computed once per activity place and reused across labels; each label still
passes its own arrival, driver, fuel, custody and exposure admission checks.
The separate ledger owns the measured pilot outcomes; this source description
does not isolate the causal effect of each mechanism. A useful
later-loading label can still be pruned before
its benefit becomes visible at delivery. A refusal such as `ride_time` or `no retained schedule` therefore
describes the bounded search outcome; it is not a certificate that the route
order, residual problem or workload is mathematically infeasible. An untimed
witness with more scheduling labels is separate feasibility evidence only when
its saved visits replay under the untouched original problem. Its order is never
fed to a cold optimizer.

The 09 ejection extension tries two whole-job blockers only after single-blocker
passes fail. At depth two, six nonfrozen blockers give at most fifteen pairs per
candidate vehicle. The target and both displaced jobs must be scheduled before
committing; failed or expired attempts atomically restore touched routes and
unassigned accounting. While reinserting the second blocker, the first cannot
be evicted again to conceal incomplete restoration. Frozen custody/prefix work
and the original deadline remain protected. This is a bounded engineering
neighborhood, not an unrestricted ejection or novelty claim.

## Proof review correction

Writing the restricted shortcut argument exposed an additional nonmetric corner
case. A feasible direct coalescing edge can cost 100 while returning through the
depot costs 1+1. Stopping after coalescing would then hide a cheaper append, even
on the same owner. The correction uses the minimum of both estimates for owner
ranking and sorts the actual alternatives. The focused directed nonmetric
regression expects a complete four-unit route instead of a 102-unit coalesced
route. This is a local correctness-of-ranking example, not a new routing theorem.

## Claims and remaining limits

The code changes require matched saved results to establish their actual effects.
The dated validation ledger owns subsequent measurements; this document does not
report a fresh run. The saved 04c summary log (`../../results/fleet-quality-2026-10-19/checks/summarize-04c.log`)
records complete coverage for the 200-activity mixed cold case, while that
historical snapshot's original 5k road cold and larger mixed cold outputs were partial. Their shorter
partial-route distances do not qualify as distance wins. This preserves the
distinction between a local construction/scheduling repair and complete generic
search at larger scale. These notes must not be read as
proof of global optimality, a complete feasible-discovery guarantee or superiority
over FILO2, HGS, PyVRP or another solver.

The completed [10b results](RESULTS-2026-10-20.md) and
final aggregate (`../../results/fleet-quality-2026-10-19/published/metrics-final10b.json`)
qualify all eight original-road comparisons: cold distance is 69.84–75.40% lower
and warm distance 4.02–8.91% lower than the matched baseline. The cold/warm distance
ratio moves from 2.183–2.684 to 0.682–0.725 on those cases. Mixed warm candidates
cover all 2,428 and 4,853 jobs, against partial baselines. Mixed cold remains
partial at 1,755/2,428 and 3,568/4,853, so none of these four mixed pairs qualifies
for distance comparison. Both large cold residual inputs have separate successful
feasibility witnesses. Their omissions are bounded-search failures, not input
infeasibility. The 5k cold count is still below 05b's 1,860, while 10k exceeds
05b's 3,008. The [ledger](EXPERIMENT-LEDGER.md) retains all earlier regressions and
failed proof attempts. No controlled ablation isolates a mechanism's causal effect.

Greedy order, a bounded owner shortlist, a limited set of block permutations,
heuristic general estimates and the bounded-label scheduler can still miss better
or feasible assignments. Time/fuel estimates do not certify actual road travel,
energy consumption or driver availability. Real traffic and business uncertainty
remain input and validation concerns described in the operational model.

Established ALNS and dynamic-routing context remains in the
existing bibliography (`../fleet-business-2026-10-19/references.bib`). The marginal
edge identities and suffix-capacity derivation here are engineering reasoning
about the inspected implementation; no source is cited as endorsing these
particular caches, heuristic thresholds or benchmark outcomes.
