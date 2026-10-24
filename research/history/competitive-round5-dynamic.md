# Cross-route assignment under one-second dynamic epochs

This experiment preserves the original official EURO controller, revealed
requests, dispatch rule, original directed matrices and one-second static
allocation. It is an assignment search experiment, not a new dispatch policy.
All code is original Rust built on our MIT0.3.3 memetic kernel; no native HGS
implementation or competitor output is linked or supplied to the optimizer.

## Exact whole-route group assignment

For a union `U` of at most14 currently assigned jobs, compute the minimum route
cost `c(S)` for every feasible nonempty subset `S⊆U`. A route-prefix state is
`(S,last)` with a Pareto frontier `(distance,earliest_departure)`. One state
dominates another only if both quantities are no larger, since their remaining
jobs, load and static monotone time maps are identical. Capacity is the initial
delivery load of the selected subset. The closing depot edge is checked only
when recording a completed column, so directed nonmetric inputs remain valid.

The second DP partitions `U` into at most the available physical group vehicles:

`F(U,k)=min_{S⊆U, least(U)∈S} c(S)+F(U\S,k−1)`.

The least-bit condition removes route-order symmetry. A group may activate an
idle vehicle or leave one unused; the true fixed vehicle objective is retained.
Finite wall/arena limits abort transactionally, and complete optimal group
memberships can be cached independently of their former ordering. Groups can
overlap repeatedly. No global-optimality claim follows from a restricted group.

Variant01's eleven-day total is3,802,935 versus fresh HGS3,784,874 (+0.4772%)
and fresh0.3.3=3,803,500 (−0.0149%). All eleven audits confirm identical epoch
inputs/hints/dispatch sets/worlds, complete coverage and zero hard violations.
Its small pair/triple optimum rarely improves the incumbent enough to beat HGS.

## Global restricted-master pricing

Variant02 augments this local exact DP with a feasible dual over archived route
columns. Start customer prices at zero, then raise one price by the minimum
slack of its incident columns. Every known column inequality `sum(pi_j)≤c_r`
is preserved. A newly enumerated route with `c(S)−sum(pi_j)<0` is therefore a
useful new column for the current restricted master. Up to32 such columns per
group are added to the existing global exact-cover archive. A separate seeded
assignment RNG reduces changes to the base evolutionary random stream.

These prices bound the restricted master only. Newly available routes can
violate the old dual; this is the reason to generate them, not a valid global
lower-bound certificate for the full route problem.

Variant02's eleven-day total is3,807,712 versus its fresh HGS3,790,779
(+0.4467%) and reused, exactly input-matched0.3.3=3,803,500 (+0.1107%). It
generated16,266 new columns across56 router calls but also reduced offspring
from27,844 in01 to21,559. This experiment did not justify promoting the pricing
operator. Its own fresh HGS figures are retained rather than substituting a
weaker earlier HGS control.

## Selected-customer reassignment design

Whole-route unions grow exponentially and omit larger assignment chains. A
stronger bounded neighborhood can freeze the background sequence in4–6
recipient routes while making6–8 selected boundary customers flexible. For each
recipient `v` and selected subset `S`, solve an exact route DP over
`(S, next_frozen_position, last_node)`; the next edge either consumes the next
fixed background node or an unvisited selected customer. The frontier again
keeps nondominated distance and earliest departure. Initial capacity is the
full frozen-background load plus all selected jobs eventually assigned to that
route. The exact joint reassignment is

`G(v,M)=min_{S⊆M} G(v−1,M\S)+c_v(S)`.

This costs `O(m3^k)` for the recipient partition after bounded per-route column
enumeration. It preserves all fixed background orders while exploring changes
across more routes than the whole-union DP. Empty and activated vehicles must
retain their actual objective costs. Deadline interruption must roll back the
entire transaction; only the canonical scheduler and full verifier may publish
an improved incumbent.

Variant03 implements that neighborhood with up to6 related background routes,
8 selected customers and one idle recipient,4ms slices every8 offspring. The
whole-route01/02 operator is disabled by default for this trial. Independent
tests compare48 directed TW/capacity/fixed-cost cases against every physical
assignment and every background-preserving permutation. The inactive-vehicle
adversary uses an unreachable direct depot edge and a necessary nonmetric
prefix bridge; it confirms an unused vehicle incurs no route edge or cost.

The first03 eleven-day campaign totals3,817,682 versus freshHGS3,817,605:
only+0.0020% (77 objective units). The known seven days lose0.3762%, while the
previously seen four validation days win0.6335%. It completed1,969 exact
neighborhoods, aborted128 slices, and accepted33 joint assignment improvements
totaling16,085 intermediate objective units across56 nonempty router calls.
This is not a consistent HGS win. Shared-host overhead and HGS quality changed
during this run, so a full frozen03 repeat with fresh HGS and fresh0.3.3 controls
is required before interpreting the narrow aggregate gap. The older0.3.3
controls remain explicitly reused evidence, not contemporaneous speed proof.

All timed observations and negative variants are retained under
`results/competition-round5/dynamic-search`. The research instances retain their
original CC BY-NC4.0 terms. The previously seen eleven days are not blind data;
new61/67/73/97 confirmation days were declared before their observations.

The full03 repeat with fresh controls disproved the first near-tie: candidate
3,863,799 versus HGS3,815,744 (+1.2594%) and0.3.3=3,816,550 (+1.2380%).
The 327/day83 loss (458,484 versus HGS426,689 and release418,911) remains in the
scorecard. Complete coverage and zero violations do not establish good routing
quality.03 must not be promoted as a consistent improvement.

## Assignment heredity and route fragmentation

The native HGS source constructs both OX and SREX offspring before selecting a
penalized-cost candidate (`Genetic.cpp::bestOfSREXAndOXCrossovers`). Its official
wrapper explicitly passes `-useWallClockTime1`, so both native backends retain
wall-clock static allocations. No competitor route data is used by our code.

Our inherited route crossover copied a random set of parent-A routes plus all
remaining filtered parent-B routes. This can create more fragmented route
boundaries than either parent, consuming short-epoch education and repair.
Variant04 tests an original overlap-based selective crossover using the same
observed matrix, without original coordinates. LetU be the customers inq
related A routes. For disjoint B routes,

`|U Δ union(B_selected)| = |U| − sum(2|U∩B_r| − |B_r|)`.

Thus the q largest overlap scores exactly minimize the customer symmetric
difference for that A cluster and q. The child transplants those B routes
intact into the selected A physical slots, removes B duplicates from the
remaining A routes, and regret3-reinserts onlyU\V. Its recombination never
creates more physical route slots than A used. Time/capacity violations can
remain only in private offspring and use the existing education/repair; the
published incumbent remains fully verified and no worse than its seed.

Tests enumerate1,024 customer-set/q cases against all choose-q route subsets,
plus128 crossover seeds checking exact customer coverage and physical route
slot limits. Both expensive exact assignment operators are off in04 to measure
whether better assignment inheritance preserves evolutionary throughput.

Candidate04 wins both development aggregates (−0.40225% and−0.18140% versus
fresh HGS), but fails the independent confirmation: candidate3,752,062 versus
HGS3,740,925 (+0.29771%) and release3,751,866 (+0.00522%). Fresh four losses are
458/day61=459,979 versus458,365,258/day67=283,716 versus282,436, and327/day73=
365,898 versus361,379;313/day97 wins249,560 versus251,279.04 is not promoted.

## Best-of recombination and a lost-incumbent regression

The native HGS preselects its OX and SREX children under the active penalty
weights before education.05 tests an original version of that idea: our
OX-plus-penalized-Split child competes with our matrix-based aligned child, then
only the cheaper penalized state gets an education pass. The experimental
switch `ROUTEFORGE_DYNAMIC_BEST_OF=0` disables this preselection while retaining
aligned crossing and entry capture; an entire cohort must use one fixed
recorded switch value. The root-owned orthogonal ablation uses the ORIGINAL
random crossing plus only the incumbent bugfix, on its separate declared CPU.

The discovered bug is concrete: the inherited education routine captured only
after an accepted local move. A feasible incoming child already at a local
optimum could therefore improve the incumbent yet never be captured.05 captures
the incoming feasible state at education entry and counts such improvements
separately. The targeted regression uses two singleton routes costing4 and a
feasible joint child costing3 with **zero accepted moves**. A capacity1 variant
confirms the cheap infeasible child cannot replace the incumbent. Preselection
also has a regression where increasing current capacity penalty flips the
selected child; it never relies on stale raw costs.

The next untouched confirmation seeds101/103/107/109 were declared before any05
selection. The now-seen61/67/73/97 outcomes cannot be called fresh again.

The full frozen05 development campaign totals3,770,399 versus freshHGS3,777,185
(−0.17966%,8/11 days better) and reused0.3.3=3,815,806 (−1.18997%). The known
seven are effectively tied, with a retained79-unit loss (+0.00333%); the four
previously seen validation days win0.48775%. All56 nonempty calls passed the
independent revealed-world audit with complete coverage and zero hard
violations. This is one development observation, not confirmation or evidence
of consistent superiority. The old release controls are explicitly reused and
cannot establish contemporaneous speed improvement.

Across those56 calls,05 generated44,570 offspring and1,875,567,121 move
evaluations. Its31,749 best-of attempts selected29,889 aligned children and1,858
OX children; two attempts produced no selectable child at the deadline. Thus
the aligned child won94.15% of actual selections. Entry capture found23
feasible incumbent improvements out of1,455 recorded feasible best events.
Those counters establish that the regression occurs in the native workload,
but only the separate ablations can attribute the final-cost change to entry
capture versus crossover selection. Both exact assignment operators remained
disabled. After this cohort, all dynamic builds and timings were paused for
the root-owned quiet benchmark block; no new confirmation days were consumed.
