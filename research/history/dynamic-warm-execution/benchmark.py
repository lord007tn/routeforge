#!/usr/bin/env python3
"""Four seed31 worlds comparing execution backends behind one cached planner."""
import argparse
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
import time
from types import SimpleNamespace

HERE = Path(__file__).resolve().parent
LAB = HERE.parents[1]
DISPATCH = LAB / "engines/dispatch-search"
ROOT = LAB / "results/competition-round5/dynamic-warm-execution/development-31"
CONTROLLER = HERE / "run_controller.py"
STRICT_HGS_EXECUTION = False
PROFILE, SEED = "dynamic-warm-execution-v1", 31
ESTIMATOR_SHA = "c8f1e5180da6f501a9e865278a959cd21f8254f2305d8eb329e7fda3a0619255"
HGS_SHA = "7ace54f0a2dd5f7211963fa955361e0f83256bb8ebdb4e24129518f3cb3f9361"
REFERENCE_SHA = "6bb2008ce7aacb1e87f9ee0496be83883f459dc6db6cbdde0cea6398a1cdd71e"
EURO_POOL_SHA = "906499d9e843f55115c6e75424a974e8ef7aff5fa1fc1e604144bc79c658d6fa"
CASES = ((258, "ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt", ("rust", "hgs")),
         (458, "ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt", ("hgs", "rust")))
DEVELOPMENT_PINS = {
    258: "119dce9a6ec44f59e057b19c55a17aec674562a7d109ce9ec983cc189e684412",
    458: "485bc7f11152b088f41ac2bd4d934a91412f22e8b9955572dd6f1bb23d25bd98"}
READINESS = LAB / "results/competition-round5/dynamic-warm-execution/real-child-preflight-01/summary.json"
READINESS_SHA = "ROOT_TO_PIN"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def load(path):
    return json.loads(Path(path).read_bytes())


def save(path, value):
    Path(path).write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")


def finite(value):
    return type(value) in (int, float) and math.isfinite(value) and value >= 0


def digest_json(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()).hexdigest()


def unchanged(pins):
    for path, digest in pins.items():
        require(not Path(path).is_symlink() and sha(path) == digest, "registered source/input/binary changed: " + str(path))


def module(name, path, expected=None):
    if expected is not None:
        require(sha(path) == expected, "reviewed source version differs: " + str(path))
    spec = importlib.util.spec_from_file_location(name, path)
    result = importlib.util.module_from_spec(spec)
    sys.modules[name] = result
    spec.loader.exec_module(result)
    return result


def dependencies():
    sys.path[:0] = [str(DISPATCH), str(LAB / "engines/route-master"), str(HERE)]
    require(sha(LAB / "engines/route-master/euro_pool.py") == EURO_POOL_SHA, "reviewed EURO helper changed before import")
    benchmark = module("warm_dispatch_benchmark", DISPATCH / "benchmark.py")
    require(sha(Path(benchmark.euro_pool.__file__)) == EURO_POOL_SHA
            and sha(benchmark.euro_pool.REFERENCE_PATH) == REFERENCE_SHA, "reviewed EURO reference/helper changed")
    return SimpleNamespace(benchmark=benchmark, euro=benchmark.euro_pool, reference=benchmark.euro_pool.reference(),
                           rust=module("warm_execution_adapter", HERE / "rust_routes.py"),
                           trajectory=module("trajectory", DISPATCH / "trajectory.py"))


def readiness(result, rust_sha, controller_sha, adapter_sha):
    require(result.get("schema") == "dynamic-warm-real-child-v1" and result.get("passed") is True
            and result.get("binary_sha256") == rust_sha and result.get("estimator_binary_sha256") == ESTIMATOR_SHA
            and result.get("adapter_source_sha256") == adapter_sha and result.get("run_controller_source_sha256") == controller_sha
            and all(result.get(key) is True for key in ("native_invoked", "reaped", "hint_coverage_verified"))
            and result.get("native_status") == "verified_native_complete",
            "source-bound actual warm-child readiness has not passed")


def preflight(helpers):
    """Old seed27 receipts bind identities only, never inherited resource wins."""
    native = helpers.rust.native_identity()
    require(native["binary_sha256"] == helpers.rust.BINARY_SHA and native["selected_request_limit"] == 256
            and native["production_source_files"] == 27 and native["compiled_rust_sources"] == 24,
            "frozen route refiner omitted its restricted source/domain identity")
    watched = {Path(path): digest for path, digest in native["source_sha256"].items()}
    baseline, estimator, official, instances = None, None, None, {}
    for size, instance, _ in CASES:
        archive = LAB / f"results/competition-round5/dispatch-search/trajectory-timebox-development-v1-27-{size}"
        summary = archive / "summary.json"
        require(sha(summary) == DEVELOPMENT_PINS[size], "c8 development identity receipt changed")
        prior = load(summary)
        require(prior.get("instance") == instance and prior.get("estimator_binary_sha256") == ESTIMATOR_SHA
                and prior.get("hgs_binary_sha256") == HGS_SHA and prior.get("postflight_identity_check") == "passed",
                "c8 development receipt has different binary/input identity")
        if baseline is None:
            baseline, official = prior["estimator_source_sha256"], prior["official_sha256"]
        require(prior["estimator_source_sha256"] == baseline and prior["official_sha256"] == official,
                "the two c8 identity closures differ")
        require(sha(helpers.euro.REFERENCE_PATH.with_name("verify_world.py")) == prior["source_sha256"]["verify_world.py"],
                "reviewed independent revealed-world verifier changed")
        watched[summary] = DEVELOPMENT_PINS[size]
        for name, digest in baseline.items():
            watched[archive / "source" / name] = digest
        candidate = archive / "binaries" / ("dispatch-columns-" + ESTIMATOR_SHA[:16])
        watched[candidate] = ESTIMATOR_SHA
        estimator = estimator or candidate
        path = helpers.euro.REPO / "instances" / instance
        instances[size] = path
        watched[path] = prior["instance_sha256"]
    for name, digest in official.items():
        watched[helpers.euro.REPO / name] = digest
    hgs = helpers.euro.REPO / "baselines/hgs_vrptw/genvrp"
    watched[hgs] = HGS_SHA
    sources = helpers.benchmark.executed_sources("trajectory", trajectory_timebox=True)
    sources += [HERE / name for name in ("benchmark.py", "test_benchmark.py", "rust_routes.py", "test_rust_routes.py", "protocol.md", "README.md")]
    sources.append(CONTROLLER)
    qa_script, qa_result = helpers.benchmark.TIMEBOX_REAL_CHILD_SCRIPT, helpers.benchmark.TIMEBOX_REAL_CHILD_RESULT
    qa_sources = {name: sha(DISPATCH / name) for name in ("trajectory.py", "test_trajectory.py")}
    qa_sources[qa_script.name] = sha(qa_script)
    helpers.benchmark.validate_timebox_real_child_qa(load(qa_result), qa_sources)
    sources += [qa_script, qa_result, READINESS]
    require(re.fullmatch(r"[0-9a-f]{64}", READINESS_SHA) is not None and sha(READINESS) == READINESS_SHA,
            "ROOT_TO_PIN: passed actual warm-child readiness receipt is not pinned")
    readiness(load(READINESS), helpers.rust.BINARY_SHA, sha(CONTROLLER), sha(HERE / "rust_routes.py"))
    watched.update({path: sha(path) for path in sources})
    unchanged(watched)
    binaries = {"estimator": estimator, "rust": Path(native["binary_path"]), "hgs": hgs}
    plan = {"profile": PROFILE, "world_seed": SEED, "cpu_affinity": [16], "num_workers": 1,
            "epoch_budget_s": 3, "planning_cap_s": .30, "execution_deadline_from_observation_s": 2.65,
            "estimator_binary_sha256": ESTIMATOR_SHA, "rust_binary_sha256": helpers.rust.BINARY_SHA,
            "hgs_binary_sha256": HGS_SHA, "native_identity": native,
            "reference_usage": "seed27 source/input/binary identity only; historical resources and scores not inherited",
            "source_sha256": {path.relative_to(LAB).as_posix(): digest for path, digest in watched.items()
                              if path not in set(binaries.values()) | set(instances.values())},
            "input_sha256": {str(size): watched[path] for size, path in instances.items()},
            "binary_original_paths": {name: str(path) for name, path in binaries.items()},
            "resource_preflight": {"path": READINESS.relative_to(LAB).as_posix(), "sha256": sha(READINESS)},
            "notes": ["Known seen world31 is a fresh measurement, not unseen confirmation.",
                      "No new address-space or whole-day CPU cap; one CPU affinity and observed GNU resources.",
                      "Cold depot dispatch waves with fixed selected routes; no moving/onboard fleet claim."]}
    return plan, watched, binaries, instances


def submissions_valid(submissions, epochs):
    require(len(submissions) == len(epochs) and len(epochs) > 0, "epoch submission/replay inventory differs")
    for ordinal, item in enumerate(submissions):
        require(type(item.get("submission")) is int and item["submission"] == ordinal and item.get("strict_limit_s") == 3
                and item.get("within_limit") is True and finite(item.get("elapsed_s")) and item["elapsed_s"] <= 3,
                "strict observation-through-flush submission deadline failed")


def process_usage(text):
    require(isinstance(text, str) and bool(text.strip()), "GNU process resource record is missing")
    values = text.strip().splitlines()[-1].split(",")
    require(len(values) == 4, "GNU process resource record is missing")
    elapsed, user, system = map(float, values[:3])
    require(all(finite(value) for value in (elapsed, user, system)) and values[3].isdecimal(), "GNU process resource domain differs")
    return {"elapsed_s": elapsed, "user_s": user, "system_s": system, "peak_rss_kib": int(values[3])}


def boundary_signature(observation, receipt, action, backend, tools):
    instance = observation["epoch_instance"]
    execution = receipt["execution"]
    boundary = execution.get("route_refiner", {})
    require(boundary.get("kind") == backend and boundary.get("profile") == PROFILE
            and finite(boundary.get("absolute_execution_deadline")), "actual routing backend/deadline boundary differs")
    floor = boundary.get("supplied_initial_routes")
    n = len(instance["request_idx"]) - 1
    require(type(floor) is list and all(type(row) is list and row for row in floor)
            and all(type(j) is int and 1 <= j <= n for row in floor for j in row), "supplied execution floor has invalid epoch nodes")
    selected = sorted(j for row in floor for j in row)
    require(len(selected) == len(set(selected)) and execution.get("selected_original_nodes") == selected,
            "execution changed or duplicated the planned dispatch set")
    array_instance = tools.lists_to_np(instance)
    floor_cost = int(tools.validate_static_solution(array_instance, floor, allow_skipped_customers=True)) if floor else 0
    cost = int(tools.validate_dynamic_epoch_solution(array_instance, action))
    require(type(execution.get("cost")) is int and type(execution.get("initial_cost")) is int
            and execution["initial_cost"] == floor_cost and execution["cost"] == cost <= floor_cost
            and receipt.get("native_execution_cost") == receipt.get("cost") == cost,
            "execution changed the original objective or violated its supplied floor")
    ids = instance["request_idx"]
    require(sorted(j for row in action for j in row) == [ids[j] for j in selected], "action changed global request coverage")
    remaining = receipt.get("execution_budget_remaining_at_start_s")
    require(finite(remaining) and math.isclose(remaining + receipt["planning_elapsed_s"], 2.65, abs_tol=1e-6),
            "execution received another observation-relative allocation")
    return {"epoch": observation["current_epoch"], "dispatch": [ids[j] for j in selected],
            "supplied_initial_routes": [[ids[j] for j in row] for row in floor], "floor_cost": floor_cost,
            "observed_instance_sha256": digest_json(instance)}


def runtime_startup(startup, expected):
    """Bind source content and the actual driver's process-local sealed FD."""
    fields = {"schema", "binary_sha256", "source_sha256", "runtime_id", "binary_original_path",
              "creator_pid", "executable", "memfd", "required_seals", "seals", "source_validation", "prepared_elapsed_s"}
    require(type(startup) is dict and set(startup) == fields and type(expected) is dict,
            "runtime startup schema differs")
    for value in (startup, expected):
        sources = value.get("source_sha256")
        require(value.get("schema") == "warm-execution-runtime-v2" and type(sources) is dict and bool(sources)
                and all(type(name) is str and type(digest) is str and re.fullmatch(r"[0-9a-f]{64}", digest)
                        for name, digest in sources.items()), "runtime fixed-source content map differs")
        content = {key: value[key] for key in ("schema", "binary_sha256", "source_sha256")}
        require(type(value.get("runtime_id")) is str and value["runtime_id"] == digest_json(content),
                "runtime content ID does not bind its full source map")
    require(all(startup[key] == expected[key] for key in
                ("schema", "runtime_id", "binary_sha256", "source_sha256", "binary_original_path", "source_validation"))
            and startup["source_validation"] == "startup_full_sha256_loaded_checkers_final_full_sha256_required"
            and type(startup["creator_pid"]) is int and startup["creator_pid"] > 1
            and type(startup["memfd"]) is int and startup["memfd"] >= 0
            and startup["executable"] == f"/proc/self/fd/{startup['memfd']}"
            and type(startup["required_seals"]) is int and startup["required_seals"] == expected["required_seals"] == 15
            and type(startup["seals"]) is int and startup["seals"] >= 0 and startup["seals"] & 15 == 15
            and finite(startup["prepared_elapsed_s"]), "runtime source/binary/process/immutable-seal binding differs")
    return startup


def runtime_world_proof(directory, expected):
    startup = runtime_startup(load(directory / "runtime-startup.json"), expected)
    final = load(directory / "runtime-final.json")
    require(type(final) is dict and set(final) == {"schema", "runtime_id", "full_source_postflight_passed", "checked_files", "elapsed_s"}
            and final["schema"] == startup["schema"] and final["runtime_id"] == startup["runtime_id"]
            and final["full_source_postflight_passed"] is True and type(final["checked_files"]) is int
            and final["checked_files"] == len(startup["source_sha256"]) and finite(final["elapsed_s"]),
            "runtime full-source final postflight is absent or incomplete")
    return startup


def strict_hgs_execution(directory, observation, receipt, action, *, execution_directory=None):
    """A supplied cutoff or a later 3s submission is not a full-adapter proof."""
    execution_directory = directory / "execution" if execution_directory is None else Path(execution_directory)
    require(not (execution_directory / "strict-hgs-failure.json").exists(),
            "retained strict HGS failure cannot be superseded by a success receipt")
    execution = receipt["execution"]
    proof = execution.get("strict_execution")
    fields = {"schema", "status", "started_at", "underlying_returned_at", "receipt_publication_started_at",
              "finished_at", "elapsed_s", "absolute_deadline", "collection_deadline", "admission_reserve_s",
              "receipt_publication_checked", "resource_valid"}
    require(type(proof) is dict and set(proof) == fields and proof.get("schema") == "warm-hgs-execution-strict-v1"
            and proof.get("status") == "passed" and proof.get("resource_valid") is True
            and proof.get("receipt_publication_checked") is True and execution.get("resource_valid") is True,
            "complete strict HGS execution timing is missing")
    clocks = ("started_at", "underlying_returned_at", "receipt_publication_started_at", "finished_at", "elapsed_s",
              "absolute_deadline", "collection_deadline", "admission_reserve_s")
    require(all(finite(proof[name]) for name in clocks)
            and proof["absolute_deadline"] == execution["route_refiner"]["absolute_execution_deadline"]
            and proof["admission_reserve_s"] == .040
            and proof["collection_deadline"] == proof["absolute_deadline"] - .040
            and proof["started_at"] < proof["collection_deadline"]
            and proof["started_at"] <= proof["underlying_returned_at"] <= proof["receipt_publication_started_at"] <= proof["finished_at"] <= proof["absolute_deadline"]
            and proof["elapsed_s"] <= 2.65 and finite(execution.get("elapsed_s"))
            and execution["elapsed_s"] == proof["elapsed_s"]
            and math.isclose(proof["elapsed_s"], proof["finished_at"] - proof["started_at"], rel_tol=0., abs_tol=1e-9),
            "full HGS execution or publication exceeded or changed its original absolute deadline")
    before = {key: proof[key] for key in ("schema", "started_at", "underlying_returned_at", "receipt_publication_started_at",
                                         "absolute_deadline", "collection_deadline", "admission_reserve_s")}
    before["status"] = "publication_pending"
    published = load(execution_directory / "strict-hgs-prepublication.json")
    underlying = {key: value for key, value in execution.items()
                  if key not in {"strict_execution", "elapsed_s", "resource_valid", "route_refiner"}}
    require(type(published) is dict and set(published) == {"timing", "routes", "execution"}
            and digest_json(published["timing"]) == digest_json(before)
            and digest_json(published["execution"]) == digest_json(underlying),
            "strict HGS full result/receipt publication differs from its actual returned metadata")
    routes = published["routes"]
    requests = observation["epoch_instance"]["request_idx"]
    require(type(routes) is list and all(type(row) is list and row for row in routes)
            and all(type(job) is int and 1 <= job < len(requests) for row in routes for job in row)
            and [[requests[job] for job in row] for row in routes] == action,
            "strict HGS published full routes differ from the submitted original request IDs")
    return proof


def rust_execution(directory, observation, receipt, action, adapter, tools, expected_runtime=None):
    require(not (directory / "execution/failure.json").exists()
            and not (directory / "execution/native/failure.json").exists(),
            "retained execution failure cannot be superseded by a success receipt")
    execution, native = receipt["execution"], receipt["execution"].get("native")
    require(execution.get("schema") == adapter.SCHEMA and execution.get("backend") == "independent_fd17_rust"
            and execution.get("resource_valid") is True and finite(execution.get("elapsed_s")) and execution["elapsed_s"] <= 2.65
            and isinstance(native, dict) and native.get("binary_sha256") == adapter.BINARY_SHA
            and native.get("resource_valid") is True
            and native.get("admission_reserve_s") == .040 and native.get("native_finalization_reserve_s") == .150,
            "Rust execution source, lifecycle or observed deadline proof is missing")
    if expected_runtime is None:
        require(native.get("postflight_passed") is True, "legacy Rust fixed-source postflight is missing")
        executable = str(adapter.BINARY)
    else:
        keys = ("schema", "runtime_id", "binary_sha256", "creator_pid", "binary_original_path",
                "executable", "memfd", "required_seals", "seals", "source_validation")
        compact = {key: expected_runtime[key] for key in keys}
        compact["fixed_source_postflight"] = "pending"
        require(type(native.get("runtime")) is dict and digest_json(native["runtime"]) == digest_json(compact)
                and expected_runtime["binary_sha256"] == adapter.BINARY_SHA
                and native.get("postflight_passed") is False and native.get("instance_postflight_passed") is True
                and native.get("fixed_source_postflight") == "pending",
                "Rust runtime differs or deferred source proof was relabeled as per-epoch postflight")
        executable = expected_runtime["executable"]
    original = observation["epoch_instance"]
    selected = execution["selected_original_nodes"]
    require(len(selected) <= adapter.MAX_JOBS, "Rust selected set exceeds the frozen native domain")
    nodes = [0] + selected
    filtered = {key: (value if key == "capacity" else [[value[a][b] for b in nodes] for a in nodes]
                     if key == "duration_matrix" else [value[a] for a in nodes]) for key, value in original.items()}
    inverse = {j: i for i, j in enumerate(nodes)}
    floor = [[inverse[j] for j in row] for row in execution["route_refiner"]["supplied_initial_routes"]]
    native_dir = directory / "execution/native"
    require(load(directory / "execution/original-instance.json") == original
            and sha(directory / "execution/original-instance.json") == execution["original_instance_sha256"]
            and load(native_dir / "original-instance.json") == filtered and native.get("initial_routes") == floor
            and native.get("selected_request_ids") == [original["request_idx"][j] for j in selected]
            and native.get("physical_catalogue_ids") == [original["customer_idx"][j] for j in selected],
            "Rust filtered matrix/global request/catalogue or supplied warm floor differs")
    problem, hint = load(native_dir / "problem.json"), load(native_dir / "hint.json")
    command = native.get("command")
    attempted = command is not None
    require(type(native.get("search_budget_ms")) is int and native["search_budget_ms"] >= 0,
            "native search grant is not a bounded integer")
    expected_problem, expected_hint = adapter.convert(filtered, floor, 1)
    expected_problem["config"]["time_limit_ms"] = native["search_budget_ms"] if attempted else 0
    require(digest_json(problem) == digest_json(expected_problem) and digest_json(hint) == digest_json(expected_hint),
            "canonical native model/hint changed original data, fixed seed1 or undeclared configuration")
    deadline = execution["route_refiner"]["absolute_execution_deadline"]
    require(native.get("absolute_deadline") == deadline and finite(native.get("allocation_observed_at")),
            "Rust allocation was not observed inside the supplied absolute execution clock")
    available_grant = math.floor(1000 * (deadline - .040 - .150 - native["allocation_observed_at"]))
    hinted = [[stop["job"] + 1 for stop in route["stops"]] for route in hint["routes"]]
    require(hinted == floor and all(type(stop["job"]) is int and stop.get("activity") == 0 for route in hint["routes"] for stop in route["stops"])
            and problem["travel"]["durations_s"] == problem["travel"]["distances_m"] == filtered["duration_matrix"],
            "actual native hint or directed original travel matrix differs")
    if attempted:
        require(isinstance(command, list) and len(command) == 5 + len(adapter.PROFILE_ARGS), "Rust native command inventory differs")
        scratch = Path(command[2]).parent
        require(command == [executable, "improve", str(scratch / "problem.json"), str(scratch / "hint.json"),
                            str(scratch / "solution.json"), *adapter.PROFILE_ARGS]
                and 2 <= len(selected) <= adapter.MAX_JOBS
                and native["search_budget_ms"] >= math.ceil(adapter.MIN_LAUNCH_S * 1000)
                and native["search_budget_ms"] == problem["config"]["time_limit_ms"]
                and type(native.get("native_pid")) is int and native["native_pid"] > 1
                and native.get("native_pgid") == native["native_pid"] and native.get("native_reaped") is True
                and native.get("remaining_owned_processes") == [], "actual Rust invocation/reaping/warm grant differs")
        require(native.get("child_cutoff") == deadline - .040 and native["search_budget_ms"] == available_grant
                and finite(native.get("observed_native_return_at")) and type(native.get("observed_exit_after_cutoff")) is bool
                and native["observed_exit_after_cutoff"] is (native["observed_native_return_at"] >= native["child_cutoff"]),
                "Rust search/finalization/admission allocation or observed cutoff differs")
        if expected_runtime is not None:
            marker = load(native_dir / "native-process.json")
            require(marker.get("pid") == native["native_pid"] and marker.get("pgid") == native["native_pid"]
                    and marker.get("parent_pid") == expected_runtime["creator_pid"] and marker.get("command") == command,
                    "sealed native launch was not owned by the validated runtime creator")
    else:
        require(native.get("native_pid") is None and native.get("native_pgid") is None
                and native.get("native_reaped") is None and native.get("native_exit_code") is None
                and native.get("cancelled_at_owned_deadline") is False
                and native.get("observed_exit_after_cutoff") is False and native.get("remaining_owned_processes") == []
                and execution.get("skipped") is True,
                "no-launch floor claimed a native child")
        require(native["search_budget_ms"] == 0 and
                (native.get("status") == "verified_floor_small_instance" and len(selected) < 2
                 or native.get("status") == "verified_floor_no_launch_budget" and len(selected) >= 2
                    and available_grant < math.ceil(adapter.MIN_LAUNCH_S * 1000)),
                "no-child fallback does not match its actual small-instance or insufficient-budget domain")
    complete = native.get("status") == "verified_native_complete"
    late = native.get("status") == "observed_late_complete_floor"
    if complete or late:
        require(attempted and type(native.get("native_exit_code")) is int and native["native_exit_code"] == 0
                and native.get("cancelled_at_owned_deadline") is False
                and native.get("native_statistics", {}).get("statistics", {}).get("supported") is True,
                "completed native refinement was not the supported zero-exit kernel")
        _, rich_check = adapter._checkers()
        rows, cost, canonical = adapter.admit(filtered, problem, load(native_dir / "solution.json"), tools, rich_check)
        require(cost == native.get("candidate_cost") and cost <= native["initial_cost"]
                and canonical == native.get("canonical_replay"), "native canonical full replay differs")
        chosen = rows if complete and cost < native["initial_cost"] else floor
        require(native.get("routes") == chosen and native["observed_exit_after_cutoff"] is late,
                "native selected another warm/tie/late incumbent")
        if late:
            require(native.get("floor_retained") is True and native["cost"] == native["initial_cost"]
                    and native.get("late_complete_output_not_selected") is True
                    and native.get("cutoff_output_status") == "complete_valid_not_selected", "late output changed the supplied floor")
    else:
        require(native.get("status") in {"verified_floor_small_instance", "verified_floor_no_launch_budget", "verified_floor_owned_deadline"}
                and native.get("floor_retained") is True and native.get("routes") == floor
                and native.get("cost") == native.get("initial_cost"), "fallback is not the explicit verified supplied floor")
        if attempted:
            require(native.get("cancelled_at_owned_deadline") is True and type(native.get("native_exit_code")) is int
                    and native["native_exit_code"] in (-signal.SIGKILL, 0), "attempted fallback has no owned deadline cancellation")
            output, status = native_dir / "solution.json", native.get("cutoff_output_status")
            if status == "complete_valid_not_selected":
                _, rich_check = adapter._checkers()
                _, cost, _ = adapter.admit(filtered, problem, load(output), tools, rich_check)
                require(cost <= native["initial_cost"] and native.get("late_complete_output_not_selected") is True,
                        "cancelled complete output did not pass original replay")
            elif status == "missing":
                require(not output.exists(), "missing-output fallback retained an unclassified file")
            elif status == "empty":
                require(output.is_file() and not output.read_bytes().strip(), "empty-output fallback contains data")
            elif status == "unfinished_prefix":
                raw = output.read_bytes()
                require(raw.startswith(b"{") and not raw.rstrip().endswith(b"}"), "cancelled prefix is a complete or non-object output")
                try:
                    adapter.decode(output)
                except json.JSONDecodeError as error:
                    require(error.msg != "Extra data", "cancelled output has trailing malformed data")
                else:
                    raise ValueError("cancelled prefix was actually complete")
            else:
                raise ValueError("cancelled output has an unknown retained-byte classification")
    expected_action = [[original["request_idx"][nodes[j]] for j in row] for row in native["routes"]]
    require(expected_action == action, "submitted routes differ from the admitted native/floor incumbent")
    return {"attempted": int(attempted), "completed": int(complete), "fallback": int(not complete), "warm_hint_verified": int(attempted)}


def routing_proof(directory, backend, actions, replay, helpers, plan):
    paths = sorted((directory / "tmp").glob("epoch-*/receipt.json"))
    observations = sorted((directory / "tmp").glob("epoch-*/observation.json"))
    require(len(paths) == len(observations) == len(replay["epochs"]), "planner/observation/action epoch counts differ")
    receipts = [load(path) for path in paths]
    work = helpers.benchmark.trajectory_timebox_receipts(receipts, ESTIMATOR_SHA)
    boundary = load(directory / "routing-boundary.json")
    require(boundary == {"profile": PROFILE, "backend": backend, "source_sha256": plan["source_sha256"],
                         "estimator_binary_sha256": ESTIMATOR_SHA}, "controller used another source/planner/backend boundary")
    expected_runtime = runtime_world_proof(directory, plan["runtime_identity"]) if "runtime_identity" in plan else None
    sys.path.insert(0, str(helpers.euro.REPO))
    tools = __import__("tools")
    signatures, strict_hgs, native_work = [], [], dict.fromkeys(("attempted", "completed", "fallback", "warm_hint_verified"), 0)
    for path, observed, receipt, epoch in zip(paths, observations, receipts, replay["epochs"]):
        observation = load(observed)
        require(observation["current_epoch"] == receipt["epoch"] == epoch["epoch"], "planner receipt has another actual epoch")
        if receipt["native_completed"]:
            require(type(receipt.get("native_exit_code")) is int and receipt["native_exit_code"] == 0, "completed planner has a nonzero/untyped exit")
            routes, metadata = helpers.trajectory._admit(load(path.parent / "trajectory.request.json"), load(path.parent / "trajectory.stdout"))
            require(metadata == receipt["model"] and routes == receipt["execution"]["route_refiner"]["supplied_initial_routes"],
                    "default19 ten-cover model or supplied current floor differs")
        action = actions[str(receipt["epoch"])]
        signatures.append(boundary_signature(observation, receipt, action, backend, tools))
        if backend == "hgs" and STRICT_HGS_EXECUTION:
            strict_hgs.append(strict_hgs_execution(path.parent, observation, receipt, action))
        if backend == "rust":
            if expected_runtime is None:
                values = rust_execution(path.parent, observation, receipt, action, helpers.rust, tools)
            else:
                values = rust_execution(path.parent, observation, receipt, action, helpers.rust, tools, expected_runtime=expected_runtime)
            for key, value in values.items():
                native_work[key] += value
    result = {"timebox_work": work, "execution_signatures": signatures, "rust_work": native_work,
              "native_execution_exercised": backend != "rust" or native_work["attempted"] > 0 and native_work["warm_hint_verified"] == native_work["attempted"]}
    if expected_runtime is not None:
        result["runtime_proof"] = {"runtime_id": expected_runtime["runtime_id"], "creator_pid": expected_runtime["creator_pid"],
                                   "full_source_postflight_passed": True}
    if backend == "hgs" and STRICT_HGS_EXECUTION:
        result["strict_hgs_execution"] = {"epochs": len(strict_hgs), "all_within_absolute_deadline": True,
                                           "max_elapsed_s": max(item["elapsed_s"] for item in strict_hgs)}
    return result


def comparison(rows):
    result = []
    for size, _, _ in CASES:
        by = {row["backend"]: row for row in rows if row["size"] == size}
        same = (set(by) == {"rust", "hgs"} and all(row.get("validated") is True for row in by.values())
                and by["rust"].get("execution_signatures") == by["hgs"].get("execution_signatures"))
        result.append({"size": size, "same_dispatch_and_supplied_floors": same,
                       "candidate_cost": by.get("rust", {}).get("reported_cost"), "control_cost": by.get("hgs", {}).get("reported_cost"),
                       "candidate_win": same and by["rust"]["reported_cost"] < by["hgs"]["reported_cost"]})
    return result


def decision(rows, postflight):
    exact = [(row.get("size"), row.get("backend")) for row in rows] == [(size, backend) for size, _, arms in CASES for backend in arms]
    valid = exact and postflight is True and all(row.get("validated") is True and row.get("world_valid") is True
                and row.get("native_execution_exercised") is True and isinstance(row.get("world_validation_sha256"), str)
                and re.fullmatch(r"[0-9a-f]{64}", row["world_validation_sha256"]) is not None for row in rows)
    pairs = comparison(rows)
    comparable = valid and all(pair["same_dispatch_and_supplied_floors"] for pair in pairs)
    status = ("failed_declared_screen_no_expansion" if not valid else "stop_dispatch_or_floor_divergence" if not comparable else
              "review_only_no_automatic_expansion" if all(pair["candidate_win"] for pair in pairs) else "stop_no_both_day_routing_quality_win")
    return status, pairs, comparable


def group_members(group):
    require(type(group) is int and group > 1 and Path("/proc/self/stat").is_file(), "Linux original process-group observation is required")
    found = []
    for path in Path("/proc").glob("[0-9]*/stat"):
        try:
            raw = path.read_text()
            fields = raw[raw.rfind(")") + 2:].split()
            if int(fields[2]) == group and fields[0] not in {"Z", "X"}:
                found.append({"pid": int(path.parent.name), "session_id": int(fields[3]), "start_ticks": int(fields[19])})
        except (OSError, ValueError, IndexError):
            continue
    return found


def private_cleanup(directory, backend, outer_group, adapter, outer_error, expected_runtime=None):
    ledger = directory / "private-processes"
    markers = [load(path) for path in sorted(ledger.glob("*.json"))]
    archived = [load(path) for path in sorted((directory / "tmp").glob("epoch-*/execution/native/native-process.json"))]
    require(all(marker in markers for marker in archived), "an archived private native launch omitted its persistent ledger marker")
    require(backend == "rust" or not markers, "unchanged HGS execution acquired an undeclared private Rust child")
    observations = []
    for marker in markers:
        pid = marker.get("pid")
        executable = str(adapter.BINARY) if expected_runtime is None else expected_runtime["executable"]
        require(type(pid) is int and pid > 1 and marker.get("pgid") == marker.get("session_id") == pid
                and type(marker.get("start_ticks")) is int and marker["start_ticks"] > 0
                and marker.get("parent_pgid") == outer_group and marker.get("command", [None])[0] == executable
                and (expected_runtime is None or marker.get("parent_pid") == expected_runtime["creator_pid"]),
                "private child marker is not bound to this original owned arm")
        live = group_members(pid)
        require(all(item["session_id"] == marker["session_id"]
                    and (item["pid"] != pid or item["start_ticks"] == marker["start_ticks"]) for item in live),
                "recorded private PID/group was reused; no unrelated process may be signalled")
        for sig in (signal.SIGTERM, signal.SIGKILL):
            if not live:
                break
            try:
                os.killpg(pid, sig)
            except ProcessLookupError:
                pass
            until = time.monotonic() + .25
            while time.monotonic() < until:
                live = group_members(pid)
                if not live:
                    break
                time.sleep(.01)
        require(not live, "owned private native process group survived cleanup")
        observations.append({"marker": marker, "live_after_cleanup": live})
    if backend == "rust" and outer_error:
        require((directory / "tmp").is_dir(), "failed Rust strategy did not retain an archive proving its launch inventory")
    native_records = list((directory / "tmp").glob("epoch-*/execution/native/receipt.json"))
    native_records += list((directory / "tmp").glob("epoch-*/execution/native/failure.json"))
    for path in native_records:
        native = load(path)
        if native.get("native_pid") is not None:
            require(any(marker.get("pid") == native.get("native_pid") and marker.get("command") == native["command"] for marker in markers),
                    "claimed native invocation has no original persistent marker")
    return observations


def run_episode(root, case, backend, instance, plan, helpers):
    directory = root / f"n{case}" / f"seed-{SEED}" / backend / "lookahead"
    directory.mkdir(parents=True, exist_ok=False)
    ledger = directory / "private-processes"
    ledger.mkdir()
    command = ["/usr/bin/time", "-f", "%e,%U,%S,%M", "-o", str(directory / "process.resource"), "taskset", "-c", "16",
               sys.executable, "-B", str(helpers.euro.REPO / "controller.py"), "--instance", str(instance), "--instance_seed", str(SEED),
               "--epoch_tlim", "3", "--timeout", "180", "--", sys.executable, "-B", str(CONTROLLER),
               backend, str(directory / "tmp"), "--plan", str(root / "plan.json")]
    environment = dict(os.environ, OMP_NUM_THREADS="1", OPENBLAS_NUM_THREADS="1", MKL_NUM_THREADS="1", RAYON_NUM_THREADS="1",
                       PYTHONDONTWRITEBYTECODE="1", DISPATCH_COLUMNS_BINARY=plan["frozen_binary_paths"]["estimator"],
                       DYNAMIC_WARM_PROCESS_LOG=str(ledger))
    row = {"size": case, "seed": SEED, "backend": backend, "policy": "lookahead", "command": command,
           "validated": False, "world_valid": False, "native_execution_exercised": False, "external_timeout": False}
    child, started, cleanup_error = None, time.monotonic(), None
    try:
        with (directory / "controller.stdout").open("x") as stdout, (directory / "controller.stderr").open("x") as stderr:
            child = subprocess.Popen(command, cwd=helpers.euro.REPO, env=environment, stdout=stdout, stderr=stderr, start_new_session=True)
            row["owned_process_group"] = {"pid": child.pid, "pgid": child.pid}
            save(directory / "owned-group.json", row["owned_process_group"])
            row["process_exit_code"] = child.wait(timeout=200)
    except subprocess.TimeoutExpired:
        row.update(external_timeout=True, process_exit_code=124, execution_error="full-world external timeout")
    except OSError as error:
        row.update(process_exit_code=127, execution_error=f"{type(error).__name__}: {error}")
    finally:
        row["full_process_wall_s"] = time.monotonic() - started
        try:
            require(child is not None, "no original owned process group was created")
            row["owned_live_group_after_cleanup"] = helpers.benchmark.cleanup_group(child)
            require(not row["owned_live_group_after_cleanup"] and not group_members(child.pid), "outer controller group survived cleanup")
            expected_runtime = None
            if "runtime_identity" in plan and (directory / "runtime-startup.json").is_file():
                expected_runtime = runtime_startup(load(directory / "runtime-startup.json"), plan["runtime_identity"])
            row["private_owned_groups"] = private_cleanup(directory, backend, child.pid, helpers.rust,
                                                           row.get("process_exit_code") != 0 or row["external_timeout"],
                                                           expected_runtime=expected_runtime)
        except (OSError, ValueError, KeyError, TypeError) as error:
            cleanup_error = f"{type(error).__name__}: {error}"
            row["cleanup_error"] = cleanup_error
    try:
        row["process_resource"] = (directory / "process.resource").read_text().strip()
        row["resource_usage"] = process_usage(row["process_resource"])
        require(type(row.get("process_exit_code")) is int and row["process_exit_code"] == 0 and not row["external_timeout"]
                and row.get("execution_error") is None and cleanup_error is None, "full-world execution or owned cleanup failed")
        text = (directory / "controller.stdout").read_text()
        cost = re.search(r"Cost of solution: (\d+)", text)
        require(cost is not None and "Solution:\n" in text, "official controller did not publish a complete solution")
        actions = json.loads(text.split("Solution:\n", 1)[1].strip())
        save(directory / "actions.json", actions)
        replay = helpers.reference.replay(instance, SEED, 3, actions)
        row.update(reported_cost=int(cost[1]), independent_replay=replay)
        require(replay.get("valid") is True and replay["cost"] == row["reported_cost"], "reported cost or complete original-world replay differs")
        submissions = [json.loads(line) for line in (directory / "epoch-submissions.jsonl").read_text().splitlines()]
        submissions_valid(submissions, replay["epochs"])
        row.update(submissions=submissions, world_valid=True, max_submission_s=max(item["elapsed_s"] for item in submissions))
        row.update(routing_proof(directory, backend, actions, replay, helpers, plan))
        require(row["native_execution_exercised"], "Rust native warm execution was not actually invoked")
        row["validated"] = True
    except (OSError, ValueError, KeyError, TypeError, AttributeError, AssertionError) as error:
        row["validation_error"] = f"{type(error).__name__}: {error}"
    save(directory / "qualification.json", row)
    row["artifact_sha256"] = {path.relative_to(directory).as_posix(): sha(path) for path in sorted(directory.rglob("*")) if path.is_file()}
    return row


def execute_declared(run, record):
    """Retain completed failures; never continue through unknown owned work."""
    rows = []
    for size, _, arms in CASES:
        for backend in arms:
            row = run(size, backend)
            rows.append(row)
            record(rows)
            if row.get("cleanup_error"):
                break
        if rows[-1].get("cleanup_error"):
            break
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.parse_args()
    require(Path("/proc/self/stat").is_file() and 16 in os.sched_getaffinity(0), "Linux CPU16 and /proc supervision are required")
    require(not any(key.startswith(("LOCAL_", "ROUTEFORGE_", "GUIDED_")) for key in os.environ), "unregistered ambient solver controls")
    root = ROOT
    root.mkdir(parents=True, exist_ok=False)
    report = {"profile": PROFILE, "world_seed": SEED, "declared_outcomes": 4, "epoch_budget_s": 3, "cpu_affinity": [16],
              "num_workers": 1, "rows": [], "screen_decision": "preflight", "routing_comparison_valid": False}
    save(root / "summary.json", report)
    try:
        helpers = dependencies()
        plan, watched, binaries, instances = preflight(helpers)
        binary_paths = set(binaries.values())
        for path, digest in list(watched.items()):
            if path in binary_paths:
                continue
            copied = root / "source" / path.relative_to(LAB)
            copied.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, copied)
            watched[copied] = digest
        frozen = {}
        for name, path in binaries.items():
            copied = root / "binaries" / (name + "-" + sha(path)[:16])
            copied.parent.mkdir(exist_ok=True)
            shutil.copyfile(path, copied)
            copied.chmod(0o755)
            watched[copied] = sha(path)
            frozen[name] = str(copied)
        plan["frozen_binary_paths"] = frozen
        save(root / "plan.json", plan)
        watched[root / "plan.json"] = sha(root / "plan.json")
        unchanged(watched)
        report.update(screen_decision="running", plan_sha256=sha(root / "plan.json"), source_sha256=plan["source_sha256"],
                      input_sha256=plan["input_sha256"], binary_sha256={name: sha(path) for name, path in binaries.items()})
        def record(rows):
            report["rows"] = rows
            save(root / "summary.json", report)
            for size, instance, arms in CASES:
                case_root = root / f"n{size}"
                case_root.mkdir(exist_ok=True)
                save(case_root / "summary.json", {"instance": instance, "seeds": [SEED], "epoch_budget_s": 3,
                      "arm_order": list(arms), "rows": [row for row in rows if row["size"] == size]})
        try:
            def run(size, backend):
                unchanged(watched)
                return run_episode(root, size, backend, instances[size], plan, helpers)
            execute_declared(run, record)
            for size, _, _ in CASES:
                rows = [row for row in report["rows"] if row["size"] == size]
                if len(rows) == 2 and all(row["world_valid"] for row in rows):
                    case = root / f"n{size}"
                    command = [sys.executable, "-B", str(helpers.euro.REFERENCE_PATH.with_name("verify_world.py")), str(case)]
                    with (case / "world-verifier.stdout").open("x") as stdout, (case / "world-verifier.stderr").open("x") as stderr:
                        child = subprocess.run(command, stdout=stdout, stderr=stderr, cwd=helpers.euro.REPO, check=False)
                    require(child.returncode == 0, "independent identical revealed-world verification failed")
                    proof = load(case / "world-validation.json")
                    require(proof.get("all_same_day_revealed_streams_identical") is True, "two execution arms saw different revealed worlds")
                    for row in rows:
                        row["world_validation_sha256"] = sha(case / "world-validation.json")
        finally:
            drift = []
            for path, digest in watched.items():
                try:
                    if sha(path) != digest:
                        drift.append(str(path))
                except OSError:
                    drift.append(str(path))
            report.update(postflight_identity_check="failed" if drift else "passed", identity_drift=drift)
            status, pairs, comparable = decision(report["rows"], not drift)
            report.update(screen_decision=status, comparisons=pairs, routing_comparison_valid=comparable)
            record(report["rows"])
    except (OSError, ValueError, KeyError, TypeError, RuntimeError) as error:
        report.update(screen_decision="failed_declared_screen_no_expansion", error=f"{type(error).__name__}: {error}")
        save(root / "summary.json", report)
    print(json.dumps({"root": str(root), "screen_decision": report["screen_decision"], "outcomes": len(report["rows"])}), flush=True)
    return 0 if report["screen_decision"] == "review_only_no_automatic_expansion" else 1


if __name__ == "__main__":
    sys.exit(main())
