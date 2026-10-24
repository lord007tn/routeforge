#!/usr/bin/env python3
"""Exercise every vehicle occupied at an explicit synthetic road-node boundary.

An ID-only hint is deliberately unverified. Only engine-rescheduled plans that
pass a separate validate-replan process count as feasible benchmark results.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import math
import os
from pathlib import Path
import resource
import shutil
import signal
import subprocess
import time

LAB = Path(__file__).resolve().parents[1]


def save(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8") as stream:
        json.dump(value, stream, separators=(",", ":"))
        stream.write("\n")


def load(path):
    with path.open(encoding="utf-8") as stream:
        return json.load(stream)


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def limits():
    resource.setrlimit(resource.RLIMIT_AS, (8 * 1024**3, 8 * 1024**3))


def invoke(engine, arguments, prefix, cores):
    measurement = prefix.with_suffix(".resource")
    start = time.perf_counter()
    timeout = False
    with prefix.with_suffix(".stdout").open("wb") as stdout, prefix.with_suffix(".stderr").open("wb") as stderr:
        process = subprocess.Popen(["/usr/bin/time", "-f", "%e,%M", "-o", str(measurement),
            "taskset", "-c", cores, str(engine), *map(str, arguments)], stdout=stdout, stderr=stderr,
            start_new_session=True, preexec_fn=limits)
        try:
            code = process.wait(timeout=60)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
            code, timeout = None, True
    rss = None
    if measurement.exists():
        try:
            rss = int(measurement.read_text().splitlines()[-1].split(",")[1])
        except (ValueError, IndexError):
            pass
    return {"exit_code": code, "timed_out": timeout, "wall_s": time.perf_counter() - start,
            "peak_rss_kib": rss, "memory_limit_gib": 8, "hard_wall_limit_s": 60}


def place(location):
    return {"location": location, "service_s": 5,
            "windows": [{"start_s": 0, "end_s": 86400}]}


def visit_hint(job, activity, location):
    return {"kind": "activity", "location": location, "job_id": job, "activity_id": activity,
        "station_id": None, "place_index": 0, "arrival_s": 0, "service_start_s": 0, "departure_s": 0,
        "load_after": [], "fuel_after_l": None, "fuel_added_l": 0,
        "distance_from_previous_m": 0, "driving_from_previous_s": 0, "closure_wait_from_previous_s": 0}


def empty_hint():
    return {"schema_version": 1, "status": "unverified_id_hint", "dispatchable": False,
        "termination": "unverified_id_hint", "routes": [], "unassigned": [],
        "total_distance_m": 0, "total_duration_s": 0, "total_fuel_used_l": 0,
        "objective_cost": 0, "unassigned_priority": 0,
        "statistics": {"elapsed_ms": 0, "search_elapsed_ms": 0, "iterations": 0,
                       "candidate_evaluations": 0, "workers": 0, "seed": 42}, "data": {},
        "warnings": ["Unverified ID-only scheduling hint; never count these timings or totals as a feasible plan."]}


def generate(vehicles, per_vehicle, budget):
    problem = {"problem_type": "GVRPMTW", "locations": [], "resources": ["packages", "weight_kg"],
        "travel": {"kind": "synthetic_euclidean", "coordinates_m": [], "speed_mps": 10},
        "vehicles": [], "jobs": [], "fuel_stations": [],
        "conditions": [{"kind": "traffic", "start_s": 100, "end_s": 86400,
                        "duration_multiplier": 1.08, "source": "SYNTHETIC all-active congestion"},
                       {"kind": "weather", "start_s": 100, "end_s": 86400,
                        "duration_multiplier": 1.02, "fuel_multiplier": 1.05, "source": "SYNTHETIC rain"}],
        "objective": {"per_distance_m": 1, "per_duration_s": .05, "per_vehicle": 50},
        "config": {"time_limit_ms": budget, "parallelism": 4, "max_iterations": 100000,
            "candidate_vehicles": 4, "insertion_positions": 8, "insertion_beam": 8,
            "schedule_beam": 2, "regret_batch": 8, "allow_partial": False, "seed": 20261016},
        "provenance": {"matrix_source": "SYNTHETIC translated local delivery corridors; no road provider",
                       "traffic_source": "SYNTHETIC updates", "weather_source": "SYNTHETIC updates"}}
    states, locks, hint = [], [], empty_hint()
    for v in range(vehicles):
        identifier = f"active-{v:05d}"
        x, y = (v % 100) * 2000, (v // 100) * 2000
        start = len(problem["locations"])
        problem["locations"].extend([f"depot-{v:05d}", f"observed-road-node-{v:05d}"])
        problem["travel"]["coordinates_m"].extend([[x, y], [x + 100, y]])
        problem["vehicles"].append({"id": identifier, "start": start, "end": start,
            "shift": {"start_s": 0, "end_s": 86400}, "capacity": [per_vehicle, per_vehicle * 10],
            "max_stops": per_vehicle + 10, "max_places": per_vehicle + 10,
            "max_distance_m": 100000, "max_route_duration_s": 86400,
            "fuel": {"tank_l": 100, "initial_l": 80, "reserve_l": 5, "litres_per_km": .18,
                     "idle_litres_per_hour": .4, "load_litres_per_km_per_unit": [.005, .0001]}})
        state = {"vehicle_id": identifier, "location": start + 1, "available_from_s": 100,
            "fuel_l": 79.95, "distance_consumed_m": 100, "stops_consumed": 0,
            "route_started_at_s": 0, "visited_locations": [], "onboard": []}
        route = {"vehicle_id": identifier, "stops": [], "visits": [], "distance_m": 0,
                 "duration_s": 0, "fuel_used_l": 0, "fuel_added_l": 0, "objective_cost": 0}
        for index in range(per_vehicle):
            job_id = f"cargo-{v:05d}-{index:02d}"
            location = len(problem["locations"])
            problem["locations"].append(f"drop-{v:05d}-{index:02d}")
            problem["travel"]["coordinates_m"].append([x + 150 + index * 50, y])
            job_index = len(problem["jobs"])
            problem["jobs"].append({"id": job_id, "initial_load": [1, 5],
                "allowed_vehicle_ids": [identifier], "activities": [{"id": "drop", "kind": "delivery",
                    "load_change": [-1, -5], "places": [place(location)]}]})
            state["onboard"].append({"job_id": job_id, "load": [1, 5]})
            route["stops"].append({"job": job_index, "activity": 0})
            route["visits"].append(visit_hint(job_id, "drop", location))
        states.append(state)
        locks.append({"vehicle_id": identifier, "activities": [{"job_id": state["onboard"][0]["job_id"],
                                                                 "activity_id": "drop", "place_index": 0}]})
        hint["routes"].append(route)
    return {"revision": 1, "previous_revision": None, "now_s": 100, "problem": problem,
            "previous_solution": hint, "vehicle_states": states, "completed": [], "committed_prefixes": locks}


def next_epoch(request, result):
    problem = request["problem"]
    first = {route["vehicle_id"]: next(v for v in route["visits"] if v["kind"] == "activity")
             for route in result["solution"]["routes"]}
    if len(first) != len(problem["vehicles"]):
        return None
    now = max(v["departure_s"] for v in first.values())
    states, history, locks = [], [], []
    rows = {route["vehicle_id"]: route for route in result["solution"]["routes"]}
    vehicle_defs = {v["id"]: v for v in problem["vehicles"]}
    for old_state in request["vehicle_states"]:
        identifier = old_state["vehicle_id"]
        visit = first[identifier]
        old_fuel = visit["fuel_after_l"]
        fuel = old_fuel - (now - visit["departure_s"]) * vehicle_defs[identifier]["fuel"].get("idle_litres_per_hour", 0) / 3600
        states.append({"vehicle_id": identifier, "location": visit["location"], "available_from_s": now,
            "fuel_l": fuel, "distance_consumed_m": old_state["distance_consumed_m"] + visit["distance_from_previous_m"],
            "stops_consumed": 1, "route_started_at_s": 0, "visited_locations": [visit["location"]],
            "onboard": [cargo for cargo in old_state["onboard"] if cargo["job_id"] != visit["job_id"]]})
        history.append({"vehicle_id": identifier, "job_id": visit["job_id"], "activity_id": visit["activity_id"],
                        "place_index": visit["place_index"], "departure_s": visit["departure_s"]})
        following = next(v for v in rows[identifier]["visits"] if v["kind"] == "activity" and v["job_id"] != visit["job_id"])
        locks.append({"vehicle_id": identifier, "activities": [{"job_id": following["job_id"], "activity_id": following["activity_id"], "place_index": following["place_index"]}]})
    new_jobs = 0
    for index, state in enumerate(states):
        if index % 100:
            continue
        pickup = state["location"]
        x, y = problem["travel"]["coordinates_m"][pickup]
        delivery = len(problem["locations"])
        problem["locations"].append(f"live-new-drop-{index:05d}")
        problem["travel"]["coordinates_m"].append([x + 550, y + 20])
        problem["jobs"].append({"id": f"live-pair-{index:05d}", "initial_load": [0, 0],
            "allowed_vehicle_ids": [state["vehicle_id"]], "max_ride_time_s": 5000,
            "activities": [{"id": "pickup", "kind": "pickup", "load_change": [1, 5], "places": [place(pickup)]},
                           {"id": "drop", "kind": "delivery", "load_change": [-1, -5], "places": [place(delivery)]}]})
        new_jobs += 1
    problem["conditions"] = [{"kind": "traffic", "start_s": now, "end_s": 86400, "duration_multiplier": 1.35,
                              "source": "SYNTHETIC changed congestion forecast"},
                             {"kind": "weather", "start_s": now, "end_s": 86400, "duration_multiplier": 1.12,
                              "fuel_multiplier": 1.1, "source": "SYNTHETIC changed rain forecast"}]
    return {"revision": 2, "previous_revision": 1, "now_s": now, "problem": problem,
        "previous_solution": result["solution"], "vehicle_states": states, "completed": history,
        "committed_prefixes": locks}, new_jobs


def write_report(root, report):
    lines = ["# All-occupied fleet stress", "", report["description"], "",
        f"Engine SHA256 `{report['engine_sha256']}`; CPU affinity `{report['cpu_affinity']}`; 8 GiB address-space guard and 60-second hard process wall guard.", "",
        "| Active vehicles | Initial outstanding activities | Epoch | Remaining requests | Served | Required served | Dispatchable | Prep ms | Solver call ms | Replay ms | Full process s | Peak MiB | External validation |",
        "|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---|"]
    for case in report["cases"]:
        for row in case["epochs"]:
            if "served" not in row:
                lines.append(f"| {case['vehicles']} | {case['activities']} | {row['epoch']} | process failed | | | false | | | | {row['execution']['wall_s']:.3f} | | inspect logs |")
                continue
            timing = row.get("timings", {})
            rss = row["execution"]["peak_rss_kib"]
            rss_label = f"{rss/1024:.1f}" if rss is not None else "unavailable"
            lines.append(f"| {row['active_occupied_vehicles']} | {case['activities']} | {row['epoch']} | {row['remaining_requests']} | {row['served']} | {row['required_served']}/{row['required']} | {row['dispatchable']} | {timing.get('preparation_ms','unavailable')} | {timing.get('solver_call_ms','unavailable')} | {timing.get('independent_replay_ms','unavailable')} | {row['execution']['wall_s']:.3f} | {rss_label} | {row['validation']['exit_code']==0} |")
    lines += ["", "All vehicles have departed and hold positive observed cargo. Every existing delivery is pinned to its actual owner and required; every vehicle has an accepted next stop. ID-only hints are never counted as feasible plans before the engine reschedules them and external validation succeeds.", "",
        "The workload is deliberately partitioned by physical onboard ownership. It tests large active state and constraint processing, not difficult cross-fleet reassignment quality. Travel, road-node positions, congestion and rain are synthetic. Both epochs occur at safe service boundaries; arbitrary interruption during service remains unsupported.", "",
        "The solver-call timing includes its own validation, eligibility/seed setup, search and final checks; the separate replay column is an additional in-library verifier. Full process wall also includes parsing and output serialization. External validation is a separately measured process. A 5-second configured solver budget is not a guaranteed end-to-end deadline.", ""]
    (root / "REPORT.md").write_text("\n".join(lines), encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", type=Path, default=LAB / "engines/routeforge-v3/bin/routeforge")
    parser.add_argument("--vehicles", type=int, nargs="+", default=[1000, 10000])
    parser.add_argument("--per-vehicle", type=int, default=10)
    parser.add_argument("--budget-ms", type=int, default=5000)
    parser.add_argument("--cores", default="16-19")
    parser.add_argument("--run-name", default=datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ"))
    args = parser.parse_args()
    root = LAB / "results/live-stress/all-active" / args.run_name
    root.mkdir(parents=True, exist_ok=True)
    engine_sha = sha(args.engine)
    engine = root / "bin" / engine_sha / "routeforge"
    engine.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(args.engine, engine)
    engine.chmod(0o755)
    report = {"created_utc": datetime.now(timezone.utc).isoformat(), "engine_sha256": engine_sha,
        "cpu_affinity": args.cores, "solver_budget_ms": args.budget_ms,
        "description": "Synthetic all-occupied active vehicles at explicit current road nodes. Ten observed onboard deliveries per vehicle, pinned owners, locked next activity, changed traffic/weather and a second epoch with actual first deliveries completed plus new pickup/drop bookings.", "cases": []}
    for count in args.vehicles:
        directory = root / f"vehicles-{count:05d}"
        directory.mkdir(exist_ok=True)
        request = generate(count, args.per_vehicle, args.budget_ms)
        case = {"vehicles": count, "activities": count * args.per_vehicle, "epochs": []}
        report["cases"].append(case)
        for epoch in [1, 2]:
            request_path, result_path = directory / f"epoch-{epoch}.request.json", directory / f"epoch-{epoch}.result.json"
            start = time.perf_counter()
            save(request_path, request)
            serialization_s = time.perf_counter() - start
            execution = invoke(engine, ["replan", request_path, result_path], directory / f"epoch-{epoch}-run", args.cores)
            row = {"epoch": epoch, "input_bytes": request_path.stat().st_size,
                   "input_serialization_s": serialization_s, "execution": execution}
            case["epochs"].append(row)
            if execution["exit_code"] != 0:
                print(json.dumps({"vehicles": count, "epoch": epoch, "error": execution}), flush=True)
                save(root / "summary.json", report)
                break
            result = load(result_path)
            validation = invoke(engine, ["validate-replan", request_path, result_path], directory / f"epoch-{epoch}-validation", args.cores)
            solution = result["solution"]
            unassigned = {u["job_id"] for u in solution["unassigned"]}
            required = set(result["residual_problem"].get("required_job_ids", []))
            row.update({"active_occupied_vehicles": sum(bool(s["onboard"]) for s in request["vehicle_states"]),
                "remaining_requests": len(result["residual_problem"]["jobs"]),
                "served": len(result["residual_problem"]["jobs"]) - len(unassigned),
                "required": len(required), "required_served": len(required - unassigned),
                "dispatchable": solution["dispatchable"], "vehicles_used": len(solution["routes"]),
                "timings": result.get("timings", {}), "solver_statistics": solution["statistics"],
                "validation": validation, "output_bytes": result_path.stat().st_size,
                "completed_activities": len(request["completed"]), "audit": result["audit"]})
            print(json.dumps({"vehicles": count, "epoch": epoch, "served": row["served"],
                "requests": row["remaining_requests"], "required_served": row["required_served"],
                "dispatchable": row["dispatchable"], "timings": row["timings"], "execution": execution,
                "validation": validation}), flush=True)
            save(root / "summary.json", report)
            if validation["exit_code"] != 0 or len(unassigned & required):
                break
            if epoch == 1:
                next_update = next_epoch(request, result)
                if next_update is None:
                    break
                request, added = next_update
                case["new_pickup_drop_requests"] = added
        save(root / "summary.json", report)
    write_report(root, report)
    print(root / "summary.json", flush=True)


if __name__ == "__main__":
    main()
