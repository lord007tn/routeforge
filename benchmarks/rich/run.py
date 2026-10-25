"""Rich-constraint comparison: RouteForge on the full problem, others on their subset.

usage: run.py OUT_DIR JOBS [JOBS ...] [--seconds S] [--seed N] [--cpu C]
              [--solvers routeforge,ortools,vroom,pyvrp] [--rescore]
              [--scenario city|regional]

--rescore keeps existing plans and only scores them again (for example with a
newer scorer), rewriting OUT_DIR/results.jsonl.

Environment: ROUTEFORGE_BIN (the CLI) and SCORE_BIN (the `score_plan` example,
`cargo build --release --example score_plan`).

For each size: generate the problem, solve it, write each solver's stop
sequences, and score every plan with `score_plan` under the full problem: a
route counts only if RouteForge's exact scheduler can time it with every
constraint and the independent verifier accepts it. Results are appended to
OUT_DIR/results.jsonl.
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent


def reloads_of(route: dict) -> dict:
    """A RouteForge route's reload points as stop indices, for the scorer."""
    out, stops = [], 0
    for v in route["visits"]:
        if v["kind"] == "activity":
            stops += 1
        elif v["kind"] == "reload":
            out.append(stops)
    return {"reload_before": out} if out else {}


def sh(cmd: list[str], env: dict | None = None, timeout: float | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, capture_output=True, text=True, env=env, timeout=timeout)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("out", type=Path)
    ap.add_argument("sizes", type=int, nargs="+")
    ap.add_argument("--seconds", type=float, default=60)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--cpu", default="2")
    ap.add_argument("--solvers", default="routeforge,ortools,vroom,pyvrp")
    ap.add_argument("--rescore", action="store_true")
    ap.add_argument("--scenario", default="city", choices=["city", "regional"])
    args = ap.parse_args()
    previous = {}
    if args.rescore:
        old = args.out / "results.jsonl"
        if old.exists():
            for line in old.read_text().splitlines():
                r = json.loads(line)
                previous[(r["solver"], r["jobs"], r["seed"])] = r
            old.unlink()
    args.out.mkdir(parents=True, exist_ok=True)
    rf, score = os.environ["ROUTEFORGE_BIN"], os.environ["SCORE_BIN"]
    pin = ["taskset", "-c", args.cpu]
    for n in args.sizes:
        problem = args.out / f"problem-{n}-{args.seed}.json"
        if not problem.exists():
            print(sh([sys.executable, str(HERE / "generate.py"), str(n), str(args.seed), str(problem),
                      args.scenario]).stdout.strip())
            p = json.loads(problem.read_text())
            # RouteForge searches until the budget, as the other solvers do: an
            # iteration cap far beyond what the budget allows.
            p["config"]["time_limit_ms"] = int(args.seconds * 1000)
            p["config"]["max_iterations"] = 100_000_000
            problem.write_text(json.dumps(p))
        for solver in args.solvers.split(","):
            plan = args.out / f"plan-{solver}-{n}-{args.seed}.json"
            meta = args.out / f"meta-{solver}-{n}-{args.seed}.json"
            started = time.perf_counter()
            extra = {}
            if args.rescore and plan.exists():
                if meta.exists():
                    saved = json.loads(meta.read_text())
                else:  # plans from before meta files: take the earlier record
                    r = previous.get((solver, n, args.seed), {})
                    saved = {"wall_s": r.get("wall_s", 0.0),
                             "extra": {k: r[k] for k in ("verifier", "error") if k in r}}
                wall, extra = saved["wall_s"], saved["extra"]
            elif solver == "routeforge":
                solution = args.out / f"solution-{n}-{args.seed}.json"
                env = dict(os.environ, ROUTEFORGE_KERNEL="auto", RAYON_NUM_THREADS="1")
                r = sh(pin + [rf, "solve", str(problem), str(solution)], env=env)
                wall = time.perf_counter() - started
                if not solution.exists():
                    extra["error"] = r.stderr[-300:]
                    plan.write_text(json.dumps({"routes": []}))
                else:
                    s = json.loads(solution.read_text())
                    plan.write_text(json.dumps({"routes": [{"vehicle_id": x["vehicle_id"], "stops": x["stops"],
                                                            **reloads_of(x)} for x in s["routes"]]}))
                    v = sh([rf, "validate", str(problem), str(solution)])
                    extra["verifier"] = "valid" if v.returncode == 0 else v.stdout[-200:] + v.stderr[-200:]
            else:
                r = sh(pin + [sys.executable, str(HERE / "compete.py"), solver, str(problem), str(args.seconds),
                              str(plan)], timeout=4 * args.seconds + 300)
                wall = time.perf_counter() - started
                if r.returncode != 0 or not plan.exists():
                    extra["error"] = r.stderr[-300:]
                    plan.write_text(json.dumps({"routes": []}))
            meta.write_text(json.dumps({"wall_s": round(wall, 1), "extra": extra}))
            scored = sh([score, str(problem), str(plan)])
            try:
                result = json.loads(scored.stdout)
            except json.JSONDecodeError:
                result = {"error": scored.stderr[-300:]}
            result.pop("per_route", None)
            record = {"solver": solver, "scenario": args.scenario, "jobs": n, "seed": args.seed,
                      "budget_s": args.seconds,
                      "wall_s": round(wall, 1), **result, **extra}
            with (args.out / "results.jsonl").open("a") as f:
                f.write(json.dumps(record) + "\n")
            print(f"{n} {solver}: assigned {result.get('assigned_jobs')} feasible-route jobs "
                  f"{result.get('jobs_on_feasible_routes')} infeasible routes {result.get('infeasible_routes')}/"
                  f"{result.get('routes')} failures {result.get('failures')} {extra.get('verifier', extra.get('error', ''))}",
                  flush=True)


if __name__ == "__main__":
    main()
