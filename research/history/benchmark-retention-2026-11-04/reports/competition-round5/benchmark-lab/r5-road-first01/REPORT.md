# r5-road-first01: fixed road development cohort

| Case | Candidate | Fresh release | Fresh PyVRP | vs PyVRP |
|---|---:|---:|---:|---:|
| cvrp-loggi-400 | 3,391,290 | 3,385,850 | 3,389,540 | +0.0516% |
| holdout-loggi-600 | 1,137,260 | 1,140,650 | 1,136,550 | +0.0625% |
| cvrp-loggi-1000 | 2,900,580 | 2,902,450 | 2,900,810 | -0.0079% |

Complete rankable three-case cohort and specialized road-phase audit: True.

Every loss/failure is retained in COMPARISON.json and raw suite receipts. Aggregate cost is published only by the unchanged common rankable/matched_pair/full-cohort gates.

One actualCPU8;30s nominal;40s external wall/CPU;8GiB. Outer driverCPU21. Original Loggi matrices are symmetric. PyVRP receives preserved source geometry hints while Rust uses the same original matrix. Setup and serialization are included in actual process wall/CPU, not a hard30s whole-CLI guarantee. Agent quiet scheduling is recorded externally by the root; physical host isolation is not claimed.

Frozen solver/decomposition and reconstructed frozen main preserve constructor, seed and internal clock paths; native Config has one declared policy addition. This is development evidence, not confirmation or proof of general superiority.

Candidate SHA256: `da17880a9fe2a15becfc8da75e03587b862e3ce74579dc82fe42ec395808d4cd`. See PLAN.json for all input, wheel, interpreter, source, QA and resource identities.
