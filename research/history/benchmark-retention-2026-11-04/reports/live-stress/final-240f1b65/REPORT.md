# Dynamic replay measurements

Selected vehicles execute first customer prefix then hold; all others remain undispatched. Synthetic inputs and events; no arbitrary mid-service or mid-arc preemption.

Engine SHA256: `240f1b65c8dd1eed3baa1dd9add6fa63612078f38ecc5d5431d086a74fbebe7e`. CPU affinity: `16-19`.
Initial solver budget 30000 ms; each replan budget 5000 ms.

Every successful row has a separately executed `validate-replan` command. Warm and cold use identical observed state and constraints; only the previous-plan hint differs.

| Case | Wave | Mode | Served / remaining | Required served | Dispatchable | Solver ms | Full process seconds | Peak MiB | Independent replay |
|---|---:|---|---:|---:|---|---:|---:|---:|---|
| smoke | 1 | warm | 2/2 | 2/2 | True | 2 | 0.037 | 4.1 | True |
| smoke | 1 | cold | 2/2 | 2/2 | True | 2 | 0.037 | 4.5 | True |
| smoke | 2 | warm | 2/2 | 2/2 | True | 2 | 0.037 | 4.5 | True |
| smoke | 2 | cold | 2/2 | 2/2 | True | 3 | 0.037 | 4.3 | True |
| bus-5k | 1 | warm | 2502/2507 | 22/22 | True | 5032 | 5.384 | 95.5 | True |
| bus-5k | 1 | cold | 2502/2507 | 22/22 | True | 5036 | 5.384 | 88.5 | True |
| bus-5k | 2 | warm | 2502/2514 | 22/22 | True | 5029 | 5.382 | 95.2 | True |
| bus-5k | 2 | cold | 2502/2514 | 22/22 | True | 5031 | 5.332 | 88.5 | True |
| bus-10k | 1 | warm | 5002/5007 | 18/18 | True | 4922 | 5.482 | 143.8 | True |
| bus-10k | 1 | cold | 5002/5007 | 18/18 | True | 4948 | 5.382 | 120.7 | True |
| bus-10k | 2 | warm | 5002/5014 | 18/18 | True | 4897 | 5.382 | 143.3 | True |
| bus-10k | 2 | cold | 5002/5014 | 18/18 | True | 4977 | 5.386 | 120.6 | True |
| delivery-10k | 1 | warm | 9993/9995 | 108/108 | True | 4942 | 5.283 | 178.5 | True |
| delivery-10k | 1 | cold | 9993/9995 | 108/108 | True | 4964 | 5.284 | 152.5 | True |
| delivery-10k | 2 | warm | 9998/10002 | 108/108 | True | 4937 | 5.283 | 177.7 | True |
| delivery-10k | 2 | cold | 8635/10002 | 108/108 | True | 4962 | 5.284 | 144.5 | True |

## Warm versus cold objective

This comparison is valid only where unassigned priority/count and required obligations match. It measures the benefit of retaining an incumbent, not superiority over a different engine.

| Case | Wave | Warm objective | Cold objective | Warm reduction | Same residual constraints |
|---|---:|---:|---:|---:|---|
| smoke | 1 | 14000.000 | 14000.000 | 0.00% | True |
| smoke | 2 | 14000.000 | 14000.000 | 0.00% | True |
| bus-5k | 1 | 20587.818 | 23102.277 | 10.88% | True |
| bus-5k | 2 | 20593.667 | 22750.278 | 9.48% | True |
| bus-10k | 1 | 44095.138 | 47079.388 | 6.34% | True |
| bus-10k | 2 | 44135.205 | 47328.456 | 6.75% | True |
| delivery-10k | 1 | 9841073.806 | 12294287.901 | 19.95% | True |
| delivery-10k | 2 | 9989392.917 | 10354231.805 | not comparable | True |

## Limits of this experiment

- The city and stress cases are generated scenarios with synthetic planar travel. These are not measured road traffic, weather or customer production operations.
- Only selected first customer prefixes execute. Vehicles then hold at explicit stop boundaries; other vehicles remain undispatched. Simultaneous fleet movement and arbitrary interruption during service are outside this replay.
- Full-process latency includes JSON read, residual compilation, solving, internal verification and JSON write. Input serialization and external validation have separate timings in summary.json.
- Cost and distance comparisons require matching coverage and operational obligations. A shorter partial route is not automatically better.
- The reported p95 is the nearest-rank statistic of this small observed sample on this host, not a service-level guarantee or a benchmark against other engines.

Observed latency: `{"includes": "Request read, residual compilation, solving, internal verification, output write; external verification reported separately.", "interpretation": "Small archived-event replay sample, not a production SLO.", "max_wall_s": 5.481852440992952, "min_wall_s": 0.03655376900860574, "nearest_rank_p95_wall_s": 5.481852440992952, "samples": 16}`

Archived predecessor hints and initial-solve metrics came from engine `c9e06a0e4e0e78b63f67fc38c6a2a353c0e9b2fae435e717a0be3462fcc69802`. Raw requests were replayed byte-for-byte; newly produced results use the engine SHA above.
