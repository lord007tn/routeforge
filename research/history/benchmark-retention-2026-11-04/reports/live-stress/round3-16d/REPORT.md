# Dynamic replay measurements

Selected vehicles execute first customer prefix then hold; all others remain undispatched. Synthetic inputs and events; no arbitrary mid-service or mid-arc preemption.

Engine SHA256: `16d56c05c5ae20180feef980d8d06f5020d9110c028adbdcf88924e8b79bd2be`. CPU affinity: `4-7`.
Initial solver budget 30000 ms; each replan budget 5000 ms.

Every successful row has a separately executed `validate-replan` command. Warm and cold use identical observed state and constraints; only the previous-plan hint differs.

| Case | Wave | Mode | Served / remaining | Required served | Dispatchable | Solver ms | Full process seconds | Peak MiB | Independent replay |
|---|---:|---|---:|---:|---|---:|---:|---:|---|
| smoke | 1 | warm | 2/2 | 2/2 | True | 1 | 0.037 | 4.6 | True |
| smoke | 1 | cold | 2/2 | 2/2 | True | 1 | 0.045 | 4.5 | True |
| smoke | 2 | warm | 2/2 | 2/2 | True | 1 | 0.040 | 4.6 | True |
| smoke | 2 | cold | 2/2 | 2/2 | True | 1 | 0.047 | 4.5 | True |
| bus-5k | 1 | warm | 2502/2507 | 22/22 | True | 5027 | 5.337 | 95.2 | True |
| bus-5k | 1 | cold | 2502/2507 | 22/22 | True | 5028 | 5.335 | 88.7 | True |
| bus-5k | 2 | warm | 2502/2514 | 22/22 | True | 5027 | 5.334 | 96.0 | True |
| bus-5k | 2 | cold | 2502/2514 | 22/22 | True | 5032 | 5.333 | 89.0 | True |
| bus-10k | 1 | warm | 5002/5007 | 18/18 | True | 4971 | 5.434 | 144.0 | True |
| bus-10k | 1 | cold | 5002/5007 | 18/18 | True | 5023 | 5.439 | 120.4 | True |
| bus-10k | 2 | warm | 5002/5014 | 18/18 | True | 4955 | 5.435 | 145.7 | True |
| bus-10k | 2 | cold | 5002/5014 | 18/18 | True | 5009 | 5.386 | 121.1 | True |
| delivery-10k | 1 | warm | 9993/9995 | 108/108 | True | 4998 | 5.335 | 177.2 | True |
| delivery-10k | 1 | cold | 9993/9995 | 108/108 | True | 5020 | 5.285 | 155.5 | True |
| delivery-10k | 2 | warm | 9998/10002 | 108/108 | True | 4980 | 5.338 | 177.1 | True |
| delivery-10k | 2 | cold | 9829/10002 | 108/108 | True | 5021 | 5.338 | 150.4 | True |

## Warm versus cold objective

This comparison is valid only where unassigned priority/count and required obligations match. It measures the benefit of retaining an incumbent, not superiority over a different engine.

| Case | Wave | Warm objective | Cold objective | Warm reduction | Same residual constraints |
|---|---:|---:|---:|---:|---|
| smoke | 1 | 14000.000 | 14000.000 | 0.00% | True |
| smoke | 2 | 14000.000 | 14000.000 | 0.00% | True |
| bus-5k | 1 | 20585.796 | 23059.764 | 10.73% | True |
| bus-5k | 2 | 20611.930 | 22721.501 | 9.28% | True |
| bus-10k | 1 | 44279.455 | 47797.974 | 7.36% | True |
| bus-10k | 2 | 44261.982 | 48116.604 | 8.01% | True |
| delivery-10k | 1 | 9826873.604 | 12325280.463 | 20.27% | True |
| delivery-10k | 2 | 9981388.872 | 12162515.878 | not comparable | True |

## Limits of this experiment

- The city and stress cases are generated scenarios with synthetic planar travel. These are not measured road traffic, weather or customer production operations.
- Only selected first customer prefixes execute. Vehicles then hold at explicit stop boundaries; other vehicles remain undispatched. Simultaneous fleet movement and arbitrary interruption during service are outside this replay.
- Full-process latency includes JSON read, residual compilation, solving, internal verification and JSON write. Input serialization and external validation have separate timings in summary.json.
- Cost and distance comparisons require matching coverage and operational obligations. A shorter partial route is not automatically better.
- The reported p95 is the nearest-rank statistic of this small observed sample on this host, not a service-level guarantee or a benchmark against other engines.

Observed latency: `{"includes": "Request read, residual compilation, solving, internal verification, output write; external verification reported separately.", "interpretation": "Small archived-event replay sample, not a production SLO.", "max_wall_s": 5.4393653009901755, "min_wall_s": 0.03732580800715368, "nearest_rank_p95_wall_s": 5.4393653009901755, "samples": 16}`

Archived predecessor hints came from engine `c9e06a0e4e0e78b63f67fc38c6a2a353c0e9b2fae435e717a0be3462fcc69802`; inherited initial-solve metrics retain their producing engines: `c9e06a0e4e0e78b63f67fc38c6a2a353c0e9b2fae435e717a0be3462fcc69802`. The immediate request archive is `results/live-stress/round2-2bf10969`. Raw requests were replayed byte-for-byte; newly produced results use the engine SHA above.
