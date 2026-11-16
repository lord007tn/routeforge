# Dynamic replay measurements

Selected vehicles execute first customer prefix then hold; all others remain undispatched. Synthetic inputs and events; no arbitrary mid-service or mid-arc preemption.

Engine SHA256: `c9e06a0e4e0e78b63f67fc38c6a2a353c0e9b2fae435e717a0be3462fcc69802`. CPU affinity: `16-19`.
Initial solver budget 30000 ms; each replan budget 5000 ms.

Every successful row has a separately executed `validate-replan` command. Warm and cold use identical observed state and constraints; only the previous-plan hint differs.

| Case | Wave | Mode | Served / remaining | Required served | Dispatchable | Solver ms | Full process seconds | Peak MiB | Independent replay |
|---|---:|---|---:|---:|---|---:|---:|---:|---|
| smoke | 1 | warm | 2/2 | 2/2 | True | 1 | 0.035 | 4.2 | True |
| smoke | 1 | cold | 2/2 | 2/2 | True | 1 | 0.035 | 4.1 | True |
| smoke | 2 | warm | 2/2 | 2/2 | True | 1 | 0.036 | 4.1 | True |
| smoke | 2 | cold | 2/2 | 2/2 | True | 1 | 0.036 | 4.3 | True |
| bus-5k | 1 | warm | 2502/2507 | 22/22 | True | 5021 | 5.281 | 138.8 | True |
| bus-5k | 1 | cold | 2502/2507 | 22/22 | True | 5022 | 5.281 | 138.9 | True |
| bus-5k | 2 | warm | 2502/2514 | 22/22 | True | 4920 | 5.231 | 139.2 | True |
| bus-5k | 2 | cold | 2502/2514 | 22/22 | True | 5026 | 5.282 | 139.4 | True |
| bus-10k | 1 | warm | 5002/5007 | 18/18 | True | 5044 | 5.541 | 226.3 | False |
| bus-10k | 1 | cold | 5002/5007 | 18/18 | True | 5041 | 5.484 | 211.9 | False |
| bus-10k | 2 | warm | 5002/5014 | 18/18 | True | 5037 | 5.586 | 214.8 | False |
| bus-10k | 2 | cold | 5002/5014 | 18/18 | True | 5044 | 5.483 | 211.6 | False |
| delivery-10k | 1 | warm | 9993/9995 | 108/108 | True | 4952 | 5.290 | 176.0 | True |
| delivery-10k | 1 | cold | 8686/9995 | 108/108 | True | 4956 | 5.282 | 146.0 | True |
| delivery-10k | 2 | warm | 9998/10002 | 108/108 | True | 4940 | 5.283 | 174.4 | True |
| delivery-10k | 2 | cold | 9790/10002 | 108/108 | True | 4974 | 5.232 | 153.0 | True |

## Warm versus cold objective

This comparison is valid only where unassigned priority/count and required obligations match. It measures the benefit of retaining an incumbent, not superiority over a different engine.

| Case | Wave | Warm objective | Cold objective | Warm reduction | Same residual constraints |
|---|---:|---:|---:|---:|---|
| smoke | 1 | 14000.000 | 14000.000 | 0.00% | True |
| smoke | 2 | 14000.000 | 14000.000 | 0.00% | True |
| bus-5k | 1 | 20922.181 | 22471.753 | 6.90% | True |
| bus-5k | 2 | 20919.804 | 22477.052 | 6.93% | True |
| bus-10k | 1 | 45715.755 | 50487.623 | 9.45% | True |
| bus-10k | 2 | 44976.157 | 50701.536 | 11.29% | True |
| delivery-10k | 1 | 9883715.054 | 10696510.983 | not comparable | True |
| delivery-10k | 2 | 9989392.917 | 12040755.357 | not comparable | True |

## Limits of this experiment

- The city and stress cases are generated scenarios with synthetic planar travel. These are not measured road traffic, weather or customer production operations.
- Only selected first customer prefixes execute. Vehicles then hold at explicit stop boundaries; other vehicles remain undispatched. Simultaneous fleet movement and arbitrary interruption during service are outside this replay.
- Full-process latency includes JSON read, residual compilation, solving, internal verification and JSON write. Input serialization and external validation have separate timings in summary.json.
- Cost and distance comparisons require matching coverage and operational obligations. A shorter partial route is not automatically better.
- The reported p95 is the nearest-rank statistic of this small observed sample on this host, not a service-level guarantee or a benchmark against other engines.

Observed latency: `{"includes": "Subprocess startup, JSON input read, residual compilation, solve, internal verification, JSON output write; external validation and caller input serialization reported separately.", "interpretation": "Small observed replay sample on this host, not a production service-level guarantee.", "max_wall_s": 5.585591223003576, "min_wall_s": 0.03489873000944499, "nearest_rank_p95_wall_s": 5.585591223003576, "samples": 16}`
