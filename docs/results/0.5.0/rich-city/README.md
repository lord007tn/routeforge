# Rich-constraint comparison, city scenario, RouteForge 0.5.0

[`summary.md`](summary.md) and [`results.csv`](results.csv) come from
[`benchmarks/rich`](../../../../benchmarks/rich/README.md) on the same generated
problems as the [0.4.0 comparison](../../2026-10-24/rich/README.md) (250, 500,
1,000 and 2,000 jobs, seed 1; budgets 30, 30, 50 and 100 s; one pinned CPU per
size). The OR-Tools 9.15.6755, VROOM 1.15.2 and PyVRP 0.14.1 plans are the 0.4.0
ones, rescored with the 0.5.0 scorer (sha256 `782e42347ce738f3fd5b9c606a60076889f4b995f96d3b13cb54896d4fa0dbc4`);
their numbers are unchanged. RouteForge 0.5.0 (sha256
`40b86040bc4c6b474990d334edc7b5230b31700dc63ee65fc4fcaca8c45ca2c2`) searched
for the whole budget: the 0.4.0 runs had stopped at the default 2,000
iterations, after 10–51 s. Every RouteForge plan also passed `routeforge
validate` as a whole.
