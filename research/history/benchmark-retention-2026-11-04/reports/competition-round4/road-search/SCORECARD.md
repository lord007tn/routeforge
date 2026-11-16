# Frozen E road-CVRP scorecard

| Case | Seeds | Previous release | E | PyVRP | E vs PyVRP | E wins |
|---|---|---:|---:|---:|---:|---:|
| cvrp-loggi-1000 | 42,43,44 | 2,974,303.33 | 2,902,070.00 | 2,906,470.00 | -0.1514% | 2/3 |
| cvrp-loggi-400 | 42,43,44 | 3,439,020.00 | 3,389,323.33 | 3,391,126.67 | -0.0532% | 2/3 |
| holdout-loggi-600 | 42,43,44 | 1,152,446.67 | 1,138,570.00 | 1,137,253.33 | +0.1158% | 1/3 |

Nominal search 30 seconds; one CPU 8; 40-second wall/CPU guard; 8 GiB memory cap. Every ranked result independently replays original costs and clocks. Source model and configured input hashes, resources, failed adapter invocations and variants are retained in `scorecard.json`. Native search timings include different setup costs; these are not hard 30-second end-to-end latency guarantees.

E was selected on the 1,000-stop seed 42 before its untuned seeds 43/44 and its 400/600-case results were evaluated. Case 400 and case 600 were predeclared before implementation, but earlier B results on them were already visible before E was finalized: these are validation cases, not blind algorithm-development holdouts. No per-seed best-of-variants selection is used. Three seeds do not establish statistical superiority or universal state of the art.
