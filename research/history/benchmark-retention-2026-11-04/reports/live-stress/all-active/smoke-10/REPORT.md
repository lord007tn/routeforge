# All-occupied fleet stress

Synthetic all-occupied active vehicles at explicit current road nodes. Ten observed onboard deliveries per vehicle, pinned owners, locked next activity, changed traffic/weather and a second epoch with actual first deliveries completed plus new pickup/drop bookings.

Engine SHA256 `15417bfa46a0f02e4c3a449752e36f9c88e373fe568f08d51705217f0d61cf57`; CPU affinity `16-19`; 8 GiB address-space guard and 60-second hard process wall guard.

| Active vehicles | Initial outstanding activities | Epoch | Remaining requests | Served | Required served | Dispatchable | Prep ms | Solver call ms | Replay ms | Full process s | Peak MiB | External validation |
|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---|
| 10 | 100 | 1 | 100 | 100 | 100/100 | True | 4 | 453 | 0 | 0.524 | 5.2 | True |
| 10 | 100 | 2 | 91 | 91 | 90/90 | True | 3 | 454 | 0 | 0.526 | 5.7 | True |

All vehicles have departed and hold positive observed cargo. Every existing delivery is pinned to its actual owner and required; every vehicle has an accepted next stop. ID-only hints are never counted as feasible plans before the engine reschedules them and external validation succeeds.

The workload is deliberately partitioned by physical onboard ownership. It tests large active state and constraint processing, not difficult cross-fleet reassignment quality. Travel, road-node positions, congestion and rain are synthetic. Both epochs occur at safe service boundaries; arbitrary interruption during service remains unsupported.

The solver-call timing includes its own validation, eligibility/seed setup, search and final checks; the separate replay column is an additional in-library verifier. Full process wall also includes parsing and output serialization. External validation is a separately measured process. A 5-second configured solver budget is not a guaranteed end-to-end deadline.
