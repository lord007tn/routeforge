"""Isolated fd17 route refinement for an already selected EURO dispatch set.

This module does not select requests, call HGS, or modify the current controller.
Its callback has controller.native_routes' signature, with a required warm floor.
"""
from __future__ import annotations

import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

# Absolute source root recorded in the historical build receipts (redacted).
RECORDED_LAB_PREFIX = os.environ.get("ROUTEFORGE_RECORDED_LAB_PREFIX", "/workspace/routing-engine-lab/")

LAB = Path(__file__).resolve().parents[2]
PACKAGE = LAB / "results/competition-round5/dynamic-empty-pair-ordinary01"
BINARY = PACKAGE / "target/release/examples/stall_nomination_memetic"
BINARY_SHA = "fd17d4fef779272e8d407189e6627e7fb793f96d98e2cb555b9b532d0e1aea57"
RECORD_PINS = {
    "BUILD-BINDING.json": "43c5dd903ee95848a2b5feab3d8fdde9f58fb305236f58b19e691adadf4c7958",
    "DECLARATION.json": "7293d8dbc75c96e9f691508cbe4a0727085fab6afea16cab5c5999c64a2f9b2a",
    "RECEIPT.json": "0e1b72e6e60b6b4cc6fed95a5e33e89babf80b5f0fe080059f87bb21b2c7a60d",
}
CHECKER_PINS = {
    "tools": ("third_party/euro-neurips-vrp-2022-quickstart/tools.py", "ea584fb797fda6257092f1070df0c490af07804d87ef494f74d04358b8afbdee"),
    "rich_replay": ("benchmarks/rich_replay.py", "d8d3a852d9cb836ceec49c91f6e857452594812f12f501e6c25095ff60d8c56c"),
    "rich_check": ("benchmarks/rich_check.py", "e3c4ca1d58081bc64d736e392c166210bb2ab2179d0ae3f51792cd09fb559be8"),
}
FIELDS = {"is_depot", "customer_idx", "request_idx", "coords", "demands", "capacity",
          "time_windows", "service_times", "duration_matrix", "must_dispatch"}
MAX_JOBS = 256  # Actual frozen split_population::supports, not the dispatch1500 guard.
MAX_SCALAR = (1 << 31) - 1
ADMISSION_RESERVE_S = .040
NATIVE_FINALIZATION_RESERVE_S = .150
MIN_LAUNCH_S = .010
PROFILE_ARGS = ["20", "40", "full", "0", "4", "14", "0", "8", "6", "8"]
SCHEMA = "independent-rust-warm-execution-v1"


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def write(path, value):
    with Path(path).open("x", encoding="utf-8") as stream:
        json.dump(value, stream, allow_nan=False, separators=(",", ":"))
        stream.write("\n")


def decode(path):
    def constant(value):
        raise ValueError("nonfinite JSON constant: " + value)
    def pairs(values):
        result = {}
        for key, value in values:
            if key in result:
                raise ValueError("duplicate JSON field: " + key)
            result[key] = value
        return result
    return json.loads(Path(path).read_bytes(), parse_constant=constant, object_pairs_hook=pairs)


def _integer(value, label, low=0, high=MAX_SCALAR):
    if type(value) is not int or not low <= value <= high:
        raise ValueError(label + " must be a bounded exact integer")
    return value


def _plain(value):
    if isinstance(value, dict):
        return {key: _plain(item) for key, item in value.items()}
    if isinstance(value, (list, tuple)):
        return [_plain(item) for item in value]
    if hasattr(value, "tolist"):
        return _plain(value.tolist())
    return value


def _instance(instance):
    """Refuse every field outside the original revealed cold-depot schema."""
    original = _plain(instance)
    if type(original) is not dict or set(original) != FIELDS:
        raise ValueError("only the exact revealed cold EURO instance fields are supported")
    n = len(original["demands"]) - 1
    if not 0 <= n <= 1500:
        raise ValueError("the revealed dispatch profile supports at most1500 observed requests")
    _integer(original["capacity"], "capacity", 1)
    for name in FIELDS - {"capacity", "duration_matrix"}:
        if type(original[name]) is not list or len(original[name]) != n + 1:
            raise ValueError("invalid observed vector: " + name)
    if (original["is_depot"] != [True] + [False] * n
            or any(type(x) is not bool for x in original["is_depot"] + original["must_dispatch"])):
        raise ValueError("exact single-depot/boolean mandatory flags required")
    requests = original["request_idx"]
    if (requests[0] != 0 or any(type(x) is not int or x < 0 or x >= 1 << 63 for x in requests)
            or any(a >= b for a, b in zip(requests, requests[1:]))):
        raise ValueError("global request identities must be distinct and ordered with depot0")
    for customer in original["customer_idx"]:
        _integer(customer, "physical catalogue identity")
    if original["customer_idx"][0] != 0:
        raise ValueError("physical depot identity must be0")
    for point in original["coords"]:
        if (type(point) is not list or len(point) != 2 or any(type(x) not in (int, float)
                or not math.isfinite(x) for x in point)):
            raise ValueError("finite original auxiliary coordinates required")
    for i, (demand, service, window) in enumerate(zip(original["demands"], original["service_times"], original["time_windows"])):
        _integer(demand, "demand", 0, original["capacity"])
        _integer(service, "service")
        if type(window) is not list or len(window) != 2:
            raise ValueError("one service-start window per request required")
        _integer(window[0], "window start")
        _integer(window[1], "window end", window[0])
        if i == 0 and (demand != 0 or service != 0):
            raise ValueError("nonzero depot load/service is outside this adapter")
    matrix = original["duration_matrix"]
    if type(matrix) is not list or len(matrix) != n + 1:
        raise ValueError("full original directed matrix required")
    for i, row in enumerate(matrix):
        if type(row) is not list or len(row) != n + 1:
            raise ValueError("directed matrix is not square")
        for value in row:
            _integer(value, "directed driving seconds")
        if row[i] != 0:
            raise ValueError("original matrix diagonal must be0")
    return original


def normalize(instance, initial):
    original = _instance(instance)
    n = len(original["demands"]) - 1
    if n > MAX_JOBS:
        raise ValueError("fd17 supports at most256 selected requests; no projection/truncation")
    floor = _plain(initial)
    if (type(floor) is not list or any(type(row) is not list or not row for row in floor)
            or any(type(j) is not int or not 1 <= j <= n for row in floor for j in row)
            or sorted(j for row in floor for j in row) != list(range(1, n + 1))):
        raise ValueError("provided warm floor must cover the exact selected request set once")
    return original, floor


def convert(original, floor, seed):
    """Keep request identity distinct from repeated physical catalogue identity."""
    n = len(original["demands"]) - 1
    requests, customers = original["request_idx"], original["customer_idx"]
    problem = {
        "schema_version": 1, "problem_type": "VRPTW",
        "locations": [f"request-node-{r}@catalogue-{c}" for r, c in zip(requests, customers)],
        "resources": ["units"],
        "travel": {"kind": "matrix", "distances_m": original["duration_matrix"], "durations_s": original["duration_matrix"]},
        "vehicles": [{"id": f"depot-vehicle-{i}", "start": 0, "end": 0, "capacity": [original["capacity"]],
                      "shift": {"start_s": original["time_windows"][0][0], "end_s": original["time_windows"][0][1]}}
                     for i in range(n)],
        "jobs": [{"id": f"request-{requests[i]}", "initial_load": [original["demands"][i]],
                  "activities": [{"id": "drop", "kind": "delivery", "load_change": [-original["demands"][i]],
                                  "places": [{"location": i, "service_s": original["service_times"][i],
                                              "windows": [{"start_s": original["time_windows"][i][0],
                                                           "end_s": original["time_windows"][i][1]}]}]}]}
                 for i in range(1, n + 1)],
        "objective": {"per_distance_m": 1, "per_duration_s": 0, "per_fuel_l": 0, "per_vehicle": 0},
        "config": {"parallelism": 1, "seed": seed, "time_limit_ms": 0, "max_iterations": 100000, "allow_partial": False},
        "provenance": {"matrix_source": "Original directed integer driving seconds; distance field is an objective proxy, not physical metres."},
    }
    hint = {"schema_version": 1, "status": "unverified_warm_hint", "dispatchable": False,
            "termination": "provided_current_route_floor", "unassigned": [], "unassigned_priority": 0,
            "total_distance_m": 0, "total_duration_s": 0, "total_fuel_used_l": 0, "objective_cost": 0,
            "statistics": {"elapsed_ms": 0, "search_elapsed_ms": 0, "iterations": 0,
                           "candidate_evaluations": 0, "workers": 0, "seed": seed}, "data": {}, "warnings": [],
            "routes": [{"vehicle_id": f"depot-vehicle-{v}", "stops": [{"job": j - 1, "activity": 0} for j in row],
                        "visits": [], "distance_m": 0, "duration_s": 0, "fuel_used_l": 0,
                        "fuel_added_l": 0, "objective_cost": 0} for v, row in enumerate(floor)]}
    return problem, hint


def _record_relative(name):
    prefix = RECORDED_LAB_PREFIX
    if not name.startswith(prefix):
        raise ValueError("frozen build source escaped the original lab")
    path = (LAB / name[len(prefix):]).resolve()
    source_root = (PACKAGE / "source").resolve()
    if not path.is_relative_to(source_root):
        raise ValueError("compiler source escaped the frozen package source root")
    return path.relative_to(source_root).as_posix()


def source_pins(binary):
    pins = {PACKAGE / name: digest for name, digest in RECORD_PINS.items()}
    _unchanged(pins)
    binding, declaration, receipt = [decode(PACKAGE / name) for name in ("BUILD-BINDING.json", "DECLARATION.json", "RECEIPT.json")]
    inventory = declaration["applied_source_inventory"]
    flat = {_record_relative(path): digest for path, digest in binding["actual_source_sha256"]["flat"].items()}
    compiled = {name: digest for name, digest in inventory.items() if name.endswith(".rs") and not name.endswith("/dynamic_empty_pair_v1_tests.rs")}
    if (len(inventory) != 28 or len(flat) != 24 or flat != compiled
            or binding["binary_sha256"] != BINARY_SHA or receipt["status"] != "passed"
            or receipt["all_attempted_children_reaped_and_groups_empty"] is not True):
        raise ValueError("frozen fd17 ordinary source/artifact binding differs")
    for name, digest in inventory.items():
        pins[PACKAGE / "source" / name] = digest
    pins[Path(binary)] = BINARY_SHA
    for relative, digest in CHECKER_PINS.values():
        pins[LAB / relative] = digest
    for name in ("rust_routes.py", "test_rust_routes.py", "protocol.md", "README.md"):
        path = Path(__file__).with_name(name)
        pins[path] = sha(path)
    _unchanged(pins)
    return pins


def native_identity(binary=None):
    """Read-only preflight proof for the external cohort's immutable closure."""
    executable = Path(binary) if binary is not None else BINARY
    pins = source_pins(executable)
    return {"schema": SCHEMA, "binary_path": str(executable), "binary_sha256": BINARY_SHA,
            "selected_request_limit": MAX_JOBS, "ordinary_source_files": 28, "compiled_rust_sources": 24,
            "production_source_files": 27, "original_cargo_argv_retained": False,
            "source_sha256": {str(path): digest for path, digest in pins.items()}}


def _unchanged(pins):
    for path, digest in pins.items():
        if path.is_symlink() or sha(path) != digest:
            raise ValueError("source/binary/input identity changed: " + str(path))


def _checkers():
    if not __debug__:
        raise ValueError("independent assertion-based checkers require Python without-O")
    loaded = {}
    for name, (relative, digest) in CHECKER_PINS.items():
        path = LAB / relative
        _unchanged({path: digest})
        module = sys.modules.get(name)
        if module is not None:
            if Path(module.__file__).resolve() != path.resolve():
                raise ValueError("foreign loaded checker: " + name)
        else:
            spec = importlib.util.spec_from_file_location(name, path)
            module = importlib.util.module_from_spec(spec)
            sys.modules[name] = module
            spec.loader.exec_module(module)
        loaded[name] = module
    return loaded["tools"], loaded["rich_check"].check


def group_members(pgid):
    """The private child session must contain no live process after reaping."""
    if not Path("/proc/self/stat").is_file():
        raise RuntimeError("Linux/proc is required for owned-group verification")
    members = []
    for path in Path("/proc").glob("[0-9]*/stat"):
        try:
            raw = path.read_text()
        except (FileNotFoundError, ProcessLookupError):
            continue
        tail = raw[raw.rfind(")") + 2:].split()
        if int(tail[2]) == pgid and tail[0] not in ("Z", "X"):
            members.append(int(path.parent.name))
    return sorted(members)


def _process_identity(pid):
    raw = Path(f"/proc/{pid}/stat").read_text()
    fields = raw[raw.rfind(")") + 2:].split()
    if int(fields[2]) != pid or int(fields[3]) != pid:
        raise RuntimeError("native child did not establish its private group/session")
    return {"start_ticks": int(fields[19]), "session_id": int(fields[3])}


def _run(command, cutoff, directory, environment, receipt, *, pass_fds=()):
    ledger = Path(environment.get("DYNAMIC_WARM_PROCESS_LOG", ""))
    if not ledger.is_absolute() or not ledger.is_dir() or ledger.is_symlink():
        raise ValueError("an existing absolute arm-owned DYNAMIC_WARM_PROCESS_LOG directory is required before launch")
    child = None
    with (directory / "native.stdout").open("xb") as out, (directory / "native.stderr").open("xb") as err:
        try:
            launch_options = {"start_new_session": True}
            if pass_fds:
                launch_options["pass_fds"] = pass_fds
            child = subprocess.Popen(command, stdout=out, stderr=err, env=environment, **launch_options)
            receipt.update(native_pid=child.pid, native_pgid=child.pid, native_reaped=False)
            marker = {"pid": child.pid, "pgid": child.pid, **_process_identity(child.pid),
                      "parent_pid": os.getpid(), "parent_pgid": os.getpgrp(),
                      "command": command, "cutoff": cutoff, "started": time.monotonic(), "directory": str(directory)}
            persistent = ledger / f"native-{os.getpid()}-{child.pid}.json"
            write(persistent, marker)
            receipt["persistent_process_marker"] = str(persistent)
            write(directory / "native-process.json", marker)
            try:
                child.wait(timeout=max(0., cutoff - time.monotonic()))
            except subprocess.TimeoutExpired:
                receipt["cancelled_at_owned_deadline"] = True
                try:
                    os.killpg(child.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                child.wait()
        finally:
            if child is not None:
                if child.poll() is None:
                    try:
                        os.killpg(child.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    child.wait()
                receipt.update(native_exit_code=child.returncode, native_reaped=True)
                remaining = group_members(child.pid)
                receipt["remaining_owned_processes"] = remaining
                if remaining:
                    os.killpg(child.pid, signal.SIGKILL)
                    raise RuntimeError("owned native group was not empty after leader reaping")


def admit(original, problem, result, tools, rich_check):
    n = len(original["demands"]) - 1
    if (type(result) is not dict or result.get("schema_version") != 1 or type(result.get("schema_version")) is not int
            or result.get("status") != "complete_feasible" or result.get("dispatchable") is not True
            or result.get("unassigned") != [] or type(result.get("routes")) is not list):
        raise ValueError("Rust output is not a complete canonical feasible solution")
    rows, vehicles = [], set()
    vehicle_ids = {v["id"] for v in problem["vehicles"]}
    def scalar(value, label):
        if type(value) not in (int, float) or not math.isfinite(value) or value < 0 or value != int(value):
            raise ValueError("invalid exact canonical scalar: " + label)
    for route in result["routes"]:
        if type(route) is not dict or route.get("vehicle_id") in vehicles or route.get("vehicle_id") not in vehicle_ids:
            raise ValueError("Rust output repeats or invents a physical depot vehicle")
        vehicles.add(route["vehicle_id"])
        if type(route.get("stops")) is not list or not route["stops"]:
            raise ValueError("published Rust routes must be nonempty")
        row = []
        for stop in route["stops"]:
            if (type(stop) is not dict or set(stop) != {"job", "activity"}
                    or type(stop["job"]) is not int or not 0 <= stop["job"] < n
                    or type(stop["activity"]) is not int or stop["activity"] != 0):
                raise ValueError("Rust output stop changed the selected job/activity domain")
            row.append(stop["job"] + 1)
        rows.append(row)
        for field in ("distance_m", "duration_s", "fuel_used_l", "fuel_added_l", "objective_cost"):
            scalar(route.get(field), field)
        if type(route.get("visits")) is not list:
            raise ValueError("complete canonical visits required")
        for visit in route["visits"]:
            if type(visit) is not dict:
                raise ValueError("canonical visit must be an object")
            for field in ("arrival_s", "service_start_s", "departure_s", "fuel_added_l", "distance_from_previous_m",
                          "driving_from_previous_s", "closure_wait_from_previous_s"):
                scalar(visit.get(field), field)
            if type(visit.get("load_after")) is not list or len(visit["load_after"]) != 1:
                raise ValueError("canonical load dimension changed")
            scalar(visit["load_after"][0], "load_after")
            _integer(visit.get("location"), "visit location", 0, n)
            if visit.get("place_index") is not None:
                _integer(visit["place_index"], "place index", 0, 0)
            if (visit.get("kind") not in ("start", "activity", "end") or visit.get("fuel_after_l") is not None
                    or visit["fuel_added_l"] != 0 or visit["closure_wait_from_previous_s"] != 0):
                raise ValueError("native output left the admitted cold/no-fuel visit domain")
    if sorted(j for row in rows for j in row) != list(range(1, n + 1)):
        raise ValueError("Rust output omitted or repeated selected requests")
    cost = tools.validate_static_solution(tools.lists_to_np(original), rows)
    for field in ("objective_cost", "total_distance_m", "total_duration_s", "total_fuel_used_l", "unassigned_priority"):
        scalar(result.get(field), field)
    if result["objective_cost"] != cost or result["total_distance_m"] != cost:
        raise ValueError("Rust objective differs from original directed-matrix replay")
    statistics = result.get("statistics")
    if (type(statistics) is not dict or set(statistics) != {"elapsed_ms", "search_elapsed_ms", "iterations", "candidate_evaluations", "workers", "seed"}
            or any(type(value) is not int or value < 0 for value in statistics.values())
            or statistics["workers"] != 1 or statistics["seed"] != problem["config"]["seed"]):
        raise ValueError("canonical native seed/worker/statistics identity differs")
    canonical = rich_check(problem, result)
    if canonical.get("valid") is not True or canonical.get("served_jobs") != n or canonical.get("unassigned_jobs") != 0:
        raise ValueError("independent original canonical replay failed")
    return rows, int(cost), canonical


def native_routes(instance, deadline, directory, seed, initial_solution=None, *, binary=None, runtime=None):
    """Refine the supplied exact-D floor; return one full verified incumbent."""
    started = time.monotonic()
    if type(deadline) not in (int, float) or not math.isfinite(deadline) or deadline <= started:
        raise TimeoutError("no remaining absolute execution budget")
    if runtime is not None and binary is not None:
        raise ValueError("an explicit runtime cannot override its sealed native binary")
    _integer(seed, "solver seed", 0, (1 << 31) - 1)
    directory = Path(directory)
    if not directory.is_dir() or any(directory.iterdir()):
        raise ValueError("native execution requires an existing empty owned directory")
    executable = Path(binary) if binary is not None else BINARY
    receipt = {"schema": SCHEMA, "backend": "independent_fd17_rust", "status": "running",
               "binary_sha256": BINARY_SHA, "absolute_deadline": deadline, "started": started,
               "admission_reserve_s": ADMISSION_RESERVE_S, "native_pid": None, "native_pgid": None,
               "native_finalization_reserve_s": NATIVE_FINALIZATION_RESERVE_S,
               "native_exit_code": None, "native_reaped": None, "cancelled_at_owned_deadline": False,
               "observed_exit_after_cutoff": False, "cutoff_output_status": "not_late",
               "remaining_owned_processes": [], "command": None, "search_budget_ms": 0,
               "candidate_cost": None, "floor_retained": True, "resource_valid": False,
               "postflight_passed": False, "error": None}
    pins = {}
    try:
        if (os.name != "posix" or not hasattr(os, "sched_getaffinity") or len(os.sched_getaffinity(0)) != 1):
            raise ValueError("independent route execution requires one inherited Linux CPU")
        if any(key.startswith(("LOCAL_", "ROUTEFORGE_", "GUIDED_")) for key in os.environ):
            raise ValueError("ambient algorithm controls are not registered")
        original, floor = normalize(instance, initial_solution)
        if runtime is None:
            pins = source_pins(executable)
            tools, rich_check = _checkers()
            bound_runtime = None
        else:
            from runtime_v2 import borrow_runtime
            bound_runtime = borrow_runtime(runtime)
            executable = Path(bound_runtime["executable"])
            tools, rich_check = bound_runtime["tools"], bound_runtime["rich_check"]
            receipt.update(runtime=bound_runtime["receipt"], instance_postflight_passed=False,
                           fixed_source_postflight="pending", phase_elapsed_s={})
        floor_cost = int(tools.validate_static_solution(tools.lists_to_np(original), floor)) if floor else 0
        problem, hint = convert(original, floor, seed)
        original_path, problem_path, hint_path = [directory / name for name in ("original-instance.json", "problem.json", "hint.json")]
        write(original_path, original)
        write(hint_path, hint)
        pins.update({original_path: sha(original_path), hint_path: sha(hint_path)})
        receipt.update(initial_cost=floor_cost, cost=floor_cost, selected_request_ids=original["request_idx"][1:],
                       physical_catalogue_ids=original["customer_idx"][1:], selected_requests=len(original["demands"]) - 1,
                       depot_vehicle_slots=len(problem["vehicles"]), initial_routes=floor)
        cutoff = deadline - ADMISSION_RESERVE_S
        allocated_at = time.monotonic()
        grant = math.floor((cutoff - NATIVE_FINALIZATION_RESERVE_S - allocated_at) * 1000)
        receipt["allocation_observed_at"] = allocated_at
        if runtime is not None:
            receipt["phase_elapsed_s"].update(prepare_s=allocated_at - started, native_wait_s=0.)
        admission_started = allocated_at
        best, best_cost = floor, floor_cost
        if len(problem["jobs"]) < 2 or grant < math.ceil(MIN_LAUNCH_S * 1000):
            write(problem_path, problem)
            pins[problem_path] = sha(problem_path)
            receipt["status"] = "verified_floor_small_instance" if len(problem["jobs"]) < 2 else "verified_floor_no_launch_budget"
        else:
            problem["config"]["time_limit_ms"] = grant
            write(problem_path, problem)
            command = [str(executable), "improve", str(problem_path), str(hint_path), str(directory / "solution.json"), *PROFILE_ARGS]
            receipt.update(command=command, search_budget_ms=grant, child_cutoff=cutoff)
            pins[problem_path] = sha(problem_path)
            environment = dict(os.environ, RAYON_NUM_THREADS="1", OMP_NUM_THREADS="1", OPENBLAS_NUM_THREADS="1", MKL_NUM_THREADS="1")
            if bound_runtime is None:
                _run(command, cutoff, directory, environment, receipt)
            else:
                native_wait_started = time.monotonic()
                _run(command, cutoff, directory, environment, receipt, pass_fds=bound_runtime["pass_fds"])
            receipt["observed_native_return_at"] = time.monotonic()
            if runtime is not None:
                receipt["phase_elapsed_s"]["native_wait_s"] = receipt["observed_native_return_at"] - native_wait_started
            admission_started = receipt["observed_native_return_at"]
            receipt["observed_exit_after_cutoff"] = receipt["observed_native_return_at"] >= cutoff
            _unchanged(pins)
            if receipt["cancelled_at_owned_deadline"]:
                if receipt["native_exit_code"] not in (-signal.SIGKILL, 0):
                    raise RuntimeError("native failed before owned deadline cancellation")
                receipt["status"] = "verified_floor_owned_deadline"
                output = directory / "solution.json"
                receipt["cutoff_output_status"] = "missing"
                if output.exists():
                    raw = output.read_bytes()
                    try:
                        late = decode(output)
                    except json.JSONDecodeError as error:
                        if not raw.strip():
                            receipt["cutoff_output_status"] = "empty"
                        elif error.msg == "Extra data" or not raw.startswith(b"{") or raw.rstrip().endswith(b"}"):
                            raise ValueError("cancelled child left malformed non-prefix output")
                        else:
                            receipt["cutoff_output_status"] = "unfinished_prefix"
                            receipt["partial_output_retained_only"] = True
                    else:
                        # A complete bad output cannot hide behind a timeout.
                        _, late_cost, _ = admit(original, problem, late, tools, rich_check)
                        if late_cost > floor_cost:
                            raise ValueError("late native output violated its incumbent floor")
                        receipt["late_complete_output_not_selected"] = True
                        receipt["cutoff_output_status"] = "complete_valid_not_selected"
            else:
                if receipt["native_exit_code"] != 0:
                    raise RuntimeError("native optimizer exited unsuccessfully")
                result = decode(directory / "solution.json")
                native = decode(directory / "native.stdout")
                if type(native) is not dict or native.get("statistics", {}).get("supported") is not True:
                    raise ValueError("native did not enter the frozen supported routing kernel")
                rows, cost, canonical = admit(original, problem, result, tools, rich_check)
                if cost > floor_cost:
                    raise ValueError("native violated the supplied verified incumbent floor")
                receipt.update(candidate_cost=cost, canonical_replay=canonical, native_statistics=native)
                if receipt["observed_exit_after_cutoff"]:
                    receipt.update(status="observed_late_complete_floor", cutoff_output_status="complete_valid_not_selected",
                                   late_complete_output_not_selected=True)
                elif cost < floor_cost:
                    best, best_cost = rows, cost
                    receipt["floor_retained"] = False
                    receipt["status"] = "verified_native_complete"
                else:
                    receipt["status"] = "verified_native_complete"
        _unchanged(pins)
        receipt.update(postflight_passed=runtime is None, cost=best_cost, routes=best,
                       elapsed_s=time.monotonic() - started, skipped=receipt["command"] is None)
        if runtime is not None:
            receipt["instance_postflight_passed"] = True
            receipt["phase_elapsed_s"]["admission_and_input_postflight_s"] = time.monotonic() - admission_started
        receipt["resource_valid"] = time.monotonic() <= deadline
        if not receipt["resource_valid"]:
            raise TimeoutError("execution preparation/replay/postflight exceeded its absolute deadline")
        write(directory / "receipt.json", receipt)
        if time.monotonic() > deadline:
            raise TimeoutError("execution receipt publication exceeded its absolute deadline")
        return [best], receipt
    except BaseException as error:
        receipt.update(status="failed", error=f"{type(error).__name__}: {error}", elapsed_s=time.monotonic() - started,
                       resource_valid=False)
        write(directory / "failure.json", receipt)
        raise


def execute(instance, initial_routes, directory, deadline, seed, *, binary=None, runtime=None):
    """Exact balanced._execute boundary: original epoch nodes in and out."""
    started = time.monotonic()
    if runtime is not None and binary is not None:
        raise ValueError("an explicit runtime cannot override its sealed native binary")
    original = _instance(instance)
    n = len(original["demands"]) - 1
    initial = _plain(initial_routes)
    if type(initial) is not list or any(type(row) is not list or not row for row in initial):
        raise ValueError("selected floor must be a list of nonempty ordered routes")
    selected = sorted(j for row in initial for j in row)
    if any(type(j) is not int or not 1 <= j <= n for j in selected) or len(selected) != len(set(selected)):
        raise ValueError("selected floor repeated or invented original epoch nodes")
    if len(selected) > MAX_JOBS:
        raise ValueError("fd17 cannot refine more than256 selected requests")
    directory = Path(directory)
    directory.mkdir(parents=True, exist_ok=False)
    nodes = [0] + selected
    inverse = {original_node: local for local, original_node in enumerate(nodes)}
    filtered = {key: (value if key == "capacity" else
                     [[value[a][b] for b in nodes] for a in nodes] if key == "duration_matrix" else
                     [value[a] for a in nodes]) for key, value in original.items()}
    local_floor = [[inverse[j] for j in row] for row in initial]
    write(directory / "original-instance.json", original)
    write(directory / "selected-mapping.json", [{"local_node": local, "epoch_node": node,
          "request_id": original["request_idx"][node], "catalogue_id": original["customer_idx"][node]}
          for local, node in enumerate(nodes)])
    original_sha = sha(directory / "original-instance.json")
    native_dir = directory / "native"
    native_dir.mkdir()
    if runtime is None:
        snapshots, native = native_routes(filtered, deadline, native_dir, seed, initial_solution=local_floor,
                                          binary=binary)
    else:
        snapshots, native = native_routes(filtered, deadline, native_dir, seed, initial_solution=local_floor,
                                          runtime=runtime)
    rows = [[nodes[j] for j in row] for row in snapshots[0]]
    if sorted(j for row in rows for j in row) != selected or sha(directory / "original-instance.json") != original_sha:
        raise ValueError("execution changed original input or selected request coverage")
    receipt = {"schema": SCHEMA, "backend": "independent_fd17_rust", "skipped": native["skipped"],
               "initial_cost": native["initial_cost"], "cost": native["cost"], "selected_original_nodes": selected,
               "native": native, "original_instance_sha256": original_sha,
               "elapsed_s": time.monotonic() - started, "resource_valid": time.monotonic() <= deadline}
    write(directory / "receipt.json", receipt)
    if time.monotonic() > deadline:
        receipt.update(resource_valid=False, error="execution mapping/receipt publication exceeded its absolute deadline")
        write(directory / "failure.json", receipt)
        raise TimeoutError("selected-D mapping and final receipt exceeded the absolute execution deadline")
    return rows, receipt
