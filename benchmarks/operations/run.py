"""Serial solve/replan benchmark. Every successful output gets a fresh CLI replay.

Retains failed, partial and timed-out arms. Run output outside the repository.
Use --cpu on Linux for a single pinned core. All incidents/observations are synthetic.
"""
import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import time

from generate import generate


def write(path, value):
    raw = json.dumps(value, separators=(",", ":"), allow_nan=False).encode()
    path.write_bytes(raw)
    return hashlib.sha256(raw).hexdigest()


def run(args):
    args.output.mkdir(parents=True, exist_ok=False)
    binary = args.binary.resolve()
    environment = os.environ.copy()
    environment["ROUTEFORGE_KERNEL"] = args.kernel
    manifest = {"binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
                "source_revision": subprocess.check_output([args.git, "rev-parse", "HEAD"], cwd=Path(__file__).parent).decode().strip(),
                "source_dirty": bool(subprocess.check_output([args.git, "status", "--porcelain", "--untracked-files=normal"], cwd=Path(__file__).parent)),
                "platform": platform.platform(), "cpu": args.cpu, "kernel": args.kernel,
                "budget_ms": args.budget_ms, "process_timeout_s": args.timeout,
                "max_stops_per_truck": args.max_stops,
                "synthetic": True, "started_unix_s": time.time()}
    write(args.output / "manifest.json", manifest)
    prefix = ["taskset", "-c", str(args.cpu)] if args.cpu is not None else []
    rows = []
    for seed in args.seeds:
        problem = generate(args.jobs, args.trucks, seed, args.budget_ms)
        if args.max_stops is not None:
            if args.max_stops < 1:
                raise ValueError("max_stops must be positive")
            for vehicle in problem["vehicles"]:
                vehicle["max_stops"] = args.max_stops
        previous, unavailable = None, set()
        cases = ["cold"]
        if args.dynamic:
            cases += ["traffic-weather", "road-close", "road-reopen-stop-update", "capacity-change", "accident", "driver-absent"]
        for revision, case in enumerate(cases):
            directory = args.output / f"seed-{seed}-{case}"
            directory.mkdir()
            if case == "traffic-weather":
                problem["conditions"].append({"kind": "weather", "start_s": 0, "end_s": 21600,
                    "duration_multiplier": 1.6, "fuel_multiplier": 1.1, "source": "synthetic observed storm"})
            if case == "road-close":
                used = [(a["location"], b["location"]) for route in (previous or {}).get("routes", [])
                        for a, b in zip(route["visits"], route["visits"][1:]) if a["location"] != b["location"]]
                problem["conditions"].append({"kind": "traffic", "start_s": 0, "end_s": 30000,
                    "closed": True, "arc": list(used[0]) if used else [0, 1], "source": "synthetic closure"})
            if case == "road-reopen-stop-update":
                problem["conditions"] = [c for c in problem["conditions"] if not c.get("closed")]
                # Redirect a future stop to an existing registered location.
                problem["jobs"][0]["activities"][1]["places"][0]["location"] = 1
                added = copy.deepcopy(problem["jobs"][-1])
                added["id"] = "new-order"
                problem["jobs"].append(added)
                problem["required_job_ids"].append(added["id"])
            if case == "capacity-change":
                for vehicle in problem["vehicles"][2::10]:
                    vehicle["capacity"][0] /= 2
            if case == "accident":
                unavailable = {v["id"] for v in problem["vehicles"][::10]}
            if case == "driver-absent":
                for driver in problem["driver_policy"]["drivers"][1::10]:
                    driver["forbidden_windows"] = [{"start_s": 0, "end_s": 43200}]
            is_replan = revision > 0
            request = problem
            if is_replan:
                request = {"revision": revision + 1, "previous_revision": revision, "now_s": revision,
                    "problem": problem, "previous_solution": previous,
                    "vehicle_states": [{"vehicle_id": v["id"], "location": 0, "available_from_s": revision,
                        "fuel_l": v["fuel"]["initial_l"], "onboard": [], "available": v["id"] not in unavailable,
                        "current_driver_id": f"driver-{i}"} for i, v in enumerate(problem["vehicles"])],
                    "completed": []}
            input_path, output_path = directory / "input.json", directory / "output.json"
            digest = write(input_path, request)
            row = {"seed": seed, "case": case, "jobs": len(problem["jobs"]),
                "activities": sum(len(j["activities"]) for j in problem["jobs"]),
                "trucks": args.trucks, "locations": len(problem["locations"]), "input_sha256": digest,
                "verified": False, "outcome": "not_run", "served_jobs": None, "unassigned": None,
                "dispatchable": None, "wall_s": None, "peak_rss_kib": None}
            row["unavailable_trucks"] = len(unavailable)
            row["unavailable_drivers"] = sum(bool(d.get("forbidden_windows")) for d in problem["driver_policy"]["drivers"])
            start = time.monotonic()
            try:
                # GNU time measures the child on Linux; replay is timed separately.
                timing = ["/usr/bin/time", "-f", "%M", "-o", str(directory / "rss.txt")] if platform.system() == "Linux" else []
                result = subprocess.run(prefix + timing + [str(binary), "replan" if is_replan else "solve", str(input_path), str(output_path)],
                    env=environment, capture_output=True, timeout=args.timeout)
                row["wall_s"] = round(time.monotonic() - start, 3)
                row["wall_within_budget"] = row["wall_s"] <= args.budget_ms / 1000
                (directory / "stderr.txt").write_bytes(result.stderr)
                if timing and (directory / "rss.txt").exists():
                    values = (directory / "rss.txt").read_text().splitlines()
                    row["peak_rss_kib"] = int(values[-1]) if values and values[-1].isdigit() else None
                row["outcome"] = "process_failed"
                if result.returncode == 0:
                    replay_start = time.monotonic()
                    replay = subprocess.run(prefix + [str(binary), "validate-replan" if is_replan else "validate", str(input_path), str(output_path)],
                        env=environment, capture_output=True, timeout=args.timeout)
                    row["replay_wall_s"] = round(time.monotonic() - replay_start, 3)
                    (directory / "replay.json").write_bytes(replay.stdout)
                    (directory / "replay-stderr.txt").write_bytes(replay.stderr)
                    payload = json.loads(output_path.read_text())
                    solution = payload["solution"] if is_replan else payload
                    used_ids = {r["vehicle_id"] for r in solution["routes"] if r["stops"]}
                    row.update(verified=replay.returncode == 0,
                        outcome="verified" if replay.returncode == 0 else "replay_failed",
                        served_jobs=len(problem["jobs"]) - len(solution["unassigned"]),
                        unassigned=len(solution["unassigned"]), dispatchable=solution["dispatchable"],
                        used_trucks=sum(bool(r["stops"]) for r in solution["routes"]),
                        used_cargo_trucks=sum(v["id"] in used_ids and v["capacity"][2] == 0 for v in problem["vehicles"]),
                        used_passenger_vehicles=sum(v["id"] in used_ids and v["capacity"][2] > 0 for v in problem["vehicles"]),
                        solver_elapsed_ms=solution["statistics"]["elapsed_ms"],
                        distance_m=solution["total_distance_m"], duration_s=solution["total_duration_s"])
                    previous = solution if row["verified"] else None
                    if is_replan:
                        row["reassigned_jobs"] = payload["audit"]["reassigned_jobs"]
                        row["changed_successors"] = payload["audit"]["changed_successors"]
            except subprocess.TimeoutExpired:
                row.update(outcome="timeout", wall_s=round(time.monotonic() - start, 3), wall_within_budget=False)
                previous = None
            rows.append(row)
            # Write each receipt immediately so interruptions retain completed arms.
            write(args.output / "results.json", rows)
            print(json.dumps(row), flush=True)
            if row["outcome"] != "verified":
                break  # Do not invent the next revision after an unapplied event.
    return 0 if all(r["verified"] for r in rows) else 1


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--jobs", type=int, required=True)
    parser.add_argument("--trucks", type=int, required=True)
    parser.add_argument("--seeds", type=int, nargs="+", default=[1, 2, 3])
    parser.add_argument("--budget-ms", type=int, default=20000)
    parser.add_argument("--timeout", type=float, default=180)
    parser.add_argument("--kernel", choices=["0", "1", "auto", "hybrid"], default="auto")
    parser.add_argument("--cpu", type=int)
    parser.add_argument("--dynamic", action="store_true")
    parser.add_argument("--max-stops", type=int, help="Override each truck's activity limit to exercise occupied fleets")
    parser.add_argument("--git", default="git", help="Use git.exe when WSL reads a Windows-created worktree")
    raise SystemExit(run(parser.parse_args()))
