# All-occupied fleet stress

Synthetic all-occupied active vehicles at explicit current road nodes. Ten observed onboard deliveries per vehicle, pinned owners, locked next activity, changed traffic/weather and a second epoch with actual first deliveries completed plus new pickup/drop bookings.

Engine SHA256 `440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d`; CPU affinity `12-15`; 8 GiB address-space guard and 60-second hard process wall guard.

| Active vehicles | Initial outstanding activities | Epoch | Remaining requests | Served | Required served | Dispatchable | Prep ms | Solver call ms | Replay ms | Full process s | Peak MiB | External validation |
|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---|
| 1000 | 10000 | 1 | 10000 | 10000 | 10000/10000 | True | 34 | 129 | 9 | 0.427 | 101.3 | True |
| 1000 | 10000 | 2 | 9010 | 9010 | 9000/9000 | True | 37 | 4779 | 8 | 5.043 | 130.2 | True |
| 10000 | 100000 | 1 | 100000 | 100000 | 100000/100000 | True | 651 | 1328 | 221 | 4.196 | 769.8 | True |
| 10000 | 100000 | 2 | 90100 | 90100 | 90000/90000 | True | 599 | 5334 | 245 | 8.127 | 978.6 | True |

All vehicles have departed and hold positive observed cargo. Every existing delivery is pinned to its actual owner and required; every vehicle has an accepted next stop. ID-only hints are never counted as feasible plans before the engine reschedules them and external validation succeeds.

The workload is deliberately partitioned by physical onboard ownership. It tests large active state and constraint processing, not difficult cross-fleet reassignment quality. Travel, road-node positions, congestion and rain are synthetic. Both epochs occur at safe service boundaries; arbitrary interruption during service remains unsupported.

The solver-call timing includes its own validation, eligibility/seed setup, search and final checks; the separate replay column is an additional in-library verifier. Full process wall also includes parsing and output serialization. External validation is a separately measured process. A 5-second configured solver budget is not a guaranteed end-to-end deadline.
