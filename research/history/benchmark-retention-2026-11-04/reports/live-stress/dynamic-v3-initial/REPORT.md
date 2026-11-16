# Dynamic replay measurements

Selected vehicles execute first customer prefix then hold; all others remain undispatched. Synthetic inputs and events; no arbitrary mid-service or mid-arc preemption.

Engine SHA256: `a6d20b11b48035e0d52b8d47e9e7bdafe8ef2c48b50b4a6b0ca799bcd2f71e4a`. CPU affinity: `16-19`.
Initial solver budget 30000 ms; each replan budget 5000 ms.

Every successful row has a separately executed `validate-replan` command. Warm and cold use identical observed state and constraints; only the previous-plan hint differs.

| Case | Wave | Mode | Served / remaining | Required served | Dispatchable | Solver ms | Full process seconds | Peak MiB | Independent replay |
|---|---:|---|---:|---:|---|---:|---:|---:|---|
| smoke | 1 | warm | 2/2 | 2/2 | True | 56 | 0.119 | 4.2 | True |
| smoke | 1 | cold | 2/2 | 2/2 | True | 56 | 0.118 | 4.2 | True |
| smoke | 2 | warm | 2/2 | 2/2 | True | 55 | 0.117 | 4.3 | True |
| smoke | 2 | cold | 2/2 | 2/2 | True | 55 | 0.117 | 4.1 | True |
| bus-5k | 1 | warm | 2502/2507 | 22/22 | True | 5020 | 5.331 | 140.7 | True |
| bus-5k | 1 | cold | 2502/2507 | 22/22 | True | 5021 | 5.330 | 137.0 | True |
| bus-5k | 2 | warm | 2502/2514 | 22/22 | True | 5019 | 5.330 | 136.0 | True |
| bus-5k | 2 | cold | 2502/2514 | 22/22 | True | 5022 | 5.282 | 140.3 | True |
| bus-10k | 1 | warm | 5002/5007 | 21/21 | True | 5038 | 5.633 | 215.6 | True |
| bus-10k | 1 | cold | 5002/5007 | 21/21 | True | 5039 | 5.485 | 204.5 | True |
| bus-10k | 2 | warm | 5002/5014 | 21/21 | True | 5036 | 5.482 | 225.0 | True |
| bus-10k | 2 | cold | 5002/5014 | 21/21 | True | 5038 | 5.432 | 211.6 | True |
| delivery-10k | 1 | warm | 9993/9995 | 102/102 | True | 4934 | 5.282 | 176.4 | True |
| delivery-10k | 1 | cold | 9993/9995 | 102/102 | True | 4962 | 5.283 | 153.7 | True |
| delivery-10k | 2 | warm | 9998/10002 | 102/102 | True | 4920 | 5.284 | 177.3 | True |
| delivery-10k | 2 | cold | 9998/10002 | 102/102 | True | 4963 | 5.286 | 156.2 | True |

## Warm versus cold objective

This comparison is valid only where unassigned priority/count and required obligations match. It measures the benefit of retaining an incumbent, not superiority over a different engine.

| Case | Wave | Warm objective | Cold objective | Warm reduction | Same residual constraints |
|---|---:|---:|---:|---:|---|
| smoke | 1 | 14000.000 | 14000.000 | 0.00% | True |
| smoke | 2 | 14000.000 | 14000.000 | 0.00% | True |
| bus-5k | 1 | 21240.161 | 22408.376 | 5.21% | True |
| bus-5k | 2 | 21281.461 | 22380.495 | 4.91% | True |
| bus-10k | 1 | 45917.464 | 50688.921 | 9.41% | True |
| bus-10k | 2 | 45568.879 | 51278.950 | 11.14% | True |
| delivery-10k | 1 | 9488432.213 | 12295953.742 | 22.83% | True |
| delivery-10k | 2 | 9642659.082 | 12369800.214 | 22.05% | True |

## Limits of this experiment

- The city and stress cases are generated scenarios with synthetic planar travel. These are not measured road traffic, weather or customer production operations.
- Only selected first customer prefixes execute. Vehicles then hold at explicit stop boundaries; other vehicles remain undispatched. Simultaneous fleet movement and arbitrary interruption during service are outside this replay.
- Full-process latency includes JSON read, residual compilation, solving, internal verification and JSON write. Input serialization and external validation have separate timings in summary.json.
- Cost and distance comparisons require matching coverage and operational obligations. A shorter partial route is not automatically better.
- The reported p95 is the nearest-rank statistic of this small observed sample on this host, not a service-level guarantee or a benchmark against other engines.

Observed latency: `{"includes": "Subprocess startup, JSON input read, residual compilation, solve, internal verification, JSON output write; external validation and caller input serialization reported separately.", "interpretation": "Small observed replay sample on this host, not a production service-level guarantee.", "max_wall_s": 5.63282068099943, "min_wall_s": 0.11708712999825366, "nearest_rank_p95_wall_s": 5.63282068099943, "samples": 16}`
