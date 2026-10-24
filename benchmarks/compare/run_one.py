"""Run one solver on one instance and print a JSON result line.

usage: run_one.py SOLVER INSTANCE.vrp SECONDS SEED
"""
import json
import sys
from pathlib import Path

from check import check
from instances import read, read_bks
from solvers import run

name, path, seconds, seed = sys.argv[1], Path(sys.argv[2]), float(sys.argv[3]), int(sys.argv[4])
inst = read(path)
try:
    routes, info, wall = run(name, inst, path, seconds, seed)
except Exception as exc:  # report adapter failures as data, never hide them
    routes, info, wall = [], {"error": f"{type(exc).__name__}: {exc}"}, 0.0
result = check(inst, routes)
bks = read_bks(path.with_suffix(".sol"), inst.kind)
print(json.dumps({
    "instance": inst.name, "kind": inst.kind, "customers": inst.n - 1, "solver": name,
    "budget_s": seconds, "seed": seed, "wall_s": round(wall, 3), "feasible": result.feasible,
    "cost": round(result.cost, 3), "routes": result.routes, "bks": bks,
    "gap_pct": round(100 * (result.cost - bks) / bks, 3) if bks and result.feasible else None,
    "errors": result.errors, **{k: v for k, v in info.items() if k != "error"},
    **({"error": info["error"]} if "error" in info else {}),
}))
