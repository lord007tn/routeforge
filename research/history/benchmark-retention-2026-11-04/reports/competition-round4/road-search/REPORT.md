# Original road-CVRP challenger

The fixed E prototype improves every measured seed over our previous 16d release. It narrowly improves mean cost over PyVRP 0.14 on the 1,000- and 400-stop road cases and retains a small mean loss on the 600-stop case. It is a measured improvement for our engine, not a universal PyVRP win.

| Original road case | Mean 16d | Mean E | Mean PyVRP | E vs 16d | E vs PyVRP | Wins vs PyVRP |
|---|---:|---:|---:|---:|---:|---:|
| Loggi 1,000 | 2,974,303.33 | 2,902,070 | 2,906,470 | -2.4286% | -0.1514% | 2/3 |
| Loggi 400 CVRP | 3,439,020 | 3,389,323.33 | 3,391,126.67 | -1.4451% | -0.0532% | 2/3 |
| Loggi 600 | 1,152,446.67 | 1,138,570 | 1,137,253.33 | -1.2041% | +0.1158% | 1/3 |

Each mean uses seeds 42, 43 and 44. All 27 ranked solver results serve every job and pass independent original-world validation. All nine matched comparisons assert identical configured input SHA-256, one CPU 8, 30-second nominal search allocation, 40-second hard wall/CPU guard and 8 GiB memory cap. No objective rounding, road-to-Euclidean substitution or binding-constraint removal is used. Three seeds and these small mean margins do not establish statistical superiority.

E was frozen before untuned seeds 43/44 and its own additional-case results. The 400/600 cases were predeclared before implementation, but earlier B results were visible before E was finalized. They are validation cases rather than blind algorithm-development holdouts. No seed or case selects a different variant.

## What changed

The earlier segment backend carries general time-window labels and stays capacity feasible during local search. The new original kernel proves all clock bounds redundant for the entire specialized profile, then uses direct asymmetric arc deltas and exact prefix loads. One-, two- and three-customer relocation, 1-1/2-1/2-2 swaps, directed reversal, tail exchange and full-gap SWAP* explore a penalized capacity landscape. A top-three insertion cache remains exact after a customer's removal because only its two adjacent old gaps disappear; the new removal bridge is tested explicitly.

A small route population and whole-route inheritance change assignment partitions. Related-customer removal/reinsertion creates new neighborhoods. Private capacity violations receive normalized adaptive penalties; 10x-penalty repair and explicit empty-vehicle activation help restore feasibility. Route modification timestamps avoid retesting unchanged route pairs. Every published route is canonically scheduled and must preserve all jobs and improve the actual feasible incumbent cost.

This does not flatten rich routing. The structural guard refuses operational history, locks, onboard jobs, passenger/fuel rules, binding route limits, alternate places, skills and incompatible vehicle assignments. Matrix arcs must all be finite, customer windows cover the whole common shift, and `max_arc_duration * (n+1) + sum(service)` must fit the shift. If that conservative proof fails, the original incumbent remains unchanged and integration must use the general backend.

## Source research and rejected alternatives

The pinned PyVRP checkout `abe53138ca43bce75ed95c99e37c7452f14e53d2` was inspected; its ILS, activity proximity, move operators, changed-route filtering and perturbations informed independent Rust designs. The installed comparator is separately identified PyVRP 0.14.0, with relevant Python/native extension hashes in `PYVRP_IDENTITY.json`. The original Loggi matrices are symmetric; directed nonmetric correctness is established by generated mathematical oracles, not by mislabeling the dataset.

Initial A returned 2,993,470 on the development probe. B improved to 2,923,070 in matched measurement after adding all tail cuts, block exchanges and cached SWAP*. Late acceptance without crossover (C3) worsened to 2,943,260; route timestamps improved that configuration to 2,934,240 (D), still weaker than B. E restores population/crossover while retaining timestamps, repair and empty-route activation. Every variant remains archived; C and C2 were compile-only and are not ranked.

Read-only exact move diagnostics found no large overlooked easy improvement in the B/E incumbents: best missing feasible reversed-orientation cut deltas are -40/-120; the bounded 12-neighbor three-route full-gap cycle neighborhood contains no improving B/E cycle. PyVRP has three such improving cycles, best -110. This is a bounded diagnostic rather than a proof that all ejection chains are exhausted. E's improvement trades more depot distance for less inter-customer distance, so minimizing depot legs alone would be a misleading objective.

Nine unique mathematical/canonical/guard tests and Clippy with warnings denied pass; `checks.txt` retains the checks. `archives/` contains source snapshots and SHA identities. `scorecard.json` retains all 35 observations, including negative variants and the three initial system-Python package-resolution errors; correct-venv PyVRP controls were rerun. Exact matched results are in `SCORECARD.md` and are reproducible with `report.py`.

## Promotion decision

Promote the fixed E kernel for its guarded matrix-CVRP profile: improvement over our release is consistent across all nine measurements, while rich and short-epoch paths retain their existing algorithms. Keep the adverse 600-case mean and 1,000-stop seed-44 loss visible. Actual integrated-main results must be recorded separately: this report identifies the immutable prototype binary `7da4fd41d7fba00413035a7fb5824640f116312e2e1e448984b76bd0f976a1b6`, not a subsequently compiled main executable.
