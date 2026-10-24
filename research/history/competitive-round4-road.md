# Round 4 directed road CVRP investigation

The untouched pinned PyVRP source was inspected at `third_party/PyVRP`, specifically `pyvrp/cpp/search/neighbourhood.cpp`, `PerturbationManager.cpp`, `LocalSearch.cpp`, `Swap.h` and `SwapTails.cpp`. The new Rust implementation is original; no third-party implementation was copied. PyVRP's public algorithm ideas include cost-based activity proximity, route-level local search and removing/inserting related activities. This experiment asks whether focused, constant-time directed CVRP moves and controlled capacity infeasibility can improve our matrix cases under the same budget.

The reviewed checkout is commit `abe53138ca43bce75ed95c99e37c7452f14e53d2`; the benchmark comparator is the separately installed **PyVRP 0.14.0** wheel. They are not asserted to be byte-identical. The installed Python ILS and official 0.14 documentation also use late acceptance. Installed native extension and relevant Python source SHA-256 values are retained in `road-search/PYVRP_IDENTITY.json`; timed receipts record the actual package version and one-CPU affinity.

Before algorithm selection, the additional cases `cvrp-loggi-400` and `holdout-loggi-600` were declared to the parent agent. The latter retains all original constraints and can be used only if its actual model passes the specialized guard; no binding duration bound will be removed. Seeds 43 and 44 are untuned confirmation seeds. The 1,000-stop case seed 42 is the development case.

## Model and hypotheses

The Loggi 1,000 CVRP projection has 31 available vehicles, each capacity 180, and total demand 5,419 (97.1% utilization of the complete available fleet). Its imported road distances are symmetrized in the original source; we do not claim this fixture is asymmetric. The new backend nevertheless evaluates general directed matrices and includes asymmetric move oracles.

The existing static backend has only feasible capacity moves. Its nearest activities are selected by outgoing distance only, and its segment aggregation carries general time-window machinery. Hypotheses: a dedicated constant-time kernel can explore more capacity-barrier-crossing trajectories per second, while preserving a strictly feasible publication floor; a union of incoming/outgoing road proximity is more suitable for directed roads; route inheritance and destroy/reinsert can change assignment partitions that ordinary relocation cannot.

The new `road_memetic` backend accepts only a static homogeneous-depot delivery CVRP with distance plus fixed vehicle objective, at most four capacity resources, no operational state, and at most 2,500 jobs. Its all-orders time certificate is `max_arc_duration * (n + 1) + sum(service) <= shift_span`, with every single customer window covering the whole shift. Binding duration, distance, stop and place restrictions are rejected. This is conservative and sound even without a triangle inequality.

Internal individuals may exceed capacity. Their score is `distance + fixed_vehicle_cost + lambda * sum_d(max(load_d-capacity_d,0)/capacity_d)`. The penalty adapts every eight offspring. No infeasible trajectory is returned: every published improvement is rescheduled with the canonical scheduler, with a complete unique job multiset and a true-objective incumbent floor.

The implemented neighborhoods are directed one- and two-node relocation, single-node swap, exact directed reversal, nonreversing tail exchange and full-gap SWAP*. Search starts from the existing constructor, maintains a small pool, inherits complete routes from two parents, and removes/reinserts related activity clusters. Original implementations and all measured variants remain under the round-4 road folder.

## Evidence status

Work in progress. Results and promotion decision will be appended after matched measurement and independent validation. A development probe is not a competitor win.

The pinned current PyVRP source is **iterated local search with late acceptance**, not its older HGS architecture. This is confirmed in `pyvrp/IteratedLocalSearch.py` and the [official 0.14 API documentation](https://pyvrp.readthedocs.io/en/stable/api/pyvrp.html). Its local search marks recently changed activities as promising and skips route pairs that have not changed since their last test (`cpp/search/LocalSearch.cpp` and `SearchSpace.cpp`). This led to a new original timestamp-based route activity cache. No implementation was copied. The late-acceptance reference used by PyVRP is [Burke and Bykov, 2017](https://doi.org/10.1016/j.ejor.2016.07.012).

Measured development history (all 1,000-stop seed 42, one CPU 8, 30-second nominal search):

| Variant | Changes | Valid full distance |
|---|---|---:|
| A (probe, no external measurement receipt) | Initial directed soft-capacity kernel | 2,993,470 |
| B (matched harness) | All tail cuts, 2-1/2-2 exchanges, exact top-3 SWAP* insertion cache | 2,923,070 |
| C3 | Late acceptance, no crossover, probabilistic high-penalty repair, empty-route activation | 2,943,260 |
| D | C3 plus route-update timestamps | 2,934,240 |

The initial B probe produced 2,919,990; the matched receipt's 2,923,070 is the score used in comparisons. Wall-budget search is not bitwise deterministic in iteration count. On the same fresh cohort the previous 16d executable returned 2,972,330 and PyVRP returned 2,905,740, all valid/full. None of the variants above beat PyVRP. Rejected variants and binary/source identities are retained.

Variant E restores population/crossover acceptance while retaining D's route timestamps, empty-route activation and probabilistic 10x-penalty repair. Its seed-42 cost is **2,904,770**, narrowly better than PyVRP's 2,905,740. This is a development-seed observation, not yet evidence of an aggregate win. The binary `7da4fd41d7fba00413035a7fb5824640f116312e2e1e448984b76bd0f976a1b6` and its full configuration were frozen before running untuned seeds 43 and 44. Its held-out 400-stop result is 3,387,050 versus PyVRP 3,390,800; its held-out 600-stop result is 1,140,650 versus PyVRP 1,136,960, a retained loss. No holdout constraint or objective was changed.

The 400/600 cases were predeclared, but B's results on them were visible before E was finalized. They are additional validation cases, not blind algorithm-development holdouts. E's configuration was frozen before its own results on these cases and before untuned seeds 43/44. No variant is chosen by a confirmation-seed score.

Read-only route-structure diagnostics are implemented in `results/competition-round4/road-search/diagnose.py`. They use exact original directed arc costs and do not write solver input or solutions. On the B incumbent, only two feasible reversed-orientation 2-opt-star cuts improve cost, with best delta -40; on E, two cuts improve with best delta -120. Among all capacity-feasible three-route full-gap cyclic customer exchanges generated by 12 incoming/outgoing nearest neighbors, neither B nor E has an improving cycle (1,557 and 2,744 candidates tested). This is a bounded neighborhood, not a proof that no three-route improvement exists. PyVRP has three such improving cycles, best -110. These observations argue against claiming that a missed simple orientation or a short nearest-neighbor cycle explains the remaining quality difference.

The successful E assignment pays more depot distance (914,230 versus B's 873,100) and less inter-customer distance (1,990,540 versus 2,049,970). PyVRP pays 1,006,790 depot and 1,898,950 customer distance. Thus minimizing depot legs alone would push in the wrong direction here; the quality tradeoff is the full partition and route shape. Frozen diagnostic inputs/solutions and checksums are recorded with each diagnostic.

## Untuned 1,000-stop confirmation

The same E binary and default configuration were used for all seeds; selection did not switch back to B on an adverse seed.

| Seed | Previous 16d release | E | PyVRP |
|---:|---:|---:|---:|
| 42 | 2,972,330 | 2,904,770 | 2,905,740 |
| 43 | 2,964,620 | 2,882,940 | 2,918,520 |
| 44 | 2,985,960 | 2,918,500 | 2,895,150 |
| Mean | 2,974,303.33 | **2,902,070** | 2,906,470 |

Mean E cost is 2.4286% below our release and 0.1514% below PyVRP. E wins two seeds and loses one. The difference to PyVRP is small and three runs do not establish statistical superiority. All results serve all 1,000 jobs with no canonical/Python validation violations, on one CPU 8, 30 seconds nominal search, 40 seconds hard CPU/wall guard and 8 GiB memory limit. Rust whole-process times are approximately 30.1 seconds, PyVRP adapter plus search approximately 32-33 seconds; these include different setup work and are not a new hard real-time guarantee.

Unique verification now includes directed relocation/reversal oracles, all 2-1/2-2 block exchange deltas, all tail cuts/end gaps with empty routes, exact top-three SWAP* insertion-cache versus all-gap removal oracles, 1,000 random-commit load/cost/reversal/prefix cache checks, route-inheritance job conservation, canonical multi-seed incumbent improvement, binding time/live-state refusal, and valid five-dimensional/passenger/fuel/history guards. Nine tests and Clippy with warnings denied pass. Earlier guard-fixture failures were corrected by supplying the required seat dimension and required locked job; no guard or production behavior was weakened.

All source/binary identities are retained under the road folder. Rejected A/B/C/D variants remain available, including compile-only C/C2 pins. `archives/` holds small tracked source snapshots even though bulky `variant-*` work folders are ignored by Git. The final integrated main executable requires a new benchmark pass; prototype evidence does not establish its identity or performance.

The complete nine-comparison validation cohort is now finished. On Loggi 400, E mean cost is 3,389,323.33 versus PyVRP 3,391,126.67 (-0.0532%, two of three wins). On Loggi 600, E is 1,138,570 versus PyVRP 1,137,253.33 (+0.1158%, one of three wins); this small remaining loss is retained. E improves all nine seed/case observations over our own 16d release. Full raw identities, means, matched-budget assertions and all negative experiments are in `results/competition-round4/road-search/{REPORT.md,SCORECARD.md,scorecard.json}`.

An initial system-Python control invocation failed to find the PyVRP package. Those adapter-error records are retained in `road-b-seed42`; the controls were rerun using `benchmarks/.venv/bin/python` in `road-controls42-venv`. This was an environment error, not a solver infeasibility. The correct fresh PyVRP seed-42 costs are 2,905,740 (1,000), 3,390,800 (400) and 1,136,960 (600). Fresh 16d costs are 2,972,330, 3,445,330 and 1,152,940. B costs are 2,923,070, 3,396,890 and 1,144,350. All passed canonical original-world checks; the 600-stop case passed the original retained clock certificate.
