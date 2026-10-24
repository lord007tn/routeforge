#!/usr/bin/env python3
"""Bounded, reproducible stop-boundary dynamic replay and warm/cold comparison.

This is a synthetic execution trace: a selected set of vehicles execute their
first customer prefix and then hold; other vehicles remain undispatched. It is
not a simulation of every vehicle moving simultaneously, nor a production SLO.
"""
import argparse
import copy
from datetime import datetime, timezone
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import signal
import subprocess
import time

LAB = Path(__file__).resolve().parents[1]
CASES = {
    "smoke": (LAB / "examples/live/initial.problem.json", None),
    "bus-5k": (LAB / "datasets/canonical/city-bus-10000-activities-10000-vehicles.json", 2500),
    "bus-10k": (LAB / "datasets/canonical/city-bus-10000-activities-10000-vehicles.json", None),
    "delivery-10k": (LAB / "datasets/canonical/stress-10000-deliveries-10000-vehicles.json", None),
}


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def save(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, separators=(",", ":")) + "\n", encoding="utf-8")


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def invoke(engine, arguments, prefix, timeout, cores):
    stdout, stderr, resource = [prefix.with_suffix(ext) for ext in [".stdout", ".stderr", ".resource"]]
    command = ["/usr/bin/time", "-f", "%e,%M", "-o", str(resource), "taskset", "-c", cores,
               str(engine), *map(str, arguments)]
    started = time.perf_counter()
    timed_out = False
    with stdout.open("wb") as out, stderr.open("wb") as err:
        try:
            process = subprocess.Popen(command, stdout=out, stderr=err, start_new_session=True)
            code = process.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
            timed_out, code = True, None
    elapsed = time.perf_counter() - started
    rss = None
    if resource.exists():
        try:
            _, rss = resource.read_text().strip().splitlines()[-1].split(",")
            rss = int(rss)
        except ValueError:
            pass
    return {"exit_code": code, "timed_out": timed_out, "wall_s": elapsed,
            "peak_rss_kib": rss, "stderr": str(stderr.relative_to(LAB))}


def route_activity(p, visit):
    job = next(j for j in p["jobs"] if j["id"] == visit["job_id"])
    return job, next(a for a in job["activities"] if a["id"] == visit["activity_id"])


def observed_prefixes(p, solution, limit):
    by_job = {j["id"]: j for j in p["jobs"]}
    options = []
    for route in solution["routes"]:
        for index, visit in enumerate(route["visits"]):
            if visit["kind"] == "activity":
                options.append((visit["departure_s"], route, index))
                break
    options.sort(key=lambda row: (row[0], row[1]["vehicle_id"]))
    if not options:
        raise RuntimeError("Initial plan has no customer visit to execute")
    first = options[0][0]
    chosen = [row for row in options if row[0] <= first + 60][:limit]
    now = max(row[0] for row in chosen) + 5
    vehicles = {v["id"]: v for v in p["vehicles"]}
    observed = {}
    history = []
    for departure, route, last in chosen:
        vehicle = vehicles[route["vehicle_id"]]
        prefix = route["visits"][:last + 1]
        fuel = prefix[-1].get("fuel_after_l")
        if fuel is not None:
            fuel -= (now - departure) * vehicle["fuel"].get("idle_litres_per_hour", 0) / 3600
            if fuel < vehicle["fuel"]["reserve_l"]:
                continue
        members = {v["job_id"] for v in route["visits"] if v["kind"] == "activity"}
        loads = {identifier: list(by_job[identifier].get("initial_load", [0] * len(p["resources"]))) for identifier in members}
        pickup_clocks = {}
        visited = set()
        records = []
        for visit in prefix:
            if visit["kind"] != "activity":
                continue
            job, activity = route_activity(p, visit)
            loads[job["id"]] = [a + b for a, b in zip(loads[job["id"]], activity["load_change"])]
            if activity["kind"] == "pickup":
                pickup_clocks[job["id"]] = visit["departure_s"]
            visited.add(visit["location"])
            records.append({"vehicle_id": vehicle["id"], "job_id": job["id"], "activity_id": activity["id"],
                            "place_index": visit["place_index"], "departure_s": visit["departure_s"]})
        onboard = [{"job_id": identifier, "load": cargo, "pickup_departure_s": pickup_clocks.get(identifier)}
                   for identifier, cargo in loads.items() if any(x > 1e-6 for x in cargo)]
        observed[vehicle["id"]] = {"vehicle_id": vehicle["id"], "location": prefix[-1]["location"],
            "available_from_s": now, "fuel_l": fuel, "distance_consumed_m": sum(v["distance_from_previous_m"] for v in prefix),
            "stops_consumed": len(records), "route_started_at_s": prefix[0]["departure_s"],
            "visited_locations": sorted(visited), "onboard": onboard, "available": True,
            "_held_from_s": now}
        history.extend(records)
    if not observed:
        raise RuntimeError("No prefix can safely hold its observed fuel reserve")
    return now, observed, history


def current_states(p, observed, now, broken):
    states = []
    for vehicle in p["vehicles"]:
        if vehicle["id"] in observed:
            state = copy.deepcopy(observed[vehicle["id"]])
            held = state.pop("_held_from_s")
            state["available_from_s"] = now
            if state["fuel_l"] is not None:
                state["fuel_l"] -= (now - held) * vehicle["fuel"].get("idle_litres_per_hour", 0) / 3600
            states.append(state)
        else:
            states.append({"vehicle_id": vehicle["id"], "location": vehicle["start"],
                "available_from_s": max(now, vehicle["shift"]["start_s"]),
                "fuel_l": vehicle.get("fuel", {}).get("initial_l"), "distance_consumed_m": 0,
                "stops_consumed": 0, "route_started_at_s": None, "visited_locations": [],
                "onboard": [], "available": vehicle["id"] not in broken})
    return states


def locks(p, previous, observed, completed):
    by_job = {j["id"]: j for j in p["jobs"]}
    prefixes = []
    for route in previous["routes"]:
        if route["vehicle_id"] not in observed:
            continue
        for visit in route["visits"]:
            if visit["kind"] != "activity" or (visit["job_id"], visit["activity_id"]) in completed:
                continue
            activity = next(a for a in by_job[visit["job_id"]]["activities"] if a["id"] == visit["activity_id"])
            place = next(i for i, place in enumerate(activity["places"]) if place["location"] == visit["location"])
            prefixes.append({"vehicle_id": route["vehicle_id"], "activities": [{"job_id": visit["job_id"],
                "activity_id": visit["activity_id"], "place_index": place}]})
            break
    return prefixes


def new_booking(template, identifier, now):
    job = copy.deepcopy(template)
    job["id"] = identifier
    if len(job["activities"]) == 1:
        delivery = job["activities"][0]
        quantity = job.get("initial_load", [-x for x in delivery["load_change"]])
        pickup = copy.deepcopy(delivery)
        pickup.update({"id": "event-pickup", "kind": "pickup", "load_change": quantity})
        for candidate in pickup["places"]:
            candidate["location"] = max(0, candidate["location"] - 1)
        job["activities"] = [pickup, delivery]
        job["initial_load"] = [0] * len(quantity)
        job["precedence"] = [[0, 1]]
    for activity in job["activities"]:
        for place in activity["places"]:
            for window in place["windows"]:
                window["start_s"] = max(window["start_s"], now + 30)
                window["end_s"] = max(window["end_s"], window["start_s"] + 1200)
    return job


def metrics(result, execution, validation):
    solution = result["solution"]
    required = set(result["residual_problem"].get("required_job_ids", []))
    unassigned = {j["job_id"] for j in solution["unassigned"]}
    return {"process": execution, "independent_validation": validation,
        "constraint_replay_valid": validation["exit_code"] == 0,
        "remaining_requests": len(result["residual_problem"]["jobs"]),
        "served_requests": len(result["residual_problem"]["jobs"]) - len(unassigned),
        "unassigned_priority": solution["unassigned_priority"], "unassigned_requests": len(unassigned),
        "required_requests": len(required), "required_served": len(required - unassigned),
        "dispatchable": solution["dispatchable"], "vehicles_used": len(solution["routes"]),
        "distance_m": solution["total_distance_m"], "objective_cost": solution["objective_cost"],
        "solver_elapsed_ms": solution["statistics"]["elapsed_ms"],
        "search_elapsed_ms": solution["statistics"]["search_elapsed_ms"], "audit": result["audit"]}


def percentile(values, probability):
    values = sorted(values)
    if not values:
        return None
    return values[max(0, math.ceil(probability * len(values)) - 1)]


def write_markdown(root, report):
    lines = ["# Dynamic replay measurements", "", report["simulation"], "",
             f"Engine SHA256: `{report['engine_sha256']}`. CPU affinity: `{report['cpu_affinity']}`.",
             f"Initial solver budget {report['initial_budget_ms']} ms; each replan budget {report['replan_budget_ms']} ms.", "",
             "Every successful row has a separately executed `validate-replan` command. Warm and cold use identical observed state and constraints; only the previous-plan hint differs.", "",
             "| Case | Wave | Mode | Served / remaining | Required served | Dispatchable | Solver ms | Full process seconds | Peak MiB | Independent replay |", "|---|---:|---|---:|---:|---|---:|---:|---:|---|"]
    for case in report["cases"]:
        for wave in case["waves"]:
            for mode, data in wave["modes"].items():
                if "served_requests" not in data:
                    lines.append(f"| {case['name']} | {wave['wave']} | {mode} | process failed | | false | | {data['process']['wall_s']:.3f} | | inspect stderr |")
                    continue
                rss = data["process"]["peak_rss_kib"]
                rss = f"{rss / 1024:.1f}" if rss is not None else "unavailable"
                lines.append(f"| {case['name']} | {wave['wave']} | {mode} | {data['served_requests']}/{data['remaining_requests']} | {data['required_served']}/{data['required_requests']} | {data['dispatchable']} | {data['solver_elapsed_ms']} | {data['process']['wall_s']:.3f} | {rss} | {data['constraint_replay_valid']} |")
    lines += ["", "## Warm versus cold objective", "",
              "This comparison is valid only where unassigned priority/count and required obligations match. It measures the benefit of retaining an incumbent, not superiority over a different engine.", "",
              "| Case | Wave | Warm objective | Cold objective | Warm reduction | Same residual constraints |", "|---|---:|---:|---:|---:|---|"]
    for case in report["cases"]:
        for wave in case["waves"]:
            warm, cold = wave["modes"].get("warm", {}), wave["modes"].get("cold", {})
            if "objective_cost" not in warm or "objective_cost" not in cold:
                continue
            comparable = all(warm[k] == cold[k] for k in ["unassigned_priority", "unassigned_requests", "required_requests", "required_served"])
            reduction = f"{100 * (1 - warm['objective_cost'] / cold['objective_cost']):.2f}%" if comparable and cold["objective_cost"] else "not comparable"
            lines.append(f"| {case['name']} | {wave['wave']} | {warm['objective_cost']:.3f} | {cold['objective_cost']:.3f} | {reduction} | {wave.get('same_residual_constraints', False)} |")
    lines += ["", "## Limits of this experiment", "",
              "- The city and stress cases are generated scenarios with synthetic planar travel. These are not measured road traffic, weather or customer production operations.",
              "- Only selected first customer prefixes execute. Vehicles then hold at explicit stop boundaries; other vehicles remain undispatched. Simultaneous fleet movement and arbitrary interruption during service are outside this replay.",
              "- Full-process latency includes JSON read, residual compilation, solving, internal verification and JSON write. Input serialization and external validation have separate timings in summary.json.",
              "- Cost and distance comparisons require matching coverage and operational obligations. A shorter partial route is not automatically better.",
              "- The reported p95 is the nearest-rank statistic of this small observed sample on this host, not a service-level guarantee or a benchmark against other engines.", "",
              "Observed latency: `" + json.dumps(report["observed_latency"], sort_keys=True) + "`", ""]
    (root / "REPORT.md").write_text("\n".join(lines), encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", type=Path, default=LAB / "engines/routeforge-v3/bin/routeforge")
    parser.add_argument("--cases", nargs="+", choices=CASES, default=["smoke"])
    parser.add_argument("--initial-ms", type=int, default=30000)
    parser.add_argument("--replan-ms", type=int, default=5000)
    parser.add_argument("--waves", type=int, default=2)
    parser.add_argument("--selected", type=int, default=12)
    parser.add_argument("--cores", default="16-19")
    parser.add_argument("--run-name", default=datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ"))
    args = parser.parse_args()
    root = LAB / "results/live-stress" / args.run_name
    root.mkdir(parents=True, exist_ok=True)
    engine_sha = sha(args.engine)
    engine = root / "bin" / engine_sha / "routeforge"
    engine.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(args.engine, engine)
    engine.chmod(0o755)
    report = {"created_utc": datetime.now(timezone.utc).isoformat(), "engine_sha256": engine_sha,
        "cpu_affinity": args.cores, "initial_budget_ms": args.initial_ms, "replan_budget_ms": args.replan_ms,
        "simulation": "Selected vehicles execute first customer prefix then hold; all others remain undispatched. Synthetic inputs and events; no arbitrary mid-service or mid-arc preemption.",
        "cases": [], "observed_latency": {}}
    all_latencies = []
    for name in args.cases:
        directory = root / name
        directory.mkdir(exist_ok=True)
        source, limit = CASES[name]
        p = load(source)
        if limit:
            p["jobs"] = p["jobs"][:limit]
        p.setdefault("config", {}).update({"time_limit_ms": args.initial_ms, "parallelism": 4,
                                          "max_iterations": 100000, "allow_partial": True})
        initial_path, solution_path = directory / "initial.problem.json", directory / "initial.solution.json"
        save(initial_path, p)
        initial_run = invoke(engine, ["solve", initial_path, solution_path], directory / "initial-run", args.initial_ms / 1000 + 120, args.cores)
        case = {"name": name, "source": str(source.relative_to(LAB)), "source_sha256": sha(source),
            "initial_requests": len(p["jobs"]), "initial_activities": sum(len(j["activities"]) for j in p["jobs"]),
            "available_vehicles": len(p["vehicles"]), "initial_run": initial_run, "waves": []}
        report["cases"].append(case)
        if initial_run["exit_code"] != 0:
            save(root / "summary.json", report)
            continue
        previous = load(solution_path)
        case["initial_served"] = len(p["jobs"]) - len(previous["unassigned"])
        case["initial_validation"] = invoke(engine, ["validate", initial_path, solution_path], directory / "initial-validation", 120, args.cores)
        now, observed, history = observed_prefixes(p, previous, args.selected)
        completed = {(h["job_id"], h["activity_id"]) for h in history}
        cancelled, broken = set(), set()
        case["executing_vehicles"] = len(observed)
        for wave in range(1, args.waves + 1):
            wave_dir = directory / f"wave-{wave:02d}"
            wave_dir.mkdir(exist_ok=True)
            now += 30
            commitments = locks(p, previous, observed, completed)
            protected = {h["job_id"] for h in history} | {cargo["job_id"] for state in observed.values() for cargo in state["onboard"]}
            protected |= {a["job_id"] for prefix in commitments for a in prefix["activities"]}
            templates = [j for j in p["jobs"] if j["id"] not in protected | cancelled]
            new_count = min(3 if name == "smoke" else 12, len(templates))
            for index, template in enumerate(templates[:new_count]):
                p["jobs"].append(new_booking(template, f"live-{wave:02d}-{index:03d}", now))
            cancelled.update(j["id"] for j in templates[new_count:new_count + (1 if name == "smoke" else 5)])
            unused = [v["id"] for v in p["vehicles"] if v["id"] not in observed and v["id"] not in broken]
            broken.update(unused[:1])
            p.setdefault("conditions", []).extend([
                {"kind": "traffic", "start_s": now, "end_s": now + 1200, "duration_multiplier": 1.08, "source": "SYNTHETIC live congestion update"},
                {"kind": "weather", "start_s": now, "end_s": now + 1800, "duration_multiplier": 1.03, "fuel_multiplier": 1.02, "source": "SYNTHETIC rain update"}])
            p["config"]["time_limit_ms"] = args.replan_ms
            request = {"revision": wave + 1, "previous_revision": wave, "now_s": now,
                "problem": p, "previous_solution": previous,
                "vehicle_states": current_states(p, observed, now, broken), "completed": history,
                "cancelled_job_ids": sorted(cancelled), "committed_prefixes": commitments}
            row = {"wave": wave, "now_s": now, "new_requests": new_count,
                   "cancelled_total": len(cancelled), "empty_vehicle_breakdowns_total": len(broken), "modes": {}}
            case["waves"].append(row)
            warm_result = None
            for mode in ["warm", "cold"]:
                mode_request = dict(request)
                if mode == "cold":
                    mode_request["previous_solution"] = None
                request_path, result_path = wave_dir / f"{mode}.request.json", wave_dir / f"{mode}.result.json"
                write_start = time.perf_counter()
                save(request_path, mode_request)
                input_write_s = time.perf_counter() - write_start
                execution = invoke(engine, ["replan", request_path, result_path], wave_dir / f"{mode}-run", args.replan_ms / 1000 + 120, args.cores)
                if execution["exit_code"] != 0:
                    row["modes"][mode] = {"process": execution, "input_write_s": input_write_s}
                    continue
                result = load(result_path)
                validation = invoke(engine, ["validate-replan", request_path, result_path], wave_dir / f"{mode}-validation", 120, args.cores)
                values = metrics(result, execution, validation)
                values["input_write_s"] = input_write_s
                row["modes"][mode] = values
                all_latencies.append(execution["wall_s"])
                if mode == "warm":
                    warm_result = result
                elif warm_result:
                    row["same_residual_constraints"] = result["residual_problem"] == warm_result["residual_problem"]
            print(json.dumps({"case": name, "wave": wave, "modes": {mode: {k: v for k, v in values.items() if k in ["served_requests", "remaining_requests", "dispatchable", "solver_elapsed_ms", "constraint_replay_valid"]} for mode, values in row["modes"].items()}}), flush=True)
            save(root / "summary.json", report)
            if warm_result is None:
                break
            previous = warm_result["solution"]
    report["observed_latency"] = {"samples": len(all_latencies), "min_wall_s": min(all_latencies, default=None),
        "max_wall_s": max(all_latencies, default=None), "nearest_rank_p95_wall_s": percentile(all_latencies, .95),
        "includes": "Subprocess startup, JSON input read, residual compilation, solve, internal verification, JSON output write; external validation and caller input serialization reported separately.",
        "interpretation": "Small observed replay sample on this host, not a production service-level guarantee."}
    save(root / "summary.json", report)
    write_markdown(root, report)
    print(root / "summary.json", flush=True)


if __name__ == "__main__":
    main()
