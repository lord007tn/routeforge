#!/usr/bin/env python3
"""Native EURO controller replay; compare dispatch policies with identical HGS.

No future realized requests or hindsight solutions are consulted. The new
due-neighbor rule only groups currently observed feasible pairs with due work.
Competition dispatch waves are a separate model from live onboard route repair.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import itertools
import json
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
import time

LAB = Path(__file__).resolve().parents[1]
REPO = LAB / "third_party/euro-neurips-vrp-2022-quickstart"


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def due_neighbor(observation, rng):
    """Independent simple rule; no copied RegretPolicy implementation."""
    import numpy as np
    due = observation["must_dispatch"].copy()
    due[0] = True
    matrix = observation["duration_matrix"]
    windows = observation["time_windows"]
    service = observation["service_times"]
    demand = observation["demands"]
    due_customers = np.flatnonzero(due)[1:]
    selected = due.copy()

    def feasible_pair(order):
        clock, previous = 0, 0
        for customer in order:
            clock = max(clock + matrix[previous, customer], windows[customer, 0])
            if clock > windows[customer, 1]:
                return False
            clock += service[customer]
            previous = customer
        return clock + matrix[previous, 0] <= windows[0, 1]

    for customer in np.flatnonzero(~due):
        direct = matrix[0, customer] + matrix[customer, 0]
        for other in due_customers:
            if demand[customer] + demand[other] > observation["capacity"]:
                continue
            detour_before = matrix[0, customer] + matrix[customer, other] - matrix[0, other]
            detour_after = matrix[other, customer] + matrix[customer, 0] - matrix[other, 0]
            if ((detour_before <= .35 * direct and feasible_pair([customer, other]))
                    or (detour_after <= .35 * direct and feasible_pair([other, customer]))):
                selected[customer] = True
                break
    result = {}
    for key, value in observation.items():
        if key in {"observation", "static_info"}:
            continue
        if key == "capacity":
            result[key] = value
        elif key == "duration_matrix":
            result[key] = value[selected][:, selected]
        else:
            result[key] = value[selected]
    return result


def rust_backend(engine):
    """Preserve the official static subproblem and check both output formats."""
    epoch = 0

    def solve(instance, time_limit=3600, tmp_dir="tmp", seed=1, initial_solution=None):
        nonlocal epoch
        import tools
        count = len(instance["coords"]) - 1
        if not count:
            yield [], 0
            return
        epoch += 1
        directory = Path(tmp_dir) / f"epoch-{epoch:02d}"
        directory.mkdir(parents=True, exist_ok=True)
        matrix = instance["duration_matrix"].tolist()
        jobs = [{"id": f"request-{i}", "initial_load": [int(instance["demands"][i])],
                 "activities": [{"id": "drop", "kind": "delivery", "load_change": [-int(instance["demands"][i])],
                                 "places": [{"location": i, "service_s": int(instance["service_times"][i]),
                                             "windows": [{"start_s": int(instance["time_windows"][i, 0]),
                                                          "end_s": int(instance["time_windows"][i, 1])}]}]}]}
                for i in range(1, count + 1)]
        search_ms = max(int(time_limit - 2), 1) * 1000
        problem = {"locations": [f"node-{i}" for i in range(count + 1)], "resources": ["units"],
                   "travel": {"kind": "matrix", "distances_m": matrix, "durations_s": matrix},
                   "vehicles": [{"id": f"vehicle-{i}", "start": 0, "end": 0, "capacity": [int(instance["capacity"])],
                                 "shift": {"start_s": int(instance["time_windows"][0, 0]),
                                           "end_s": int(instance["time_windows"][0, 1])}} for i in range(1, count + 1)],
                   "jobs": jobs, "config": {"parallelism": 1, "seed": seed, "time_limit_ms": search_ms,
                                              "max_iterations": 100000, "allow_partial": False},
                   "provenance": {"matrix_source": "Official directed integer driving seconds reused as proxy objective weights in distance field; no physical metre interpretation."}}
        hint = {"schema_version": 1, "status": "unverified_singleton_hint", "dispatchable": False,
                "termination": "hint", "unassigned": [], "unassigned_priority": 0,
                "total_distance_m": 0, "total_duration_s": 0, "total_fuel_used_l": 0, "objective_cost": 0,
                "statistics": {"elapsed_ms": 0, "search_elapsed_ms": 0, "iterations": 0,
                               "candidate_evaluations": 0, "workers": 0, "seed": seed}, "data": {}, "warnings": [],
                "routes": [{"vehicle_id": f"vehicle-{i}", "stops": [{"job": i - 1, "activity": 0}],
                            "visits": [], "distance_m": 0, "duration_s": 0, "fuel_used_l": 0,
                            "fuel_added_l": 0, "objective_cost": 0} for i in range(1, count + 1)]}
        problem_path, hint_path, result_path = [directory / name for name in ["problem.json", "hint.json", "solution.json"]]
        problem_path.write_text(json.dumps(problem))
        hint_path.write_text(json.dumps(hint))
        started = time.perf_counter()
        subprocess.run([str(engine), "improve", str(problem_path), str(hint_path), str(result_path)],
                       check=True, stdout=sys.stderr, timeout=time_limit)
        subprocess.run([str(engine), "validate", str(problem_path), str(result_path)],
                       check=True, stdout=sys.stderr, timeout=time_limit)
        solution = json.loads(result_path.read_text())
        if solution["unassigned"]:
            raise ValueError("Rust returned incomplete selected dispatch coverage")
        routes = [[stop["job"] + 1 for stop in route["stops"]] for route in solution["routes"] if route["stops"]]
        cost = tools.validate_static_solution(instance, routes)
        if solution["objective_cost"] != cost:
            raise ValueError("Rust proxy objective differs from official driving-time objective")
        (directory / "receipt.json").write_text(json.dumps({"epoch_static_requests": count,
            "search_budget_ms": search_ms, "rust_and_external_validation_wall_s": time.perf_counter() - started,
            "official_cost": int(cost), "rust_statistics": solution["statistics"],
            "problem_sha256": sha(problem_path), "result_sha256": sha(result_path)}) + "\n")
        yield routes, cost

    return solve


def solver(policy, temporary, backend="hgs", engine=None):
    sys.path.insert(0, str(REPO))
    import numpy as np
    if not hasattr(np, "bool8"):
        np.bool8 = np.bool_  # Compatibility spelling only; not an algorithm change.
    from baselines.strategies import STRATEGIES
    STRATEGIES["due_neighbor"] = due_neighbor
    if backend == "routeforge":
        from types import SimpleNamespace
        import solver as official
        from environment import ControllerEnvironment
        official.solve_static_vrptw = rust_backend(Path(engine))
        args = SimpleNamespace(strategy=policy, verbose=True, tmp_dir=temporary, solver_seed=1)
        official.run_baseline(args, ControllerEnvironment(sys.stdin, sys.stdout), strategy=STRATEGIES[policy])
        return
    sys.argv = [str(REPO / "solver.py"), "--strategy", policy,
                "--verbose", "--tmp_dir", temporary]
    runpy.run_path(str(REPO / "solver.py"), run_name="__main__")


def replay(instance, seed, epoch_limit, actions):
    sys.path.insert(0, str(REPO))
    import numpy as np
    import tools
    from environment import VRPEnvironment
    env = VRPEnvironment(seed, tools.read_vrplib(str(instance)), epoch_limit)
    observation, _ = env.reset()
    epochs = []
    total = 0
    done = False
    while not done:
        epoch = observation["current_epoch"]
        action = actions[str(epoch)]
        row = {"epoch": epoch, "observed_requests": len(observation["epoch_instance"]["request_idx"]) - 1,
               "must_dispatch": int(observation["epoch_instance"]["must_dispatch"].sum()),
               "dispatched": sum(map(len, action))}
        observation, reward, done, info = env.step([np.array(route, dtype=int) for route in action])
        if info["error"]:
            raise ValueError(info["error"])
        row["cost"] = int(-reward)
        epochs.append(row)
        total -= int(reward)
    return {"valid": True, "cost": total, "epochs": epochs}


def run(args):
    root = LAB / "results/competitive-dynamic" / args.run_name
    root.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(__file__, root / "wrapper.source.py")
    engine = None
    if "routeforge" in args.backends:
        if not args.routeforge:
            raise ValueError("--routeforge is required for the Rust backend")
        engine = root / "bin" / sha(args.routeforge) / "routeforge"
        engine.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(args.routeforge, engine)
        engine.chmod(0o755)
    instance = REPO / "instances" / args.instance
    report = {"created_utc": datetime.now(timezone.utc).isoformat(), "instance": args.instance,
        "instance_sha256": sha(instance), "seeds": args.seeds, "epoch_budget_s": args.epoch_seconds,
        "cpu_affinity": args.cores, "policies": args.policies, "backends": args.backends,
        "rust_binary_sha256": sha(engine) if engine else None,
        "source_revision": subprocess.check_output(["git", "-C", str(REPO), "rev-parse", "HEAD"], text=True).strip(),
        "controller_sha256": sha(REPO / "controller.py"), "solver_sha256": sha(REPO / "solver.py"),
        "hgs_binary_sha256": sha(REPO / "baselines/hgs_vrptw/genvrp"),
        "policy_code_sha256": sha(Path(__file__)),
        "notes": ["Official controller and environment are unchanged; solutions are independently replayed through a fresh environment.",
            "The official static HGS subtracts 2 seconds and enforces a minimum of 1 second per epoch; this is not a full epoch-budget HGS search.",
            "Threshold0.35 was fixed before these day seeds; no training, future-arrival lookahead or hindsight oracle is used.",
            "Competition model dispatches new depot routes with unlimited vehicles; it does not model already-onboard moving vehicles or locked prefixes.",
            "Official instances are CC BY-NC4.0 research data; code is MIT."], "rows": []}
    for seed, backend, policy in itertools.product(args.seeds, args.backends, args.policies):
            directory = root / f"seed-{seed}" / backend / policy
            directory.mkdir(parents=True, exist_ok=True)
            command = ["/usr/bin/time", "-f", "%e,%U,%S,%M", "-o", str(directory / "process.resource"),
                "taskset", "-c", args.cores, sys.executable, str(REPO / "controller.py"),
                "--instance", str(instance), "--instance_seed", str(seed), "--epoch_tlim", str(args.epoch_seconds),
                "--timeout", "180", "--", sys.executable, str(Path(__file__).resolve()), "solver", policy, str(directory / "tmp"), backend, str(engine)]
            started = time.perf_counter()
            with (directory / "controller.stdout").open("w") as stdout, (directory / "controller.stderr").open("w") as stderr:
                execution = subprocess.run(command, cwd=REPO, stdout=stdout, stderr=stderr, timeout=200)
            row = {"seed": seed, "backend": backend, "policy": policy, "process_exit_code": execution.returncode,
                   "full_process_wall_s": time.perf_counter() - started,
                   "process_resource": (directory / "process.resource").read_text().strip(), "command": command}
            if execution.returncode == 0:
                text = (directory / "controller.stdout").read_text()
                row["reported_cost"] = int(re.search(r"Cost of solution: (\d+)", text).group(1))
                actions = json.loads(text.split("Solution:\n", 1)[1].strip())
                (directory / "actions.json").write_text(json.dumps(actions) + "\n")
                verification = replay(instance, seed, args.epoch_seconds, actions)
                row["independent_replay"] = verification
                if verification["cost"] != row["reported_cost"]:
                    raise ValueError("controller/replay cost mismatch")
            report["rows"].append(row)
            (root / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
            print({key: row.get(key) for key in ["seed", "backend", "policy", "process_exit_code", "reported_cost", "full_process_wall_s"]}, flush=True)
    lines = ["# Native EURO dispatch experiment", "", "Official controller, observed-day seeds and epoch budget for every policy/backend. Both backends receive max(epoch limit - 2, 1) seconds static search allocation, one core. No future realized requests are used.", "",
             "| Day seed | Backend | Policy | Total route cost | Full day process s | Native replay valid |", "|---:|---|---|---:|---:|---|"]
    for row in report["rows"]:
        lines.append(f"| {row['seed']} | {row['backend']} | {row['policy']} | {row.get('reported_cost','failed')} | {row['full_process_wall_s']:.3f} | {row.get('independent_replay',{}).get('valid',False)} |")
    lines += ["", *["- " + note for note in report["notes"]], ""]
    (root / "REPORT.md").write_text("\n".join(lines))
    if any(row["process_exit_code"] != 0 for row in report["rows"]):
        raise SystemExit(1)


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "solver":
        solver(sys.argv[2], sys.argv[3], sys.argv[4] if len(sys.argv) > 4 else "hgs", sys.argv[5] if len(sys.argv) > 5 else None)
    else:
        parser = argparse.ArgumentParser(description=__doc__)
        parser.add_argument("--instance", default="ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt")
        parser.add_argument("--seeds", nargs="+", type=int, default=[17, 29, 47])
        parser.add_argument("--policies", nargs="+", choices=["greedy", "lazy", "due_neighbor"], default=["greedy", "lazy", "due_neighbor"])
        parser.add_argument("--epoch-seconds", type=int, default=3)
        parser.add_argument("--backends", nargs="+", choices=["hgs", "routeforge"], default=["hgs"])
        parser.add_argument("--routeforge", type=Path)
        parser.add_argument("--cores", default="16")
        parser.add_argument("--run-name", default="euro-dispatch-v1")
        run(parser.parse_args())
