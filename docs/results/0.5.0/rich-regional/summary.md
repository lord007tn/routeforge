# Rich-constraint comparison: regional

Each solver plans the same generated regional fleet (multi-trip vans, per-vehicle prices, EU driving rules, rest areas). RouteForge models every constraint; the others receive the subset they express natively (see `benchmarks/rich/compete.py`). Every plan is then timed under the full constraints by RouteForge's exact scheduler and kernel replay, and replayed route by route by the independent verifier.

* **Claimed**: jobs the solver put on routes.
* **Executable**: jobs on routes that can run with every constraint.
* **After dropping violations**: jobs kept when each broken route greedily drops the jobs that break it (a lower bound on what the route could serve).

| Jobs | Budget s | Solver | Claimed | Executable | After dropping violations | Broken routes | Main causes |
|---|---|---|---|---|---|---|---|
| 250 | 30 | RouteForge | 250 | **250** | 250 | 0/19 | – |
| 250 | 30 | OR-Tools | 202 | **185** | 197 | 1/21 | driving rules 1 |
| 250 | 30 | VROOM | 204 | **204** | 204 | 0/21 | – |
| 250 | 30 | PyVRP | 250 | **186** | 242 | 5/20 | windows 5 |
| 500 | 30 | RouteForge | 500 | **500** | 500 | 0/38 | – |
| 500 | 30 | OR-Tools | 394 | **339** | 375 | 4/42 | driving rules 3, windows 1 |
| 500 | 30 | VROOM | 409 | **409** | 409 | 0/42 | – |
| 500 | 30 | PyVRP | 500 | **486** | 499 | 1/42 | windows 1 |
| 1000 | 50 | RouteForge | 1000 | **1000** | 1000 | 0/75 | – |
| 1000 | 50 | OR-Tools | 750 | **750** | 750 | 0/83 | – |
| 1000 | 50 | VROOM | 783 | **783** | 783 | 0/83 | – |
| 1000 | 50 | PyVRP | 986 | **856** | 968 | 11/83 | windows 10, driving rules 1 |
