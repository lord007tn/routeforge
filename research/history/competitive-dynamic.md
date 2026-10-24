# Dynamic routing: primary sources, measured gaps and bounded repair

This work separates two different decisions: routing already accepted/onboard work under an observed fleet state, and deciding which currently optional depot requests to dispatch. An improvement in one model is not evidence of superiority in the other.

## Inspected, pinned sources

Exact revisions, local license-file hashes and repository instruction inventory are in [competitive-dynamic-sources.json](competitive-dynamic-sources.json). Source checkouts are retained under `third_party/`; no upstream solver implementation was copied into the RouteForge operator.

| Official repository | Pinned revision | Observed license and relevance |
|---|---|---|
| [reinterpretcat/vrp](https://github.com/reinterpretcat/vrp/tree/e49bee0eccb9d732d0e020d7f9bbbb378e2de2bc) | `e49bee0e` | Apache-2.0; rich Rust modeling, Rosomaxa population, adaptive operator selection, regret reconstruction, adjusted string removal and initial-solution loading. |
| [ORTEC competition quickstart](https://github.com/ortec/euro-neurips-vrp-2022-quickstart/tree/77a1a24e6b30baf3aab8931c020302c3975ca77e) | `77a1a24e` | MIT code; **CC BY-NC 4.0 instance data**. Native controller, environment, integer road-duration matrices and HGS baseline. |
| [Winning ML-CO implementation](https://github.com/tumBAIS/euro-meets-neurips-2022/tree/e90e91008ff2c447f5c6a5b1102efac8060bcce1) | `e90e9100` | MIT; learned request profits, prize-collecting HGS, sampling-based rolling-horizon/Monte Carlo alternatives and evaluation. |
| [RegretPolicy_DVRPTW](https://github.com/PeterDieter/RegretPolicy_DVRPTW/tree/18bde1217ae1479804faf23019ee46c9fe7c8d0f) | `18bde121` | No top-level license found. Source was inspected for ideas; no implementation copied or incorporated. |

`vrp-core/.../recreate_with_regret.rs` compares insertion costs across distinct vehicle actors. `adjusted_string_removal.rs` implements bounded adjacent-string destruction. `rosomaxa/.../dynamic_selective.rs` learns which search operator to apply; that name alone does not mean online vehicle-state management. The pragmatic initial reader explicitly leaves feasibility checking to its consumer. Its relation documentation describes `any`, `sequence`, and `strict` locks, with restrictions around multi-place/window jobs and constraint checking. A rich-state adapter must therefore independently validate returned plans, rather than assume those features are fully equivalent to our residual model. These are pinned-source observations, not a benchmark of Rosomaxa.

## Mathematical choices that matter

At an event boundary, represent the observed state by current vehicle nodes/times/fuel, per-job onboard resources and pickup clocks, consumed budgets, completed facts, accepted activity prefixes, known pending requests and the travel-data version. Compile it to one residual feasibility set \(F_t\). Completed work is a fact; old planned arrival times are not facts.

Compare feasible plans lexicographically by missing operational obligations, unassigned priority, unassigned count, then remaining-horizon objective. This prevents a short partial plan from winning against a complete plan. Onboard ownership and accepted place/order constraints remain hard constraints in every candidate.

An optional stability selector first finds the best coverage class and its lowest observed candidate cost \(c_*\). It admits only candidates satisfying

\[
c(x)\le c_*+\epsilon_{abs}+\epsilon_{rel}|c_*|.
\]

Among these, it minimizes previously accepted jobs dropped, vehicle reassignment and changed successor edges, in that order. Both budgets default to zero. This is a bounded tradeoff over an independently verified candidate pool, not an optimality certificate or a claim that nonzero cost regret is commercially worthwhile. The isolated `engines/replan-policy-lab` crate contains this experiment; it is not enabled in the production solver.

## What the papers and implementations suggest

[Baty et al.](https://arxiv.org/abs/2304.00789) use a learned dispatch policy with combinatorial optimization for the competition's wave problem. The pinned implementation predicts request profits and solves a prize-collecting routing problem; its training can use hindsight targets. That supports separating dispatch decisions from route construction. We have not trained or benchmarked their learned policy here, and do not claim to beat the competition winner.

[Ghannam and Gleixner](https://arxiv.org/html/2307.11800v2) adapt HGS to choose variable-size dispatch sets. Their method normalizes route quality for the number selected, includes a deadline-related term, and adds optional-customer add/delete/swap moves. Their reported study also contains cases worse than a simple greedy strategy. These mechanisms motivate an explicit optional-request policy, rather than interpreting today's complete static route as a universally good online dispatch decision.

[Christiaens and Vanden Berghe](https://doi.org/10.1287/trsc.2019.0914) motivate removing contiguous route strings and recreating with deliberately incomplete insertion search. For our accepted/onboard state, destruction must respect ownership and the fixed prefix; an unrestricted string-removal implementation would be incorrect. A future event-local ruin experiment should remove only uncommitted suffix work and compare equal **total** compute allocations against global reoptimization.

## A reproduced route-quality gap and implemented repair

The released engine `8d6c6a96` has bounded final suffix reversal. It can nevertheless stop at a directed-metric local optimum. A seven-node shortest-path matrix with six onboard deliveries and the first customer activity locked has incumbent order `[1,4,3,2,5,6]`, cost 228. Every permitted contiguous suffix reversal costs at least 228. A same-vehicle activity relocation reaches at most 182: at least **20.18%** less, without changing served work, owner or the accepted prefix.

The independently implemented `src/suffix_descent.rs` explores that missing neighborhood. Each candidate retains the exact activity multiset on its vehicle and leaves prefix indices untouched. The full rich scheduler checks precedence, pickup clocks, resource capacity, time windows, fuel and place choices before accepting a strict actual objective reduction. Tests include the directed local optimum, expired deadlines/localized selection, and multi-activity pickup/drop with weather and fuel.

The operator has cooperative deadlines, a 4,096 global evaluation cap, 96 evaluations per route, four improving passes, and a 512-activity route cap. Short suffixes enumerate insertion positions; longer ones use a few boundary/nearby positions. Root integration samples bounded vehicle groups; explicit affected-vehicle selection is available. Sampling is not a guarantee that every changed route in a 10,000-vehicle fleet is polished. Routes above the cap need a separate bounded-window experiment.

An actual shared-budget CLI trace (`../../results/competitive-dynamic/locked-directed-2bf10969/REPORT.md`) compares immutable `8d6c6a96` and `2bf10969`, both with a 300 ms solver allocation inside a measured 500 ms total request/write/solve/independent-verification budget. All eight plans pass independent replan validation and have exactly equal residual Problems across engines/hints. After replacing travel times, warm cost improves **228→166 (27.19%)**; cold cost remains 166. The next event actually completes the first drop, carries five onboard jobs at the observed node/clock, locks the next drop, and adds a paired pickup/drop booking and rain. Warm cost improves **199→180 (9.55%)**, while cold remains 199. Every row retains full coverage/required service and fits the shared total budget (about 94–126 ms for event1, 374–386 ms for event2). This is a small adversarial neighborhood test, not representative fleet evidence.

## Actual competition protocol experiment

The original official controller and environment are unchanged. A fixed, independently written **due-neighbor** dispatch rule serves all must-go requests and adds an observed optional request only when a feasible pair with due work has incremental drive cost at most 35% of its singleton round trip. The threshold was fixed before day seeds 17, 29 and 47. The rule reads current observations only: no future realized requests, hidden simulator state, hindsight plans or paid training.

Every backend/policy/day uses the same official instance `ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt`, one CPU core, and a three-second controller epoch limit. The official HGS wrapper subtracts two seconds, with a one-second minimum; Rust receives that same one-second static search allocation. Both start from singleton incumbents. Rust preserves capacity, depot hours, service times, single customer windows and the exact directed integer duration matrix. Duration values are reused as proxy objective weights in the canonical distance field so the objective equals the official driving-time sum; **these encoded weights are not physical metres**. Every Rust epoch passes Rust replay, full selected-request coverage and exact official cost equality. Every completed day is replayed through a fresh official environment.

The 18-episode matched table and raw receipts are in euro-backends-2bf10969 (`../../results/competitive-dynamic/euro-backends-2bf10969/REPORT.md`). All 18 were valid. Same-policy Rust costs still exceed HGS: due-neighbor totals across the three days are **1,352,294 vs 1,285,456** (Rust about 5.20% worse). Rust due-neighbor beats HGS greedy, **1,352,294 vs 1,433,306** (about 5.65% less), illustrating the benefit of policy separately from backend quality. The stronger same-policy HGS remains the relevant remaining gap.

Diagnostic replays confirm the static fast backend ran: construction took 0 ms in the recorded events, roughly 4.6–5.7 million candidates were evaluated per epoch, and final replay rejected no accepted move. The remaining gap is search quality within the short budget, not a fallback to the general rich scheduler. Diagnostics are distinct reruns, not the original day timings. This is one road-matrix context and three simulated day seeds, not a generalization study across unseen cities or a benchmark against the learned winning entry.

The pinned short-budget backend restores the best route set every fourth stagnant descent and tries ruin sizes 6/10/14/18. Recorded ruin attempts all completed feasible reconstruction; this counter does **not** mean they improved the objective. No no-op ratio is recorded, so it cannot be inferred. A late-acceptance history or a larger, varied removal size for sub-200-request epochs is a justified isolated experiment, not an accepted production improvement. Such a variant must include construction and replay inside its one-second comparison and test a separate matrix/day context before promotion.

## Rich-state scaling remains a separate table

On immutable combined candidate `2bf10969`, all 16 existing warm/cold replays and all four all-occupied fleet epochs passed independent replan verification. The 10,000-vehicle run served all 100,000 outstanding onboard deliveries in 3.848 seconds; after every vehicle completed one drop and 100 paired requests arrived, it served all 90,100 remaining requests in 9.373 seconds. The latter solver call was 5.838 seconds under a nominal five-second configuration, and separate verification took 10.845 seconds. These adverse timings are retained. A configured search limit is not an end-to-end deadline.

These are synthetic, partitioned owner-constrained boundary scenarios. Their travel/weather values are not calibrated provider observations, and they do not prove hard realtime operation during arbitrary road/service interruption. Native EURO dispatch waves have unlimited new depot routes and no ongoing onboard fleet; neither experiment is substituted for the other. See warm/cold replay (`../../results/live-stress/round2-2bf10969/REPORT.md`) and all-occupied replay (`../../results/live-stress/all-active/round2-2bf10969/REPORT.md`).

## Next evidence needed

1. Broader equal-budget locked/onboard traces beyond the completed two-event adversarial CLI regression, including more affected vehicles and genuinely new request patterns.
2. Held-out road-matrix contexts and multiple routing seeds for the short-budget native HGS gap, with policy and backend ablations kept separate.
3. Event-aware prioritization of changed routes instead of only worker sampling; count missed deadlines and full preparation/verification/I/O.
4. Future-arrival anticipation only from a historical training split or declared distribution available to every solver. An oracle has a separate label and cannot establish an online win.
5. Direct Rosomaxa rich-model adapters only after proving or explicitly rejecting unsupported locks, multi-place/time-window relations, onboard/fuel clocks and dynamic travel semantics.

## Independent audit of the optional rich block experiment

The later `rich_descent::improve_with_blocks` experiment adds ordered length-1-to-3 relocation and length-1-to-3 versus length-1-to-2 exchanges for at most 2,000 jobs. A read-only review found no route-coverage, eligibility or directed-cost acceptance defect under its documented precondition: validated, feasible, full-fleet-aligned incumbent routes. Each move drains and splices the same activity references; it cannot introduce or remove selected work. A cross-route candidate is committed only after **both** proposed routes pass the full scheduler and their combined actual configured cost strictly decreases. The first route is not mutated if the second schedule fails. Directed distance screens sum every arc of the proposed sequence, including the reversed internal arcs and each vehicle's own start/end.

The supported guard excludes locked prefixes, pickup/drop jobs, multiple places and ride clocks, and routes supported by the specialized static backend; atomic deliveries can still retain multiple time windows, traffic, weather, fuel, skills and vehicle eligibility. These constraints reach the scheduler. The public helper is not an input validator: malformed, duplicated or nonaligned input routes are outside its contract, and final whole-solution verification remains required.

Two limitations are material for interpreting results. First, a decreasing-distance filter is a heuristic: it can omit a move that increases customer-sequence distance but lowers configured duration/fuel/vehicle cost. Second, projection sorting, whole-route cloning and distance scans do not check the clock internally; the cooperative deadline is not a hard end-to-end limit. The neighborhood does not target empty destination vehicles through its job-neighbor list. None of these observations implies that an accepted move violates constraints.

The five rich-descent tests cover directed matrices and pinned eligibility, required coverage and replay, traffic/fuel/capacity, disjoint windows, deadline/lock rejection and a directed reversal trap. The independent `tests/rich_transactions.rs` regression additionally covers distinct depots and a deliberately rejected second route under each of eligibility, capacity and time-window limits. In every scenario the geometrically promising transaction would reduce cost 203 to 5 if only that binding limit were relaxed. The source retains a nonempty feasible route, actual opt-in block scheduling is asserted, and failure leaves the exact original route bytes and all 17 activities unchanged before independent replay. The targeted test and Clippy pass. This remains selected regression coverage, rather than an exhaustive block proof. The directed reversal trap reaches a better result with the opt-in block helper, but the measured cold New York 30-second block variants regressed. Accordingly, `improve` keeps blocks disabled and production calls do not use `improve_with_blocks`. A small constructed improvement is not a promotion criterion.

The native competition evidence now also has a fresh revealed-world audit (`../../results/competitive-dynamic/euro-backends-2bf10969/WORLD-VALIDATION.md`). All 18 backend/policy/day combinations served every revealed request (494, 479 and 482 for the three day seeds), with zero hard violations and no duplicates. Each day's arrival-stream hash matches across all six backend/policy combinations. These hashes were computed after evaluation and were never online policy inputs. The independent audit retains whole-process CPU and peak-memory observations beside the native cost.

## Second held-out road-matrix context

After fixing the due-neighbor threshold at 0.35 and completing the first table, the unchanged policy/backend wrapper was run on official `ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt` with new simulated day seeds 13 and 31. Instance SHA-256 is `2c87aea0e274a856f3a8c5e8513dcd95cce84a94afa878a02e98f69171839b73`. Policy wrapper SHA-256 remains `3d101541d1bd0238cca47794fc956303b11226be0ca76466f2eebc984c128a66`, identical to the first matched 18-episode experiment. The Rust executable remains immutable `2bf10969baf6e184dc1812192be5ba2dc093b972534a25894e9ef368624e8665`; these measurements do not identify later integrated release candidates.

Both native HGS and Rust used one CPU core (16), the same one-second routing search allocation and three-second official controller epoch limit. No threshold tuning, training, future realized arrivals or hindsight inputs were introduced. The same adapter checks apply: exact directed integer road-duration matrix and service/window/capacity semantics, equal native cost, complete selected-request coverage, Rust replay for every Rust epoch, and fresh official-environment replay for both engines.

| Simulated day seed | HGS native cost | Rust native cost | Served / revealed, each engine | Hard violations, each | HGS full-day wall s | Rust full-day wall s |
|---:|---:|---:|---:|---:|---:|---:|
| 13 | 283,502 | 303,169 | 439/439 | 0 | 6.445 | 6.852 |
| 31 | 281,929 | 298,999 | 446/446 | 0 | 6.240 | 6.897 |

The two-day totals are **565,431 for HGS and 602,168 for Rust**: Rust is **6.50% worse** under the same policy. Original whole-day CPU use is 5.22–5.27 seconds per run; peak process RSS is 41.4–43.0 MiB. The independent revealed-world audit confirms the same arrival-stream hash for both backends in each day, no duplicate service, complete coverage and zero hard violations. This preserves the adverse short-budget backend result on a second context. It is not a comparison against a learned winning dispatch policy, and two contexts/five simulated days are not a broad generalization claim.

Exact costs, wall times, command lines, binary/source/input hashes and all per-epoch canonical Problems, hints, solutions and receipts are retained in euro-holdout-context-2bf (`../../results/competitive-dynamic/euro-holdout-context-2bf/REPORT.md`); `../../results/competitive-dynamic/euro-holdout-context-2bf/WORLD-VALIDATION.md` and `world-validation.json` retain the independent same-world coverage/constraint audit. The first table and its artifacts were not rewritten. The official instance license is CC BY-NC 4.0, so these are research benchmark data rather than a commercial dataset grant.

From the `routing-engine-lab` root in WSL, reproduce under a fresh run name:

```sh
benchmarks/.venv/bin/python tools/euro_dispatch_experiment.py \
  --instance ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt \
  --backends hgs routeforge \
  --routeforge results/competition-round2/candidates/2bf10969baf6e184dc1812192be5ba2dc093b972534a25894e9ef368624e8665/bin/routeforge \
  --policies due_neighbor --seeds 13 31 --cores 16 --epoch-seconds 3 \
  --run-name euro-holdout-context-rerun

taskset -c 16 benchmarks/.venv/bin/python tools/verify_euro_world.py \
  results/competitive-dynamic/euro-holdout-context-rerun
```

The needed source revisions, HGS build details and data license are pinned in `research/competitive-dynamic-sources.json` and the run summary. The only new compute for this holdout was the four requested backend/day episodes and their independent replay; no policy search was performed on these outcomes.
