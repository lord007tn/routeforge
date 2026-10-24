"""Summarise rich-comparison results as Markdown and CSV.

usage: report.py OUT_DIR RESULTS.jsonl [MORE.jsonl ...]
"""
from __future__ import annotations

import csv
import json
import sys
from pathlib import Path

NAMES = {"routeforge": "RouteForge", "ortools": "OR-Tools", "vroom": "VROOM", "pyvrp": "PyVRP"}
ORDER = ["routeforge", "ortools", "vroom", "pyvrp"]
LABELS = {
    "cargo_exposure": "cargo age",
    "cargo_mixing": "incompatible cargo",
    "passenger_mixing": "mixed passengers",
    "ride_time": "ride time",
    "time_window_or_fuel": "windows, fuel or rests",
    "capacity": "capacity",
    "rest_rules": "driving rules",
    "window_or_driver": "windows",
    "return_distance_or_shift": "shift or distance",
    "distance_or_shift": "shift or distance",
    "route_duration": "route duration",
    "reload_trips": "trip limit",
    "reload_capacity": "capacity",
    "capacity_or_mixing": "capacity",
}
SCENARIOS = {
    "city": "the same generated city fleet",
    "regional": "the same generated regional fleet (multi-trip vans, per-vehicle prices, EU driving rules, rest areas)",
}


def main() -> None:
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    rows = [json.loads(line) for p in sys.argv[2:] for line in Path(p).read_text().splitlines() if line.strip()]
    rows.sort(key=lambda r: (r["jobs"], ORDER.index(r["solver"])))
    scenario = rows[0].get("scenario", "city") if rows else "city"
    title = "# Rich-constraint comparison" + ("" if scenario == "city" else f": {scenario}")
    lines = [title, "",
             f"Each solver plans {SCENARIOS[scenario]}. RouteForge models every constraint; the others "
             "receive the subset they express natively (see `benchmarks/rich/compete.py`). Every plan is then "
             "timed under the full constraints by RouteForge's exact scheduler and kernel replay, and replayed "
             "route by route by the independent verifier.", "",
             "* **Claimed**: jobs the solver put on routes.",
             "* **Executable**: jobs on routes that can run with every constraint.",
             "* **After dropping violations**: jobs kept when each broken route greedily drops the jobs that "
             "break it (a lower bound on what the route could serve).", "",
             "* **Cost**: the executable routes priced by the problem's objective at each vehicle's rates, as "
             "RouteForge times them.", "",
             "| Jobs | Budget s | Solver | Claimed | Executable | After dropping violations | Broken routes | Cost | Main causes |",
             "|---|---|---|---|---|---|---|---|---|"]
    for r in rows:
        causes = sorted((r.get("failures") or {}).items(), key=lambda kv: -kv[1])
        cause = ", ".join(f"{LABELS.get(k, k)} {v}" for k, v in causes[:3]) or "–"
        routes = r.get("routes", 0)
        broken = f"{r.get('infeasible_routes', 0)}/{routes}" if routes else "no solution"
        lines.append(f"| {r['jobs']} | {r['budget_s']:.0f} | {NAMES[r['solver']]} | {r.get('assigned_jobs', 0)} | "
                     f"**{r.get('jobs_on_feasible_routes', 0)}** | {r.get('jobs_after_dropping_violations', 0)} | "
                     f"{broken} | {r.get('feasible_cost', 0):,.0f} | {cause} |")
    lines.append("")
    (out / "summary.md").write_text("\n".join(lines))
    with (out / "results.csv").open("w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["jobs", "budget_s", "solver", "claimed", "executable", "after_dropping_violations",
                    "routes", "broken_routes", "executable_km", "executable_cost", "wall_s", "failures"])
        for r in rows:
            w.writerow([r["jobs"], r["budget_s"], r["solver"], r.get("assigned_jobs", 0),
                        r.get("jobs_on_feasible_routes", 0), r.get("jobs_after_dropping_violations", 0),
                        r.get("routes", 0), r.get("infeasible_routes", 0), r.get("feasible_km", 0),
                        r.get("feasible_cost", 0), r.get("wall_s"), json.dumps(r.get("failures") or {})])
    print((out / "summary.md").read_text())


if __name__ == "__main__":
    main()
