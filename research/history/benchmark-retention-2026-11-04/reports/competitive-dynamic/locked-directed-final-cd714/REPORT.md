# Shared-budget locked/onboard CLI regression

Both engines: 300ms configured solver allocation inside a measured 500ms total request/write/solve/independent-verify budget, CPU17. No extra refinement solve.

| Epoch | Engine | Hint | Cost | Served | Required | Independent replay | Total ms | Within total budget |
|---:|---|---|---:|---:|---:|---|---:|---|
| 1 | baseline | warm | 228.0 | 6 | 6 | True | 89.394 | True |
| 1 | baseline | cold | 166.0 | 6 | 6 | True | 88.962 | True |
| 1 | candidate | warm | 166.0 | 6 | 6 | True | 87.644 | True |
| 1 | candidate | cold | 166.0 | 6 | 6 | True | 90.205 | True |
| 2 | baseline | warm | 199.0 | 6 | 5 | True | 376.449 | True |
| 2 | baseline | cold | 199.0 | 6 | 5 | True | 373.810 | True |
| 2 | candidate | warm | 180.0 | 6 | 5 | True | 374.856 | True |
| 2 | candidate | cold | 199.0 | 6 | 5 | True | 374.078 | True |

Synthetic adversarial metric case; not a representative fleet benchmark. Epoch2 retains an actually completed drop, observed onboard load/current node/clock, a locked next stop, one new paired booking and a new weather forecast. Raw inputs/results and both verifier logs are preserved. All compared residual Problems were exactly equal.
