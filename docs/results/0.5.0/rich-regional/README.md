# Rich-constraint comparison, regional scenario, RouteForge 0.5.0

[`summary.md`](summary.md) and [`results.csv`](results.csv) come from
[`benchmarks/rich`](../../../../benchmarks/rich/README.md) with
`--scenario regional` (250, 500 and 1,000 jobs, seed 1; budgets 30, 30 and 50 s;
one pinned CPU per size, solvers in sequence): multi-trip vans, per-vehicle
prices, EU driving rules with split breaks, extended days and part of the week
already driven, and nine truck parks as rest areas.

OR-Tools 9.15.6755, VROOM 1.15.2 and PyVRP 0.14.1 received each vehicle's
prices; PyVRP also received the reloads, which the other two cannot model. None
of them models the driving rules or rest areas. PyVRP's and RouteForge's
multi-trip plans were timed at their own reload points. RouteForge 0.5.0 sha256
`7b7e3945c19c500b10703420a0c044de4e0db04736fc367c84eec429a2e226f2`, scorer
`e69559e16ec8627303ebf856946a6e2ed79380fbb552612a1a012b9ea8933d43`; every
RouteForge plan also passed `routeforge validate` as a whole.

Without reloads, OR-Tools and VROOM fill each van once, so they plan fewer jobs;
the jobs they do plan mostly run. PyVRP plans reloads and prices: it serves every
job at 250 and 500 jobs, as RouteForge does, and 975 of 1,000 (one route breaks
the driving rules). The cost column prices every solver's executable routes with
the same RouteForge timing: at equal coverage RouteForge's plans cost 4.3% (250
jobs) and 9.8% (500 jobs) less than PyVRP's. The other adapters price arcs only,
so their plans do not see waiting time.

A first run had given PyVRP its reloads without their 20 min loading time, and
its plans then missed windows under the real loading time; the adapter now
declares a reload depot with that loading time, and PyVRP's plans were re-run.
