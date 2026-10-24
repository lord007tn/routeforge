# Large-CVRP historical population and global-order recombination audit

Status: **source-only conditional proposal; execution HOLD**. This audit read
the sources and retained reports named below. It ran no import, helper, parser,
test, compiler, generator, profiler, solver or Git command. It changes this
document only. `road-alias-occurrence/bridge-v1`, the guarded-cache candidate,
frozen sources, inputs and prior results remain untouched. Root chooses any
finite oracle, implementation, source freeze and execution separately.

## Decision

There is a source-supported distinction worth an independent finite proposal:
**a bounded memory of own complete feasible large-CVRP assignments, with a
whole-instance order crossover and a linear hard-capacity decoder**. The
selected large path retains one accepted working assignment and one best
assignment. Its implemented four-route Split is a local, single-state order
generator; it does not consult historical parents.

This is a transfer of mechanisms already present in our small static/dynamic
experiments into a different scaling domain, not a new population/OX invention.
The distinct hypothesis is that historical whole-assignment information can
generate useful new large-instance route groupings under bounded global work.
It is not a claim that the full current ILS cannot reach those groupings.
Finite examples below deliberately distinguish these statements.

The evidence does **not** justify native integration, a quality campaign,
promotion, reopening the stopped road archive, or predicting a FILO2 win. A
finite decoder/transaction oracle is the next concrete deliverable if root
elects to proceed. Arbitrary-f64 exactness and a hidden finite-fleet fallback
are excluded from the first hypothesis.

## What is actually present

Line references are to the source read for this audit; root must bind the exact
source closure before executable work. In the table, `src/` abbreviates
`engines/routeforge-v3/src/`.

| Source | Source observation and implication |
|---|---|
| `engines/routeforge-v3/src/solver.rs:2086–2123` | For complete supported problems above2500 jobs, positive iterations and at least5000ms, the front end calls `localized_cvrp::improve_with_settings`, then returns when supported. It passes neighbours12, temperature3, strings=true, repartition=true, stronger_strings=false, cycles=true. |
| `src/localized_cvrp.rs:30–41` | The **library** `Settings::default()` disables strings/repartition/cycles and uses temperature0.8. That differs from the explicit production front-end override above. A standalone default-library call must not be described as the production-selected configuration. |
| `src/localized_cvrp.rs:120–143,1077–1088,1146–1174` | Search owns one physical working route assignment; the outer loop retains a separate complete best. Transactions restore changed routes and the exponential acceptance rule can accept feasible worsening states. There is no historical population or parent selection in this path. |
| `src/localized_cvrp.rs:409–460` | `split_order` is an exact real-arithmetic fixed-order, at-most-k partition DP with k-by-n tables and a backward capacity scan. Its worst-case work is O(k n²), memory O(k n), for the order it receives. It is not global ordering optimization. |
| `src/localized_cvrp.rs:461–540,1113` | At iteration multiples of256, the enabled repartition selects at most four nearest nonempty routes, refuses more than800 collected jobs, generates an angular or nearest-neighbor order, then decodes it with at most the selected number of vehicles. Thus a Split implementation exists and is enabled by the production front end, but its input is a local single-state subset. |
| `src/localized_cvrp.rs:259–399,674–758` | Ordinary recreate already has a full-fleet fallback if local insertion finds no feasible choice; whole-route ruin, spatial walks, adjacent strings and three-route cycles also exist. It would be false to describe the full old solver as incapable of cross-route movement. |
| `src/split_population.rs:11,49–79,379–434,436–476` | Our own feasible population, route/order inheritance, exact structure comparisons and survival already exist, but `MAX_JOBS=256` bounds this backend. It constructs dense distances/durations and a general fixed-order DP. Removing its size guard is not a scalable implementation. |
| `src/penalized_population.rs:97–100`; `src/observer_recombination.rs:1647–1649` | These support predicates inherit the small static bound through `split_population::supports`. The dynamic observer's OX/aligned population is not the selected5k/10k kernel. |
| `src/observer_recombination.rs:211–243,859–891,1098–1158` | The existing observer backend builds a dense `(n+2)²` arc array, uses quadratic penalized Split, and already mixes shuffled parent orders. Its unlimited-order decode can refuse a result exceeding the fleet. Reusing its Data or lifting its guard would retain quadratic allocation/work. |

`research/competitive-round4-large.md` records why the localized kernel and its
four-route Split were introduced. `research/competitive-round5-large.md` records
later chains, long CROSS, overload variants and complete pair exchange. The
proposed historical input is absent from those inspected large-kernel paths;
the underlying crossover idea is already present elsewhere in our code.

The local MIT HGS headers provide mathematical context, not implementation:
`third_party/HGS-CVRP/Program/Genetic.h` exposes OX plus Split/population, and
`Program/Split.h` explicitly distinguishes unlimited and limited fleet.
No GPL code or competitor solution is used. The root-refreshed primary Split
reference reports O(n) hard-capacity unlimited-fleet Split and O(nm) limited-
fleet Split: [Vidal, Split algorithm](https://arxiv.org/pdf/1508.02759),
[author's Split Library](https://github.com/vidalt/Split-Library). The derivation
below is explicit; no external implementation is translated.

## Prior negatives remain binding evidence

These are readings of retained reports, not new executions or refreshed timing
measurements.

* `quiet-block/quiet15-development-retry/REPORT.md`: the complete eight-row large
  development block loses all8 FILO2 rows, aggregate+0.3653%; it improves release
  by0.1605%. A previous one-case10k win did not establish consistent superiority.
* `research/competitive-round5-cached.md`: sparse/current-arc caching loses its
  fixed-work computational check. Higher stochastic proposal rates were not an
  equal-work speed proof. No cache combination is inferred here.
* `dirty-education/r5-dirty01-development/REPORT.md`: the changed scheduler loses
  all8 FILO2 and release rows; aggregate+1.5050% against FILO2. This proposal does
  not silently enable dirty education.
* `mixed-assignment/RESEARCH.md` and `block-assignment/RESEARCH.md`: the one-token-
  per-route exact matching variants lose both original Ghent screens to FILO2.
  They preserve each selected route's residual order, use one outgoing token
  per route, and optimize a fixed token selection. A whole-order child has a
  different neighborhood, but greater expressive power alone predicts no win.
* `research/competitive-round5-observer-recombination.md`: the dynamic
  publication observer loses0.51613% in its original11 cohort against HGS.
  Saved unselected crossover witnesses add no final gain over the canonical
  guide there. This tests publication retention in the small dynamic model,
  not scalable feasible-only historical mixing in the large localized path.
* `road-route-archive/CENSUS-RESULT.md`: exact whole-route column covers gain0
  on the three frozen road400/600/1000 terminal-parent pairs, so that archive
  branch stops. This proposal neither adds more parents to rescue that census
  nor treats it as large-instance evidence. It generates new routes from an
  order; it does not select a cover from unchanged saved parent columns.

## One fixed first hypothesis

The following is a source proposal, with one common policy across all original
large cases. Its constants are a bounded engineering choice, not values fitted
to new scores; changing them would create a separately reviewed hypothesis.

1. Retain a FIFO ring of at most8 **own complete feasible** physical assignments,
   with complete directed structural keys. The existing separately feasible best
   remains protected outside the ring. Compare keys exactly, not by hash alone.
   No comparator plan, saved optimized plan, new seed, changed model or warm
   start is an input.
2. At the existing256-iteration repartition cadence, capture the current
   committed feasible state once. When at least two distinct ring members
   exist, try one global child **in place of that cadence's local four-route
   repartition**. A singleton ring uses the original local repartition. This
   is an intentional search-policy change; original RNG trajectories will not
   be claimed equal after it is enabled.
3. Select two distinct ring members uniformly. Flatten each in stored physical
   fleet order, skipping empty slots. Draw two uniform job positions and retain
   their inclusive min-to-max interval from parent A; fill remaining positions in parent B
   order while excluding already preserved IDs. No extra mutation, route-order
   shuffle, infeasible pool, penalty adaptation, diversity weight or new local
   move is added in this first hypothesis.
4. Decode that one complete permutation by the linear hard-capacity DP below.
   Reconstruct its entire partition. If its used-route count exceeds the actual
   available fleet, **refuse the child**; do not truncate routes, discard jobs,
   activate extra vehicles, insert a hidden O(nm) fallback or alter the model.
5. A proposed child is private until complete job identity, every resource,
   fleet and exact objective guards succeed. Schedule the complete fleet in
   original vehicle order, including empty slots. Recompute its canonical
   physical objective and retain the canonical incumbent on any failure.
   Apply a completed child through a whole-fleet transaction so the unchanged
   outer acceptance rule can accept it or restore the exact prior assignment.
   Rebuild owner/position/load/cost arrays from the complete child; do not splice
   stale labels from either parent. Keep the existing bounded local education
   and three-cycle policy. No global local-optimum claim follows.

The first implementation would therefore test historical order inheritance
under a bounded decoder, rather than combine the failed matching, dirty,
overload, stronger-string, route-archive or observer-publication candidates.
Canonical acceptance and the existing independent feasible best remain the
authority; a low DP score is never publication evidence.

This is a prospective integration policy, **separate from the first mathematical
finite proof**. A first pure decoder/OX oracle would accept explicit integer
directed costs, demands, fleet, parent permutations and cut positions. It would
not create a ring, choose its cadence, educate a child, run an optimizer or
claim a performance/quality result. Ring retention and education integration
require their own later frozen policy and root decision.

## Cost, capacity, coverage and fleet mathematics

Work on the already supported homogeneous common-depot static profile with the
all-orders clock certificate. The first operator additionally certifies exact
depot-loaded cancellation: nonnegative q[j,d] and activity change exactly−q[j,d]
in every represented resource. No binding unrepresented policy is removed.
Along each delivery route, resource load is nonincreasing, so initial summed
load is its peak and is independent of order/gap. D≤4 is the actual dimension
count; unused dimensions do not supply feasibility.

For a complete order u[0..n), let

    Q[d,j] = sum_{h<j} q[u[h],d]
    P[j]   = sum_{h=0}^{j-2} c(u[h],u[h+1]),  P[0]=P[1]=0.

Here c is the original distance objective on an arc, and f is the original
nonnegative charge per used vehicle. A nonempty segment [i,j) is feasible iff
Q[d,j]−Q[d,i]≤capacity[d] for every d. Its physical objective is

    C(i,j) = c(DEPOT,u[i]) + P[j]−P[i+1] + c(u[j−1],DEPOT) + f.

Let L[j] be the least feasible cut i for endpoint j. Nonnegative demands make
the valid cuts exactly [L[j],j−1] and make L[j] nondecreasing, including when
some demands are zero. All D limits can be advanced by monotone cursors in
O(nD), with an explicit check that every singleton fits.

The unlimited-route optimum for this fixed order obeys

    F[0] = 0
    F[j] = P[j] + c(u[j−1],DEPOT) + f
           + min_{L[j]≤i<j} { F[i] + c(DEPOT,u[i]) − P[i+1] }.

Each predecessor's bracketed value is independent of j. Insert i=j−1 into a
monotone minimum deque, remove cuts below L[j], and retain one predecessor for
reconstruction. The deque key is `(F_cost[i]+a[i], F_route_count[i], i)`:
compare exact objective first, then fewer routes, then the earliest predecessor.
The chosen result is therefore lex(cost, route count, earliest predecessor),
with the same rule recursively resolving its prefix. Each cut enters and
leaves at most once. This gives O(nD+n) arithmetic work and O(nD+n)
auxiliary storage. It does not require symmetry, a triangle inequality, a full
matrix or approximate nearest-neighbor distances. Symmetry remains part of
the unchanged localized backend's domain.

OX preserves every job exactly once: the retained A interval has no duplicate
IDs; filtering those IDs from the complete B permutation leaves exactly its
complement, which fills precisely the unoccupied positions. Split creates
disjoint nonempty consecutive segments whose union is that complete order.
Padding the reconstructed k≤V routes to the original V physical slots preserves
coverage and fleet; every nonempty segment pays f exactly once. Validate these
properties independently before mutation rather than trusting the proof's
implementation prerequisites.

This decoder optimizes its fixed order with **unlimited** route count. A result
with k≤V is an optimum among all partitions of that order and is fleet-feasible.
A result with k>V is refused, even if a costlier valid V-route partition exists.
It would be false to call this a complete finite-fleet decoder. An exact
finite-fleet recurrence is

    F[k,j] = b[j] + min_{L[j]≤i<j} {F[k−1,i] + a[i]},

with a[i]=c(DEPOT,u[i])−P[i+1], b[j]=P[j]+c(u[j−1],DEPOT)+f.
One deque per successive route layer gives O(Vn+nD) work; retaining all
predecessors costs O(Vn). If V can grow with n, this is not a uniform linear
bound. It is deliberately outside the first proposal. Fleet-refusal rate must
be reported; repeated refusals cannot be hidden by choosing new orders/seeds.

## Numerical contract: real arithmetic is not arbitrary binary64

The factorization changes addition/subtraction association relative to native
route left folds. A prefix subtraction can also lose a small load increment
after a very large cumulative demand. Nonnegative inputs and a final canonical
replay do not make those intermediate comparisons exact.

The first decoder therefore requires a **checked exact-integer certificate**:

* Each represented capacity and initial demand, and the exact cancelling
  activity change, is integral and representable without loss. Build cumulative demands with checked
  integer arithmetic and bound all totals before conversion/comparison; do not
  infer this from integer coordinates or inspect only the last route's load.
* Require a positive integral distance weight and nonnegative integral f for
  this first native certificate. Check raw rounded distances and their integer
  products with the weight using checked integer arithmetic, then confirm the
  unchanged floating expression agrees. Evaluate every required adjacent/depot
  objective arc with the original geometry/rounding/weight expression. These evaluated objective atoms and f
  must be finite, nonnegative integers. Check the original raw distance totals
  too when binding canonical distance-times-weight evaluation. No rounding of
  a fractional objective or demand is allowed to obtain eligibility.
* Use a conservative checked integer bound for all cumulative loads, internal
  costs, reconstructed complete objective, and signed transformed a/F+a/b
  intermediates, strictly within the consecutive binary64-integer range
  2^53−1. A sufficient bound can use the actual maximum atom B and checked
  `8*(n+V+1)*B`; this covers up to n temporary decoded routes before the fleet
  refusal, not just V routes. Load and raw-distance totals require their own independent bounds. Perform the
  products and conversions in checked integer arithmetic, never as a rounded
  floating-point guard. Treat negative/positive zero representation separately
  from arithmetic equality where raw state is compared.
* Recompute each reconstructed route's demand and objective independently,
  preserve the actual fleet-indexed route order, then perform native canonical
  scheduling. Publication still requires the original objective and all
  constraints to pass. Any guard failure refuses only this operator, records
  its reason and retains the ordinary large solver; it changes no input model.

Under that certificate, integer prefixes/differences and objective comparisons
are exact for the stated recurrence. General fractional/magnitude domains are
**not covered**. An alternative ranking approximation with canonical acceptance
would be another reviewed source contract, not an undeclared fallback. Root
must inspect eligibility of the complete original cohort before a quality
protocol, without choosing configurations per eligible case after scores.

## No-extra-dense-matrix interface and resource bound

The prospective decoder interface needs only `(order, depot_arc, adjacent_arc,
demand, capacity, fixed_cost, actual_fleet, deadline/work_cap)` and returns
either a complete private partition plus exact certificate or an explicit
refusal. It must share the existing immutable problem/geometry, job locations
and neighborhood data. It must not instantiate `observer_recombination::Data`,
`split_population::Data`, a new solver or another constructor.

With P=8, capture/key validation and worst-case exact ring comparison cost
O(P(n+V)+nD). OX is O(n). Required on-demand arc evaluation is O(n), then Split
is O(nD+n), reconstruction O(n), and rebuilding the fleet arrays O(n+V+nD).
Private parent/ring storage is O(P(n+V)), keys O(Pn), and decoding adds
O(nD+n+V). There is no new n-by-n or population-by-n-by-n allocation. Sharing
existing neighbors is necessary; rebuilding a KD tree per child is not part
of this bound.

The complete native scheduler/independent verifier work, whole-fleet copying,
allocation, ring comparison and every rejected attempt count inside the same
continuous original solve budget. The arithmetic bound is **not** a claim that
the generic scheduler itself is a constant-cost operation or that this change
is faster. The isolated fixed-work cache loss and the profiled refresh/edge
costs make full-copy/replay frequency material. One attempt per existing256
cadence bounds extra global work per ILS iteration amortized by that cadence;
it does not guarantee a favorable wall-time tradeoff. Deadline/work expiry
discards a private child atomically and retains all refusal/progress counters.

## Independent finite separation and counterexamples

All following values are hand-derived proposed oracles, not executed tests.
Use distinct job IDs at coincident positions if needed; all-order windows and
shifts must satisfy the unchanged temporal certificate. Let depot be0 on a
line, L=−10, R=+10, unit demand, capacity2, two available vehicles, unit distance
weight and f=1. Each mixed L/R route costs41; a same-location pair costs21.

**Historical information and creation of new routes.** Jobs1,3 are at L and
2,4 at R. Current A is `[1,2];[3,4]`, cost82. An alternative historical parent
B1 is `[3,2];[1,4]`, also82. Keep only position0/job1 from A's giant order
`[1,2,3,4]` and fill from B1's order `[3,2,1,4]`: child order is `[1,3,2,4]`.
Its feasible two-route Split is `[1,3];[2,4]`, cost42. Neither child route is
an unchanged column of either parent; every two-column cover from those parent
routes costs82. Thus this is generation rather than saved-column selection.

Now replace historical B1 by B2=`[2,3];[4,1]`, with the same cost82. Its fill
order produces `[1,2,3,4]` and Split cost82. Hold **all** old current/best,
owner/position/load/cache/controller/RNG/clock values fixed. The entire old
large-solver next transition is identical under these two external histories:
neither history is an input to its Search state. The proposed parent-conditioned
transition can differ. That is an information-dependence separation for the
whole old transition, not merely a comparison against one local move.

This example does **not** trap old ILS: an ordinary feasible exchange of jobs2
and3, or a suitable existing local repartition, already obtains cost42. Nor does
it prove the two historical states occur in native5k/10k search with useful
frequency. Claiming a whole-ILS quality barrier from this oracle would be wrong.
The small dynamic backend already has the parent-information capability; its
absence is specific to the selected large path.

**Unlimited Split is not finite-fleet Split.** For order `[L,R,R,L]` with the
same demands/capacity/fleet/f, the only feasible two-segment cut is after2:
`[L,R];[R,L]`, cost82. The unlimited optimum is `[L];[R,R];[L]`, cost63 using
three vehicles; four singletons cost84. The first decoder must refuse63 under
fleet2. It must not report infeasibility of the original order/problem, because
the valid two-route partition82 exists. This is an independent adversary for
the exact fleet policy and for any proposed silent unlimited/limited fallback.

The finite suite should additionally enumerate all cuts of small orders and
all route limits, compare the linear unrestricted result to an independent
quadratic DAG oracle, reconstruct every selected segment, and recompute costs,
all load dimensions, complete coverage, fixed fees and physical fleet slots.
Include zero-demand jobs, coincident coordinates, exact capacity boundaries,
nonzero f, nonfinite/overflow certificates, prefix cancellation adversaries,
expired work/deadline at each transaction boundary and exact rollback. Check
the historical-information oracle with frozen parent order/cut choices; a
random test finding one good child is not an exhaustive or probability claim.

## Advancement and STOP conditions

Root may choose an independent finite oracle and then a separate implementation
proposal. No implementation or execution is authorized by this document.

Before any quality campaign, a separately frozen own-state diagnostic must
retain the complete fixed scope and distinguish: structurally distinct ring
states; actual mating attempts/parents/cuts; integer/profile refusals; fleet
refusals; completed new route/partition witnesses; canonical child versus both
parents/current/best; accepted global transactions; and total work/replay cost.
No saved competitor plan, offline own optimized plan or selected seed may be a
start or rescue input. An incomplete scope remains incomplete; a negative
first scope cannot be rescued by changing the ring/cadence/decoder.

No distinct historical parents, no completed admissible novel assignments, or
no useful canonical children in the predeclared occurrence scope is a reason
to STOP before combining this with more operators. A positive occurrence only
permits a separately matched original-model comparison with all overhead in
budget. It cannot establish a FILO2 win, explain the existing gap, authorize
promotion or consume untouched confirmation automatically.

The central unresolved question is empirical: does additional historical
assignment information pay for its copying/decoding/replay cost on the original
large models? Source absence and the finite42-versus82 example alone do not
answer it.
