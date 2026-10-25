# Rich-constraint comparison, city scenario, RouteForge 0.5.0

[`summary.md`](summary.md) and [`results.csv`](results.csv) come from
[`benchmarks/rich`](../../../../benchmarks/rich/README.md) on the same generated
problems as the [0.4.0 comparison](../../2026-10-24/rich/README.md) (250, 500,
1,000 and 2,000 jobs, seed 1; budgets 30, 30, 50 and 100 s; one pinned CPU per
size). The OR-Tools 9.15.6755, VROOM 1.15.2 and PyVRP 0.14.1 plans are the 0.4.0
ones, rescored with the 0.5.0 scorer (sha256 `e69559e16ec8627303ebf856946a6e2ed79380fbb552612a1a012b9ea8933d43`);
their numbers are unchanged. RouteForge 0.5.0 (sha256
`7b7e3945c19c500b10703420a0c044de4e0db04736fc367c84eec429a2e226f2`) searched
for the whole budget: the 0.4.0 runs had stopped at the default 2,000
iterations, after 10–51 s. Every RouteForge plan also passed `routeforge
validate` as a whole.
