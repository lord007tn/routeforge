# Shared-budget locked/onboard CLI regression

Both engines: 300ms configured solver allocation inside a measured 500ms total request/write/solve/independent-verify budget, CPU17. No extra refinement solve.

| Epoch | Engine | Hint | Cost | Served | Required | Independent replay | Total ms | Within total budget |
|---:|---|---|---:|---:|---:|---|---:|---|
| 1 | baseline | warm | 228.0 | 6 | 6 | True | 126.523 | True |
| 1 | baseline | cold | 166.0 | 6 | 6 | True | 93.709 | True |
| 1 | candidate | warm | 166.0 | 6 | 6 | True | 114.870 | True |
| 1 | candidate | cold | 166.0 | 6 | 6 | True | 107.001 | True |
| 2 | baseline | warm | 199.0 | 6 | 5 | True | 386.406 | True |
| 2 | baseline | cold | 199.0 | 6 | 5 | True | 381.802 | True |
| 2 | candidate | warm | 180.0 | 6 | 5 | True | 381.919 | True |
| 2 | candidate | cold | 199.0 | 6 | 5 | True | 374.390 | True |

Synthetic adversarial metric case; not a representative fleet benchmark. Epoch2 retains an actually completed drop, observed onboard load/current node/clock, a locked next stop, one new paired booking and a new weather forecast. Raw inputs/results and both verifier logs are preserved. All compared residual Problems were exactly equal.
