# RouteForge against PyVRP, VROOM and OR-Tools

12 December 2026 · local WSL Ubuntu release build · [RouteForge 72a60f1](https://github.com/lord007tn/routeforge/commit/72a60f1c9ff4da7af78420e81ff4315731373a49)

**RouteForge ranked first for distance on this sample. PyVRP was close. VROOM finished fastest overall.** All four served every required stop in the main test. The routing logic in v0.8.0 matches the measured revision. The binary hash in the replay identifies the earlier benchmark build. Each case contributes equally, after averaging two runs. A lower gap means a shorter route set relative to the published best-known solution. The primary objective is total distance. Vehicle count, elapsed time and business cost are separate measures.

## Main result

| Solver | Complete | Mean gap | Deliveries | Pickup and delivery | Reference hits | Total adapter time |
|---|---:|---:|---:|---:|---:|---:|
| RouteForge | 48/48 | 0.271% | 0.518% | 0.023% | 30/48 | 461.0 s |
| PyVRP | 48/48 | 0.392% | 0.734% | 0.051% | 26/48 | 469.7 s |
| VROOM | 48/48 | 7.253% | 13.856% | 0.651% | 16/48 | 332.7 s |
| OR-Tools | 48/48 | 9.434% | 12.275% | 6.592% | 6/48 | 468.4 s |

## Direct matches

A win compares each case's mean gap across two runs. Differences up to 0.005 percentage points count as ties. The distance column averages percentage differences relative to the other solver's distance on each case. Negative values favor RouteForge. The last column gives an exploratory 95% interval for the mean difference in reference gap, in percentage points.

| Opponent | RouteForge wins | Ties | Losses | Mean distance change | Gap difference interval |
|---|---:|---:|---:|---:|---:|
| PyVRP | 8 | 12 | 4 | -0.119% | -0.339 to +0.066 |
| VROOM | 16 | 8 | 0 | -5.435% | -11.501 to -2.962 |
| OR-Tools | 21 | 3 | 0 | -7.618% | -13.534 to -5.456 |

### How robust is the result?

- RouteForge's mean distance was about 0.12% shorter than PyVRP's. The interval includes zero. Calling a universal winner would overstate this result. The cases form a selected sample with two runs per case.
- Removing the largest win, C2_4_1, leaves gaps of 0.282% for RouteForge and 0.326% for PyVRP. The ranking survives dropping any single instance.
- Excluding lr202 and R2_10_1, the two cases used directly for development in the last change, leaves 0.248% for RouteForge and 0.410% for PyVRP. Other cases have appeared in prior validation or historical benchmarking.
- All four losses to PyVRP were on the R2 family. On the 12 pickup-and-delivery cases 11 were ties. The remaining win was lr2_4_1.
- VROOM used about 28% less total adapter time than RouteForge. It often finished early. Its quality was stronger on paired requests than on the delivery cases. OR-Tools used the repository's Python callback adapter. Tuning, a native implementation or different initial solutions could change its results.

### Where the result changes

The two strongest RouteForge results against PyVRP were C2_4_1 and RC1_4_1. Together they explain more than the total lead. Without them, PyVRP would lead by 0.012 percentage points. RouteForge led by 0.184 points in the first pass and 0.060 in the second. In the four R2 cases, the average gap was 0.925% for RouteForge and 0.486% for PyVRP. On R2_10_1 in the separate 100-second check, the gaps were 0.917% and 0.404% respectively. The strongest observed lead is over VROOM and OR-Tools at short budgets. Longer limits can change the size of that advantage considerably.

### What to work on next

Focus the next controlled experiment on R2. Compare how the search opens routes, moves segments between long routes and spends its final improvement budget. Measure distance and vehicle count together. Include the actual fixed costs and fleet limits in a separate operating-cost test before making a dispatch decision. Keep the other problem families as regression controls.

## Longer checks

These single runs use seed 1 where supported and are excluded from the main ranking. The additional time and seed changed together, so these observations cannot isolate a time effect.

| Case | Budget | Solver | Distance | Gap | Vehicles | Elapsed |
|---|---:|---|---:|---:|---:|---:|
| lr202 | 10 s | RouteForge | 1,197.663 | 0.000% | 3 | 9.81 s |
| lr202 | 10 s | PyVRP | 1,197.663 | 0.000% | 3 | 10.01 s |
| lr202 | 10 s | VROOM | 1,224.092 | 2.207% | 4 | 0.50 s |
| lr202 | 10 s | OR-Tools | 1,264.541 | 5.584% | 4 | 10.00 s |
| R2_10_1 | 100 s | PyVRP | 37,030.100 | 0.404% | 34 | 100.31 s |
| R2_10_1 | 100 s | RouteForge | 37,219.100 | 0.917% | 32 | 99.78 s |
| R2_10_1 | 100 s | OR-Tools | 38,916.600 | 5.519% | 37 | 100.06 s |
| R2_10_1 | 100 s | VROOM | 46,237.700 | 25.370% | 23 | 100.44 s |

## Per-case gap and fleet use

The final column shows average active routes for RouteForge and PyVRP. A half route means the two runs used different vehicle counts. [Case averages](cases.csv) include all four fleet counts. [All individual runs](https://github.com/lord007tn/routeforge/releases/download/v0.8.0/runs.csv) include elapsed times, costs, seeds and hashes.

### Deliveries with time windows

| Instance | Seconds | RouteForge | PyVRP | VROOM | OR-Tools | RF / PyVRP vehicles |
|---|---:|---:|---:|---:|---:|---:|
| C101 | 5 | 0.000% | 0.000% | 0.000% | 0.000% | 10 / 10 |
| R101 | 5 | 0.000% | 0.024% | 0.403% | 1.856% | 20 / 20 |
| RC201 | 5 | 0.000% | 0.048% | 4.628% | 2.465% | 9 / 9 |
| R1_2_6 | 10 | 0.523% | 0.767% | 2.315% | 12.753% | 20 / 20 |
| R2_2_6 | 10 | 0.680% | 0.381% | 8.563% | 6.156% | 7 / 7.5 |
| C2_4_1 | 12 | 0.000% | 1.928% | 1.122% | 20.829% | 12 / 13 |
| R1_4_1 | 12 | 0.394% | 1.122% | 6.258% | 7.204% | 41 / 43.5 |
| R2_4_1 | 12 | 0.665% | 0.311% | 32.969% | 5.723% | 19 / 18.5 |
| RC1_4_1 | 12 | 1.365% | 2.634% | 5.895% | 12.936% | 38 / 39 |
| RC2_4_1 | 12 | 0.238% | 0.337% | 20.014% | 7.989% | 16 / 16 |
| R2_8_1 | 20 | 1.310% | 0.844% | 40.623% | 27.730% | 26.5 / 27 |
| R2_10_1 | 30 | 1.045% | 0.408% | 43.475% | 41.661% | 32.5 / 35 |

### Paired pickups and deliveries

| Instance | Seconds | RouteForge | PyVRP | VROOM | OR-Tools | RF / PyVRP vehicles |
|---|---:|---:|---:|---:|---:|---:|
| lr202 | 5 | 0.000% | 0.000% | 2.207% | 10.941% | 3 / 3 |
| lr201 | 5 | 0.000% | 0.000% | 0.000% | 0.914% | 4 / 4 |
| lr203 | 5 | 0.000% | 0.000% | 0.000% | 0.478% | 3 / 3 |
| lrc201 | 5 | 0.000% | 0.000% | 2.326% | 6.011% | 4 / 4 |
| lc101 | 5 | 0.000% | 0.000% | 0.000% | 0.000% | 10 / 10 |
| lr101 | 5 | 0.000% | 0.000% | 0.000% | 0.684% | 19 / 19 |
| lrc102 | 5 | 0.000% | 0.000% | 0.352% | 13.416% | 12 / 12 |
| lrc2_2_1 | 10 | 0.000% | 0.000% | 0.000% | 3.924% | 7 / 7 |
| lr1_2_1 | 10 | 0.000% | 0.000% | 0.000% | 1.586% | 20 / 20 |
| lc1_2_1 | 10 | 0.000% | 0.000% | 0.000% | 0.000% | 20 / 20 |
| lr2_4_1 | 12 | 0.277% | 0.615% | 1.570% | 30.965% | 10 / 10.5 |
| lrc1_4_1 | 12 | 0.000% | 0.000% | 1.354% | 10.185% | 37 / 37 |

## Method and limits

- The [pinned instances](https://github.com/PyVRP/Instances/tree/7474b068a8effa7f39448b241314b615c9271525) cover 12 Solomon or Gehring–Homberger delivery problems and 12 Li–Lim pickup-and-delivery problems, with 100 to 1,000 customer stops. The sample includes two cases used for tuning. The supplied best-known solutions are references, not proofs of optimality. All were checked independently and kept out of search.
- Every solver ran alone on Linux logical CPU 4 on an Intel Core Ultra 9 285HX. Each received nominal search limits of 5, 10, 12, 20 or 30 seconds by size class. These short limits differ from the older 184-case repository study. Results are fresh and should not be combined with historical scores. Runs proceeded in shuffled case order, rotating solver order and reversing it for repeat two.
- [RouteForge's adapters](https://github.com/lord007tn/routeforge/blob/72a60f1c9ff4da7af78420e81ff4315731373a49/benchmarks/compare/solvers.py) used auto mode and one worker, PyVRP 0.14.1 default solve, OR-Tools 9.15.6755 guided local search, and VROOM via pyvroom 1.15.2 at exploration level 5 with one thread. RouteForge and PyVRP used seeds 59 and 103. The other two adapters do not apply the seed and repeated their configuration. The main runs have 468 nominal seconds per solver. Elapsed time measures the adapter call after imports and shared instance parsing, including model conversion and route extraction. It excludes independent replay. It is neither CPU time nor a hard end-to-end deadline.
- The common checker recomputed distances from customer order. It checked all visits, vehicle limits, directed legs, loads, time windows, return deadlines and pickup-before-delivery on the same vehicle. Distance uses truncated tenths for deliveries and rounded thousandths for pairs. Each PyVRP input matrix matched the common reader. Every RouteForge answer also passed its separate CLI validator. A second local replay independently recomputed all 200 results from saved sequences. A reference hit means a gap no larger than 0.005%.
- The intervals use 10,000 paired bootstrap resamples of whole instances within the two problem families. They measure sensitivity to case mix in this sample. Two repetitions give limited evidence on runtime variation. These classic tests do not compare live replanning, real road networks, driver rules, transfers, operating costs or production concurrency.

## Replay the results

Download [replay.zip](https://github.com/lord007tn/routeforge/releases/download/v0.8.0/replay.zip)
and [SHA256SUMS](https://github.com/lord007tn/routeforge/releases/download/v0.8.0/SHA256SUMS)
into an empty directory. Recheck the saved routes with Python 3.12 or newer.
The audit runs offline with the standard library. Keep Python assertions enabled.

```sh
grep '  replay.zip$' SHA256SUMS | sha256sum -c -
python3 -m zipfile -e replay.zip replay
cd replay
python3 audit.py
python3 score.py
```

Expect 192 main and eight longer runs to pass. See the archive README for
a fresh timed experiment, the input manifest for original URLs and digests,
and `versions.json` for the exact binary and adapter identities. New timed
runs can follow different search paths. The [older 184-case study](../0.5.0/classic/summary.md)
used different budgets and an earlier engine.
