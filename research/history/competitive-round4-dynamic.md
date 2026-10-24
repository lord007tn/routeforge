# Round four: short-epoch dynamic routing

The native competition comparison has improved from a roughly five-percent
HGS gap to a0.520% gap over three complete selected-candidate evaluations of
the seven known days. On four predeclared unseen days, the frozen candidate
beats freshly rerun HGS by0.717% in aggregate. This is a large improvement
over RouteForge16d; the repeated known-day cohort is **not an HGS win**.
The selected candidate is original Rust code, with one configuration used for
all seven days. Repeated paired HGS runs and four predeclared unseen days are
retained alongside the development cohorts.

The first06 cohort's0.301% gap was optimistic: complete repeats produce
0.649% and0.609% gaps. All three evaluations are included. Across the25 day
evaluations in total, the candidate is0.315% above HGS. The standalone
replication report is
`results/competition-round4/dynamic-search/FINAL-06/REPORT.md`; it also
preserves the explicitly reused release16d control and all comparison limits.

## What was inspected

- [The actual native HGS time-window baseline](https://github.com/ortec/euro-neurips-vrp-2022-quickstart/tree/77a1a24e6b30baf3aab8931c020302c3975ca77e/baselines/hgs_vrptw)
  at `77a1a24e6b30baf3aab8931c020302c3975ca77e`: `Population.cpp`,
  `Genetic.cpp`, `LocalSearch.cpp`. This fork includes diverse nearest/furthest/
  sweep construction, order and route crossover, separate feasible/infeasible
  populations, adaptive penalties, and route-level relocation/exchange search.
- [HGS-CVRP](https://github.com/vidalt/HGS-CVRP/tree/1a927955cd2861a29d978f0d359d6e647db9319c/Program)
  at `1a927955cd2861a29d978f0d359d6e647db9319c`: granular neighborhoods,
  last-modification filtering and efficient move evaluation. This CVRP source
  is distinct from the native time-window executable used in the experiment.
- [PyVRP source](https://github.com/PyVRP/PyVRP/tree/abe53138ca43bce75ed95c99e37c7452f14e53d2)
  at `abe53138ca43bce75ed95c99e37c7452f14e53d2`: its current source includes
  an iterated-local-search/late-acceptance trajectory. This source inspection
  does not imply that the separately installed benchmark wheel has this exact
  revision or algorithm configuration.

These repositories informed the mathematical mechanisms and missing search
structures. Their source was not copied into the new Rust implementation.
Source/version and executable identity remain separate evidence.

## Why the prior implementation lost

The previous penalized population allocated a complete route vector and
rescored every stop for each rejected move. It rebuilt the entire job-owner
index for each visited customer. Most of a one-second epoch therefore went to
re-evaluating a small neighborhood rather than exploring new assignments.

Its giant-tour crossover also discarded useful route boundaries. A single
bootstrap individual gave it little useful diversity, and route combination
was entirely mediated by local moves. More expensive SWAP* and stricter
population quotas do not automatically help when their overhead displaces
better search within the same deadline; the rejected candidates below show
this effect.

## The selected implementation

`engines/routeforge-v3/src/dynamic_memetic.rs` is an isolated guarded backend.
It supports at most256 homogeneous static delivery jobs, one place and one
time window per activity, up to four capacity dimensions, directed travel,
and distance plus fixed vehicle costs. It refuses the richer live operational
state that this particular label algebra does not represent. The surrounding
engine keeps its general scheduler for those cases.

1. **Exact sequence labels.** A sequence stores duration D, time warp W,
   earliest/latest arrival E/L, distance, and capacity loads. Concatenating A
   and B across travel time t uses:

   ```text
   delta = D_A - W_A + t
   wait  = max(E_B - delta - L_A, 0)
   warp  = max(E_A + delta - L_B, 0)
   D_AB = D_A + D_B + t + wait
   W_AB = W_A + W_B + warp
   E_AB = max(E_A, E_B - delta) - wait
   L_AB = min(L_A, L_B - delta) + warp
   ```

   Cached forward and reverse subsequences allow rejected moves to concatenate
   a fixed number of fragments. Only accepted moves materialize new vectors.
   Depot opening/closing, service times, asymmetric arcs and excess capacity
   are included. Ownership is maintained after accepted moves and route
   modification stamps skip unchanged neighborhoods.

2. **Safe lower bounds.** Distance plus capacity penalties omits only the
   nonnegative time-warp term. If that lower bound cannot improve the current
   penalized score, evaluating the temporal labels is unnecessary. This is
   valid for directed matrices and does not assume that distance-best insertion
   positions are time-window-best positions. In one representative182-job
   epoch this filters35.8million of36.9million proposals. Across that case,
   useful proposal throughput roughly doubles relative to candidate01.

3. **More useful neighborhoods and parents.** The search adds block relocation,
   reversed two-job relocation, 2–1/2–2 exchanges, directed tail exchanges,
   route-preserving crossover, and constructive starts with different window
   and depot-distance priorities. Cluster/whole-route destruction followed by
   exact regret-three insertion crosses assignment barriers. A32-entry feasible
   late-acceptance trajectory supplies additional parents without requiring
   every intermediate step to improve the current incumbent.

4. **Restricted route-column recombination.** Individually feasible routes from
   search states form a bounded archive. Equal job subsets retain the cheaper
   feasible sequence. A deterministic, frozen column pool is combined by a
   four-word bitset exact-cover search, with the physical vehicle count as a
   hard bound. The current complete incumbent's columns are always supplied.

   Customer prices start at zero. Increasing price pi_j by the minimum slack
   of its incident columns preserves `sum(pi_j for j in C) <= cost(C)` for
   every column C. Consequently, selected cost plus the sum of prices of
   uncovered jobs lower-bounds every remaining disjoint cover. The search
   branches on a most-constrained uncovered job and stops at a three-millisecond
   target bounded by the global deadline. Cloning, mask construction, sorting,
   dual preparation and branching all consume that target; preprocessing and
   branch checkpoints preserve the incumbent on expiry. This is exact search
   over a restricted column pool, not a global VRP optimality certificate.

The default settings are20 population members,20ms education,40ms bootstrap,
with route crossover, ruin/regret, constructive diversity, late acceptance
and periodic route recombination enabled. Full-gap SWAP* and separate survivor
quotas remain optional and disabled after their complete-cohort regressions.

Every published improvement is rescheduled by the canonical rich scheduler,
independently verified, checked for complete unique coverage, and compared
against the incoming feasible objective floor. Private infeasible individuals
cannot become dispatchable output.

## Complete development cohorts

All values below use the same observed requests, unchanged due-neighbor0.35
dispatch policy, one CPU16, three-second controller epochs and a one-second
static routing allocation per nonempty epoch. Both native world replay and
the canonical epoch-input/hint/dispatch-set audit pass for every listed case.
Costs are native integer driving-second proxy weights, not physical metres.

| Context/day | Fresh HGS | Fresh16d |01 labels |02 ruin/regret |03 bounds/diversity |04 full-gap SWAP* |05 quotas |06 route columns |07 dual/endgame |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|458/17|430233|450964|439512|434551|431258|434152|432859|431450|432556|
|258/13|284426|294411|289476|286484|286331|285050|286093|284160|282952|
|258/31|283418|301618|289304|284930|284531|285374|284370|284630|282570|
|327/23|394349|414234|405318|403391|402563|408004|402544|396522|399093|
|327/43|376809|410986|392148|385620|378261|375564|381981|377212|380856|
|313/11|322783|340957|330708|324936|323136|323984|324212|324602|323077|
|313/53|277676|294227|289910|280977|277222|280786|281452|278261|277057|
|**Total**|**2369694**|**2507397**|**2436376**|**2400889**|**2383302**|**2392914**|**2393511**|**2376837**|**2378161**|

Candidate06 improves total cost5.207% against the freshly rerun release and
remains0.301% above freshly rerun HGS. The whole-cohort objective chooses06;
neither the three individual HGS wins in07 nor the327/43 win in04 are selected
case by case. Reusing the older historical HGS total2367651 would produce a
different gap; fresh controls are used for current comparisons.

The selected standalone executable is
`b25b837e7cc013195bf0860ef0ddee3103ae1a4c9c0618e06a269481ffbbf912`.
Its full core source and standalone example/test closure are retained under
`results/competition-round4/dynamic-search/candidates/`. The unmeasuredf538
development build is retained but is not treated as an additional benchmark.
The integrated production executable must be tested under its own identity.

Detailed machine-readable audits are `AUDIT-01` through `AUDIT-07` in
`results/competition-round4/dynamic-search/`. The fresh three-backend control
cohort is `r4-fresh03-*`. Subsequent explicitly reused controls are accepted
only after exact canonical problem and singleton-hint equality, identical
global selected request sets, policy AST, environment identity and full-day
revealed-stream fingerprints have been checked by `audit_cohort.py`.

## Negative experiments and remaining diagnosis

- Exact all-gap time-window SWAP* has576 independent Cartesian removal/
  insertion oracle cases and helps some cases, but its total2392914 is worse
  than03. It stays off. A distance-only top-three insertion proof was not
  incorrectly applied to time windows.
- Separate feasible/infeasible survivor quotas and category-aware selection
  give2393511, also worse than03 under this short budget. They stay off.
- Balanced feasible dual initialization plus a reserved32ms final exact-cover
  phase give2378161, slightly worse than06 overall. That complete implementation
  and its results are retained as07; the selected source is restored to06.
- An orthogonal exact assigned-route subset DP inspected36 saved worlds:
 133 eligible routes in06 yield only one improvement of61;132 eligible routes
  in03 yield no improvement. Reordering already assigned short routes is
  therefore unlikely to close the remaining aggregate gap. It is not enabled
  at the cost of a20ms search reserve. The dominant remaining opportunity is
  cooperation between routes and assignment changes.

The native HGS fork also uses the original instance coordinates for sweep
construction, angular route ordering and route-sector searches. The existing
canonical EURO adapter retains the actual directed matrix, service, demand
and windows, but drops those coordinate hints. Thus constraints and objective
are matched while RouteForge gives up an available geometric search aid.
A future matrix-derived landmark/MDS embedding could supply sweep and route
neighborhood hints without changing the observed canonical input. Passing
official coordinates as an explicit hint would instead require a newly
declared common-input cohort and fresh controls; it must not be silently
introduced into the historical comparison. No competitor plan should be used
as a starting solution.

The new Rust checks include2880 directed/fractional time-warp oracle routes,
576 exact exchanged-job gap oracles,240 fleet-bounded restricted-column subset
DP comparisons including zero-cost columns and infeasible fleets, bitset
word-boundary/fleet tests, and deadline/incumbent/guard checks. Six integration
tests and targeted Clippy with warnings denied pass.

The repeated paired final cohorts and the previously unseen71/79/83/89 day
seeds are predeclared in immutable `*-PLAN.json` files before execution.
Their `*-RECEIPT.json`, raw worlds, audits and final report are the authority
for repeated/fresh-day behavior. Full-day process CPU/RSS include the native
controller and data conversion; separately reused historical timing is not a
simultaneous comparative speed measurement.

The native dispatch competition starts new depot routes with an effectively
unlimited homogeneous fleet. It does not establish quality or latency for
already-onboard moving vehicles, locked prefixes, traffic/weather feeds or
thousands of actively changing routes. The engine's richer operational replay
and large static-route benchmarks are separate evidence.
