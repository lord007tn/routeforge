#!/usr/bin/env python3
"""Four fixed execution worlds using the qualified sealed startup runtime."""
import functools
import importlib.util
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("warm_runtime_v2_benchmark_base", HERE / "benchmark.py")
BASE = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = BASE
spec.loader.exec_module(BASE)

PROFILE = "dynamic-warm-runtime-v2"
ROOT = BASE.LAB / "results/competition-round5/dynamic-warm-execution/development-runtime-v2-31"
CONTROLLER = HERE / "run_controller_v2.py"
READINESS = BASE.LAB / "results/competition-round5/dynamic-warm-execution/real-child-runtime-v2-preflight-01/summary.json"
READINESS_SHA = "59dcdf66081f40401c901a0cc4374b2011e1c0a1f9fb46e520170ab54dfb86ca"
EXPECTED_RUNTIME_ID = "0c20bddc0f0365346224689f66b9f5575862354e98821893fd8fb894950d2dc4"
RUNTIME_FILES = ("runtime_v2.py", "test_runtime_v2.py", "runtime-v2-protocol.md",
                 "run_controller_v2.py", "benchmark_runtime_v2.py", "test_benchmark_runtime_v2.py")
_base_dependencies, _base_preflight, _base_decision = BASE.dependencies, BASE.preflight, BASE.decision


def dependencies():
    helpers = _base_dependencies()
    helpers.runtime = BASE.module("runtime_v2", HERE / "runtime_v2.py")
    return helpers


def readiness(result, rust_sha, controller_sha, adapter_sha, *, expected_runtime):
    BASE.require(result.get("schema") == "dynamic-warm-runtime-real-child-v2" and result.get("passed") is True
                 and result.get("binary_sha256") == rust_sha and result.get("estimator_binary_sha256") == BASE.ESTIMATOR_SHA
                 and result.get("adapter_source_sha256") == adapter_sha and result.get("run_controller_source_sha256") == controller_sha
                 and result.get("runtime_id") == expected_runtime["runtime_id"] == EXPECTED_RUNTIME_ID
                 and result.get("runtime_source_sha256") == BASE.sha(HERE / "runtime_v2.py")
                 and all(result.get(key) is True for key in ("native_invoked", "reaped", "hint_coverage_verified",
                         "real_cutoff_killed_and_reaped", "persistent_groups_absent", "postflight_passed", "runtime_full_source_postflight"))
                 and result.get("native_status") == "verified_native_complete"
                 and BASE.finite(result.get("warm_elapsed_s")) and result["warm_elapsed_s"] <= 2.65,
                 "source-bound sealed-runtime real-child readiness has not passed")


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
        plan, watched, binaries, instances = _base_preflight(helpers)
    finally:
        BASE.readiness = original_readiness
    watched.update({Path(name): digest for name, digest in identity["source_sha256"].items()})
    extra = [HERE / name for name in RUNTIME_FILES]
    extra += [READINESS.parent / name for name in ("runtime-startup.json", "runtime-final.json", "preflight-as-executed.py")]
    producer_name = "work/warm-runtime-v2-preflight.py"
    producer_sha = BASE.load(READINESS)["watched_sha256"][producer_name]
    BASE.require(BASE.sha(READINESS.parent / "preflight-as-executed.py") == producer_sha,
                 "actual warm-child producer differs from its pinned readiness source record")
    watched.update({path: BASE.sha(path) for path in extra})
    BASE.runtime_world_proof(READINESS.parent, identity)
    BASE.unchanged(watched)
    plan.update(runtime_identity=identity, runtime_preflight=final)
    excluded = set(binaries.values()) | set(instances.values())
    plan["source_sha256"] = {path.relative_to(BASE.LAB).as_posix(): digest for path, digest in watched.items()
                              if path not in excluded}
    plan["notes"].append("Both backends prepare the same sealed runtime before observations and require full final source SHA checks.")
    return plan, watched, binaries, instances


def decision(rows, postflight):
    runtime_valid = all(type(row.get("runtime_proof")) is dict
                        and row["runtime_proof"].get("runtime_id") == EXPECTED_RUNTIME_ID
                        and row["runtime_proof"].get("full_source_postflight_passed") is True
                        and type(row["runtime_proof"].get("creator_pid")) is int
                        and row["runtime_proof"]["creator_pid"] > 1 for row in rows)
    return _base_decision(rows, postflight is True and runtime_valid)


BASE.PROFILE, BASE.ROOT, BASE.CONTROLLER = PROFILE, ROOT, CONTROLLER
BASE.READINESS, BASE.READINESS_SHA = READINESS, READINESS_SHA
BASE.dependencies, BASE.preflight, BASE.decision = dependencies, preflight, decision


def main():
    return BASE.main()


if __name__ == "__main__":
    sys.exit(main())
