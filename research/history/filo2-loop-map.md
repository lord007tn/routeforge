# FILO2 control loop and its mathematical state

This is a source-derived map of the pinned implementation, not an assertion
that any one mechanism explains the quality gap. The recorded official source
is `acco93/filo2` commit `17b8f844b4779832d673b59d6ba28aedee1cba52`;
the recorded executable SHA-256 is
`61da3c450e9dcf48432a64597932da38f775079ba636d4c8b176a1a5db7130b2`.
The manifest is `benchmarks/dependencies/round3-filo2-build.json`. Its build uses
Release, time-limit and verbose modes, without the GUI. On 2026-10-18 the hashes
of the seven sources mapped below matched that manifest: `main.cpp`,
`Parameters.hpp`, `opt/RuinAndRecreate.hpp`, `opt/SimulatedAnnealing.hpp`,
`localsearch/LocalSearch.hpp`, `movegen/MoveGenerators.hpp`, and
`solution/Solution.hpp`. No new executable or benchmark was run for this map.

Source references below are repository-relative `file:line` anchors. The scope
is the source as inspected; later experimental controllers require their own
results and should not be silently substituted for this comparison.

## Problem and persistent states

Let `n` be the number of customers, `N=n+1` the number of vertices including the
depot, `q_i` each delivery demand and `Q` the common vehicle capacity. A complete
solution consists of disjoint depot-returning routes covering every customer
once, with route loads at most `Q`, and cost `C(S)=sum_(i,j in S) d(i,j)`.

The implemented distance is static symmetric rounded Euclidean distance,
`floor(sqrt((x_i-x_j)^2+(y_i-y_j)^2)+0.5)`, not a departure-time-dependent road
oracle: `third_party/filo2/instance/Instance.hpp:67-81`. The stored instance
fields are one capacity, coordinate arrays, demand array and neighbor lists:
`Instance.hpp:100-116`. A route slot pool allows up to a customer-scale number
of routes, rather than representing an externally supplied heterogeneous fleet:
`third_party/filo2/solution/Solution.hpp:34-42`.

FILO2 maintains three logically distinct states:

- `B`: best complete solution found, with monotonically decreasing recorded
  cost. It is updated before the acceptance decision (`main.cpp:329-350`).
- `S`: accepted working solution, whose cost is `reference_solution_cost`
  (`main.cpp:242-243,403-421`). It may be more expensive than `B`.
- `S'`: a shaken and locally improved proposal stored in `neighbor`. Rejected
  proposal edits remain undoable until the next iteration starts
  (`main.cpp:251-254`).

`get_svc()` is a bounded LRU cache of recently modified vertices, not the full
fleet or an exact record of all removed customers. Its API is explicitly
documented at `Solution.hpp:731-759`; edits insert changed endpoints, for example
at `Solution.hpp:218-220,364-365,441-447`. Default cache history is 50, passed
through `min(N,history)` at `main.cpp:58`; default value is in
`third_party/filo2/Parameters.hpp:10`.

## Initialization and one complete iteration

| Stage | Actual operation | Source |
| --- | --- | --- |
| Construct | Limited Clarke-Wright singleton-route endpoint merges | `main.cpp:58-67`; `solution/savings.hpp:15-82` |
| Optional route count reduction | Compute a first-fit-decreasing packing target and invoke ROUTEMIN only if the current route count exceeds it | `main.cpp:97,107-124` |
| Prepare sparse search | Initialize per-vertex active-neighbor fractions, shake sizes and cooling schedule | `main.cpp:149-195` |
| Restore accepted state | Undo last rejected proposal; clear proposal logs and recent-modification cache | `main.cpp:251-254` |
| Propose | Remove/reinsert a route/spatial walk of customers using `omega[seed]` | `main.cpp:265`; `opt/RuinAndRecreate.hpp:22-191` |
| Improve proposal | Apply broad exchange RVND, then ejection-chain tier; restart the tier sequence after an ejection-chain improvement | `main.cpp:127-138,289`; `localsearch/LocalSearch.hpp:194-203` |
| Adapt | Update best, candidate density, and perturbation intensity using the post-local-search result | `main.cpp:301-401` |
| Accept or reject basin | Compare the complete feasible proposal against the accepted state using annealing; retain an undo log after rejection | `main.cpp:403-424` |

The packing result named `kmin` is produced by a greedy bin-packing heuristic;
its name does not constitute a proof of the minimum possible route count.
The global time loop is at `main.cpp:245-249`; preprocessing is charged to that
clock, and the cooling period subtracts elapsed preprocessing time at
`main.cpp:193-195`. That is a cooperative iteration-level stop, not a claim that
every inner operation checks a deadline. External matched-budget meters remain
the authoritative whole-process timing evidence.

## Ruin and recreate: a compound feasible proposal

Select a uniformly random customer `s` and set a removal target `m=omega_s`
(`RuinAndRecreate.hpp:18,29-35`). Before removing each current customer, choose
the next walk vertex. With a random choice, move to its predecessor or successor
within the same route, wrapping past the depot; otherwise jump to a nearby
remaining customer, sometimes excluding all routes already touched
(`RuinAndRecreate.hpp:46-88`). Remove the current customer and any resulting
empty route; stop early if there is no next vertex
(`RuinAndRecreate.hpp:93-103`). This is a route/spatial walk, not independent
uniform removal of `m` customers.

Choose one of four reinsertion orders: shuffled, decreasing demand, decreasing
depot distance, increasing depot distance (`RuinAndRecreate.hpp:105-123`). For
each removed customer `u`, collect routes containing any of its stored nearby
customers. Examine every insertion gap in those eligible routes, subject to
`L_r+q_u<=Q` (`RuinAndRecreate.hpp:136-155`). Insertion into gap `(a,b)` costs

`Delta_insert(a,u,b)=d(a,u)+d(u,b)-d(a,b)`.

The implementation checks internal gaps and the final customer-to-depot gap
(`RuinAndRecreate.hpp:155-179`). If no eligible route exists, or opening a
singleton costs less than the best insertion delta, open a singleton route;
otherwise perform the cheapest found insertion
(`RuinAndRecreate.hpp:182-188`). Capacity is maintained during reinsertion.
Customer coverage is deliberately incomplete during removal/reinsertion but is
restored before the complete proposal is locally searched and accepted.

This changes several assignments and orders before demanding that the complete
proposal be competitive. It can therefore cross barriers that a sequence of
individually improving, immediately committed relocations cannot cross.
Whether that capability accounts for a particular benchmark loss still needs
an ablation; the source alone does not measure its contribution.

## Local improvement is broad, sparse and incremental

The first tier contains 22 exchange neighborhoods: relocate/exchange customer
strings of lengths up to three, their listed reversed variants, tails, split
and 2-opt (`main.cpp:127-132`; names are resolved to implementations at
`LocalSearch.hpp:77-148`). The second tier contains `EJCH`, constructed as
`EjectionChain<25>` at `LocalSearch.hpp:113-118`. The template parameter should
not be relabeled as an exact observed chain depth without inspecting its
implementation and execution counters.

Within a tier, operator order is shuffled, and each operator is applied once
in that pass (`LocalSearch.hpp:163-173`). An individual operator repeatedly
executes feasible improving moves and updates affected move descriptors
(`third_party/filo2/localsearch/AbstractOperator.hpp:69-117`). The composer
restarts both tiers if the later tier improved the proposal by more than the
tolerance (`LocalSearch.hpp:194-203`). This is not an exhaustive descent over
every possible unpruned move in every neighborhood.

Initial descriptor generation uses moves incident to SVC vertices
(`AbstractOperator.hpp:168-187,274`). Accepted edits update affected descriptors
rather than rescanning the whole customer set at every local operation
(`AbstractOperator.hpp:101-112,390-411`). Thus a full-fleet implementation of
the same high-level ruin/recreate plus local search can have very different
work per iteration if it lacks this cache/invalidation mechanism.

## Adaptive candidate density and perturbation size

Each vertex has `gamma_i`, initially `gamma_base=0.25` by default
(`main.cpp:149-160`; `Parameters.hpp:21`). The base move graph uses 25 nearest
neighbors by default (`Parameters.hpp:20`; `main.cpp:70,77`;
`movegen/MoveGenerators.hpp:149-175`). A vertex requests
`round(gamma_i*k)` active neighboring base moves, and an undirected move may
remain active because either endpoint requests it
(`MoveGenerators.hpp:265-332`). The per-vertex active degree therefore need
not equal that request when the other endpoint also activates moves.

After a best improvement, touched SVC vertices reset to the base fraction and
their counters reset (`main.cpp:344-350`). Otherwise, touched counters increase;
when a threshold is reached, `gamma_i=min(2*gamma_i,1)` and the counter resets
(`main.cpp:363-371`). The time-mode threshold is

`h=ceil(delta * I_estimated_total * mean(SVC_size) / N)`,

where `delta=0.50` by default. The implementation estimates remaining iteration
count from elapsed core time, observed iteration rate and remaining seconds
(`main.cpp:301-315`; `Parameters.hpp:22`). It does not count every customer
visited across an unbounded history: its SVC size is the bounded recent cache.

Perturbation starts at `omega_i=max(1,ceil(log(N)))`
(`main.cpp:180-181`). Define the code's cost-normalization statistic
`a=C(S)/(n+2*r(S))`, and `L=0.375*a`, `U=0.85*a` by default
(`main.cpp:166-173`; `Parameters.hpp:23-24`). This denominator is the literal
source formula; it should not be replaced with a claimed exact mean route-arc
count. After accepting a basin, the thresholds are recomputed from its cost and
route count (`main.cpp:418-421`).

Let `D=C(S')-C(S)` **after local search**, and let `w=omega[walk_seed]` sampled
before these updates. For each vertex in the SVC-derived list saved immediately
after ruin/recreate (`main.cpp:277-280`), update as follows
(`main.cpp:375-401`):

- If `D>U`, decrement its `omega_i` only when `omega_i>w-1`.
- If `0<=D<L`, increment only when `omega_i<w+1`.
- Otherwise, choose decrement or increment with equal probability, applying
  those same relative-to-`w` conditions.

Despite the variable name `ruined_customers`, that adaptive list is copied from
SVC, not from the private full `removed` vector in `RuinAndRecreate`. These are
relative inequalities, not an explicit absolute clamp to a fixed interval.

## Annealing and action logs

Estimate `mu` by sampling `N` random arcs, including possible depot/self arcs.
Set `T0=0.1*mu`, `Tend=0.01*T0` by default
(`main.cpp:184-195`; `Parameters.hpp:27-28`). In time mode,

`T(t)=T0*(Tend/T0)^(t/P)`.

For uniform `u` in `[0,1)`, accept when
`C(S') < C(S) - T(t)*log(u)`
(`opt/SimulatedAnnealing.hpp:26-35`). For positive `D` and positive temperature,
this is acceptance probability `exp(-D/T(t))`; improving proposals are accepted
almost surely. Thus the accepted feasible basin can become more expensive
without degrading the separately retained incumbent. The time-mode
`decrease_temperature()` is empty because temperature is computed from elapsed
time; iteration mode multiplies a stored temperature by a geometric factor
(`SimulatedAnnealing.hpp:35,50-66`).

Current proposal edits are recorded in do-list 1 and reverse undo-list 1;
accepted changes since the last best are accumulated in do-list 2. A new best
is updated by applying do-list 2 then do-list 1 (`main.cpp:331-341`). On accepting
a non-best proposal, append do-list 1 to do-list 2, clear the proposal's undo
log and update the reference cost (`main.cpp:403-416`). On rejection, next
iteration applies undo-list 1 backwards (`main.cpp:251`;
`Solution.hpp:793-823`). This avoids a whole-solution copy for every proposal;
it is distinct from the mathematical decision to retain a separate best.

## Comparison with the frozen v3 default global-tour controller

These are code differences, not separately measured causal explanations. The
comparison uses the immutable source in
`results/competition-round5/tour-search/global-tour-savings-chain-ghent2-55/source/`.
Tour-search line references in the next paragraph are relative to that snapshot,
so a later experimental controller cannot change the meaning of this table.

| Dimension | Pinned FILO2 | Frozen tour-search v3 default |
| --- | --- | --- |
| Basic iteration | Ruin/recreate complete feasible proposal, then broad local improvement, then basin acceptance | Shuffle every customer root and commit a selected local move immediately |
| Operator scheduling | Broad RVND followed by ejection tier; repeat tiers after later-tier improvement | Atomic first; chain only if atomic working move absent and base feasible; path only if previous stages absent |
| Escape | Repeated compound proposals; annealing can accept positive feasible cost changes | Strict descent of `C+lambda*excess` for normal working moves; random block kick only after a complete root pass with zero accepts |
| Work locality | Bounded SVC incident moves plus incremental affected-descriptor updates | All roots traversed each pass; accepted proposals rebuild complete Tour caches and reassignment accounting |
| Adaptation | Per-vertex candidate fractions, per-vertex removal size, geometric cooling | One global overload penalty adjusted every 100 working accepts; fixed search candidate width and bounded chain/path branching |

Tour-search anchors: `engines/tour-search/src/search.rs:101-102,153-246`
(penalized path score, partial-gain restriction and depth/state/branch bounds),
`:317-399` (full-root sweep and operator priority), `:406-460` (complete replay
and immediate commits), `:462-511` (global penalty and no-accept-pass kick).
`engines/tour-search/src/chain.rs:8-12` bounds chain depth at four, starting
overload proposals per root at four,
expanded overlays at 24 and ejected candidates at eight; those are explicit
heuristic bounds, not proofs that the full compound neighborhood was searched.

The frozen seed-54 comparison does prove a weak start: constructor costs
170643/310214 versus FILO2's logged 147644/261331 for 5k/10k; final costs
140441/254403 versus 134240/241703. See
`results/competition-round5/tour-search/global-tour-atomic-startup-ghent2-54/`,
its candidate `pipeline.json:26-28` and control `filo2-stdout.txt:6,24,39`.
FILO2 already has best costs 136943/249640 at its approximately two-second core
checkpoint. Its initial costs are internal logged objectives, not independently
replayed initial route exports. The final solutions are independently replayed.
These observations do not allocate the final loss between constructor, search,
escape or implementation throughput. Later savings/chain revisions must use
their own retained matched results rather than inherit these older figures.

A separate experimental entry point is now present in the working source:
`engines/tour-search/src/search.rs:320` (`improve_iterated`), alongside default
`improve` at `:307`, which selects `improve_policy(...,false)`. The experimental
branch separates accepted basin, feasible epoch floor and global incumbent;
after full-root epochs it performs annealing and bounded ruin/recreate. Its
controller is deliberately simpler than FILO2's per-vertex schedules. This map
records implementation intent and inspected source, not a pending benchmark
result, and the experimental entry point does not change the frozen v3 table.

Neither adding annealing nor copying the outer loop establishes parity: without affected-move
caching, a full-fleet local descent can use most of the allotted time in one
epoch. Measure proposal count, local-search CPU, changed-route count, acceptance
rate and best-cost trajectory alongside final valid cost. Operator additions,
cache engineering and acceptance changes need matched ablations to separate
their contributions.

## Rich constraints and dynamic operation remain a different contract

The mapped FILO2 loop proves behavior for its scalar-capacity static Euclidean
CVRP representation. Its `L_r+q_u<=Q` insertion check does not enforce time
windows, pickup-before-delivery, multiple service places, fuel/charging state,
passenger eligibility, weather or departure-dependent traffic. A symmetric edge
reversal also does not preserve directed time-dependent cost merely by keeping
the same endpoints. Those constraints require richer route/state summaries and
complete original-model replay, not additional labels on this acceptance rule.

Our current tour-search native `Problem` likewise contains only coordinates,
scalar demands, common capacity and supplied vehicle count
(`engines/tour-search/src/model.rs:12-16`). The canonical adapter's explicit
domain guard remains necessary. Static CVRP wins would not prove dynamic or
rich-constraint superiority. HGS dynamic dispatch episodes have different
observations, action timing, road costs and deadlines and need their existing
independent replay and matched protocol.
