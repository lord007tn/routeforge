# FILO2 follow-up: what is still different after the descriptor experiment

Source review, 2026-10-18. This follows the [existing execution/math audit](README.md),
the [seed68 descriptor findings](../descriptor-search-findings.md), and the
[completed primitive-cache diagnostic](../primitive-cache-findings.md), and
the [subsequent repeated incidence experiment](../incidence-cache-findings.md).
This map links those retained measurements; source inspection itself is not
a new routing run or proof of a causal share of the quality gap.
Later annealing and reactive-controller evidence is tracked in
[reactive search findings](../reactive-search-findings.md). The completed
seed72 annealing result is reproduced below; this note reports no reactive
quality result.

The subsequent [frozen5k/10k profiles](../static-kernel-profile-findings.md)
locate repeated insertion/ejection arithmetic and deadline polling in Rust.
They do not establish causal shares of the quality gap. The separately
registered [seed74 exact-rounding screen](../rounding-search-findings.md)
still loses to FILO2 at both sizes under equal complete budgets. This reinforces
the distinction between making one primitive cheaper and improving the search
trajectory enough to beat a competitor.

The later [seed75 matched reference comparison](../static-baseline-reentry.md)
finds Quiet15 closer to FILO2 than our published release and experimental
kernel at both sizes. All eight outcomes validate; no arm beats FILO2 at
both sizes. This changes the engineering foundation, without proving which
individual FILO2 mechanism causes the remaining gap. The subsequent guarded
regional candidate uses independently implemented [limited-fleet linear
Split](../linear-split/README.md) to enlarge joint assignment scope. It solves
only the best contiguous partition of a nominated order; choosing good
orders and reaching good basins remain heuristic work. Its seed76 screen
validates all six plans but loses to both controls at both sizes, rejecting
promotion of that eight-route policy.

The inspected repository is `routing-engine-lab/third_party/filo2`. Reading its
local `.git/HEAD` and `refs/heads/main` identifies
`17b8f844b4779832d673b59d6ba28aedee1cba52`, matching the retained audit. The
source links below use that [immutable upstream revision](https://github.com/acco93/filo2/tree/17b8f844b4779832d673b59d6ba28aedee1cba52).
Root additionally refreshes `git ls-remote origin HEAD` and checks tracked
checkout cleanliness on2026-10-18: the remote matches that exact revision and
there are no tracked modifications. No upstream source is changed.

The [rich constraint follow-up](constraint-map-followup.md) supplies the
separate schema/feasibility map, including a reproduced Python replay repair.
Its23 focused Python tests and all26 Rust constraint tests pass; the repair
does not change the capacity-only kernel or establish a FILO2 quality win.

For the current stronger Quiet15/cross-route foundation, use the subsequent
[current-cross source/math map](current-cross-map.md). The descriptor comparison
below remains specific to that separate experiment. The new map also links the
rejected active seam-rescue result and distinguishes onboard passenger policies
from the missing generic cargo policies.

## The verified execution path

| Phase | Source and mathematical meaning |
| --- | --- |
| Construct | [main.cpp:64](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/main.cpp#L64) calls limited Clarke–Wright savings. [savings.hpp:33–82](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/solution/savings.hpp#L33-L82) ranks nearby endpoint joins by `c(i,0)+c(0,j)-lambda*c(i,j)` and joins distinct compatible route endpoints when their total load fits. Optional route minimization follows when a bin-packing estimate is smaller ([main.cpp:97–118](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/main.cpp#L97-L118)). |
| Build the sparse graph | [MoveGenerators.hpp:169–237](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/movegen/MoveGenerators.hpp#L169-L237) creates twin endpoint descriptors, stores the nominated edge cost, and sorts each endpoint's incident generators. This is a bounded candidate graph, not all customer pairs. |
| Activate edges | [MoveGenerators.hpp:265–332](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/movegen/MoveGenerators.hpp#L265-L332) requests `round(gamma_i*K)` incident generators per vertex; activation by either endpoint keeps an edge active. Default `K=25`, `gamma=0.25`, the 1500 instance-neighbor list and the 100 construction-neighbor setting are separate quantities ([Parameters.hpp:10–25](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/Parameters.hpp#L10-L25)). |
| Perturb and repair | [RuinAndRecreate.hpp:22](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/opt/RuinAndRecreate.hpp#L22) removes customers through a route/neighbor walk and reinserts them into neighboring routes. The recent-vertex cache supplies the following search's active region ([main.cpp:251–289](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/main.cpp#L251-L289)). |
| Descend ordinary operators | [LocalSearch.hpp:163–171](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/LocalSearch.hpp#L163-L171) shuffles operators and applies each once within the ordinary tier. Every operator call resets and initializes its improving heap; after an accepted move it updates affected descriptors and restarts the heap scan ([AbstractOperator.hpp:70–112](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/AbstractOperator.hpp#L70-L112)). This is rough best improvement, not a persistent global best-feasible heap across all operators or outer iterations. |
| Repair a compound move | [EjectionChain.hpp:93–243](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/EjectionChain.hpp#L93-L243) can carry excess load from one route to another while keeping accumulated driving delta below `-tolerance`. Removing a customer must repair the currently overloaded route. The default bound is 25 generated relocation nodes, not an exhaustive search or a promise of 25 accepted relocations ([template:12](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/EjectionChain.hpp#L12)). |
| Close the tiers | The ordinary tier precedes the ejection tier ([main.cpp:127–138](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/main.cpp#L127-L138)). Improvement in the later tier restarts the composer at the first tier ([LocalSearch.hpp:194–202](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/LocalSearch.hpp#L194-L202)). Ordinary moves do not each restart every earlier ordinary operator. |
| Adapt and accept a basin | Best improvement resets touched activation fractions; stagnation doubles them, capped at one ([main.cpp:344–370](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/main.cpp#L344-L370)). Destruction intensity responds to the resulting cost ([main.cpp:375–401](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/main.cpp#L375-L401)). Annealing accepts against the current reference solution, with the time-based temperature `T(t)=T0*(Tf/T0)^(t/period)` and worsening acceptance probability `exp(-Delta/T)` ([SimulatedAnnealing.hpp:26–32](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/opt/SimulatedAnnealing.hpp#L26-L32)). |

The admitted objective is the symmetric static CVRP: minimize total route edge
cost, visit every customer once, and keep each positive scalar route load at
most `Q`. These mechanisms do not themselves implement pickup/drop precedence,
passenger occupancy, directed travel, time windows or live conditions.

## The cost cache that the heap actually serves

For a distinct-route relocation of `i` from `(a,i,b)` into gap `(p,j)`,

```text
delta = c(a,b) - c(a,i) - c(i,b)
      + c(p,i) + c(i,j) - c(p,j).
```

The cost depends on local endpoints. Destination load feasibility instead
depends on the current route load, `L_dest+q_i<=Q`. A remote load change can
change feasibility without changing any of those six arc terms.

FILO2 computes negative primitive deltas before checking current feasibility
at execution. Its local endpoint caches and affected incidence let it avoid
recomputing every other primitive's cost after each move. For example,
[OneOneExchange.hpp:76–96](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/OneOneExchange.hpp#L76-L96)
marks the locally affected vertices/roles, while
[the endpoint cache and delta](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/OneOneExchange.hpp#L112-L159)
reuse removed-arc terms and nominated edge cost. The common operator updates
affected generators and changes their heap entries
([AbstractOperator.hpp:397–459](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/AbstractOperator.hpp#L397-L459)).
Dependencies differ across operators; this is not a claim that every operator
uses only those six arcs.

SWAP* is an important exception to a naive local-stamp translation. Its delta
contains the best insertion gaps on the two routes after removing the selected
customers. An unrelated gap change can change that minimum. Our existing
top-three insertion cache (`../../../engines/tour-search/src/route_descent.rs#L488`)
and removal cache (`../../../engines/tour-search/src/route_descent.rs#L540`) already
accelerate this search, but their route-version dependencies remain necessary
unless a separately verified insertion structure can provide finer validity.

### The two-for-one exchange shows the cache's mathematical unit

For distinct routes, write the local strings as `A=(...,a,u,i,b,...)` and
`B=(...,p,v,j,...)`. FILO2's
`TwoOneExchange::execute` (`../../../third_party/filo2/localsearch/TwoOneExchange.hpp#L63`)
replaces them by `A'=(...,a,v,b,...)` and `B'=(...,p,u,i,j,...)`.
The internal arc `(u,i)` survives. Only four removed and four added boundary
arcs enter the cost change:

```text
delta = c(a,v) + c(v,b) + c(p,u) + c(i,j)
      - c(a,u) - c(i,b) - c(p,v) - c(v,j).

L_A' = L_A - q_u - q_i + q_v <= Q
L_B' = L_B - q_v + q_u + q_i <= Q.
```

The endpoint cache (`../../../third_party/filo2/localsearch/TwoOneExchange.hpp#L128`)
shares removed-arc terms across incident edges. The
paired delta computation (`../../../third_party/filo2/localsearch/TwoOneExchange.hpp#L162`)
reuses the nominated `c(i,j)` to score both descriptor directions. Direct
affected-role bits update just the endpoint caches and descriptors whose
terms changed. Current route loads remain a separate admission predicate.
This derivation assumes nonoverlapping distinct routes and positive CVRP
demands; the source has additional same-route cases, not covered by these
load equations.

For rich pickup/drop jobs, exchanging isolated activities can break ownership
or precedence even when these capacity equations hold. Eligibility, boundary
occupancy, fuel, clocks and locked obligations need their own admission state.
The [constraint map](constraint-map-followup.md) gives the segment-composition
equations and explains why a class mask cannot certify sequential occupancy.

## What has changed in our current implementation

The earlier audit's missing post-chain re-education observation applies to the
`routes-local` parent. It no longer describes the opt-in `routes-descriptor`
experiment. That experiment now has a cross-owner changed-adjacency frontier,
generation-stamped improving heap, cached nonimproving results and bounded
post-chain re-education. See descriptor dependencies (`../../../engines/tour-search/src/route_descent/descriptor.rs#L47`),
refresh (`../../../engines/tour-search/src/route_descent/descriptor.rs#L210`), and
closure (`../../../engines/tour-search/src/route_descent/localized.rs#L498`).

It still differs from FILO2 in three consequential ways:

1. **Cache item and invalidation.** Our key represents the best result of a
   whole move-family search. Evaluation (`../../../engines/tour-search/src/route_descent/descriptor.rs#L268`)
   can perform SWAP*, eight tail variants or five short-block scans. Every
   family shares whole-route version dependencies, so many local cost terms
   are recomputed after a distant route edit. FILO2's ordinary primitive delta
   is much smaller, with operator-specific affected incidence.
2. **Search coverage and lifetime.** Our 64-root/512-edge registry (`../../../engines/tour-search/src/route_descent/descriptor.rs#L12`)
   is recreated per education call. Truncation, 8192 family evaluations or 32
   accepts can end that call before all potentially useful work is complete;
   the controller then continues to its bounded chain closure or next proposal.
   FILO2 maintains endpoint activation fractions across outer iterations and
   adapts them under stagnation. It also prunes heuristically; neither policy
   establishes neighborhood completeness.
3. **Trajectory outside the heap.** Our parent and descriptor experiment retain
   scheduled region destruction, regret reconstruction and the best-relative
   threshold `best+max(1,best/300)`
   (recreation (`../../../engines/tour-search/src/route_descent.rs#L1555`),
   acceptance (`../../../engines/tour-search/src/route_descent/localized.rs#L461`)).
   FILO2's adaptive route walk and reference-relative annealing differ. A
   different move order or basin policy can change quality even if an isolated
   delta kernel is faster.

These are source observations. Which one causes how much of the quality gap is
not established by reading the code or counting proposals.

## What the new retained evidence rules out

The complete seed68 screen (`../../../engines/tour-search/verification/RESULTS.md`)
reports the following equal-budget costs:

| Stops | Descriptor experiment | Same-constructor Rust parent | Fresh FILO2 |
| ---: | ---: | ---: | ---: |
| 5000 | 140201 | 138295 | 134062 |
| 10000 | 253665 | 250137 | 243086 |

All six outcomes validate. Adding this descriptor/frontier/closure bundle did
not improve either parent comparison and did not beat FILO2. It remains
unpromoted. Its stale refresh counts are 57.47%/58.11% of family evaluations,
which are not measured runtime shares.

The subsequent [fixed-work component diagnostic](../primitive-cache-findings.md)
preserves identical moves, ties, physical states and final costs across full
primitive recomputation, locally stamped primitive caching and the actual
grouped block cache. The cached primitive sweep is slower than the grouped
implementation in all six frontiers. These short single-run timings do not
establish stable production slowdown ratios. Only five moves were accepted
across the six frontiers, so long-descent behavior remains weakly exercised.

Thus neither adding a heap nor caching a delta while continuing to scan every
primitive is sufficient evidence of a better implementation. The latest
primitive module (`../../../engines/tour-search/src/route_descent/primitive.rs`)
is test-only; its existence is not production integration or a quality win.

## Rich constraints: what a move must preserve

Our geometric static benchmark rejects these rich policies before projection.
It is therefore incorrect to explain its FILO2 gap by the cost of gender or
pickup/drop checks. The separate rich engine has different state and admission
rules; the [current rich schema/search map](../../rich-constraint-search-map.md)
records the implemented paths and their limitations.

Vehicle eligibility is a whitelist: a male/female-only vehicle can reject a job
before move scoring. Passenger mixing is a prefix occupancy condition instead.
[schedule.rs:24–65](../../../engines/routeforge-v3/src/schedule.rs#L24-L65)
handles eligibility, while [departure and activity-boundary replay](../../../engines/routeforge-v3/src/schedule.rs#L110-L184)
enforces the following states:

```text
q_j(k) = initial_j + sum(activity changes of job j through prefix k)
L(k)   = sum_j q_j(k),                  0 <= L(k) <= capacity
G_g(k) = sum(seats of onboard jobs in group g)
no_mixed_passengers => at most one G_g(k) is positive (production uses EPS)
```

For a flexible bus, `M+,M-,F+,F-` can be legal; `M+,F+,M-,F-` is mixed and
illegal. Both groups initially loaded at the depot already violate occupancy
at departure. A single route-wide group mask cannot express all these cases.
Every individual job must also preserve its own load, activity completeness,
owner and precedence; aggregate vehicle capacity cannot substitute for them.

General nonmixed freight is not implemented by the passenger enum. Onboard
cargo incompatibility would require `G_a(k)>0` and `G_b(k)>0` never to coexist
for a conflict edge `{a,b}`. A route-wide class ban is stronger and forbids both
classes even when they unload sequentially. Compartments require additional
state. These policies must be represented explicitly before optimized moves can
claim to support them.

A local geometric delta may nominate a rich move, but current rich scheduling
and independent replay must still admit it. Directed reversals, alternative
windows, departure-dependent conditions, fuel and onboard commitments can
change an entire suffix. The [integer passenger summary](README.md#a-checked-acceleration-for-the-passenger-rule)
is a scoped research accelerator, not a general production feasibility proof.

## The incidence experiment changes the diagnosis

The next diagnostic proposed by the earlier version of this map has now run.
The test-only incidence prototype (`../../../engines/tour-search/src/route_descent/incidence.rs`)
updates only affected primitive costs and maintains a negative-delta heap. It
covers partial-string revival and load-only feasibility wakeups, and matches
the full oracle in all 180 triple records and adversarial long traces. Yet it
loses all 30 paired repetitions at every frontier against the actual grouped
evaluator. Setup takes 88–95% of its measured total. See the
[full timings and scope](../incidence-cache-findings.md).

This result rules out treating a generic incidence heap as sufficient. Our
prototype eagerly expands 512 candidate edges into 22,528 short-block slots,
building roughly 147,000–155,000 watch links before a descent accepting zero to
three moves on these real frontiers. FILO2's
operator entry (`../../../third_party/filo2/localsearch/AbstractOperator.hpp#L70`)
initializes one operator, using its
fixed-role endpoint partial costs (`../../../third_party/filo2/localsearch/TwoOneExchange.hpp#L128`)
and operator-specific affected updates (`../../../third_party/filo2/localsearch/TwoOneExchange.hpp#L82`).
It also pays initialization per call; its cache is not free or permanently
valid across outer iterations. These are different units of computation even
though both use incidence and heaps.

The next hypothesis at that stage was a compact **single fixed-shape operator
phase**, such as the cross-route two-for-one exchange exercised by the known
block witness. Use endpoint partials and explicit affected roles instead of a
variable watch list for every generic shape. FILO2's corresponding operator
also handles certain same-route moves; the cross-route prototype would have
an explicitly narrower scope. Compare the identical operator neighborhood,
registry, ties and complete setup/update/admission work against a cheap direct
and actual grouped reference, including immediately drained frontiers and
long accepted traces. Preserve current load/owner feasibility separately from
cached arc cost. Do not compare a single cheap operator with all 44 shapes and
call that a throughput improvement.

Only a repeatable component win justifies integration and a fresh cold FILO2
comparison at equal complete process budgets. Activation, ruin/repair and
basin acceptance are separate mechanisms; their individual contributions have
not been established. No source map or isolated speed result establishes better
rich-constrained or large live-fleet routes.

### The fixed-shape follow-up has now run

The [compact two-for-one experiment](../two-one-findings.md) implements the
single-operator idea described above, with shared endpoint partials, a fixed
reverse-role index, blocked-load wakeups and current checked transactions.
All 210 triples agree. It beats the cheap direct scan on 29/30 repetitions of
the separate 32-exchange synthetic sequence, but all six real constructor
frontiers are drained and its setup makes them slower. The registered
component gate fails; the module stays test-only. The
[dependency proof](../two-one-mathematics.md) and full-row/canonical checks
establish the admitted finite correctness scope, not production speed.

The [actual-proposal diagnostic](../proposal-capture-findings.md) now retains
32 parent post-reconstruction states and finds six active two-for-one states.
However, removing the frozen owner mask on430 changed-root probes reveals
only one additional delta-2 improvement, at10k; none appears at5k. This weakens
the mask as a primary explanation of the gap. The prospective unrestricted
controller is not implemented. Activation, operator ordering and later search
remain differences; no cold route-quality result or causal attribution follows
from these finite probes. Basin acceptance was subsequently tested separately
as described next.

### Reference-relative annealing has also been tested

The retained seed72 summary (`../../../results/competition-round5/tour-search/route-annealed-ghent2-72/summary.json`)
records all six outcomes as valid with passed postflight identities. The
`routes-annealed` candidate retains the parent's construction and neighborhoods,
and replaces completed-basin admission with reference-relative time-cooled
annealing, including its charged calibration work.

| Stops | Annealed candidate | Same-constructor routes-local | Fresh FILO2 |
| ---: | ---: | ---: | ---: |
| 5000 | 139975 | 139717 | 134488 |
| 10000 | 254729 | 250657 | 243139 |

The candidate is 258/4072 above its parent and loses both FILO2 comparisons.
The registered decision is `stop_no_quality_win`; it is not promoted. Porting
this acceptance rule alone was insufficient in this development screen.
This does not isolate the effects of FILO2's complete adaptive trajectory or
establish that every annealing calibration performs worse. The
[reactive search findings](../reactive-search-findings.md) track the subsequent
activation/controller work and its execution status.

## Reading the mathematics as a search design

The [authors' FILO2 paper](https://arxiv.org/html/2306.14205v1) explains the
scalability changes: bounded neighbor storage and on-demand arc costs,
neighbor-restricted recreation, incremental solution copies, lazy route
preprocessing and a hierarchy of neighborhood tiers. The current source is
the authority for implementation details, including later updates. These
ideas reduce repeated work; they do not change the CVRP objective or prove an
optimum. There is no single extra routing formula that explains a win.

For a feasible working plan `S`, distinguish three independent decisions:

```text
Candidates(S) = moves nominated by active edges, roots, operators and owners
Admit(S,m)    = current constraints hold after applying nominated move m
Next(S,S')   = controller accepts or rejects a completed perturbed basin
```

An exact delta for every nominated move does not repair a missing candidate.
An exact feasibility check does not make its finite nomination exhaustive.
A faster local descent does not guarantee that its accepted basin trajectory
has lower final cost. The failed cache experiments separate these issues:
they preserve a neighborhood but do not establish that this neighborhood is
where useful work remains after reconstruction.

The parent's frozen-owner restriction is explicit. For selected owners `O`,
it effectively restricts local nomination to moves whose affected owners lie
in `O`. FILO2's selective vertex cache restricts an endpoint region, rather
than imposing this same owner set. A nearby unselected route can therefore
be eligible under one rule and excluded under the other. This is a source
distinction; the registered actual-proposal diagnostic (`../../../engines/tour-search/verification/proposal-capture-protocol.md`)
tests how often better moves are excluded on 32 retained real search states.
Availability on a fixed state alone cannot establish the quality or speed of
an unrestricted controller.

For rich work, a move must carry complete jobs or preserve their obligations.
Its feasibility is an ordered state transition, not only a route load sum:

```text
state = (clock, per-job and resource loads, onboard group quantities,
         fuel, open pickup times, completed obligations, locked owner/prefix)
state_after_segment = transition(segment, state_before_segment, model_revision)
```

Eligibility may reject a candidate before cost evaluation. Onboard mixing
must remain valid at departure and every activity boundary. Time-dependent
travel uses actual departure times, and changed traffic/weather must invalidate
the relevant transition state. Retaining a geometric cost cache is safe only
for the quantities whose dependencies are unchanged. The
[constraint map](constraint-map-followup.md) identifies implemented admission
paths and the missing generic cargo policy. This separation lets us study
FILO2's search scheduling without claiming that its capacity-only formulas
already solve the rich problem.
