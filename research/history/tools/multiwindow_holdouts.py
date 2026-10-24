#!/usr/bin/env python3
"""Declare three synthetic small-fleet MTW profiles before measured evaluation.

These are validation/performance holdouts, not real road or customer datasets.
No witness or competitor route is supplied to the solver.
"""
import json
import math
from pathlib import Path
import random
import sys

LAB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(LAB / "benchmarks"))
from common import sha, write


def main():
    root = LAB / "results/competition-round3/root-pool/declared-holdouts"
    root.mkdir(parents=True, exist_ok=False)
    cases = []
    for seed in [101, 211, 307]:
        rng = random.Random(seed)
        points = [[rng.randrange(100), rng.randrange(100)] for _ in range(23)]
        distances = [[0 if a == b else max(1, round(math.dist(x, y)))
                      for b, y in enumerate(points)] for a, x in enumerate(points)]
        durations = [[d / 10 for d in row] for row in distances]
        p = {"locations": [f"l{i}" for i in range(23)], "resources": ["units"],
             "travel": {"kind": "matrix", "distances_m": distances, "durations_s": durations},
             "vehicles": [{"id": f"v{v}", "start": v, "end": v, "capacity": [7],
                           "fixed_start": True, "shift": {"start_s": 0, "end_s": 300}}
                          for v in range(3)],
             "jobs": [{"id": f"j{j}", "initial_load": [1], "activities": [{"id": "drop",
                       "kind": "delivery", "load_change": [-1], "places": [{"location": j+3,
                       "service_s": 2, "windows": [{"start_s": rng.randrange(25), "end_s": 80},
                                                     {"start_s": 140, "end_s": 280}]}]}]}
                      for j in range(20)],
             "objective": {"per_distance_m": 1, "per_duration_s": 0, "per_fuel_l": 0, "per_vehicle": 0},
             "provenance": {"matrix_source": f"Synthetic seeded planar matrix {seed}; two disjoint service windows; three distinct depots; not road observations"},
             "config": {"parallelism": 1, "time_limit_ms": 5000, "seed": 42}}
        path = root / f"synthetic-mtw-{seed}-input.json"
        write(path, p)
        cases.append({"id": f"synthetic-mtw-{seed}", "path": str(path.relative_to(LAB)),
                      "sha256": sha(path), "jobs": 20, "available_vehicles": 3,
                      "source_kind": "declared-synthetic-holdout", "generator_seed": seed})
    write(root / "catalog.json", {"cases": cases, "note": "All three fixed seeds declared together before evaluation; no witness starts."})
    print(json.dumps({"catalog": str((root / "catalog.json").relative_to(LAB)), "cases": [r["id"] for r in cases]}))


if __name__ == "__main__":
    main()
