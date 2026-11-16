# Dynamic replay measurements

Selected vehicles execute first customer prefix then hold; all others remain undispatched. Synthetic inputs and events; no arbitrary mid-service or mid-arc preemption.

Engine SHA256: `5325afbf67c2aeda59ee47cf8b13aeeacab0e74b58cb5912f32a261f5c411bf6`. CPU affinity: `16-19`.
Initial solver budget 30000 ms; each replan budget 5000 ms.

Every successful row has a separately executed `validate-replan` command. Warm and cold use identical observed state and constraints; only the previous-plan hint differs.

| Case | Wave | Mode | Served / remaining | Required served | Dispatchable | Solver ms | Full process seconds | Peak MiB | Independent replay |
|---|---:|---|---:|---:|---|---:|---:|---:|---|
| smoke | 1 | warm | 2/2 | 2/2 | True | 2 | 0.071 | 4.5 | True |
| smoke | 1 | cold | 2/2 | 2/2 | True | 2 | 0.039 | 4.1 | True |
| smoke | 2 | warm | 2/2 | 2/2 | True | 2 | 0.037 | 4.5 | True |
| smoke | 2 | cold | 2/2 | 2/2 | True | 2 | 0.038 | 4.2 | True |
| bus-5k | 1 | warm | 2502/2507 | 22/22 | True | 5024 | 5.385 | 137.9 | True |
| bus-5k | 1 | cold | 2502/2507 | 22/22 | True | 5030 | 5.336 | 140.5 | True |
| bus-5k | 2 | warm | 2502/2514 | 22/22 | True | 4914 | 5.283 | 139.1 | True |
| bus-5k | 2 | cold | 2502/2514 | 22/22 | True | 5022 | 5.333 | 140.3 | True |
| bus-10k | 1 | warm | 5002/5007 | 18/18 | True | 5041 | 5.533 | 225.0 | True |
| bus-10k | 1 | cold | 5002/5007 | 18/18 | True | 5050 | 5.534 | 211.5 | True |
| bus-10k | 2 | warm | 5002/5014 | 18/18 | True | 5048 | 5.635 | 219.1 | True |
| bus-10k | 2 | cold | 5002/5014 | 18/18 | True | 5064 | 5.536 | 211.9 | True |
| delivery-10k | 1 | warm | 9993/9995 | 108/108 | True | 4964 | 5.387 | 177.9 | True |
| delivery-10k | 1 | cold | 6870/9995 | 108/108 | True | 4942 | 5.257 | 136.1 | True |
| delivery-10k | 2 | warm | 9998/10002 | 108/108 | True | 4950 | 5.384 | 168.6 | True |
| delivery-10k | 2 | cold | 8553/10002 | 108/108 | True | 4967 | 5.284 | 144.6 | True |

## Warm versus cold objective

This comparison is valid only where unassigned priority/count and required obligations match. It measures the benefit of retaining an incumbent, not superiority over a different engine.

| Case | Wave | Warm objective | Cold objective | Warm reduction | Same residual constraints |
|---|---:|---:|---:|---:|---|
| smoke | 1 | 14000.000 | 14000.000 | 0.00% | True |
| smoke | 2 | 14000.000 | 14000.000 | 0.00% | True |
| bus-5k | 1 | 20922.181 | 22323.598 | 6.28% | True |
| bus-5k | 2 | 20919.804 | 22183.965 | 5.70% | True |
| bus-10k | 1 | 45665.677 | 50641.919 | 9.83% | True |
| bus-10k | 2 | 44962.847 | 50880.099 | 11.63% | True |
| delivery-10k | 1 | 9900658.999 | 8574041.695 | not comparable | True |
| delivery-10k | 2 | 10005670.078 | 10530798.753 | not comparable | True |

## Limits of this experiment

- The city and stress cases are generated scenarios with synthetic planar travel. These are not measured road traffic, weather or customer production operations.
- Only selected first customer prefixes execute. Vehicles then hold at explicit stop boundaries; other vehicles remain undispatched. Simultaneous fleet movement and arbitrary interruption during service are outside this replay.
- Full-process latency includes JSON read, residual compilation, solving, internal verification and JSON write. Input serialization and external validation have separate timings in summary.json.
- Cost and distance comparisons require matching coverage and operational obligations. A shorter partial route is not automatically better.
- The reported p95 is the nearest-rank statistic of this small observed sample on this host, not a service-level guarantee or a benchmark against other engines.

Observed latency: `{"includes": "Request read, residual compilation, solving, internal verification, output write; external verification reported separately.", "interpretation": "Small archived-event replay sample, not a production SLO.", "max_wall_s": 5.63518688500335, "min_wall_s": 0.037161667001782916, "nearest_rank_p95_wall_s": 5.63518688500335, "samples": 16}`

Archived predecessor hints and initial-solve metrics came from engine `c9e06a0e4e0e78b63f67fc38c6a2a353c0e9b2fae435e717a0be3462fcc69802`. Raw requests were replayed byte-for-byte; newly produced results use the engine SHA above.
