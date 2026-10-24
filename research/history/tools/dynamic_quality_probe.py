#!/usr/bin/env python3
"""Shared-budget CLI regression: changed directed travel, locked onboard work,
then an executed drop and a newly revealed pickup/drop request.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import shutil
import time
import live_stress as io

LAB = Path(__file__).resolve().parents[1]
ORDER = [1, 4, 3, 2, 5, 6]
MATRIX = [[0,29,38,76,34,1,23],[17,0,9,76,34,18,40],[8,37,0,69,42,9,31],
          [9,38,47,0,43,10,32],[51,80,43,42,0,52,6],[45,28,37,85,62,0,22],[45,74,37,78,46,46,0]]


def old_matrix():
    matrix = [[0 if i == j else 1000 for j in range(7)] for i in range(7)]
    tour = [0] + ORDER + [0]
    for first, second in zip(tour, tour[1:]):
        matrix[first][second] = 10
    for middle in range(7):
        for first in range(7):
            for second in range(7):
                matrix[first][second] = min(matrix[first][second], matrix[first][middle] + matrix[middle][second])
    return matrix


def problem():
    matrix = old_matrix()
    return {"locations": [f"node-{i}" for i in range(7)], "resources": ["units"],
        "travel": {"kind": "matrix", "distances_m": matrix, "durations_s": matrix},
        "vehicles": [{"id": "v", "start": 0, "end": 0, "capacity": [6], "shift": {"start_s": 0, "end_s": 10000},
                      "locked_prefix": [{"job_id": "j1", "activity_id": "drop", "place_index": 0}]}],
        "jobs": [{"id": f"j{i}", "initial_load": [1], "allowed_vehicle_ids": ["v"],
                  "activities": [{"id": "drop", "kind": "delivery", "load_change": [-1],
                                  "places": [{"location": i, "windows": [{"start_s": 0, "end_s": 10000}]}]}]}
                 for i in range(1, 7)], "required_job_ids": [f"j{i}" for i in range(1, 7)],
        "config": {"parallelism": 1, "time_limit_ms": 300, "max_iterations": 0, "allow_partial": False}}


def hint():
    return {"schema_version": 1, "status": "unverified_id_hint", "dispatchable": False, "termination": "hint",
        "unassigned": [], "unassigned_priority": 0, "total_distance_m": 0, "total_duration_s": 0,
        "total_fuel_used_l": 0, "objective_cost": 0, "statistics": {"elapsed_ms": 0, "search_elapsed_ms": 0,
        "iterations": 0, "candidate_evaluations": 0, "workers": 0, "seed": 42}, "data": {}, "warnings": [],
        "routes": [{"vehicle_id": "v", "stops": [{"job": i-1, "activity": 0} for i in ORDER], "visits": [],
                    "distance_m": 0, "duration_s": 0, "fuel_used_l": 0, "fuel_added_l": 0, "objective_cost": 0}]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate", type=Path, required=True)
    parser.add_argument("--baseline", type=Path, default=LAB/"baselines/baseline-release-8d/bin/routeforge")
    parser.add_argument("--run-name", default="locked-directed-2bf10969")
    parser.add_argument("--cores", default="17")
    parser.add_argument("--total-ms", type=int, default=500)
    parser.add_argument("--solver-ms", type=int, default=300)
    args = parser.parse_args()
    root = LAB/"results/competitive-dynamic"/args.run_name
    root.mkdir(parents=True, exist_ok=True)
    engines = {}
    for name, path in [("baseline", args.baseline), ("candidate", args.candidate)]:
        target = root/"bin"/io.sha(path)/"routeforge"
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, target); target.chmod(0o755); engines[name] = target
    p = problem()
    io.save(root/"initial.problem.json", p); io.save(root/"initial.hint.json", hint())
    run = io.invoke(engines["baseline"], ["improve", root/"initial.problem.json", root/"initial.hint.json", root/"initial.solution.json"], root/"initial-run", 3, args.cores)
    assert run["exit_code"] == 0
    assert io.invoke(engines["baseline"], ["validate", root/"initial.problem.json", root/"initial.solution.json"], root/"initial-validation", 3, args.cores)["exit_code"] == 0
    previous = io.load(root/"initial.solution.json")
    assert previous["objective_cost"] == 70  # Seven positive arcs >=10, attained by this cycle.
    p["travel"] = {"kind": "matrix", "distances_m": MATRIX, "durations_s": MATRIX}
    p["config"].update({"time_limit_ms": args.solver_ms, "max_iterations": 100000})
    state = {"vehicle_id": "v", "location": 0, "available_from_s": 0, "fuel_l": None,
             "route_started_at_s": 0, "onboard": [{"job_id": f"j{i}", "load": [1]} for i in range(1, 7)]}
    request = {"revision": 2, "previous_revision": 1, "now_s": 0, "problem": p,
               "previous_solution": previous, "vehicle_states": [state], "completed": [],
               "committed_prefixes": [{"vehicle_id": "v", "activities": [{"job_id": "j1", "activity_id": "drop", "place_index": 0}]}]}
    report = {"engine_sha256": {name: io.sha(path) for name, path in engines.items()}, "cpu_affinity": args.cores,
        "shared_total_wall_budget_ms": args.total_ms, "same_solver_budget_ms": args.solver_ms,
        "description": "Synthetic directed shortest-path metric replacement of a prior optimum; exact shared observations, owner/prefix obligations, new pickup/drop arrival after first completed drop.",
        "initial_verified_cost": 70, "rows": []}
    for epoch in [1, 2]:
        directory = root/f"epoch-{epoch}"
        directory.mkdir(exist_ok=True)
        common = None; baseline = None
        for engine_name in ["baseline", "candidate"]:
            for mode in ["warm", "cold"]:
                start = time.perf_counter(); deadline = start + args.total_ms/1000
                actual = copy.deepcopy(request)
                if mode == "cold": actual["previous_solution"] = None
                prefix = directory/f"{engine_name}-{mode}"
                req_path = prefix.with_suffix(".request.json"); result_path = prefix.with_suffix(".result.json")
                io.save(req_path, actual)
                process = io.invoke(engines[engine_name], ["replan", req_path, result_path], directory/f"{engine_name}-{mode}-run", max(.001,deadline-time.perf_counter()), args.cores)
                row = {"epoch": epoch, "engine": engine_name, "mode": mode, "execution": process}
                if process["exit_code"] == 0:
                    validation = io.invoke(engines[engine_name], ["validate-replan", req_path, result_path], directory/f"{engine_name}-{mode}-validation", max(.001,deadline-time.perf_counter()), args.cores)
                    result = io.load(result_path)
                    metrics = io.metrics(result, process, validation)
                    row.update(metrics)
                    residual = result["residual_problem"]
                    if common is None: common = residual
                    assert residual == common, "operational residual mismatch"
                    if engine_name == "baseline" and mode == "warm": baseline = result
                row["end_to_end_ms"] = (time.perf_counter()-start)*1000
                row["inside_shared_total_wall_budget"] = row["end_to_end_ms"] <= args.total_ms
                report["rows"].append(row)
                io.save(root/"summary.json", report)
                print({k: row.get(k) for k in ["epoch","engine","mode","objective_cost","served_requests","required_served","constraint_replay_valid","end_to_end_ms","inside_shared_total_wall_budget"]}, flush=True)
        assert baseline and baseline["solution"]["dispatchable"]
        if epoch == 1:
            first = next(v for v in baseline["solution"]["routes"][0]["visits"] if v["kind"] == "activity")
            assert first["job_id"] == "j1"
            request["revision"] = 3; request["previous_revision"] = 2; request["now_s"] = first["departure_s"]
            request["previous_solution"] = baseline["solution"]
            request["completed"] = [{"vehicle_id":"v","job_id":"j1","activity_id":"drop","place_index":0,"departure_s":first["departure_s"]}]
            state.update({"location": first["location"], "available_from_s": first["departure_s"],
                          "distance_consumed_m": first["distance_from_previous_m"], "stops_consumed": 1,
                          "visited_locations": [first["location"]], "onboard": [{"job_id":f"j{i}","load":[1]} for i in range(2,7)]})
            lock = {"job_id":"j4","activity_id":"drop","place_index":0}
            p["vehicles"][0]["locked_prefix"] = []
            request["committed_prefixes"][0]["activities"] = [lock]
            p["jobs"].append({"id":"new-pair","allowed_vehicle_ids":["v"],"max_ride_time_s":500,
                "activities":[{"id":"pickup","kind":"pickup","load_change":[1],"places":[{"location":2,"windows":[{"start_s":first["departure_s"],"end_s":10000}]}]},
                              {"id":"drop","kind":"delivery","load_change":[-1],"places":[{"location":5,"windows":[{"start_s":first["departure_s"],"end_s":10000}]}]}],"precedence":[[0,1]]})
            p["conditions"] = [{"kind":"weather","start_s":first["departure_s"],"end_s":10000,"duration_multiplier":1.2,"source":"Synthetic newly revealed rain"}]
    lines = ["# Shared-budget locked/onboard CLI regression", "", f"Both engines: {args.solver_ms}ms configured solver allocation inside a measured {args.total_ms}ms total request/write/solve/independent-verify budget, CPU{args.cores}. No extra refinement solve.", "",
             "| Epoch | Engine | Hint | Cost | Served | Required | Independent replay | Total ms | Within total budget |", "|---:|---|---|---:|---:|---:|---|---:|---|"]
    for row in report["rows"]:
        lines.append(f"| {row['epoch']} | {row['engine']} | {row['mode']} | {row.get('objective_cost','failed')} | {row.get('served_requests')} | {row.get('required_served')} | {row.get('constraint_replay_valid',False)} | {row['end_to_end_ms']:.3f} | {row['inside_shared_total_wall_budget']} |")
    lines += ["", "Synthetic adversarial metric case; not a representative fleet benchmark. Epoch2 retains an actually completed drop, observed onboard load/current node/clock, a locked next stop, one new paired booking and a new weather forecast. Raw inputs/results and both verifier logs are preserved. All compared residual Problems were exactly equal.", ""]
    (root/"REPORT.md").write_text("\n".join(lines))


if __name__ == "__main__": main()
