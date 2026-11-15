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
import signal
import subprocess
import sys
import time

from generate import generate
from roads import road_travel
from shapes import PROFILES, workload


def write(path, value):
    with path.open("w", encoding="utf-8") as stream:
        json.dump(value, stream, separators=(",", ":"), allow_nan=False)
    return sha(path)


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def execute(command, environment, timeout):
    # GNU time is a parent of the solver. Kill the whole session on timeout so
    # a timed-out solver cannot contaminate the next serial measurement.
    process = subprocess.Popen(command, env=environment, stdout=subprocess.PIPE,
        stderr=subprocess.PIPE, start_new_session=os.name == "posix")
    try:
        stdout, stderr = process.communicate(timeout=timeout)
    except subprocess.TimeoutExpired:
        if os.name == "posix":
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        else:
            process.kill()
        stdout, stderr = process.communicate()
        raise subprocess.TimeoutExpired(command, timeout, output=stdout, stderr=stderr)
    return subprocess.CompletedProcess(command, process.returncode, stdout, stderr)


def run(args):
    if not 1 <= args.parallelism <= 64:
        raise ValueError("parallelism must be in [1, 64]")
    if args.max_iterations < 0:
        raise ValueError("max_iterations must be nonnegative")
    if args.profile is None and (args.jobs is None or args.trucks is None):
        raise ValueError("jobs and trucks are required without a named profile")
    if args.profile is not None and args.size is None:
        raise ValueError("size is required for a named profile")
    if args.summary_replay and args.dynamic:
        raise ValueError("summary replay currently supports cold ladders only")
    if args.road_sites is not None and args.road_sites < 2:
        raise ValueError("road_sites must be at least 2")
    if args.memory_mib is not None and (args.memory_mib <= 0 or platform.system() != "Linux"):
        raise ValueError("a positive native memory cap is supported on Linux only")
    args.output.mkdir(parents=True, exist_ok=False)
    binary = args.binary.resolve()
    environment = os.environ.copy()
    environment["ROUTEFORGE_KERNEL"] = args.kernel
    manifest = {"binary_sha256": sha(binary),
                "source_revision": subprocess.check_output([args.git, "rev-parse", "HEAD"], cwd=Path(__file__).parent).decode().strip(),
                "source_dirty": bool(subprocess.check_output([args.git, "status", "--porcelain", "--untracked-files=normal"], cwd=Path(__file__).parent)),
                "platform": platform.platform(), "cpu": args.cpu, "kernel": args.kernel,
                "python_version": platform.python_version(),
                "budget_ms": args.budget_ms, "process_timeout_s": args.timeout,
                "parallelism": args.parallelism, "cpu_set": args.cpu_set,
                "binary_source_revision": args.binary_source_revision,
                "max_iterations": args.max_iterations,
                "max_stops_per_truck": args.max_stops,
                "profile": args.profile, "rung": args.size, "road_sites": args.road_sites,
                "reassignment_cost": args.reassignment_cost,
                "memory_limit_mib": args.memory_mib, "summary_replay": args.summary_replay,
                "synthetic": True, "started_unix_s": time.time()}
    manifest["argv"] = list(sys.argv)
    manifest["source_files_sha256"] = {name: sha(Path(__file__).with_name(name))
        for name in ["run.py", "generate.py", "shapes.py", "roads.py"]}
    write(args.output / "manifest.json", manifest)
    prefix = ["taskset", "-c", str(args.cpu)] if args.cpu is not None else []
    if args.cpu_set:
        prefix = ["taskset", "-c", args.cpu_set]
    limit = ["prlimit", f"--as={args.memory_mib * 1024 * 1024}", "--"] if args.memory_mib else []
    rows = []
    for seed in args.seeds:
        generation_start = time.monotonic()
        contract = {}
        if args.profile:
            problem, contract = workload(args.profile, args.size, seed, args.budget_ms)
        else:
            problem = generate(args.jobs, args.trucks, seed, args.budget_ms)
        problem["config"]["parallelism"] = args.parallelism
        problem["config"]["max_iterations"] = args.max_iterations
        if args.reassignment_cost is not None:
            problem["config"]["reassignment_cost"] = args.reassignment_cost
        distinct_coordinates = len({tuple(p) for p in problem["travel"]["coordinates_m"]})
        if args.road_sites:
            # Shared sites on a directed travel matrix instead of unique planar points.
            road_travel(problem, args.road_sites, seed)
            distinct_coordinates = None
        generation_wall_s = time.monotonic() - generation_start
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
            case_started = time.monotonic()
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
            write_started = time.monotonic()
            digest = write(input_path, request)
            row = {"seed": seed, "case": case, "jobs": len(problem["jobs"]),
                "activities": sum(len(j["activities"]) for j in problem["jobs"]),
                "trucks": len(problem["vehicles"]), "locations": len(problem["locations"]), "input_sha256": digest,
                "workload_contract": contract,
                "distinct_coordinates": distinct_coordinates,
                "verified": False, "outcome": "not_run", "served_jobs": None, "unassigned": None,
                "dispatchable": None, "complete": False, "wall_s": None, "peak_rss_kib": None,
                "generation_wall_s": generation_wall_s,
                "input_write_wall_s": time.monotonic() - write_started}
            row["unavailable_trucks"] = len(unavailable)
            row["unavailable_drivers"] = sum(bool(d.get("forbidden_windows")) for d in problem["driver_policy"]["drivers"])
            start = time.monotonic()
            phase = "solve"
            try:
                # GNU time measures the child on Linux; replay is timed separately.
                timing = ["/usr/bin/time", "-f", "%M", "-o", str(directory / "rss.txt")] if platform.system() == "Linux" else []
                result = execute(prefix + timing + limit + [str(binary), "replan" if is_replan else "solve", str(input_path), str(output_path)],
                    environment, args.timeout)
                row["returncode"] = result.returncode
                row["wall_s"] = round(time.monotonic() - start, 3)
                row["wall_within_budget"] = row["wall_s"] <= args.budget_ms / 1000
                (directory / "stderr.txt").write_bytes(result.stderr)
                if timing and (directory / "rss.txt").exists():
                    values = (directory / "rss.txt").read_text().splitlines()
                    row["peak_rss_kib"] = int(values[-1]) if values and values[-1].isdigit() else None
                row["outcome"] = "process_failed"
                if result.returncode == 0:
                    phase = "replay"
                    replay_start = time.monotonic()
                    replay_mode = "validate-summary" if args.summary_replay else "validate-replan" if is_replan else "validate"
                    replay = execute(prefix + limit + [str(binary), replay_mode, str(input_path), str(output_path)],
                        environment, args.timeout)
                    row["replay_wall_s"] = round(time.monotonic() - replay_start, 3)
                    (directory / "replay.json").write_bytes(replay.stdout)
                    (directory / "replay-stderr.txt").write_bytes(replay.stderr)
                    row["output_sha256"] = sha(output_path)
                    row["replay_sha256"] = sha(directory / "replay.json")
                    if args.summary_replay:
                        summary = json.loads(replay.stdout) if replay.returncode == 0 else {}
                        row.update(summary)
                        row.update(verified=replay.returncode == 0 and summary.get("valid") is True,
                            outcome="verified" if replay.returncode == 0 and summary.get("valid") is True else "replay_failed")
                        row["complete"] = row["verified"] and row["unassigned"] == 0 and row["dispatchable"]
                    else:
                        payload = json.loads(output_path.read_text())
                        solution = payload["solution"] if is_replan else payload
                        metrics_from_solution(row, problem, solution, replay.returncode)
                        previous = solution if args.dynamic and row["verified"] else None
                        if is_replan:
                            row["reassigned_jobs"] = payload["audit"]["reassigned_jobs"]
                            row["changed_successors"] = payload["audit"]["changed_successors"]
                        del payload, solution
                    if contract.get("target_occupied_routes") is not None:
                        row["shape_satisfied"] = row["verified"] and row["used_trucks"] == contract["target_occupied_routes"]
                        row["complete"] = row["complete"] and row["shape_satisfied"]
            except subprocess.TimeoutExpired as error:
                (directory / "timeout-stderr.txt").write_bytes(error.stderr or b"")
                row.update(outcome="timeout", timeout_phase=phase)
                if phase == "solve":
                    row.update(wall_s=round(time.monotonic() - start, 3), wall_within_budget=False)
                else:
                    row["replay_wall_s"] = round(time.monotonic() - replay_start, 3)
                previous = None
            row["pipeline_wall_s"] = time.monotonic() - case_started
            row["input_unchanged"] = sha(input_path) == digest
            if not row["input_unchanged"]:
                row.update(verified=False, complete=False, outcome="input_changed")
            if platform.system() == "Linux":
                import resource
                row["supervisor_peak_rss_kib"] = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
            rows.append(row)
            # Write each receipt immediately so interruptions retain completed arms.
            write(args.output / "results.json", rows)
            print(json.dumps(row), flush=True)
            if row["outcome"] != "verified":
                break  # Do not invent the next revision after an unapplied event.
    return 0 if rows and all(r["complete"] for r in rows) else 1


def metrics_from_solution(row, problem, solution, returncode):
    used_ids = {r["vehicle_id"] for r in solution["routes"] if r["stops"]}
    row.update(verified=returncode == 0, outcome="verified" if returncode == 0 else "replay_failed",
        served_jobs=len(problem["jobs"]) - len(solution["unassigned"]),
        unassigned=len(solution["unassigned"]), dispatchable=solution["dispatchable"],
        used_trucks=len(used_ids),
        used_cargo_trucks=sum(v["id"] in used_ids and v["capacity"][2] == 0 for v in problem["vehicles"]),
        used_passenger_vehicles=sum(v["id"] in used_ids and v["capacity"][2] > 0 for v in problem["vehicles"]),
        solver_elapsed_ms=solution["statistics"]["elapsed_ms"],
        distance_m=solution["total_distance_m"], duration_s=solution["total_duration_s"],
        objective_cost=solution["objective_cost"],
        served_activities=sum(len(r["stops"]) for r in solution["routes"]))
    row["complete"] = row["verified"] and row["unassigned"] == 0 and row["dispatchable"]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--jobs", type=int)
    parser.add_argument("--trucks", type=int)
    parser.add_argument("--profile", choices=PROFILES)
    parser.add_argument("--size", type=int)
    parser.add_argument("--summary-replay", action="store_true")
    parser.add_argument("--memory-mib", type=int, help="Linux native address-space cap; recorded separately from measured RSS")
    parser.add_argument("--seeds", type=int, nargs="+", default=[1, 2, 3])
    parser.add_argument("--budget-ms", type=int, default=20000)
    parser.add_argument("--timeout", type=float, default=180)
    parser.add_argument("--kernel", choices=["0", "1", "auto", "hybrid"], default="auto")
    affinity = parser.add_mutually_exclusive_group()
    affinity.add_argument("--cpu", type=int)
    affinity.add_argument("--cpu-set", help="Linux taskset list, for example 2-17")
    parser.add_argument("--parallelism", type=int, default=1)
    parser.add_argument("--max-iterations", type=int, default=1000000)
    parser.add_argument("--binary-source-revision", help="Build provenance; unknown if omitted, never inferred from the runner checkout")
    parser.add_argument("--dynamic", action="store_true")
    parser.add_argument("--max-stops", type=int, help="Override each truck's activity limit to exercise occupied fleets")
    parser.add_argument("--reassignment-cost", type=float, help="Replans: price per job that leaves its previous vehicle (engine default when omitted; 0 disables)")
    parser.add_argument("--road-sites", type=int, help="Snap stops to this many shared sites and plan on a fictional directed travel matrix")
    parser.add_argument("--git", default="git", help="Use git.exe when WSL reads a Windows-created worktree")
    raise SystemExit(run(parser.parse_args()))
