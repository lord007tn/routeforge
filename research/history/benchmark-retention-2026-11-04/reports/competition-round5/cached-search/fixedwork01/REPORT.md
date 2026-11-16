# Cache-only fixed-work timing ablation

All twelve runs were independently feasible and complete, and completed 25,000 iterations. All six pairs have identical complete published solutions and every parsed original search counter. CPU 8, identical source and configuration per mode, nominal 30 s / hard 40 s / 8 GiB caps. Only the explicit cache/reference branch differs.

| Stops / repeat | Cached wall s | Reference wall s | Cached CPU s | Reference CPU s | Cached / reference wall |
|---|---:|---:|---:|---:|---:|
| 5000/0 | 3.3937 | 3.3905 | 3.270 | 3.260 | 1.0009 |
| 5000/1 | 4.0627 | 3.9783 | 3.400 | 3.630 | 1.0212 |
| 5000/2 | 3.4912 | 3.3405 | 3.380 | 3.220 | 1.0451 |
| 10000/0 | 4.6506 | 4.5590 | 4.470 | 4.410 | 1.0201 |
| 10000/1 | 4.6527 | 4.5024 | 4.510 | 4.360 | 1.0334 |
| 10000/2 | 4.6536 | 4.5039 | 4.520 | 4.370 | 1.0332 |

Ratios below 1 favor caching. Descriptive medians and ranges:

5,000 stops: median wall ratio 1.0212, median CPU ratio 1.0031; individual wall ratios 1.0009–1.0451.
10,000 stops: median wall ratio 1.0332, median CPU ratio 1.0343; individual wall ratios 1.0201–1.0334.

Controlled truncated greedy/clamped-temperature profile. Exact work and complete output equality established per pair. Three alternating-order pairs give descriptive timing evidence, not statistical significance or original full-temperature quality superiority.

The original 30 s, temperature 3 quality screen is separately retained; its stochastic work mix is not substituted for this fixed-work test. This test does not complete the eight-pair quality cohort or consume fresh confirmation seeds. No production promotion or combined SWAP* result follows from this ablation.

Reproduce analysis from the lab root: `benchmarks/.venv/bin/python results/competition-round5/cached-search/analyze_fixed_work.py`.
