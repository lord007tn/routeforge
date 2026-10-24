# Route-native search: three falsifiable next experiments

Source review dated 2026-10-18. This note records observed implementation
differences and untested experiments. It identifies hypotheses to test rather
than a proven cause of the FILO2 quality gap. The
[live kernel map](route-native-kernel.md) describes the mathematics and
publication contract. FILO2 is the pinned original commit
`17b8f844b4779832d673b59d6ba28aedee1cba52`; see its
[loop](filo2-loop-map.md) and [neighborhood](filo2-neighborhood-map.md) maps.
Route-native source links below use the immutable seed61 snapshot where
possible, so later product edits do not change the inspected implementation.

## Measured context, separate from explanations

Both development screens declared six outcomes, retained six valid outcomes,
passed their source/input/binary identity postflight and ended with
`stop_no_quality_win`. Each process had 30 seconds of aggregate wall/CPU budget,
one worker on CPU 4 and an 8 GiB limit. The candidate and global diagnostic
within each size have identical verified constructor route hashes; FILO2 starts
from its own construction.

| Frozen screen | Jobs | Designated candidate | Global diagnostic | Fresh FILO2 |
| --- | ---: | ---: | ---: | ---: |
| seed60, routes-v1 (`../../results/competition-round5/tour-search/route-native-ghent2-60/summary.json`) | 5,000 | 141,571 | 141,954 | 134,270 |
| seed60, routes-v1 | 10,000 | 259,129 | 261,136 | 242,451 |
| seed61, routes-v2 (`../../results/competition-round5/tour-search/route-pairs-ghent2-61/summary.json`) | 5,000 | 142,434 | 144,215 | 133,816 |
| seed61, routes-v2 | 10,000 | 258,156 | 259,077 | 242,783 |

The screens use different seeds and different candidate policies. Their costs
and counters are descriptive, not an isolated causal v1/v2 comparison. The
seed60 full report (`../../engines/tour-search/verification/RESULTS.md#route-native-feasible-kernel-seed60`)
and both immutable summaries retain the detailed validation and resources.

Seed61's expanded phase performed 80,099,948 customer-pair trials and accepted
377 swaps at 5k; at 10k, it performed 36,563,581 trials and accepted 306 swaps.
It recorded 516/366 phase calls and 139/60 completed no-gain phase passes,
respectively. These counters show that the added phase executed and found
improvements. They do not measure its wall-time share or the contribution of
any subexpression. In particular, the number of capacity-feasible pair trials
is not recorded, so six distance calls per admitted pair cannot be multiplied
by all trials and reported as measured square-root work or CPU percentage.

## 1. Cache route-version removal partials before changing the neighborhood

**Source facts.** For customer `u` with predecessor `p` and successor `s`, its
removal cost is

```text
rho_r(u) = d(p,s) - d(p,u) - d(u,s).
```

It is invariant while route `r`'s version is unchanged. Exact independent
reinsertion SWAP* between `u in A` and `v in B` is

```text
Delta = rho_A(u) + rho_B(v)
      + best_insert(v, A without u) + best_insert(u, B without v).
```

The inspected Rust swap_star (`../../results/competition-round5/tour-search/route-pairs-ghent2-61/source/engines/tour-search/src/route_descent.rs#L762`)
already caches the three best insertion gaps. However, after capacity checks,
its removal terms at lines 789-794 make six distance calls per evaluated pair;
the removal-bridge insertion check also recomputes the old bridge distance.
The metric (`../../results/competition-round5/tour-search/route-pairs-ghent2-61/source/engines/tour-search/src/model.rs#L100`)
computes rounded Euclidean distances rather than reading a dense matrix.

FILO2 also calculates uncached distances with a square root (`../../third_party/filo2/instance/Instance.hpp#L68`).
Its distinction is reuse: Solution incident arcs (`../../third_party/filo2/solution/Solution.hpp#L698`)
are stored, OneZeroExchange partials (`../../third_party/filo2/localsearch/OneZeroExchange.hpp#L92`)
prepare the removal contribution, and the
operator loop (`../../third_party/filo2/localsearch/AbstractOperator.hpp#L432`)
prepares the first endpoint's partial before scanning partners. Sparse anchor
edge costs are also stored once (`../../third_party/filo2/movegen/MoveGenerators.hpp#L360`).
The ejection-chain source explicitly
defers and caches removal calculations (`../../third_party/filo2/localsearch/EjectionChain.hpp#L145`).
No explicit hardware-prefetch instruction was found in the inspected local
search, solution and move-generator paths. Partial caching should not be
described as a measured hardware-prefetch advantage.

**Inference.** Recomputing invariant terms may consume work that could instead
complete more descent or recreation. The receipts do not establish its share
of runtime or whether saving it would close the quality gap.

**Untested experiment.** Add only incident-arc/removal-partial caches with
linear storage, invalidated by the existing route version on edit, recreation
and rollback. Do not add a dense customer matrix or change move order, ties,
capacity tests, selected neighborhoods or acceptance policy. First use a fixed
number of deterministic probes/commits on identical verified states: compare
every proposed delta, chosen move and final route sequence against the direct
calculation, including singleton routes and repeated coordinates. Then profile
distance calls, capacity-passed trials, cache refreshes and phase wall time in
a fixed-work run. An equal-budget run can additionally measure completed
basins and final cost, but must charge cache construction and replay. If
fixed-work time barely changes, this work hypothesis is falsified; if time
improves without quality, it is an implementation gain, not a demonstrated
explanation of the quality gap.

## 2. Let bounded recreation discover route memberships along a walk

**Source facts.** FILO2's
removal walk (`../../third_party/filo2/opt/RuinAndRecreate.hpp#L46`)
alternates route adjacency and spatial jumps. A jump starts from the current
customer and can deliberately select a previously unvisited route. Its
reinsertion (`../../third_party/filo2/opt/RuinAndRecreate.hpp#L136`)
discovers candidate route owners afresh for each removed customer from that
customer's stored neighbor list. The
default list width (`../../third_party/filo2/Parameters.hpp#L12`) is 1,500, subject
to available vertices and configured parameters. This is not its local move
generator width.

Our recreation (`../../results/competition-round5/tour-search/route-pairs-ghent2-61/source/engines/tour-search/src/route_descent.rs#L1092`)
chooses at most six occupied owners from the initial root's nearest 32
customers, plus at most two actual empty slots. That owner set stays fixed
through at most 32 removals and all regret insertions. The removed customers
can include distant customers on those routes; the limitation is the fixed
owner set, not a strict geometric radius on every removed customer.

Expanded SWAP* nominates physical route pairs (`../../results/competition-round5/tour-search/route-pairs-ghent2-61/source/engines/tour-search/src/route_descent.rs#L699`)
through the nearest-32 edge graph. It then considers every customer pair
inside each nominated pair, including customers not themselves in each
other's neighbor rows. It does not introduce arbitrary distant owner pairs
or a simultaneous multi-route repair.

Both engines can cross barriers involving more than two routes by jointly
removing customers and reconstructing feasible routes. FILO2 additionally
installs an ejection-chain tier (`../../third_party/filo2/main.cpp#L134`): its
chain logic (`../../third_party/filo2/localsearch/EjectionChain.hpp#L93`)
allows a temporary overloaded destination, fully repairs the current
overloaded source with the next relocation, and requires cumulative negative
delta. The route-native mode does not call the separate Rust chain kernel.
This is a portfolio difference, not proof that a given final assignment is
unreachable by the existing pair moves or recreation.

**Inference.** A fixed root-derived region may repeatedly preserve an
unhelpful boundary between route memberships. A growing walk could expose a
useful multi-route reassignment without adding another local operator.

**Untested experiment.** Change only how the recreation region is selected:
discover additional owners from successive removed customers instead of only
the initial root. Keep the same maximum eight rows, 32 removals, actual fleet
slots, regret reconstruction, local moves and basin policy. A broader sparse
query must remain bounded and its construction/query time must be charged.
Test job conservation, fixed fleet, transactional failure and complete replay
on tiny states. Use a fixture where every existing pair proposal is exhaustively
checked and a verified three-owner reconstruction improves; do not claim an
exclusive barrier witness without that enumeration. On fixed states record
new owner memberships outside the original region, distinct owners touched,
repair failures, post-descent gains and work. Then compare the frozen policies
under equal complete-process budgets and fresh preregistered development
seeds. If newly exposed memberships do not produce useful improvements per
observed second, reject this explanation. FILO2 may
create a singleton route (`../../third_party/filo2/opt/RuinAndRecreate.hpp#L182`);
copying that behavior without our fixed fleet guard would change the problem.

## 3. Adapt search effort and investigate basin admission only with evidence

**Source facts.** FILO2 starts with per-customer
`omega = ceil(log(number of vertices))` and adjusts the removal counts of
affected customers using post-descent cost change relative to mean arc cost
(initialization (`../../third_party/filo2/main.cpp#L169`),
feedback (`../../third_party/filo2/main.cpp#L375`)). It also resets active breadth
on global-best improvement and doubles affected vertices' active fractions
after stagnation (controller (`../../third_party/filo2/main.cpp#L344`)).

The width correction matters: the default local granular width is **25**,
with initial active fraction **0.25**. Nominal own-prefix sizes are about
6, then 13, then 25; edges can also remain active through the other endpoint.
See defaults (`../../third_party/filo2/Parameters.hpp#L20`) and
activation (`../../third_party/filo2/movegen/MoveGenerators.hpp#L265`).
It is incorrect to claim FILO2's local 25-neighbor graph is wider than our
32-neighbor graph. The 1,500-neighbor distinction above belongs to removal
and recreation, not the active local move graph.

FILO2's time-based annealing (`../../third_party/filo2/opt/SimulatedAnnealing.hpp#L26`)
compares to the current accepted reference, with

```text
T(t) = T0 * (Tf/T0)^(t/period)
P(accept a positive change Delta) = exp(-Delta/T(t)).
```

The current route-native controller (`../../results/competition-round5/tour-search/route-pairs-ghent2-61/source/engines/tour-search/src/route_descent.rs#L1352`)
instead admits completed basins when

```text
C_basin <= C_best + max(1, floor(C_best/300)).
```

It cycles removal intensity through 8/16/24/32, rather than learning a
customer-specific intensity. For `routes-pairs`, a complete no-gain expanded
pair phase is required before each basin decision.

**Measured constraint on the explanation.** The frozen seed61 candidate
recorded **zero rejected basins at both sizes**. Seed60 recorded only two at
5k and zero at 10k. Consequently these runs do not support the specific claim
that record-band rejection blocked the observed escapes. The source policies
differ, but changing admission is a weaker immediate hypothesis than the
cache and region experiments. Seed61 completed 139/60 recreations and 138/59
basins at 5k/10k; their difference from seed60 is not a paired policy effect.

**Untested experiment.** Instrument removal size, region membership, basin
signature, phase time and improvement per completed recreation. First test
only adaptive removal intensity versus the fixed cycle, holding region
selection, admission and local moves fixed. A separate admission experiment
would change only reference-based acceptance and retain a protected best;
it must not simultaneously change intensity or breadth. Fixed-work tests
should reproduce each controller's mathematical decisions for supplied
cost/temperature sequences. Equal-budget comparisons must include full
preparation and publication and report all failures. If rejected basins remain
absent, do not attribute the result to admitting previously rejected basins;
if extra completed basins yield no quality benefit, more basin throughput
alone has not explained the gap.

## Scope of any later rich-policy extension

These findings concern the certified static symmetric integer CVRP profile:
one customer vertex per whole job, positive scalar demand, common capacity,
fixed fleet and nonbinding clocks. They do not establish performance or
feasibility for traffic, weather, multiple windows, fuel, live commitments,
pickup/drop shipments or male/female policies. The adapter rejects richer
models before this projection; see the
[kernel scope](route-native-kernel.md#scalar-capacity-does-not-encode-passenger-policies)
and [rich-constraint map](../rich-constraint-search-map.md#what-is-implemented).

A later rich-policy recreation must move a whole job's coupled activities,
not treat pickup and drop as independent scalar-demand customers. It must
preserve onboard loads and executed/committed prefixes, enforce precedence
and eligibility, and replay occupancy/nonmixing at every activity boundary.
Time, fuel and ride constraints require the appropriate schedule/resource
state; deleting an activity or changing traffic cannot inherit an old
feasibility certificate. Complete rescheduling and independent admission
remain necessary. None of the proposed scalar-CVRP experiments supplies that
extension or evidence that it scales.

No native workloads, tests, builds, Git operations or product edits were
performed for this note. The experiments above remain unimplemented and
unmeasured; the frozen losses and stop decisions remain unchanged.
