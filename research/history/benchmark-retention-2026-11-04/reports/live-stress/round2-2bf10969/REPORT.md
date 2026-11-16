# Dynamic replay measurements

Selected vehicles execute first customer prefix then hold; all others remain undispatched. Synthetic inputs and events; no arbitrary mid-service or mid-arc preemption.

Engine SHA256: `2bf10969baf6e184dc1812192be5ba2dc093b972534a25894e9ef368624e8665`. CPU affinity: `16-19`.
Initial solver budget 30000 ms; each replan budget 5000 ms.

Every successful row has a separately executed `validate-replan` command. Warm and cold use identical observed state and constraints; only the previous-plan hint differs.

| Case | Wave | Mode | Served / remaining | Required served | Dispatchable | Solver ms | Full process seconds | Peak MiB | Independent replay |
|---|---:|---|---:|---:|---|---:|---:|---:|---|
| smoke | 1 | warm | 2/2 | 2/2 | True | 1 | 0.037 | 4.3 | True |
| smoke | 1 | cold | 2/2 | 2/2 | True | 2 | 0.079 | 4.6 | True |
| smoke | 2 | warm | 2/2 | 2/2 | True | 2 | 0.070 | 4.3 | True |
| smoke | 2 | cold | 2/2 | 2/2 | True | 1 | 0.038 | 4.5 | True |
| bus-5k | 1 | warm | 2502/2507 | 22/22 | True | 5028 | 5.437 | 94.9 | True |
| bus-5k | 1 | cold | 2502/2507 | 22/22 | True | 5040 | 5.383 | 88.7 | True |
| bus-5k | 2 | warm | 2502/2514 | 22/22 | True | 5029 | 5.382 | 94.4 | True |
| bus-5k | 2 | cold | 2502/2514 | 22/22 | True | 5034 | 5.332 | 88.6 | True |
| bus-10k | 1 | warm | 5002/5007 | 18/18 | True | 5044 | 5.684 | 143.6 | True |
| bus-10k | 1 | cold | 5002/5007 | 18/18 | True | 5046 | 5.481 | 120.8 | True |
| bus-10k | 2 | warm | 5002/5014 | 18/18 | True | 5012 | 5.431 | 145.5 | True |
| bus-10k | 2 | cold | 5002/5014 | 18/18 | True | 5049 | 5.432 | 120.7 | True |
| delivery-10k | 1 | warm | 9993/9995 | 108/108 | True | 5013 | 5.331 | 170.9 | True |
| delivery-10k | 1 | cold | 9094/9995 | 108/108 | True | 5024 | 5.282 | 146.2 | True |
| delivery-10k | 2 | warm | 9998/10002 | 108/108 | True | 5007 | 5.331 | 177.1 | True |
| delivery-10k | 2 | cold | 9410/10002 | 108/108 | True | 5021 | 5.285 | 147.2 | True |

## Warm versus cold objective

This comparison is valid only where unassigned priority/count and required obligations match. It measures the benefit of retaining an incumbent, not superiority over a different engine.

| Case | Wave | Warm objective | Cold objective | Warm reduction | Same residual constraints |
|---|---:|---:|---:|---:|---|
| smoke | 1 | 14000.000 | 14000.000 | 0.00% | True |
| smoke | 2 | 14000.000 | 14000.000 | 0.00% | True |
| bus-5k | 1 | 20585.743 | 23080.283 | 10.81% | True |
| bus-5k | 2 | 20612.368 | 22751.758 | 9.40% | True |
| bus-10k | 1 | 44354.558 | 48368.945 | 8.30% | True |
| bus-10k | 2 | 44301.690 | 48656.352 | 8.95% | True |
| delivery-10k | 1 | 9849487.039 | 11033013.028 | not comparable | True |
| delivery-10k | 2 | 9991442.433 | 11461337.656 | not comparable | True |

## Limits of this experiment

- The city and stress cases are generated scenarios with synthetic planar travel. These are not measured road traffic, weather or customer production operations.
- Only selected first customer prefixes execute. Vehicles then hold at explicit stop boundaries; other vehicles remain undispatched. Simultaneous fleet movement and arbitrary interruption during service are outside this replay.
- Full-process latency includes JSON read, residual compilation, solving, internal verification and JSON write. Input serialization and external validation have separate timings in summary.json.
- Cost and distance comparisons require matching coverage and operational obligations. A shorter partial route is not automatically better.
- The reported p95 is the nearest-rank statistic of this small observed sample on this host, not a service-level guarantee or a benchmark against other engines.

Observed latency: `{"includes": "Request read, residual compilation, solving, internal verification, output write; external verification reported separately.", "interpretation": "Small archived-event replay sample, not a production SLO.", "max_wall_s": 5.684181273012655, "min_wall_s": 0.037277994997566566, "nearest_rank_p95_wall_s": 5.684181273012655, "samples": 16}`

Archived predecessor hints and initial-solve metrics came from engine `c9e06a0e4e0e78b63f67fc38c6a2a353c0e9b2fae435e717a0be3462fcc69802`. Raw requests were replayed byte-for-byte; newly produced results use the engine SHA above.
