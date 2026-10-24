# Round 5 sparse/current-arc caching experiment

This candidate preserves the original localized CVRP search and tests a computational hypothesis from the read-only FILO2 review: precomputed candidate arcs and maintained route arcs might reduce repeated Euclidean arithmetic. The isolated fixed-work experiment rejected a throughput improvement for this implementation. It remains an unexported experiment; production source and defaults were not changed.

## Original implementation and correctness evidence

`engines/routeforge-v3/src/cached_localized_cvrp.rs` forks our original `localized_cvrp.rs`. It adds exact weights alongside the existing 64-neighbor lists, a depot-weight vector, each job's current incoming-arc cost and each route's return-arc cost. Route refresh updates the latter caches while preserving the original cost summation order. Hot move evaluations read known neighbor and current-arc weights directly. The uncached arithmetic, move formulas, RNG draws, operator policy, rounding and publication guards remain unchanged. No upstream implementation was copied.

Seven release tests pass, with focused Clippy also passing. The fixed-prefix oracle compares every prefix 1–64 across three seeds and two rounding modes: 384 small instances compare complete route orders, costs and every search counter with the unchanged original kernel. Both use the existing 1e−9 temperature floor to remove wall-clock cooling differences. A separate 600-edit oracle recomputes every cache from uncached distances after mixed commit/rollback sequences, including empty routes; canonical replay checks cost, load and complete coverage. The inherited block, string, repartition, random-local-move and split oracles also pass. Logs are retained in `results/competition-round5/cached-search/{tests.log,clippy.log}`.

This establishes the tested trajectory and cache invariants. It does not establish identical trajectories when a wall-clock-dependent temperature and deadline permit different amounts of work.

## Frozen artifacts and protocol

The original-budget screen used binary SHA-256 `767b4c93bf6f553eba339116d188ea0bf454ac509360cc87ed39419d03f12816`. The fixed-work follow-up used `fa6b3d1614bdd154c442ff223acf30ca9b6d55638628b5e352dcf45fb436702d`. Each has the actual 27-file Cargo local source closure, dependency file, exact sources, manifest and immutable executable under `results/competition-round5/cached-search/candidates/<sha>/`. The cache module is byte-identical in both pins: SHA-256 `ae0c1cc3217d89095d5e1ef91fbe17550f3e67d8f0f190949a2a9efcf2d42aa6`. The later example only adds an explicit optional temperature override; default temperature remains 3.

Both modes use the same immutable executable and constructor. `LOCAL_CACHE_REFERENCE=1` selects the unchanged library kernel; mode 0 selects the new cache fork. Default neighbors 12, temperature 3, enabled strings/repartition/cycles and disabled stronger strings match the published large-instance selector. All measured children used actual CPU 8, original input bytes and independent checkers, nominal 30 s solver time, hard 40 s wall and CPU caps, one CPU and 8 GiB. Protocols and run plans were saved before results. No per-case binary or seed selection was used.

## Original-budget screen

All eight runs in the two-case seed-42 screen were independently complete and valid. Results were:

| Stops | Cached | Same-CLI original | Release 0.3.3 | Fresh FILO2 |
|---|---:|---:|---:|---:|
| 5,000 | 134,734 | 134,700 | 134,565 | 133,935 |
| 10,000 | 244,188 | 244,504 | 243,088 | 242,839 |

Caching lost to both release and FILO2 on both cases. It lost to the same-CLI original by 34 at 5,000 stops and improved by 316 at 10,000 stops. Observed proposal-rate increases of 2.82% and 17.04% used differing stochastic work mixes; they were insufficient evidence of faster equal work. Detailed costs, iterations, proposals, actual time, RSS and raw paths are in `cached-search/screen01/{REPORT.md,comparison.json}`.

## Fixed-work ablation and decision

The separate engineering profile sets 25,000 iterations and temperature 1e−300, which reaches the existing 1e−9 clamp. The configured 30 s limit and all external caps stay the same. It is an altered search profile with no release/FILO2 quality ranking. Three sequential alternating-order pairs were run per original Ghent case at seed 42: original→cached, cached→original, original→cached.

All twelve runs completed with full verified coverage. Every paired complete published solution and every parsed search counter was exactly equal. All six cached runs had higher wall time than their reference:

| Stops | Median cached/original wall | Individual wall ratios | Median cached/original CPU |
|---|---:|---:|---:|
| 5,000 | 1.0212 | 1.0009–1.0451 | 1.0031 |
| 10,000 | 1.0332 | 1.0201–1.0334 | 1.0343 |

Ratios below 1 would favor caching. These are descriptive repeated timings, without a significance claim from three pairs. They give no evidence to adopt this cache implementation. The first screen's apparent higher proposal throughput did not survive the equal-work check. The added tables and current-arc maintenance cost more in this tested profile than the avoided arithmetic saved; a precise instruction-level cause has not been profiled.

`cached-search/fixedwork01/{REPORT.md,comparison.json}` preserves each pair, exact counters, complete-solution hashes, result hashes, CPU, RSS and times. `run_fixed_work.py` reproduces the declared twelve-run sequence; `analyze_fixed_work.py` requires matched inputs/caps, full validity, fixed iterations, complete output equality and all-counter equality before calculating timing ratios.

Decision: **do not promote or combine this candidate** on current evidence. The eight-pair quality development cohort was intentionally not completed after the negative computational check. Fresh confirmation seeds remain untouched by this cache experiment. All original and adverse outcomes remain retained. Builds and timings stopped after the fixed-work ablation for the team's coordinated quiet comparison block.
