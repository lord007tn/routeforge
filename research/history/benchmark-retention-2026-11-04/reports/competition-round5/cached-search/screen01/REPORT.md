# Sparse/current-arc cache: original-budget screen

The cache candidate did not improve on release 0.3.3 or FILO2 in this two-case engineering screen. Both original models have full independently verified coverage and zero reported constraint violations for every backend. This is seed 42 on Ghent 5,000 and 10,000 stops, rather than the complete eight-pair development cohort.

All processes used actual CPU 8, nominal 30 s solver time, hard 40 s wall and CPU caps, one CPU and 8 GiB. Release and FILO2 controls were freshly measured. The unchanged original localized kernel was also selected through the same immutable candidate executable, constructor, parser and publication path using `LOCAL_CACHE_REFERENCE=1`.

| Stops | Cached cost | Same-CLI original cost | Release 0.3.3 cost | FILO2 cost |
|---|---:|---:|---:|---:|
| 5,000 | 134,734 | 134,700 | 134,565 | 133,935 |
| 10,000 | 244,188 | 244,504 | 243,088 | 242,839 |

| Stops / mode | Iterations | Proposals | Whole-process wall s | Sampled CPU s | Peak process-tree RSS KiB |
|---|---:|---:|---:|---:|---:|
| 5,000 cached | 150,443 | 1,135,321,196 | 30.1166 | 29.88 | 30,548 |
| 5,000 original | 157,664 | 1,105,853,537 | 30.1614 | 29.81 | 27,860 |
| 10,000 cached | 165,418 | 1,007,576,887 | 30.1774 | 29.90 | 54,104 |
| 10,000 original | 126,270 | 885,306,529 | 31.0325 | 29.58 | 48,556 |

Proposal rates appeared 2.82% and 17.04% higher with caching, while iteration rates changed by −4.44% and +34.72%. These counters describe different wall-clock-cooled stochastic trajectories and different operator work mixes. They cannot establish the cost of equal work. The predeclared follow-up therefore fixes the iteration count and temperature floor, requires complete output and search-counter equality, and retains these original outcomes separately.

Candidate binary SHA-256: `767b4c93bf6f553eba339116d188ea0bf454ac509360cc87ed39419d03f12816`. Its actual Cargo dependency-file source closure, manifest, captured sources and executable are retained under `../candidates/<sha>/`. Default settings are neighbors 12, temperature 3, strings/repartition/cycles enabled and stronger strings disabled. No third-party implementation was copied.

`PLAN.json` predates all measured outcomes; `RECEIPT.json` retains commands, returns and times. Raw records remain in `../../benchmark-lab/cached01-screen-main-42/` and `../../benchmark-lab/cached01-screen-reference-42/`. `comparison.json` records the per-run paths and exact counters. Reproduce its calculation from the lab root with `benchmarks/.venv/bin/python results/competition-round5/cached-search/analyze_screen.py`.

The controlled follow-up is in `../fixedwork01/REPORT.md`. There is no production promotion, full-cohort claim or combined cache/SWAP* claim from this screen.
