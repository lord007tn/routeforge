# Rich-constraint comparison

Each solver plans the same generated city fleet. RouteForge models every constraint; the others receive the subset they express natively (see `benchmarks/rich/compete.py`). Every plan is then timed under the full constraints by RouteForge's exact scheduler and kernel replay, and replayed route by route by the independent verifier.

* **Claimed**: jobs the solver put on routes.
* **Executable**: jobs on routes that can run with every constraint.
* **After dropping violations**: jobs kept when each broken route greedily drops the jobs that break it (a lower bound on what the route could serve).

* **Cost**: the executable routes priced by the problem's objective at each vehicle's rates, as RouteForge times them.

| Jobs | Budget s | Solver | Claimed | Executable | After dropping violations | Broken routes | Cost | Main causes |
|---|---|---|---|---|---|---|---|---|
| 250 | 30 | RouteForge | 216 | **216** | 216 | 0/17 | 1,518 | – |
| 250 | 30 | OR-Tools | 247 | **110** | 192 | 8/18 | 285 | windows, fuel or rests 3, cargo age 2, mixed passengers 2 |
| 250 | 30 | VROOM | 249 | **118** | 198 | 7/19 | 325 | cargo age 2, mixed passengers 2, windows, fuel or rests 2 |
| 250 | 30 | PyVRP | 243 | **74** | 176 | 10/18 | 238 | windows, fuel or rests 4, cargo age 2, mixed passengers 2 |
| 500 | 30 | RouteForge | 441 | **441** | 441 | 0/35 | 2,870 | – |
| 500 | 30 | OR-Tools | 494 | **239** | 380 | 14/33 | 808 | cargo age 5, mixed passengers 4, ride time 4 |
| 500 | 30 | VROOM | 500 | **204** | 362 | 16/33 | 393 | cargo age 5, mixed passengers 4, incompatible cargo 3 |
| 500 | 30 | PyVRP | 479 | **163** | 356 | 18/34 | 371 | mixed passengers 4, ride time 4, windows, fuel or rests 4 |
| 1000 | 50 | RouteForge | 935 | **935** | 935 | 0/70 | 6,735 | – |
| 1000 | 50 | OR-Tools | 1000 | **504** | 752 | 26/65 | 1,321 | mixed passengers 9, cargo age 8, windows, fuel or rests 5 |
| 1000 | 50 | VROOM | 996 | **461** | 744 | 29/66 | 907 | mixed passengers 9, incompatible cargo 7, cargo age 6 |
| 1000 | 50 | PyVRP | 965 | **305** | 715 | 40/67 | 719 | cargo age 9, mixed passengers 9, windows, fuel or rests 9 |
| 2000 | 100 | RouteForge | 1907 | **1907** | 1907 | 0/143 | 13,278 | – |
| 2000 | 100 | OR-Tools | 0 | **0** | 0 | no solution | 0 | – |
| 2000 | 100 | VROOM | 1972 | **889** | 1492 | 58/126 | 1,663 | cargo age 22, mixed passengers 14, ride time 8 |
| 2000 | 100 | PyVRP | 1906 | **670** | 1417 | 76/134 | 1,182 | incompatible cargo 18, mixed passengers 18, cargo age 15 |
