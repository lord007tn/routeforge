# FILO2 gap: historical diagnoses and follow-up evidence

The [original audit](filo2-audit-2026-10-18/README.md) records its dated GitHub
HEAD/local-checkout comparison, the then-current bounded kernel and seed67
losses. The seed54/55/66 diagnoses below retain their historical scope. The
[updated source/math follow-up](filo2-audit-2026-10-18/algorithm-map-followup.md)
and [reactive search findings](reactive-search-findings.md) track later
experiments and execution status; this note reports no reactive quality result.
The audit qualifies FILO2's delta reuse precisely: the improving heap resets
for each operator call; affected-descriptor maintenance occurs within that
descent. The richer passenger policies are a separate admitted problem and
do not explain the capacity-only benchmark gap.

The [complete source/math map](filo2-to-rich-engine.md) now covers the control
loop, installed neighborhoods, incremental work scheduling and the separate
rich-constraint contract. The differences below are observed; attributing a
specific fraction of the loss to one mechanism still requires an ablation.

Evidence comes from the retained seed54 static Ghent2 comparison, with matched
inputs, one CPU4/thread, 30s whole-process wall/CPU and 8GiB. This diagnoses the
implementation at that stage; it does not prove that a particular replacement will win.

| Stops | Our starting cost | FILO2 logged starting cost | Our final | FILO2 final |
| ---: | ---: | ---: | ---: | ---: |
| 5000 | 170643 | 147644 | 140441 | 134240 |
| 10000 | 310214 | 261331 | 254403 | 241703 |

Our starts are 15.58%/18.71% more expensive. FILO2's first logged checkpoint,
approximately two seconds into core search, already reports 136943/249640,
better than our final costs. FILO2's initial route partition was not exported,
so its starting/checkpoint objectives are solver-log evidence, not independently
replayed initial plans. Final plans from both arms were independently replayed.

The immutable sources are the corresponding `filo2-stdout.txt` lines6,24,39
and candidate `pipeline.json` under
the seed54 receipt (`../../results/competition-round5/tour-search/global-tour-atomic-startup-ghent2-54/summary.json`).
The checkpoint percentage is core-search elapsed time, not whole-process time;
see FILO2 main.cpp lines431 and447–451.

The old constructor groups customers by depot angle, then performs nearest
ordering and at most two improving 2-opt reversals per route. FILO2's
savings constructor (`../../third_party/filo2/solution/savings.hpp`) instead ranks
capacity-compatible route endpoint joins by
`d(i,0)+d(0,j)-lambda*d(i,j)`. The pinned defaults use lambda1 and100 nearest
construction neighbors. Our initial angular assignments leave substantially
more work for the subsequent search in these observed runs.

The second concrete mechanism difference is
[capacity-directed ejection](capacity-directed-ejection.md). Our old singleton
probe requires an immediate distance-plus-overload-penalty improvement. FILO2
can start an improving but overloaded relocation, follow the capacity deficit
through further relocations, and accept the complete repaired chain. Generic
bounded path search does not provide the same targeted enumeration.

This does not isolate how much of the final 4.62%/5.25% deficit is caused by
construction versus search. A common-start ablation would be required. The
official pinned FILO2 CLI always constructs its own solution and has no initial
route input option; adding one would require a separately labeled diagnostic
binary, not a claim about the unchanged official control.

The observed loss is not explained by the candidate getting less CPU: our
processes used28.64/28.81 CPU seconds against FILO2's28.04/28.06. Both completed
without violations. Rust versus C++ is not an experimentally isolated cause.
Our duplicate full-tour replays are an identified performance opportunity, but
no profile has quantified their share. Raw candidate counts do not demonstrate
equivalent search coverage or productivity.

The following frozen revision tested an independent savings constructor and sparse
capacity-directed chains together, with original metric/load replay, unchanged
budget and complete retained outcomes. It is a bundle, not a causal ablation.
Its result is recorded in the next section; this historical diagnosis does
not establish road, dynamic, traffic, weather or moving-fleet support.

## What the subsequent revision actually changed

The seed55 screen (`../../results/competition-round5/tour-search/global-tour-savings-chain-ghent2-55/summary.json`)
tests the new savings construction and capacity-directed chains together under
the same resource envelope. All four solves are complete/feasible and pass
postflight, but both comparisons still lose:

| Stops | Original sweep | Selected savings start | Rust final | FILO2 final |
| ---: | ---: | ---: | ---: | ---: |
| 5000 | 170643 | 150501 | 142322 | 134594 |
| 10000 | 310214 | 265303 | 258443 | 244161 |

The constructor is now substantially closer to FILO2's logged147644/261331,
but the whole engine remains about5.74%/5.85% behind. It accepts360/398 genuine
repaired chains; their presence does not prove that the full policy is better.
Starting quality alone did not close the observed performance gap. A different
seed and two bundled changes prevent causal attribution of the difference
against the previous engine version.

The official seed55 control logs retain the same initial costs and reach
137762/251623 at their first roughly two-core-second checkpoint, still better
than our final values. The remaining question is which local-search operators,
acceptance policy and trajectory preserve more useful improvements from an
identical starting plan. That requires a separately labeled common-start
diagnostic, not relabeling the official control or more unconstrained tuning.

## Assessment after bounded education, seed 66

Source/data review, 2026-10-18. The earlier sections retain their historical
seed 54/55 evidence. By seed66, the kernel had
route-native SWAP*, forward/reversed short strings, tail/split-style
recombinations, intra-route 2-opt, insertion/removal caches and repaired
multi-route chains. Counting FILO2's 22 installed operator variants against a
smaller number of Rust function names would therefore misstate the remaining
gap. The [full source/math map](filo2-to-rich-engine.md),
[neighborhood map](filo2-neighborhood-map.md) and
[current bounded-controller note](bounded-route-education.md) describe their
different nomination and scheduling rules.

The complete, independently replayed
seed66 rerun (`../../results/competition-round5/tour-search/route-local-ghent2-66-r1/summary.json`)
has the same original inputs, 30s whole wall/CPU, one CPU 4 worker and 8GiB:

| Stops | Bounded education | Its focused-chain parent | Fresh FILO2 |
| ---: | ---: | ---: | ---: |
| 5000 | 138022 | 141486 | 133657 |
| 10000 | 250773 | 256370 | 242385 |

The new policy saves 3464/5597, or 2.4483%/2.1832% relative to its parent.
It remains 4365/8388, or 3.2658%/3.4606% above FILO2. Both Rust constructors
independently replay and match exactly; all six outcomes and original
postflight checks pass. The registered decision is `stop_no_quality_win`.
The interrupted original attempt has no original postflight and contributes
no costs or completed quality gate to this rerun.

The bounded policy completes 4946/4664 proposals against 239/79 for its parent,
and changes full-queue enqueues from 2590000/3770000 to 5000/10000. Those are
observed work counts. A bounded phase and the parent's completed sparse/pair
descent contain different work; their counts are not an iteration-speed
ratio, and neither matches a FILO2 printed iteration. The candidate still
records 85034/80410 affected-route replays. No CPU profile attributes a share
of runtime to those replays, distance calculations, queueing or caching.
Immediate chain gains 30978/25606 include revisited and later rejected
trajectories; they are not the chains' causal contribution to final cost.

### Source differences in the routes-local parent

1. **The same move families do not imply the same examined moves.** The
   routes-local controller freezes at most 8 physical owners, uses width 8 ordinary
   probes, and stops local education at 256 roots or 32 accepts; every eighth
   proposal adds global width 32 work capped at 1024 roots/64 accepts
   (localized.rs:12 (`../../engines/tour-search/src/route_descent/localized.rs#L12`),
   phase scheduling:403 (`../../engines/tour-search/src/route_descent/localized.rs#L403`)).
   Its sparse short-string nomination remains start-anchored rather than the
   optional introduced-edge mode
   (probe:1394 (`../../engines/tour-search/src/route_descent.rs#L1394`)). FILO2's
   descriptors have operator-specific edge meanings: E11 descriptor (i,j)
   exchanges i with prev(j), rather than necessarily exchanging the two
   descriptor endpoints
   (OneOneExchange.hpp:19 (`../../third_party/filo2/localsearch/OneOneExchange.hpp#L19`)).
   Consequently a useful cross-route assignment can be outside our nominated
   local region or appear under a different geometric anchor. This is an
   actual coverage difference; how much final cost it explains is unmeasured.

2. **FILO2 prioritizes cached move descriptors; the routes-local parent prioritizes
   bounded customer-root work.** FILO2 initializes operators from its recent
   changed-vertex cache, applies feasible heap moves, and updates affected
   descriptors after each accepted edit
   (AbstractOperator.hpp:70 (`../../third_party/filo2/localsearch/AbstractOperator.hpp#L70`),
   initialization:169 (`../../third_party/filo2/localsearch/AbstractOperator.hpp#L169`),
   updates:381 (`../../third_party/filo2/localsearch/AbstractOperator.hpp#L381`)).
   Default recent history is 50 vertices; it is not our fixed 8-owner region
   (Parameters.hpp:10 (`../../third_party/filo2/Parameters.hpp#L10`)). Rust caches
   insertion gaps/removal partials, but a root still scans its nominated
   operators and chooses a move
   (insertion cache:488 (`../../engines/tour-search/src/route_descent.rs#L488`),
   removal cache:540 (`../../engines/tour-search/src/route_descent.rs#L540`),
   probe:1394 (`../../engines/tour-search/src/route_descent.rs#L1394`)). FILO2 also
   stores generator-edge costs
   (MoveGenerators.hpp:175 (`../../third_party/filo2/movegen/MoveGenerators.hpp#L175`)).
   Less repeated evaluation and better move prioritization are testable
   hypotheses, not measured explanations of the seed66 gap. The subsequent
   descriptor and incidence experiments are recorded in the linked follow-up;
   they did not establish a production win.

3. **Its search breadth and destruction respond to local history.** FILO2
   adapts per-vertex candidate fractions after successes/stagnation and adjusts
   per-vertex destruction sizes using the post-search proposal cost
   (main.cpp:344 (`../../third_party/filo2/main.cpp#L344`),
   shaking updates:375 (`../../third_party/filo2/main.cpp#L375`)). Our default region
   uses at most 6 nominated occupied owners plus 2 actual empty owners, with
   removal intensity cycling 8,16,24,32 and regret reconstruction inside that
   fixed region
   (route_descent.rs:1563 (`../../engines/tour-search/src/route_descent.rs#L1563`)).
   FILO2 walks through route/spatial neighbors and may reinsert into routes
   found through its separately stored large neighbor catalogue
   (RuinAndRecreate.hpp:29 (`../../third_party/filo2/opt/RuinAndRecreate.hpp#L29`),
   reinsertion:136 (`../../third_party/filo2/opt/RuinAndRecreate.hpp#L136`)). This
   establishes different region coverage and adaptation, not that every
   larger region would improve our result within 30s.

4. **Chain and basin policies still differ.** Rust allows 64 cyclic chain roots
   per proposal, 24 overlay states per root and at most 4 relocations
   (ejection.rs:6 (`../../engines/tour-search/src/route_descent/ejection.rs#L6`)).
   FILO2's `EjectionChain<25>` bounds generated relocation nodes and uses a heap
   plus predecessor links; 25 must not be advertised as 25 observed relocations
   or a measured chain depth
   (EjectionChain.hpp:12 (`../../third_party/filo2/localsearch/EjectionChain.hpp#L12`),
   expansion:114 (`../../third_party/filo2/localsearch/EjectionChain.hpp#L114`)).
   Its later-tier improvement restarts the tier sequence
   (LocalSearch.hpp:194 (`../../third_party/filo2/localsearch/LocalSearch.hpp#L194`));
   the routes-local controller permits only one chain batch before its proposal
   decision (localized.rs:441 (`../../engines/tour-search/src/route_descent/localized.rs#L441`)).
   Its acceptance is `C(proposal)<=C(best)+max(1,floor(C(best)/300))`.
   FILO2 accepts a worse proposal of increase delta relative to its accepted
   state with probability `exp(-delta/T(t))`, where T cools over elapsed time
   (SimulatedAnnealing.hpp:26 (`../../third_party/filo2/opt/SimulatedAnnealing.hpp#L26`)).
   Both retain a separate feasible best. These are different reachable
   trajectories, not evidence that our current controller cannot accept worse
   basins: it records 1666/1557 such admissions in this rerun.

The seed66 conclusion is that bounded scheduling improved our
complete policy, but did not reproduce FILO2's move coverage, descriptor
maintenance, adaptive regions or basin trajectory. The source establishes
those differences. Their individual quality/CPU contributions still require
frozen controlled comparisons or profiling. Older introduced-edge/cache and
walk experiments were adverse; their existence must remain visible and cannot
be replaced by a claim that adding an operator name guarantees a win.

Reference-relative cooled annealing has since been tested in the complete
seed72 screen (`../../results/competition-round5/tour-search/route-annealed-ghent2-72/summary.json`).
Its candidate costs 139975/254729 exceed the same-constructor routes-local
costs 139717/250657, and fresh FILO2 costs 134488/243139 remain lower. All six
outcomes validate, postflight passes, and `stop_no_quality_win` prevents
promotion. Thus annealing is no longer merely an unimplemented suggestion.
See the [updated source map](filo2-audit-2026-10-18/algorithm-map-followup.md)
and [reactive search findings](reactive-search-findings.md) for subsequent work;
this paragraph makes no claim about a reactive screen outcome.

### Passenger policy changes feasibility, not this comparison's explanation

The current [rich constraint map](../constraint-search-map.md) separates the two
required rules. A job's passenger group must belong to its vehicle's whitelist
([schedule.rs:35](../../engines/routeforge-v3/src/schedule.rs#L35)). A female-only
vehicle rejects male and unspecified riders regardless of route order.
For no simultaneous mixing, after every activity boundary k require
`sum_g 1[G_g(k)>EPS]<=1`, where G_g is that group's actual onboard seats.
This is checked at departure, including initial onboard loads, and after each
pickup/drop ([schedule.rs:109](../../engines/routeforge-v3/src/schedule.rs#L109),
[activity update:180](../../engines/routeforge-v3/src/schedule.rs#L180)).
Male pickup/drop followed by female pickup/drop can be valid; boarding the
second group before unloading the first is not. A route-wide union of groups
would incorrectly reject the valid sequential case. Moves must preserve a
whole job's activities, precedence and per-job load, then replay affected
routes; scalar total capacity or a short-distance delta cannot establish
these conditions. Live suffix moves additionally preserve locked prefixes and
observed onboard ownership
([dynamic.rs:432](../../engines/routeforge-v3/src/dynamic.rs#L432)). The independent
verifier repeats group/whitelist checks separately
([verify.rs:9](../../engines/routeforge-v3/src/verify.rs#L9)). Arbitrary cargo-class
conflict graphs and route-wide nonmixed freight remain absent; passenger labels
are not a generic cargo implementation.

The timed geometric kernel's input contains only coordinates, scalar demand,
capacity and fleet slots
(model.rs:12 (`../../engines/tour-search/src/model.rs#L12`)). Rich comparison
adapters reject unsupported passenger policies rather than silently dropping
them (common.py:39 (`../../benchmarks/common.py#L39`)). These constraints are
inactive in the seed 66 comparison and cannot excuse the FILO2 loss. This screen
has 110 supplied vehicles; neither 10k stops nor a passing rich unit test proves
10k moving vehicles with real-time traffic/weather and passenger constraints.
