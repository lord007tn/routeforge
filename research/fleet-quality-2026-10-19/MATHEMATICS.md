# Marginal-cost rich construction: derivation and limits

Investigation date: 2026-10-19; source review updated 2026-10-20. This document
describes the constructor implemented in
[`solver.rs`](../../engines/routeforge-v3/src/solver.rs), specifically
`coverage_route`, `coverage_delta`, `append_construct`, the private
[`coverage_pair.rs`](../../engines/routeforge-v3/src/coverage_pair.rs) helper and
the construction phase of `worker`. It is an engineering derivation, not a novelty or global optimality
claim. Operational feasibility remains defined by the
[rich operational model](../fleet-operations-2026-10-19/MATHEMATICS.md) and checked
by the full rich scheduler and independent output replay.

## Decisions and objective

A job is an atomic precedence-constrained block of remaining activities. Vehicles
and jobs may have heterogeneous capacities, places, windows, equipment, passenger
policies, actual onboard state and accepted prefixes. The constructor never
relaxes these definitions to obtain a cheaper candidate.

For a route R, the configured engine cost is

    C(R) = w_d D(R) + w_t T(R) + w_f F(R) + w_v I(R nonempty).

Weights are the supplied nonnegative distance, elapsed-duration, fuel and vehicle
activation weights. They are not automatically currency units or contract
revenue. Whole-consignment projected contribution remains a separate
[business objective](../fleet-business-2026-10-19/MATHEMATICS.md).

The broader solver compares missing obligations, omitted priority, omitted job
count and then operating cost lexicographically. This constructor proposes
coverage; it does not replace that incumbent comparison or independently select
which contractual obligations may be abandoned.

For each admitted insertion, the decisive quantity is the fully scheduled delta

    delta_actual(v,j) = C(schedule(v, candidate stops)) - C(old route v).

Geometry and baseline times rank candidate owners. They do not admit a route.
An absolute completion rank also contains the old route's clock. For example,
comparing `old_tail_time + travel_to_new_pickup` across vehicles can favor a
vehicle with an earlier existing finish over a route that already passes the new delivery. It is
not an estimate of the added objective. The marginal construction subtracts the
old cost; the separate earliest-finish attempt intentionally uses a temporal
rank to diversify coverage, rather than asserting that the two objectives agree.

## Whole-block append

Let u be the old route's last activity location, e the vehicle end, and
b_1,...,b_m one precedence-valid activity block for the new job. For an empty
route take u equal to the current vehicle start. With selected places fixed, the
direct-edge append estimate is

    delta_d_append = d(u,b_1) + sum_{i=1}^{m-1} d(b_i,b_{i+1})
                     + d(b_m,e) - I(old nonempty) d(u,e).

An empty route has zero old emitted-route cost; it must not subtract a fictitious
start-to-end trip. The formula replaces the old return edge with the appended
path. Directed distances are allowed. No triangle inequality is needed for this
edge identity. If direct return data is unavailable, the implementation does not
invent a connection; general estimates remain heuristic and the scheduler must
find an actual legal route.

This is an estimate rather than a general exact delta: fuel stops, driver
handover detours or a different choice among existing alternative places can
change more than the final edge.

## Bounded pickup and delivery gaps

The additional candidate applies only to a two-activity pickup/delivery job with
one place per activity and zero initial load. Let x be the pickup and z the
delivery. Gap coordinates 0,...,m refer to the unchanged old activity order.
Choose pickup gap i and delivery gap j with i <= j. Insert delivery at j first,
then pickup at i, so the gap coordinates do not shift during construction. Every
old activity retains its relative order.

For an old gap g with neighboring locations a_g,b_g define

    E(g,x) = d(a_g,x) + d(x,b_g) - d(a_g,b_g).

For i < j, the two replaced edges are distinct:

    delta_d_pair = E(i,x) + E(j,z).

For i = j there is only one replaced edge, so the formula must instead be

    delta_d_pair = d(a_i,x) + d(x,z) + d(z,b_i) - d(a_i,b_i).

Summing two independent replacements at the same gap would double-subtract the
old edge and fail to price the pickup-to-delivery connection. The empty old route
subtracts zero, because its old emitted cost is zero. Baseline duration uses the
same edge identities plus both new service durations. For unavailable old direct
arcs in a detour-rich route, the ranking proxy subtracts zero rather than
inventing a direct connection; full scheduling remains authoritative.

### Shared-location tail-drop special case

When i is adjacent to an old pickup at exactly x and j=m, this includes the
earlier shared-pickup coalescing candidate. A shared warehouse or passenger
pickup can therefore be far from the vehicle start. Matching now includes any
old activity: a new parcel may be picked up immediately after an existing unload
at the same location.

For a nonempty old route with final activity u, the estimated distance change is

    delta_d_coalesce = d(u,z) + d(z,e) - d(u,e).

The pickup's extra edge is d(x,x)=0. Matrix validation requires both distance and
duration diagonals to be present and zero, consistent with realized same-node
travel; a positive diagonal is invalid input. The general pair estimate includes
that edge explicitly, while the simplified formula omits its zero value. Both
pickup and drop service durations are retained. Whole-block append remains an
independent fallback and duplicate activity sequences are removed.

Neither gap is allowed inside an accepted activity prefix. The
cache records actual activity visits, so driver waits, handovers and refuel visits
do not shift the activity gap indices. Appending the whole job remains a separate
candidate. Neither candidate removes or reassigns an existing onboard or
committed job.

In detailed mode, each planning call retains a cheapest gap and up to one distinct
temporal gap for each declared window. Candidate pools contain matching-location adjacent
gaps, window-boundary gaps and endpoints. Without a matching location, geometric
gap scans provide spatial candidates. For each window the extra choice minimizes
proximity to that particular window, so an early appointment cannot consume the
later window's temporal alternative. With `W_p` pickup windows and `W_d` delivery
windows, at most `(1+W_p)(1+W_d)` pair plans arise before duplicate gaps, capacity
screens and deadline expiry reduce the set. This is a window-dependent bound,
not a fixed four-plan limit. The old time is only a ranking hint; it cannot reject
a gap as temporally infeasible because a new schedule may change waiting or departure.
Before/after gaps allow service at one location to be ordered around distinct
appointments. This bounded subset can still miss feasible plans.

The final 10b source makes this detail adaptive. Before processing a job, let
`U` be earlier failed jobs plus the current job and all untried jobs, and let

    B = max(config.candidate_vehicles,1) * max(config.regret_batch,1).

The implementation uses saturating integer arithmetic. Detailed per-window
search applies when `U <= B`; earlier failures remain counted even near the end
of a pass. Above that threshold, coarse mode keeps the cheapest gap and one
temporal alternative across all windows, giving at most two choices per activity
and four pair plans. This limits retained candidates, not the cost of building
route caches or scoring the gap pool. All windows and constraints remain in
scheduling admission. The [completed comparison](RESULTS-2026-10-20.md) measures
the combined implementation; it does not isolate this policy's causal effect.

### Owner nomination before pair refinement

For occupied owners outside the broad-depot branch, `owner_hint` samples both
boundaries of every activity window, neighboring activity gaps, and nearby gaps
at matching locations. It uses the cached ready-time sequence and location index
instead of enumerating all route gaps for every owner. Building that cache still
costs work when a route changes.

The owner cost hint sums independently cheapest sampled edge replacements for
each activity; temporal hints summarize proximity and finish times. Independent
choices can violate pickup/delivery coupling, so this hint is neither a feasible
pair plan nor a certified lower bound. Let `L=clamp(candidate_vehicles,1,4)`.
Nomination takes up to `L` owners by estimated cost and `L` by temporal proximity,
deduplicates their union, then generates actual bounded pair plans for those
nominees and recomputes the normal owner rank. The final general-pair shortlist
has at most `L` owners, including an eligible empty owner when retained. The
cost/time union can contain up to eight occupied nominees before refinement.
Only the refined shortlist is initially scheduled; the best owner need not have
been nominated. In final 10b bulk mode, generic failure-only fallback is capped
at `L` additional untried owners (at most four). Detailed mode retains the full
untried generic-owner list under the same deadline. Broad-depot failure rescue
keeps its existing detailed gap neighborhood in either mode.

### Broad-window depot shortcut

The streaming constructor selects a smaller neighborhood for a `simple_pair`
whose pickup is at the particular vehicle's current start. A simple pair has a
remaining pickup followed by a delivery, exactly one place per activity, and
zero initial job load within `EPS`. For this shortcut, each activity must have a
window spanning that vehicle's entire shift. Broad windows are a branch condition;
they do not relax a narrower appointment.

For a nonempty old route, the cached depot boundary exists only when emitted
activity visits correspond one-for-one to old stops, a nonempty leading run of
pickups occurs at the vehicle start, at least one activity follows that run, and
the insertion boundary is outside the locked prefix. The extra quantity must fit
every capacity dimension over the cached suffix from that boundary through the
old tail. The shortcut proposes pickup immediately after those leading pickups
and delivery after the old tail; ordinary whole-block append remains a separate
candidate. If no admissible cached boundary exists, this branch offers append
alone in its initial trials. An empty route already has only one pair ordering.

If every initial owner trial fails, the fallback first ranks eligible occupied
wide-depot owners by the same cheap owner key, then can reach untried generic
owners omitted by nomination/refinement and empty-owner fallbacks. Missing general
pair indexes are constructed lazily when reached. It schedules bounded interior
pair plans and ordinary append under the existing deadline, accepting the first
feasible result. This is a coverage fallback rather than a minimum-delta
comparison across every rescue owner; it is skipped once any initial owner has
succeeded. The final 10b bulk cap applies to the generic fallback portion, not
the pre-existing broad-depot portion.

This avoids building/scanning the general pair-gap index for that owner during
ranking. Building its cached suffix loads and fully scheduling candidates still
cost work; failure-only rescue can also scan further owners. It does not establish
that interior delivery gaps are dominated, that all owners share one depot, or that
cargo, driver, fuel, exposure, transfer and
route-duration restrictions are nonbinding. Those restrictions remain admission
checks, and the broader repair remains necessary when the smaller neighborhood
does not find full coverage.

### Multidimensional interval capacity bound

For resource r, let L_r(k) be the old route's published load after its first k
activities, including k=0 initial load. The new quantity is onboard only between
its two insertion gaps. A necessary capacity condition is

    max_{i <= k <= j} L_r(k) + q_r <= capacity[v,r] + EPS,

for every resource r. When delivery is appended at j=m this reduces to the old
suffix bound

    P_r(i) + q_r <= capacity[v,r] + EPS,
    P_r(i) = max_{k >= i} L_r(k).

Using that suffix bound for an interior delivery would be incorrect: unrelated
later pickups may reach capacity after the new cargo has already been unloaded.
The cache stores actual load boundaries, actual activity locations, departure
times and location-to-adjacent-gap lists. It is rebuilt only for an altered
route. The small number of retained pair plans scan their onboard intervals for
capacity. Spatial discovery may still scan the route when no location matches.

Passing this condition does not establish feasibility: cargo class conflicts,
passenger eligibility/nonmixing, refrigeration, job loads, precedence, lifetime,
fuel, driver calendars, handovers, locks, windows and route limits still require
the full scheduler. It is a coalescing capacity screen, not a capacity-only
routing backend.

## Weighted alternatives and general ranking

Baseline directed durations tau_0 and declared service times give an approximate
incremental elapsed quantity, using the same added-path/removed-return form and
all added service durations. Coalescing includes pickup service even though its
geometric pickup detour is normally zero.

For alternative places the greedy local selection minimizes configured weighted
travel/service cost, with distance as a tie-break. It must not select the nearest
place by metres when the declared objective prices seconds instead. This remains
a greedy place estimate; full scheduling can choose another place or window.

The ranking proxy uses

    delta_C_hat = w_d delta_d_hat + w_t delta_t_hat
                  + w_f delta_F_hat + w_v I(old empty),
    delta_F_hat = r_drive delta_d_hat / 1000
                  + r_idle delta_t_hat / 3600.

This fuel expression is a ranking proxy, not the physical fuel evaluator. It
uses baseline elapsed estimates, includes time that may actually be driving, and
does not model load-dependent burn, refuel visits or forecast integration. The
actual scheduler calculates fuel, waiting, conditions and service consumption.
Likewise delta_t_hat is not a traffic prediction or a general lower bound.

For every owner, its rank is the minimum of its append estimate and its retained
pair estimates. Its sequences are evaluated in increasing estimate order.
This minimum is necessary even for distance-only search: an arbitrary directed
matrix need not satisfy d(u,z) <= d(u,x)+d(x,z), so returning through the pickup
can be cheaper than direct coalescing.

The final general-pair streaming shortlist has at most `L` owners including its
retained empty owner. A depot-only shortlist can retain an empty owner in addition
to its `L` ranked owners. Actual candidate deltas select the best fully scheduled
result among the evaluated pair plans and ordinary append. The failure-only
rescue is separate and can reach additional owners. For jobs with more than two
remaining activities, a shortlisted owner's failed append enables bounded
interior whole-block positions: two geometric choices, route endpoints, and
first-activity window boundaries with their preceding gaps. The block remains on
one vehicle, retains its precedence-valid activity order, and every candidate
passes the full scheduler. It does not enumerate arbitrary interleavings with
old activities. Generally, estimates more than 10% above the best
actual delta are skipped. That threshold is a bounded search heuristic, not a
dominance rule or a completeness certificate. Temporal/cost errors in a general
estimate can exclude a better candidate.

## Restricted early-exit argument

The early exit is restricted to all of the following:

- No duration or fuel weight; only distance and fixed activation are priced.
- Every vehicle has no fuel model, and every remaining driver assignment has no
  handover detour.
- Every activity has exactly one place.
- Validated matrix input has present, exactly zero distance and duration
  diagonals. This is a model invariant, not an additional owner-loop scan or a
  metric/symmetry assumption; positive diagonals are rejected by validation.
- The current route is a valid emitted route, and all compared candidates retain
  its old activity order and places.

In that subset, waiting and driver-calendar pauses change time but not the
traveled edge sequence. Ordinary append and general pair-gap estimates use the
priced edge replacements above. Broad-depot coalescing omits the new pickup's
same-location edge, which is zero under the validated model. `Network::leg` checks
baseline reachability and realizes an admitted same-node leg with zero distance
and duration. Validation makes that behavior consistent with baseline edge
arithmetic; invalid positive diagonals are not an accepted solver case. Outside
the remaining objective/fuel/handover/place restrictions, estimates remain heuristic.
The local exact-edge statements apply to the constructed alternatives, not every
possible insertion.

Let h_v be the minimum estimate of owner v's retained constructed alternatives,
including append. For each such alternative a,

    actual_delta(v,a) >= estimate(v,a) >= h_v.

Owners are ordered by h_v. If a fully scheduled candidate has
actual_delta <= h_v + EPS, later owners with h_w >= h_v cannot produce a strictly
smaller delta beyond the declared tolerance within this candidate set. The
constructor may stop. Sorting the owner's own alternatives is also required: a
feasible but expensive coalescing candidate must not hide a cheaper append.

This is a local real-arithmetic argument with floating-point implementation and
the engine tolerance, not a formal computer-verified theorem. It does not prove
that the shortlist is globally best, that the scheduler retained every feasible
timing, or that another activity ordering could not improve the fleet.

## Search and deadline contract

Jobs are ordered by frozen custody, required status, priority, eligible-owner
scarcity and window urgency. These keys are precomputed. Cost ties use existing
tail availability and route length, keeping time balancing secondary to marginal
cost instead of replacing the objective.

The earliest-finish alternative ranks an owner using its existing tail time and
baseline travel/service to the first appended activity, or the bounded pair
plan's delivery-finish hint. It preserves the tail-time floor, so a candidate
inserted before the old tail is not treated as making that old work disappear.
Its first feasible scheduled sequence ends that job's owner search. The
marginal-cost attempt instead ranks by minimum estimated delta, orders sequences
by that estimate and compares actual scheduled deltas. Both retain the same
custody, eligibility and accepted-prefix restrictions.

The 07/08 source changes make the temporal reserve conditional. For job `j`, let
`S_j` be the shortest shift span among its eligible vehicles, used only when that
minimum is positive and finite. A job counts as tight if at least one activity
satisfies, at every alternative place `p` of that activity,

    sum_{w in windows[p]} (window_end[w] - window_start[w]) < S_j / 2.

At least 10% of all jobs must count as tight to reserve temporal-construction
time. Jobs without a positive finite eligible span do not count as tight. Summed
window lengths upper-bound the union when windows overlap, so this is a
conservative nomination heuristic, not an exact measure of usable driver time
or a feasibility classification. A broad alternative place prevents that
activity from satisfying the all-places test.

Let `t0` be the start of this construction allocation and `R` the remaining worker
search time. Append construction ends by `t0+R/2`. With the tightness gate enabled,
marginal construction ends by `t0+R/4`, reserving half the append allocation for
earliest-finish construction. Otherwise marginal construction retains the full
append allocation. An incomplete pass can use the remaining append time for the
temporal attempt; there is no second fresh budget.

In the 08 source, `CoverageOutcome` distinguishes `Finished` from
`BudgetExhausted`; actual coverage remains in `State::unassigned`. After a clean
partial pass, the earliest-finish attempt restarts from the identical operational
initial state, preserving the independent alternative needed for the small
temporal ownership trap. After a timed-out marginal pass, it instead continues
from the partially constructed current state, retaining already scheduled work
and attempting its remaining jobs. This avoids spending the reserve rebuilding
the same prefix. The solver keeps the lexicographically better state and supplies
no reference assignment.

Rich construction, ordinary insertion repair and ejection repair still share a
construction deadline of `t0+3R/4`, leaving the existing refinement interval. If
coverage is still incomplete before ordinary repair, that repair receives at most
two thirds of the time then remaining to the construction deadline. The final
third is reserved for ejection, whose own bounds and the same outer deadline
still apply. This is an allocation change, not proof that either repair succeeds.

For focused repair on large instances, the active set contains the selected
focus and its bounded neighboring jobs, plus every frozen custody/prefix job.
Required future backlog outside that set is deferred rather than expanding each
focused repair to the whole backlog. Deferred jobs are restored to `unassigned`
unchanged; they retain required status and continue to count in coverage and
lexicographic comparison. No obligation is removed or reported as served.

Owner scans, block activities, alternative-place scans and candidate schedules
check cooperative expiry. Jobs that fail or are not reached remain explicitly
pending. Sorting, model preparation, replay and serialization still cost time;
external end-to-end measurements and supervision are required for a hard API
deadline. These paragraphs describe the allocation behavior introduced in 07/08
and retained in 10b. The [final results](RESULTS-2026-10-20.md) measure all fourteen
matched requests; the [ledger](EXPERIMENT-LEDGER.md) preserves earlier regressions.
The final mixed cold counts remain partial at 1,755/2,428 and 3,568/4,853 despite
separate exact-residual feasibility proofs. These measurements establish neither
complete discovery nor a causal ablation of the allocation formulas.

### Bounded two-job ejection

The 09 source extends ejection only after the single-blocker passes fail. At
recursion depth two, each candidate vehicle contributes at most six nonfrozen,
nontabu whole-job blockers, so at most `6 choose 2 = 15` pairs are attempted per
vehicle. Both jobs' complete activity sets are removed, the kept route and new
target are scheduled, then both displaced jobs must be reinserted. While
restoring the second, the first is protected from being ejected again and hiding
an incomplete chain.

Route changes and the unassigned-list checkpoint form one transaction. Failure
or deadline expiry rolls back the touched routes and restores job accounting;
the outer repair accepts only an improved coverage/priority key. Frozen custody
and prefix work cannot be blockers. The existing depth, nearby-owner shortlist,
ejection allocation and outer construction deadline remain in force. This
neighborhood can discover a move needing two simultaneous releases, but it does
not enumerate unrestricted ejection chains or prove feasibility completeness.
It is a local engineering extension, not a novelty claim.

The transfer coordinator owns its bounded rendezvous attempts. For supported
transfers with handling greater than `EPS`, one window per endpoint, and exactly
equal start/end times fixing the same rendezvous, the first uncoupled attempt
receives up to three quarters of the original budget and the attempt limit is
two. General rendezvous cases begin with one quarter and allow up to four
attempts. These are allocations within one original deadline, not independent
fresh budgets. Inner searches do not admit a changed original cross-vehicle
handoff. Every final candidate is replayed in the original coupled world, and a
verified original incumbent remains a quality floor.

## Pickup waiting branches and scheduling limits

For a two-activity pickup/delivery job, let `s` be pickup service start, `s_p` its
service duration, and `a_w` the start of a compatible delivery window. A ride bound
`R` measures delivery service start minus pickup departure. Therefore a necessary
pickup-start floor for serving that window is

    h_ride(w) = max(0, a_w - R - s_p).

Cargo lifetime instead spans loading service start through unloading completion.
For duration bound `E` and delivery service duration `s_d`, the corresponding
necessary floor is

    h_exposure(w) = max(0, a_w + s_d - E).

Absent bounds contribute zero; the combined floor is their maximum. The exposure
floor is used only when the declared exposure resource is positively loaded at
this pickup. Multi-activity FIFO cargo jobs do not gain an exact scheduling
algorithm from this two-activity construction.

`pickup_service_floors` retains sorted distinct floors across compatible delivery
places and all their windows. It additionally considers a delivery start

    t(w,c) = max(window_start[w], driver_interval_start[c])

when that start is within the customer window and `t(w,c)+s_d` fits within the
driver work interval, using the same engine tolerance as admission. The floor
formulas above substitute this `t(w,c)` for `a_w`. All declared assignment
calendars, including possible future handover drivers, can contribute these
suggestions. They do not select a driver, prove a handover can occur, or replace
normal driver/custody checks. These calendar intersections allow a broad delivery
window spanning a driver break to suggest a later loading time even when the
customer's lower window bound alone would suggest an earlier pickup.

At the first pickup, these floors contribute
latest-direct-departure candidates. At any pickup in the route, the scheduler
branches on `max(arrival, pickup_window_start, floor)` and then seeks an allowed
driver work start within that pickup window. Floors that clamp to an already
represented start do not create duplicate branches. A later unloading window can
require a later pre-loading wait even when an earlier unloading window is blocked
by the driver calendar. Waiting before loading avoids starting a new onboard
lifetime too early; idle fuel, existing onboard cargo and every other operational
constraint are still evaluated normally.

The 08 source hoists these floor suggestions outside the label loop:
it computes one vector per activity place, respecting place compatibility and
the accepted place lock, and reuses it across all current labels. The suggestions
depend on model/job/place/calendar data, not a label's arrival or active driver.
Those label-specific values, travel, custody, fuel and all operational checks
still enter normal expansion. This is a candidate-construction cache change,
not a feasibility shortcut or a measured speed improvement.

These are necessary timing candidates, not sufficient feasibility tests or an
enumeration of every useful continuous waiting time. The scheduler checks actual
travel, delivery start/completion, ride time and exposure, but prunes intermediate
labels to a configured beam by prefix cost, time and fuel. When there are more
labels than a beam of size greater than one, one fuel-rich prefix can be retained.
A second diversity rule considers active lifetime clocks. Earlier 06b behavior
considered ride-limited jobs only; the 08 source also considers cargo.
For label `ell`, its candidate priority is

    expiry(ell) = min({pickup_departure[ell,j] + R_j : active ride clock j}
                     union {loaded_at[ell,b] + E_j : active FIFO cargo batch b of job j}).

Cargo contributes only for a declared duration bound `E_j` and batch quantity
greater than `EPS`. Fully unloaded batches and distance-only exposure limits add
no absolute time expiry. Multiple active batches contribute their earliest
expiry, preserving their original loading times rather than resetting lifetime
at a later activity. Cargo-only jobs can now participate in this shared reserve.
Labels without an active bounded time clock are not candidates for this reservation.

It seeks the label with the latest such minimum absolute expiry, using prefix
cost to break ties. This differs from remaining slack: newly loaded labels can
have the same slack while later loading gives a later absolute delivery expiry.
At most one label outside the beam can replace a retained slot for this rule,
only when its expiry improves that slot beyond `EPS`. The best-score label at
index zero and any fuel-rich reserved slot are protected. If those priorities
consume the available slots, no lifetime reservation is made; a one-label beam
has no such reservation. This remains one combined cargo/ride replacement,
rather than an additional slot for each clock type. Cargo exposure and ride
limits still require ordinary admission and independent replay.

These finite diversity reservations are not exact dominance relations and do not
increase the beam size. A label that would enable a later legal delivery can
still be lost. Thus a successful replay establishes physical validity of emitted
visits, while `no retained schedule` or
a `ride_time` refusal does not prove infeasibility. Any higher-beam untimed witness
is separate from timed cold optimization and must replay its saved visits under
the untouched original problem.

## Research provenance and evidence

Insertion edge differences, multidimensional prefix loads and bounded candidate
search are established optimization ideas. The particular cache, candidate
composition, ranking proxy and budget fractions here are local engineering
choices. No new mathematical primitive or published superiority is claimed.

The repository's bibliography (`../fleet-business-2026-10-19/references.bib`) retains
[Ropke and Pisinger's ALNS paper](https://pubsonline.informs.org/doi/10.1287/trsc.1050.0135)
as context for the surrounding pickup/delivery search, and
[Pillac et al.'s dynamic-routing review](https://www.cirrelt.ca/documentstravail/cirrelt-2011-62.pdf)
as context for rolling operational decisions. Neither source is evidence that
this constructor is novel, globally optimal or superior to a competitor.

The [root-cause record](ROOT-CAUSE.md) cites saved observations. Focused source
regressions are in
[`rich_construction_quality.rs`](../../engines/routeforge-v3/tests/rich_construction_quality.rs);
test execution and matched benchmark outcomes belong in the dated validation
ledger. This document itself introduces no new benchmark result.
