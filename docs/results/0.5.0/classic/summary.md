# Classic benchmark comparison

Seeds: 1. Instances: 184. Gap: percent above the best-known solution (BKS), feasible runs only. At BKS: gap at most 0.005%.

| Set | n | RouteForge solved | RouteForge mean gap | RouteForge at BKS | PyVRP solved | PyVRP mean gap | PyVRP at BKS | OR-Tools solved | OR-Tools mean gap | OR-Tools at BKS | VROOM solved | VROOM mean gap | VROOM at BKS |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| pdptw100 | 56 | 56/56 | 0.10 | 53 | 56/56 | 0.01 | 54 | 56/56 | 4.83 | 18 | 56/56 | 1.25 | 32 |
| pdptw200 | 12 | 12/12 | 0.02 | 11 | 12/12 | 0.00 | 12 | 12/12 | 6.21 | 4 | 12/12 | 0.36 | 8 |
| pdptw400 | 6 | 6/6 | 0.08 | 5 | 6/6 | 0.06 | 5 | 6/6 | 8.38 | 2 | 6/6 | 0.95 | 2 |
| pdptw600 | 6 | 6/6 | 0.00 | 6 | 6/6 | 0.18 | 2 | 6/6 | 9.27 | 0 | 6/6 | 1.51 | 2 |
| pdptw800 | 6 | 6/6 | 0.07 | 4 | 6/6 | 0.32 | 2 | 6/6 | 22.05 | 1 | 6/6 | 2.88 | 2 |
| pdptw1000 | 6 | 6/6 | 0.02 | 4 | 6/6 | 0.20 | 3 | 6/6 | 28.23 | 1 | 6/6 | 4.94 | 2 |
| vrptw100 | 56 | 56/56 | 0.16 | 36 | 56/56 | 0.17 | 35 | 56/56 | 3.69 | 11 | 56/56 | 1.61 | 18 |
| vrptw200 | 12 | 12/12 | 0.33 | 4 | 12/12 | 0.21 | 5 | 12/12 | 4.88 | 1 | 12/12 | 2.56 | 3 |
| vrptw400 | 6 | 6/6 | 0.51 | 2 | 6/6 | 0.36 | 2 | 6/6 | 6.14 | 1 | 6/6 | 4.65 | 1 |
| vrptw600 | 6 | 6/6 | 0.63 | 2 | 6/6 | 0.83 | 1 | 6/6 | 7.47 | 0 | 6/6 | 6.55 | 1 |
| vrptw800 | 6 | 6/6 | 1.05 | 1 | 6/6 | 0.67 | 1 | 6/6 | 7.73 | 0 | 6/6 | 8.22 | 1 |
| vrptw1000 | 6 | 6/6 | 1.33 | 2 | 6/6 | 0.76 | 2 | 6/6 | 8.65 | 0 | 6/6 | 9.11 | 1 |
| **all** | 184 | **184/184** | **0.22** | **130** | **184/184** | **0.18** | **124** | **184/184** | **6.51** | **39** | **184/184** | **2.33** | **73** |

## RouteForge head to head

Per instance and seed: RouteForge cost lower (win), equal within 0.005% (tie), or higher (loss). An unsolved run loses to a solved one; two unsolved runs tie.

| Opponent | Set | Wins | Ties | Losses |
|---|---|---|---|---|
| PyVRP | pdptw100 | 1 | 53 | 2 |
| PyVRP | pdptw200 | 0 | 11 | 1 |
| PyVRP | pdptw400 | 0 | 5 | 1 |
| PyVRP | pdptw600 | 4 | 2 | 0 |
| PyVRP | pdptw800 | 4 | 2 | 0 |
| PyVRP | pdptw1000 | 2 | 3 | 1 |
| PyVRP | vrptw100 | 11 | 34 | 11 |
| PyVRP | vrptw200 | 4 | 3 | 5 |
| PyVRP | vrptw400 | 1 | 2 | 3 |
| PyVRP | vrptw600 | 3 | 1 | 2 |
| PyVRP | vrptw800 | 2 | 1 | 3 |
| PyVRP | vrptw1000 | 1 | 2 | 3 |
| PyVRP | **all** | 33 | 119 | 32 |
| OR-Tools | pdptw100 | 38 | 18 | 0 |
| OR-Tools | pdptw200 | 8 | 4 | 0 |
| OR-Tools | pdptw400 | 4 | 2 | 0 |
| OR-Tools | pdptw600 | 6 | 0 | 0 |
| OR-Tools | pdptw800 | 5 | 1 | 0 |
| OR-Tools | pdptw1000 | 5 | 1 | 0 |
| OR-Tools | vrptw100 | 45 | 11 | 0 |
| OR-Tools | vrptw200 | 11 | 1 | 0 |
| OR-Tools | vrptw400 | 5 | 1 | 0 |
| OR-Tools | vrptw600 | 6 | 0 | 0 |
| OR-Tools | vrptw800 | 6 | 0 | 0 |
| OR-Tools | vrptw1000 | 6 | 0 | 0 |
| OR-Tools | **all** | 145 | 39 | 0 |
| VROOM | pdptw100 | 23 | 32 | 1 |
| VROOM | pdptw200 | 4 | 8 | 0 |
| VROOM | pdptw400 | 4 | 2 | 0 |
| VROOM | pdptw600 | 4 | 2 | 0 |
| VROOM | pdptw800 | 4 | 2 | 0 |
| VROOM | pdptw1000 | 4 | 2 | 0 |
| VROOM | vrptw100 | 37 | 17 | 2 |
| VROOM | vrptw200 | 9 | 3 | 0 |
| VROOM | vrptw400 | 5 | 1 | 0 |
| VROOM | vrptw600 | 5 | 1 | 0 |
| VROOM | vrptw800 | 5 | 1 | 0 |
| VROOM | vrptw1000 | 5 | 1 | 0 |
| VROOM | **all** | 109 | 72 | 3 |

## Wall time

Mean wall seconds per run (budget: max(10, customers/10) s).

| Set | budget s | RouteForge | PyVRP | OR-Tools | VROOM |
|---|---|---|---|---|---|
| pdptw100 | 10 | 9.8 | 10.1 | 10.1 | 0.5 |
| pdptw200 | 20 | 20.1 | 20.6 | 20.6 | 1.7 |
| pdptw400 | 40 | 40.2 | 40.8 | 40.7 | 7.7 |
| pdptw600 | 60 | 60.9 | 61.5 | 61.4 | 25.1 |
| pdptw800 | 80 | 81.8 | 82.4 | 82.3 | 55.2 |
| pdptw1000 | 100 | 102.5 | 103.2 | 103.0 | 88.9 |
| vrptw100 | 10 | 9.8 | 10.1 | 10.1 | 2.4 |
| vrptw200 | 20 | 19.6 | 20.1 | 20.1 | 7.0 |
| vrptw400 | 40 | 39.5 | 40.2 | 40.1 | 29.0 |
| vrptw600 | 60 | 59.6 | 60.1 | 60.1 | 53.4 |
| vrptw800 | 80 | 79.7 | 80.2 | 80.2 | 76.8 |
| vrptw1000 | 100 | 99.7 | 100.3 | 100.1 | 101.5 |
