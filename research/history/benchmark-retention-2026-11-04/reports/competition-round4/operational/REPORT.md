# Active-state regression: actual final executable

Both releases use the same four CPUs12-15, five-second configured solver setting and eight-GiB per-process address-space limit. Each result was checked by a separate `validate-replan` process.

| Vehicles | Initial activities | Epoch | Served requests | 0.3.2 full wall s | 0.3.3 full wall s | 0.3.3 solver call ms | Same observed model |
|---:|---:|---:|---:|---:|---:|---:|:---:|
| 1,000 | 10,000 | 1 | 10,000 | 0.375 | 0.427 | 129 | True |
| 1,000 | 10,000 | 2 | 9,010 | 5.044 | 5.043 | 4779 | True |
| 10,000 | 100,000 | 1 | 100,000 | 4.499 | 4.196 | 1328 | True |
| 10,000 | 100,000 | 2 | 90,100 | 8.217 | 8.127 | 5334 | True |

All required cargo was served; all four final outputs were complete, dispatchable and accepted by separate validation. Timings are single shared-host observations, not service SLOs or a statistically established speedup.

The workload is partitioned by physical onboard ownership. It tests observed cargo, fuel, committed next stops, completed history and synthetic traffic/weather updates. It does not establish winning cross-fleet reassignment at100k stops. The native HGS dispatch competition uses a different model and is reported separately.

The first attempted affinity24-27 is unavailable on this WSL host; its taskset failures remain preserved. The valid pair uses the actual available CPUs12-15. No failed artifact was overwritten.

Observed-model equality compares every request field except the previous-solution hint. Second-epoch raw bytes can differ because hints carry measured solver statistics; raw byte equality is recorded separately and is not assumed. No cost or speed winner is inferred from those different hint bytes.

See `comparison.json` for exact input/output hashes and phase timings. Raw evidence is retained under `results/live-stress/all-active/round4-main-final-valid-affinity` and `round4-control-16d`.
