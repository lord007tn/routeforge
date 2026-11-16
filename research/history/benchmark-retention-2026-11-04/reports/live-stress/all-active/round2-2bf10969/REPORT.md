# All-occupied fleet stress

Synthetic all-occupied active vehicles at explicit current road nodes. Ten observed onboard deliveries per vehicle, pinned owners, locked next activity, changed traffic/weather and a second epoch with actual first deliveries completed plus new pickup/drop bookings.

Engine SHA256 `2bf10969baf6e184dc1812192be5ba2dc093b972534a25894e9ef368624e8665`; CPU affinity `16-19`; 8 GiB address-space guard and 60-second hard process wall guard.

| Active vehicles | Initial outstanding activities | Epoch | Remaining requests | Served | Required served | Dispatchable | Prep ms | Solver call ms | Replay ms | Full process s | Peak MiB | External validation |
|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---|
| 1000 | 10000 | 1 | 10000 | 10000 | 10000/10000 | True | 35 | 129 | 10 | 0.434 | 101.1 | True |
| 1000 | 10000 | 2 | 9010 | 9010 | 9000/9000 | True | 37 | 4778 | 8 | 5.096 | 130.5 | True |
| 10000 | 100000 | 1 | 100000 | 100000 | 100000/100000 | True | 480 | 1128 | 206 | 3.848 | 850.5 | True |
| 10000 | 100000 | 2 | 90100 | 90100 | 90000/90000 | True | 529 | 5838 | 218 | 9.373 | 1012.1 | True |

All vehicles have departed and hold positive observed cargo. Every existing delivery is pinned to its actual owner and required; every vehicle has an accepted next stop. ID-only hints are never counted as feasible plans before the engine reschedules them and external validation succeeds.

The workload is deliberately partitioned by physical onboard ownership. It tests large active state and constraint processing, not difficult cross-fleet reassignment quality. Travel, road-node positions, congestion and rain are synthetic. Both epochs occur at safe service boundaries; arbitrary interruption during service remains unsupported.

The solver-call timing includes its own validation, eligibility/seed setup, search and final checks; the separate replay column is an additional in-library verifier. Full process wall also includes parsing and output serialization. External validation is a separately measured process. A 5-second configured solver budget is not a guaranteed end-to-end deadline.
