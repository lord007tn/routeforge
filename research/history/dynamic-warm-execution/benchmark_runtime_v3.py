#!/usr/bin/env python3
"""Fresh four-world comparison requiring complete HGS execution inside D."""
import functools
import importlib.util
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("warm_runtime_v3_common", HERE / "benchmark_runtime_v2.py")
COMMON = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = COMMON
spec.loader.exec_module(COMMON)
BASE = COMMON.BASE

PROFILE = "dynamic-warm-runtime-v3-strict"
ROOT = BASE.LAB / "results/competition-round5/dynamic-warm-execution/development-runtime-v3-strict-31"
CONTROLLER = HERE / "run_controller_v3.py"
READINESS = BASE.LAB / "results/competition-round5/dynamic-warm-execution/real-child-runtime-v3-strict-preflight-04/summary.json"
READINESS_SHA = "56ee6f71bf83ac3dc08f827eab8049f482dc629855111de4239ae595624e8542"
EXPECTED_RUNTIME_ID = COMMON.EXPECTED_RUNTIME_ID
RUNTIME_FILES = COMMON.RUNTIME_FILES + ("run_controller_v3.py", "benchmark_runtime_v3.py",
                                        "test_benchmark_runtime_v3.py", "runtime-v3-protocol.md")


def readiness(result, rust_sha, controller_sha, adapter_sha, *, expected_runtime):
    BASE.require(result.get("schema") == "dynamic-warm-runtime-real-child-v3-strict" and result.get("passed") is True
                 and result.get("binary_sha256") == rust_sha and result.get("estimator_binary_sha256") == BASE.ESTIMATOR_SHA
                 and result.get("hgs_binary_sha256") == BASE.HGS_SHA
                 and result.get("adapter_source_sha256") == adapter_sha and result.get("run_controller_source_sha256") == controller_sha
                 and result.get("runtime_id") == expected_runtime["runtime_id"] == EXPECTED_RUNTIME_ID
                 and result.get("runtime_source_sha256") == BASE.sha(HERE / "runtime_v2.py")
                 and all(result.get(key) is True for key in ("native_invoked", "reaped", "hint_coverage_verified",
                         "real_cutoff_killed_and_reaped", "persistent_groups_absent", "postflight_passed", "runtime_full_source_postflight",
                         "hgs_preflight_passed", "real_hgs_invoked", "hgs_full_execution_resource_valid", "real_hgs_cutoff_reaped"))
                 and result.get("native_status") == "verified_native_complete"
                 and BASE.finite(result.get("warm_elapsed_s")) and result["warm_elapsed_s"] <= 2.65
                 and BASE.finite(result.get("hgs_elapsed_s")) and result["hgs_elapsed_s"] <= 2.65,
                 "source-bound strict full-execution readiness has not passed for both backends")


def readiness_hgs_proof(root, result, tools):
    """Admit raw warm/cutoff publications and actual child evidence, not flags."""
    root = Path(root)
    artifacts = result.get("artifact_sha256")
    BASE.require(type(artifacts) is dict and bool(artifacts), "strict readiness omitted its complete artifact inventory")
    paths = list(root.rglob("*"))
    BASE.require(not any(path.is_symlink() for path in paths), "strict readiness artifact tree contains a symlink")
    actual = {path.relative_to(root).as_posix() for path in paths if path.is_file() and path != root / "summary.json"}
    BASE.require(set(artifacts) == actual and "summary.json" not in artifacts,
                 "strict readiness artifact inventory is incomplete or has extra entries")
    mandatory = {"plan.json", "hgs-warm-boundary.json", "hgs-cutoff-boundary.json", "hgs-child-lifecycle.json"}
    mandatory.update(f"{stage}/{name}" for stage in ("hgs-warm", "hgs-cutoff")
                     for name in ("strict-hgs-prepublication.json", "current.vrptw", "hgs.stdout", "hgs.stderr"))
    BASE.require(mandatory <= set(artifacts), "strict readiness omitted a raw HGS proof or child input/output")
    watched = {}
    for name, digest in artifacts.items():
        relative = Path(name)
        path = root / relative
        BASE.require(type(name) is str and not relative.is_absolute() and ".." not in relative.parts
                     and path.resolve().is_relative_to(root.resolve()) and not path.is_symlink()
                     and type(digest) is str and BASE.re.fullmatch(r"[0-9a-f]{64}", digest) is not None
                     and BASE.sha(path) == digest, "strict readiness raw artifact changed: " + str(name))
        watched[path] = digest
    plan = BASE.load(root / "plan.json")
    original, floor = plan["instance"], plan["supplied_floor"]
    BASE.require(original["request_idx"] == [0, 101, 202] and BASE.digest_json(floor) == BASE.digest_json([[2, 1]])
                 and plan["expected_floor_cost"] == 31 and plan["known_optimum"] == 15
                 and plan["hgs_execution_seconds"] == 2.65 and plan["hgs_cutoff_execution_seconds"] == .120
                 and type(plan["cpu"]) is int and plan["cpu"] == 16,
                 "strict HGS readiness changed the known original fixture or budgets")
    array = tools.lists_to_np(original)
    BASE.require(int(tools.validate_static_solution(array, floor)) == 31,
                 "strict HGS readiness supplied floor differs from the original model")
    hgs = BASE.LAB / "third_party/euro-neurips-vrp-2022-quickstart/baselines/hgs_vrptw/genvrp"
    BASE.require(result.get("hgs_binary_sha256") == BASE.HGS_SHA and BASE.sha(hgs) == BASE.HGS_SHA,
                 "strict HGS readiness native binary differs")
    lifecycle = BASE.load(root / "hgs-child-lifecycle.json")
    children = lifecycle.get("children")
    BASE.require(type(children) is list and len(children) == 2, "strict HGS readiness did not retain exactly two actual children")
    pids, observations = set(), []
    for index, (stage_name, budget) in enumerate((("hgs-warm", 2.65), ("hgs-cutoff", .120))):
        stage = root / stage_name
        boundary = BASE.load(root / (stage_name + "-boundary.json"))
        BASE.require(type(boundary) is dict and set(boundary) == {"routes", "receipt"}, "strict HGS boundary schema differs")
        routes, receipt = boundary["routes"], boundary["receipt"]
        BASE.require(type(routes) is list and all(type(row) is list and row for row in routes)
                     and all(type(job) is int and 1 <= job < len(original["request_idx"]) for row in routes for job in row),
                     "strict HGS raw boundary routes contain untyped or unknown original nodes")
        action = [[original["request_idx"][job] for job in row] for row in routes]
        proof = BASE.strict_hgs_execution(root, {"epoch_instance": original}, {"execution": receipt}, action,
                                          execution_directory=stage)
        refiner = receipt["route_refiner"]
        BASE.require(refiner.get("kind") == "hgs" and refiner.get("profile") == PROFILE
                     and BASE.digest_json(refiner.get("supplied_initial_routes")) == BASE.digest_json(floor)
                     and proof["elapsed_s"] <= budget and proof["absolute_deadline"] <= proof["started_at"] + budget
                     and BASE.digest_json(receipt.get("selected_original_nodes")) == BASE.digest_json([1, 2])
                     and type(receipt.get("initial_cost")) is int and receipt["initial_cost"] == 31
                     and type(receipt.get("cost")) is int and receipt["cost"] <= 31,
                     "strict HGS raw complete execution changed fixture, floor, coverage or original budget")
        cost = int(tools.validate_static_solution(array, routes))
        BASE.require(cost == receipt["cost"] and (index != 0 or cost == 15 and routes == [[1, 2]]),
                     "strict HGS readiness result differs from original independent replay")
        native, child = receipt["native"], children[index]
        command = native.get("command")
        BASE.require(type(command) is list and len(command) == 11 and type(command[2]) is str and command[2].isdecimal()
                     and 1 <= int(command[2]) <= (3 if index == 0 else 1)
                     and command == [str(hgs), str(stage / "current.vrptw"), command[2], "-seed", "1", "-veh", "-1",
                                     "-useWallClockTime", "1", "-initialSolution", " ".join(map(str, tools.to_giant_tour(floor)))]
                     and native.get("skipped") is False and type(native.get("exit_code")) is int
                     and type(native.get("cancelled_and_reaped")) is bool
                     and native["exit_code"] in ((-15, -9) if native["cancelled_and_reaped"] else (0,))
                     and (index != 1 or native["cancelled_and_reaped"] is True),
                     "strict HGS raw native flags, actual invocation or cutoff outcome differs")
        BASE.require(type(child) is dict and type(child.get("pid")) is int and child["pid"] > 1 and child["pid"] not in pids
                     and BASE.digest_json(child.get("command")) == BASE.digest_json(command)
                     and type(child.get("returncode")) is int and child["returncode"] == native["exit_code"]
                     and child.get("reaped_and_absent") is True,
                     "strict HGS actual child PID/command/return/reaping proof differs")
        pids.add(child["pid"])
        observations.append({"stage": stage_name, "pid": child["pid"], "cost": cost,
                             "elapsed_s": proof["elapsed_s"], "returncode": child["returncode"]})
    BASE.require(result["hgs_elapsed_s"] == observations[0]["elapsed_s"],
                 "strict HGS summary elapsed differs from its raw full-execution proof")
    return {"passed": True, "artifacts": len(artifacts), "children": observations}, watched


def preflight(helpers):
    runtime = helpers.runtime.prepare_runtime()
    try:
        identity = helpers.runtime.runtime_identity(runtime)
        BASE.runtime_startup(identity, identity)
        BASE.require(identity["runtime_id"] == EXPECTED_RUNTIME_ID, "current runtime differs from the qualified content")
        final = helpers.runtime.verify_runtime(runtime)
    finally:
        helpers.runtime.close_runtime(runtime)
    original_readiness = BASE.readiness
    BASE.readiness = functools.partial(readiness, expected_runtime=identity)
    try:
        plan, watched, binaries, instances = COMMON._base_preflight(helpers)
    finally:
        BASE.readiness = original_readiness
    watched.update({Path(name): digest for name, digest in identity["source_sha256"].items()})
    extra = [HERE / name for name in RUNTIME_FILES]
    extra += [READINESS.parent / name for name in ("runtime-startup.json", "runtime-final.json", "preflight-as-executed.py")]
    producer_name = "work/warm-runtime-v3-strict-preflight.py"
    producer_sha = BASE.load(READINESS)["watched_sha256"][producer_name]
    BASE.require(BASE.sha(READINESS.parent / "preflight-as-executed.py") == producer_sha,
                 "actual strict warm-child producer differs from its pinned readiness source record")
    tools, _ = helpers.rust._checkers()
    hgs_proof, readiness_files = readiness_hgs_proof(READINESS.parent, BASE.load(READINESS), tools)
    watched.update(readiness_files)
    watched.update({path: BASE.sha(path) for path in extra})
    BASE.runtime_world_proof(READINESS.parent, identity)
    BASE.unchanged(watched)
    plan.update(runtime_identity=identity, runtime_preflight=final, strict_hgs_execution=True, hgs_readiness_proof=hgs_proof)
    excluded = set(binaries.values()) | set(instances.values())
    plan["source_sha256"] = {path.relative_to(BASE.LAB).as_posix(): digest for path, digest in watched.items()
                              if path not in excluded}
    plan["notes"].append("HGS collection receives D-.040; full admission/mapping/receipt publication must finish by original D. V2 raw results are not strict-resource qualification.")
    return plan, watched, binaries, instances


def decision(rows, postflight):
    strict = all(type(row.get("strict_hgs_execution")) is dict
                 and row["strict_hgs_execution"].get("all_within_absolute_deadline") is True
                 and type(row["strict_hgs_execution"].get("epochs")) is int
                 and row["strict_hgs_execution"]["epochs"] == len(row.get("execution_signatures", [])) > 0
                 and BASE.finite(row["strict_hgs_execution"].get("max_elapsed_s"))
                 and row["strict_hgs_execution"]["max_elapsed_s"] <= 2.65
                 for row in rows if row.get("backend") == "hgs")
    return COMMON.decision(rows, postflight is True and strict)


BASE.PROFILE, BASE.ROOT, BASE.CONTROLLER = PROFILE, ROOT, CONTROLLER
BASE.READINESS, BASE.READINESS_SHA = READINESS, READINESS_SHA
BASE.STRICT_HGS_EXECUTION = True
BASE.dependencies, BASE.preflight, BASE.decision = COMMON.dependencies, preflight, decision


def main():
    return BASE.main()


if __name__ == "__main__":
    sys.exit(main())
