# Rich-constraint comparison, 24 October 2026

[`summary.md`](summary.md) and [`results.csv`](results.csv) come from
[`benchmarks/rich`](../../../../benchmarks/rich/README.md): generated problems with
250, 500, 1,000 and 2,000 jobs (seed 1), budgets of 30, 30, 50 and 100 s, one
pinned CPU per size, solvers in sequence. Solver versions: OR-Tools 9.15.6755,
PyVRP 0.14.1, pyvroom 1.15.2. RouteForge: this branch with driving and rest rules
(commit `5e8c52a`). Plans were scored with the two-timer `score_plan` built
from the same tree.

OR-Tools found no first solution for 2,000 jobs within 100 s. Every RouteForge
plan also passed `routeforge validate` as a whole.
