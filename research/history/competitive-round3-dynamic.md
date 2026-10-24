# Round 3: short-epoch directed routing through Split and population search

The measured target is the native EURO same-policy routing gap, not future-arrival prediction. Frozen Rust `cd714cb3a4b8e7a543eaced61a051d3cbe2768236566dbd54d092d8e3f398f86` is the new matched control. The prior `2bf10969` experiments were 5.20% and 6.50% more expensive than native HGS on two directed road-matrix contexts with the same due-neighbor dispatch policy and one-second static routing allocation. Prior results retain their actual binary identity; a fresh experiment must not substitute a competitor solution as an incumbent.

## Primary sources and diagnosis

The official competition HGS source at [77a1a24e](https://github.com/ortec/euro-neurips-vrp-2022-quickstart/tree/77a1a24e6b30baf3aab8931c020302c3975ca77e/baselines/hgs_vrptw) combines giant-tour Split, order/route crossovers, local education, diverse population selection, and internal capacity/time-warp penalties with attempted repair. These are source observations, not assumptions inferred from its name. Code is MIT, and the official instance data are CC BY-NC 4.0. No upstream implementation is translated or linked into this prototype.

Current inspected [PyVRP source abe53138](https://github.com/PyVRP/PyVRP/blob/abe53138ca43bce75ed95c99e37c7452f14e53d2/pyvrp/IteratedLocalSearch.py) uses a current trajectory, a bounded history for late acceptance, penalties, restarts and an exhaustive search on new best solutions. [Official 0.13 release notes](https://github.com/PyVRP/PyVRP/releases/tag/v0.13.0) document the transition from HGS to ILS. A population is therefore a competing experimental structure, not an assertion that current PyVRP still runs a genetic algorithm.

[Vidal's Split paper](https://arxiv.org/abs/1508.02759) motivates minimum-cost partitioning of a giant tour through a shortest-path problem. Its linear CVRP algorithm uses additional structure. Our directed time-window implementation uses explicit feasible segment arcs and a DAG dynamic program; no Monge or metric shortcut is assumed. It is exact for one fixed ordering under the supported guard, not an exact general VRP algorithm.

The released static search already evaluates millions of local candidates per second and accepts only feasible routes. Its pair neighborhoods and bounded ruin/recreate remain a single evolving route set. A population plus joint route-boundary decoding may combine several good structures without requiring an individually improving sequence of pair moves. The first version remains feasible-only internally; it does not reproduce HGS's infeasible population or adaptive penalties. This is a plausible limitation to examine rather than hide if results remain adverse.

## Exact supported problem and mathematics

`src/split_population.rs` accepts complete, independently verified incumbents with 2–256 single-activity preloaded delivery jobs, one location/window per activity, a homogeneous depot/shift/capacity fleet and a distance plus fixed vehicle objective. It rejects onboard state, accepted prefixes, traffic/weather/fuel, multiple windows/places, heterogeneous capacities, pickup/drop jobs, route-duration pricing and constrained distinct-place limits. Optional homogeneous stop-count and distance limits are enforced. Explicit restrictions inherited from the static guard remain restrictions; they are not silently discarded.

For a customer permutation pi, segment arc (i,j) exists exactly when the consecutive jobs pi[i..j] fit the vehicle's capacity, customer service-start windows, service durations, shift/depot return, stop count and distance bound. Earliest feasible timing starts at the shift opening. With nonnegative static travel and no duration objective/bound, starting later cannot rescue a missed upper time bound; waiting at customer openings is explicit. The arc weight is its directed depot-to-jobs-to-depot distance times the configured distance price plus the vehicle charge.

The decoder computes D[j] = min_i D[i] + arc(i,j). If the unconstrained shortest path uses more than the available fleet, an exact route-count layered fallback computes D[k,j] = min_i D[k-1,i] + arc(i,j). Capacity and already-missed service windows permit safe prefix termination. An infeasible intermediate depot return does not: in a directed nonmetric matrix, extending the route can offer a shorter return, so that candidate is skipped while extension continues. Deadline exhaustion produces no partial decoding.

## Population and publication boundaries

Parents originate only from our supplied incumbent, its independently educated variants, route-order shuffles, current-window ordering, order-preserving crossover and small mutations. Population survival combines cost rank and nearest directed successor-edge diversity; the best-cost member is retained. Each child is fully rescheduled, educated using our existing static backend for a bounded slice, and admitted only as a complete feasible plan. Configurable defaults are population 12, 80 ms initial education, and 20 ms per child.

The public operator verifies the supplied incumbent, preserves its full job set and keeps the original routes intact until a strictly cheaper complete result passes independent whole-solution replay. The standalone `examples/split_population.rs` constructs from an ID-only hint through `solve_seeded` before any plan is counted. Parsing, incumbent scheduling, bootstrap, Split, education and final replay share the original monotonic request deadline. JSON output and a separately invoked external validator add real process overhead, which must be reported rather than described as part of a hard one-second guarantee.

## Validation and experiments

Evidence will be appended after tests and matched experiments complete. Production `solver.rs` is not hooked to this module. The standalone experiment is opt-in, and no positive result is presumed.

## Feasible-only candidate: completed matched result, rejected for promotion

The standalone candidate SHA-256 is `e51f41624d3fb966174cc677c9b0e7f2b99f16bd5e2fabd9b2b3516c428b312c`. Its source/driver and dependency lockfile snapshot are under `results/competition-round3/dynamic-search/candidates/`. Three targeted Rust tests pass, including exhaustive full-scheduler partition comparisons over 18 directed window/fleet cases, an explicit fleet-bound case, the nonmetric return case, and incumbent/unsupported-state guards. Targeted example/test Clippy is clean.

Fresh native replay used the unchanged due-neighbor0.35 policy on all seven simulated days: original458 seeds17/29/47, second258 seeds13/31, and previously untested324 seeds19/41. Each backend used the same one-core16/one-second routing allocation and three-second controller epoch limit. `cd714` was rerun as an actual control; HGS was also rerun, so its costs differ slightly from old wall-stopped runs. No old solution was reused as an incumbent.

| Context / days | Fresh HGS | Fresh cd714 | Split population | Split vs cd714 |
|---|---:|---:|---:|---:|
| ORTEC458 / 17,29,47 | 1,284,080 | 1,351,409 | 1,360,870 | +0.70% |
| ORTEC258 / 13,31 | 566,920 | 607,695 | 607,068 | -0.10% |
| ORTEC324 / 19,41 | 1,197,975 | 1,226,014 | 1,244,849 | +1.54% |
| All seven days | 3,048,975 | 3,185,118 | 3,212,787 | +0.87% |

All 21 backend/day episodes pass a fresh independent official replay, have identical same-day revealed request hashes, full revealed-request coverage, no duplicate service and zero hard violations. The aggregate candidate remains 5.37% worse than HGS and 0.87% worse than fresh cd714. This feasible-only population is **not promoted**. Its modest first-day improvement did not persist. The exact fixed-order DP and independent correctness tests remain useful; those are not evidence that the full population is competitively better.

Raw controller actions/logs, canonical Problems/ID-only hints/solutions, exact per-epoch costs and wall times, full-day CPU/RSS, binary hashes and independent `WORLD-VALIDATION.md`/JSON receipts are retained in:

- matrix458-initial (`../../results/competition-round3/dynamic-search/matrix458-initial/REPORT.md`)
- matrix458-holdout (`../../results/competition-round3/dynamic-search/matrix458-holdout/REPORT.md`)
- matrix258-holdout (`../../results/competition-round3/dynamic-search/matrix258-holdout/REPORT.md`)
- matrix324-unseen (`../../results/competition-round3/dynamic-search/matrix324-unseen/REPORT.md`)

`results/competition-round3/dynamic-search/euro_round3.py` runs `--backends hgs routeforge split`, taking the immutable released control with `--routeforge` and the separate prototype with `--split-engine`; `verify_world.py RUN_DIRECTORY` performs the independent same-world audit. The dispatch function itself is unchanged; backend routing and request/output adapters are labeled separately.

## Next structural experiment

An isolated penalized population will explore internal capacity/time-warp violations, with instance/neighbor caches reused across children and a bounded high-penalty repair phase. Infeasible or truncated repairs will never be published. Independent penalty-oracle tests and a deterministic feasible-neighborhood barrier are required before benchmarking. This explicitly addresses a missing mechanism in the first prototype; it is not a parameter-only retry or a relaxed feasibility contract.

## Penalized prototype: checked mechanism before native evaluation

The new `src/penalized_population.rs` is isolated from production dispatch. It reuses a dense static directed instance cache and 32 customer neighbors across offspring. Each route score combines exact directed distance/vehicle cost with excess initial resource load and time warp. At a customer's service-start upper bound, lateness is accumulated and the internal clock is moved back to that upper bound before service. This measures subsequent lateness without repeatedly charging the same delay. Service durations, earliest-window waiting and final depot closure are explicit. Zero violation implies the supported static route is feasible; scores are not treated as operational clocks or published plans.

Weights are normalized by current mean arc cost, travel duration and positive resource demand, then adapted in windows of eight offspring toward a bounded feasible fraction. A repair attempt uses tenfold penalties and a bounded slice inside the same request deadline. The decoder skips over-fleet partitions rather than claiming an optimal bounded soft-Split or dropping work. Empty-route insertion is explicit: customer-neighbor operations alone cannot open an empty vehicle when soft decoding selected too few routes.

Six targeted tests and targeted Clippy pass. The arithmetic oracle counts time warp 3+3+2=8 across two customer/service bounds and the final depot bound, alongside one unit of excess load. Another oracle compares 2,880 directed customer-prefix scores against the full scheduler. A resource-unit conversion by 0.01 increases the capacity penalty by 100 and preserves penalized cost; scaling distance objective price by three scales both penalty dimensions by three. A high-penalty test restores four unit-capacity routes from a complete overloaded one-route assignment, preserving every job.

The central structural fixture has six jobs and three capacity-two vehicles. Exhaustive full-scheduler optimization of every two-route union proves that no feasible two-route reassignment beats its incumbent cost 36. The new educator nevertheless accepts an actual internal capacity-infeasible transition and returns a full independently verified three-route cycle of cost 9. This is evidence of a missing search mechanism being implemented, not a claim of representative benchmark superiority.

Publication still requires the strict feasible incumbent cost floor, full rescheduling and an independent whole-solution replay. Onboard state, prefixes, pickup/drop, fuel, traffic/weather, multiple windows/places, heterogeneous vehicles, duration pricing/bounds, and distance/stop limits remain rejected by this prototype's explicit guard. No internal infeasible assignment or deadline-truncated repair can become a dispatchable result.

## Penalized population: completed seven-day matched evidence

Immutable candidate `08f4de21eb53f2215e6601c9c226c0fd8a6e18cd601e7f19b2a72d775088da55` beats the fresh released Rust control on all seven paired days: 1.46% on original458/day17, 3.14% and 1.00% on known258/days13/31, 4.38% and 6.02% on newly declared327/days23/43, and 4.06% and 4.94% on newly declared313/days11/53. Configuration was frozen before the two new contexts. No dispatch threshold, routing seed, future-observation input or model constraint was tuned between these runs.

The aggregate costs are **2,367,651 HGS; 2,582,418 released Rust; 2,488,959 penalized Rust**. That is **3.62% lower than released Rust and still 5.12% higher than HGS**. All 21 backend/day episodes have independent official replay, full revealed-request coverage, no duplicates, zero hard violations and matching same-day arrival-stream fingerprints. Full-day CPU/wall/RSS and every epoch remain in the raw reports. These comparisons concern static routing inside a native dynamic dispatch controller; they are separate from onboard/locked operational fleet replay.

The complete table and immutable identities are in `../../results/competition-round3/dynamic-search/PENALIZED-08.md`, with raw `penalized458-initial`, `penalized258-holdout`, `penalized327-unseen`, and `penalized313-unseen` run directories and their `WORLD-VALIDATION.md`/JSON receipts. The two unseen contexts were named before evaluation. This supports a conditional small, short-budget engine path; it is not evidence of beating HGS or a universal routing optimum.

## Optional full-gap SWAP*: checked but not enabled

The separate full-gap exchange variant removes one job from each route and minimizes each route's penalized insertion cost independently over every gap. Additivity makes the two independent minima equal to the full Cartesian placement optimum; directed windows and service costs are evaluated at every gap. A 24-case Cartesian oracle validates the math, and an integration assertion confirms the optional phase actually executes. The operator has cooperative clock checks and a 64-stop route bound, runs only after cheap descent stalls, and returns to cheap descent after an accepted exchange.

Three paired days compare frozen08, a recompiled flag-off control and flag-on variant. All nine episodes independently validate. Total costs are **1,202,280 frozen08; 1,207,266 recompiled off; 1,206,678 on**. The operator is 0.366% worse than frozen08 and only 0.049% below the recompiled-off control, losing to that control on two of three days. This is mixed evidence amid wall-stopped/layout variation; **the default remains off**. Accepted-exchange gains do not justify millions of extra gap evaluations under this budget. Exact binary/source identities and adverse results are retained in `../../results/competition-round3/dynamic-search/SWAP-DECISION.md`. No source tuning follows this result.

After these frozen trials, the profile guard was extended only for a mathematically implied duration bound: if `max_route_duration_s >= shift.end_s - shift.start_s`, every shift-feasible route already satisfies it. A new full-scheduler partition-oracle regression retains such a bound and rejects a smaller binding bound. This admits broader short-budget Solomon controls without silently removing a constraint. Native inputs have no duration bound, so the old and new guards agree on every native epoch.

The actual integrated CLI must be measured separately from the standalone prototype. `compare_main.py` audits explicitly reused HGS/released/prototype controls by exact canonical epoch Problem and singleton-hint equality, identical dispatch-policy AST, per-epoch dispatched global request sets, budget/affinity identities and fresh arrival-stream hashes. Historical control timing remains historical; only the new-main backend is a new measurement when this reuse mode is chosen.

## Actual integrated main: seven days, one adverse outcome retained

The actual integrated `0.3.2` CLI is immutable SHA-256 `1f8dd286f8903d4859358a7321c4a8b5ba66a2404ffda1baf08c98981141e280`. It was run on all seven days, using the same one-second native routing allocation. Its actual aggregate cost is **2,510,189**, compared with explicitly reused, input/world-matched controls **2,582,418 released Rust** and **2,367,651 HGS**. That is **2.797% better than released Rust and 6.02% worse than HGS**. It improves the released control on **six of seven days**, not seven: known258/day31 costs 300,635 versus released 298,724, a **0.640% regression**. The standalone prototype's seven wins are not substituted for integrated evidence.

All seven actual-main episodes pass fresh independent official replay, serve every revealed request without duplicates, and have zero hard violations. The comparison utility confirms identical canonical Problems, singleton hints, per-epoch global dispatch sets, policy AST, input hashes, budget/affinity, official environment and revealed-stream hashes before referencing the historical controls. Reused HGS/CD/prototype wall timings are explicitly not new contemporaneous speed measurements.

The auditable combined table is MAIN-1F8-COMPARISON/REPORT.md (`../../results/competition-round3/dynamic-search/MAIN-1F8-COMPARISON/REPORT.md`) and its full `comparison.json` receipt. Raw new-main runs are `main-1f8-458`, `main-1f8-258`, `main-1f8-327`, and `main-1f8-313`. The historical frozen08 control has a different cost (2,488,959) and binary identity; layout, initialization, deadline and search-trajectory effects remain visible rather than being relabeled as identical outcomes.

A separate diagnostic replay of the regression day's first epoch confirms that the new production branch actually ran: constructor-worker phase 0 ms, penalized operator 925 ms, 5,497,892 move evaluations, 1,513 infeasible accepts, 19 successful repairs out of 22 attempts, no replay rejection, and zero optional SWAP* activity. Its output independently validates. This diagnostic lives in `main-1f8-diagnostic`; it does not replace any original episode cost or timing.

To reproduce an actual-main context from the lab root in WSL:

```sh
benchmarks/.venv/bin/python results/competition-round3/dynamic-search/euro_round3.py \
  --instance ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt \
  --backends routeforge \
  --routeforge results/competition-round3/candidates/1f8dd286f8903d4859358a7321c4a8b5ba66a2404ffda1baf08c98981141e280/bin/routeforge \
  --policies due_neighbor --seeds 17 --cores 16 --epoch-seconds 3 \
  --run-name main-rerun-458

taskset -c 16 benchmarks/.venv/bin/python \
  results/competition-round3/dynamic-search/verify_world.py \
  results/competition-round3/dynamic-search/main-rerun-458
```

Repeat with ORTEC258 seeds13/31, ORTEC327 seeds23/43, and ORTEC313 seeds11/53 for the full seven-day protocol. Use `compare_main.py --pair NEW_RUN,OLD_CONTROL_RUN` once per context and an explicit `--output` directory to audit reuse of the matching controls. The `compare-main-selfcheck` directory is a utility self-check comparing a retained released control to itself; it is not new engine-quality evidence.

The remaining HGS gap is a measured limitation. The new operator provides a tested mechanism and a useful aggregate improvement under this small/short profile, with an adverse day disclosed. Longer routing budgets, binding duration constraints, live onboard commitments and large instances retain their own guarded backends and separate benchmark evidence.

Before the final production freeze, an explicit worker-seed entry point was added: `improve_seeded(p, routes, deadline, seed)` and `improve_with_config_seeded`. Existing entry points keep `Problem.config.seed` behavior. The caller's model is borrowed unchanged; workers do not clone the Problem to select their RNG. The common static bootstrap remains unchanged, while subsequent population/recombination/education trajectories use each worker's seed. A public regression checks full verified coverage and incumbent cost floors for three seeds, including zero, and byte-preserving refusal of live/expired inputs. Seven penalty tests plus the full-gap Cartesian test and targeted Clippy pass. Earlier immutable native measurements retain their original binaries; the final main requires its own actual replay after this integration change.

## Final packaged main: actual seven-day confirmation

The final packaged `0.3.2` executable has SHA-256 `16d56c05c5ae20180feef980d8d06f5020d9110c028adbdcf88924e8b79bd2be`. Its actual main was rerun on all seven days, on CPU16 with the unchanged `due_neighbor(0.35)` dispatch policy and one-second routing allocation per nonempty epoch inside the official three-second controller limit. This is a new measurement of the packaged executable, not a relabeling of either the frozen prototype or the earlier integrated `1f8` build.

| Context/day | Released CD714 | Final main16d | Final versus released |
|---|---:|---:|---:|
| ORTEC458/17 | 458,973 | 449,310 | -2.105% |
| ORTEC258/13 | 306,615 | 295,105 | -3.754% |
| ORTEC258/31 | 298,724 | 298,323 | -0.134% |
| ORTEC327/23 | 438,132 | 409,839 | -6.458% |
| ORTEC327/43 | 429,081 | 406,747 | -5.205% |
| ORTEC313/11 | 347,608 | 337,472 | -2.916% |
| ORTEC313/53 | 303,285 | 293,560 | -3.207% |
| **Total** | **2,582,418** | **2,490,356** | **-3.565%** |

Every final episode independently replays with full revealed-request coverage, no duplicates and zero hard violations. The final engine improves the released control on seven of seven days in this run, but its total cost remains **5.183% higher than HGS** (2,367,651) and **0.056% higher than prototype08** (2,488,959). The earlier `1f8` day31 regression and all negative Split/SWAP results remain retained. These are single recorded trajectories under a wall-clock deadline; the extra final win does not establish a statistically reliable per-day margin or eliminate timing sensitivity.

The full seven-day controller-process wall time, including controller/solver startup and the wrapper's per-epoch checks, is 49.558 seconds; individual days range from 6.634 to 8.138 seconds. This measures whole multi-epoch days, not a per-request latency guarantee. Competitor cost controls are explicitly reused historical measurements after strict equality checks; their timing is not a new simultaneous speed comparison.

Final receipts are MAIN-16D-COMPARISON/REPORT.md (`../../results/competition-round3/dynamic-search/MAIN-16D-COMPARISON/REPORT.md`) and `comparison.json`. The strict comparator checks exact canonical Problems and singleton hints, one-second allocation, immutable control hashes, unchanged dispatch-policy AST, per-epoch dispatched request sets, source instance/controller/solver hashes, CPU affinity and freshly replayed revealed-stream/environment identities. Raw final inputs, actions, binary copies and replay receipts live in `main-16d-458`, `main-16d-258`, `main-16d-327` and `main-16d-313`. Reproduce using the command above with the final SHA and fresh run names, then `verify_world.py` and `compare_main.py` against the same four historical control folders.

This competition world permits fresh depot vehicles each epoch. It does not measure changing onboard ownership, persistent locked prefixes, live weather/traffic or thousands of simultaneously occupied vehicles; those remain separate rich-state replay suites. The new population backend stays behind its small homogeneous single-window/static profile and short-budget guards.
