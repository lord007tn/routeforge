# Rich-constraint comparison: regional

Each solver plans the same generated regional fleet (multi-trip vans, per-vehicle prices, EU driving rules, rest areas). RouteForge models every constraint; the others receive the subset they express natively (see `benchmarks/rich/compete.py`). Every plan is then timed under the full constraints by RouteForge's exact scheduler and kernel replay, and replayed route by route by the independent verifier.

* **Claimed**: jobs the solver put on routes.
* **Executable**: jobs on routes that can run with every constraint.
* **After dropping violations**: jobs kept when each broken route greedily drops the jobs that break it (a lower bound on what the route could serve).

* **Cost**: the executable routes priced by the problem's objective at each vehicle's rates, as RouteForge times them.

| Jobs | Budget s | Solver | Claimed | Executable | After dropping violations | Broken routes | Cost | Main causes |
|---|---|---|---|---|---|---|---|---|
| 250 | 30 | RouteForge | 250 | **250** | 250 | 0/19 | 8,560 | – |
| 250 | 30 | OR-Tools | 202 | **185** | 197 | 1/21 | 7,375 | driving rules 1 |
| 250 | 30 | VROOM | 204 | **204** | 204 | 0/21 | 7,511 | – |
| 250 | 30 | PyVRP | 250 | **250** | 250 | 0/20 | 8,946 | – |
| 500 | 30 | RouteForge | 500 | **500** | 500 | 0/38 | 15,392 | – |
| 500 | 30 | OR-Tools | 394 | **339** | 375 | 4/42 | 12,005 | driving rules 3, windows 1 |
| 500 | 30 | VROOM | 409 | **409** | 409 | 0/42 | 12,980 | – |
| 500 | 30 | PyVRP | 500 | **500** | 500 | 0/42 | 17,068 | – |
| 1000 | 50 | RouteForge | 1000 | **1000** | 1000 | 0/76 | 28,789 | – |
| 1000 | 50 | OR-Tools | 750 | **750** | 750 | 0/83 | 20,686 | – |
| 1000 | 50 | VROOM | 783 | **783** | 783 | 0/83 | 27,703 | – |
| 1000 | 50 | PyVRP | 985 | **975** | 981 | 1/83 | 31,008 | driving rules 1 |
