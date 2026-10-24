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
`40b86040bc4c6b474990d334edc7b5230b31700dc63ee65fc4fcaca8c45ca2c2`, scorer
`782e42347ce738f3fd5b9c606a60076889f4b995f96d3b13cb54896d4fa0dbc4`; every
RouteForge plan also passed `routeforge validate` as a whole.

Without reloads, OR-Tools and VROOM fill each van once, so they plan fewer jobs;
the jobs they do plan mostly run. PyVRP plans nearly everything; its broken
routes miss windows once breaks are taken.
