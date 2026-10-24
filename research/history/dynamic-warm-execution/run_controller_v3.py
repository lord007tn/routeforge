"""Shared cached dispatch, with strict complete HGS adapter publication timing."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import sys
import time

LAB = Path(__file__).resolve().parents[2]
DISPATCH = LAB / "engines/dispatch-search"
sys.path.insert(0, str(DISPATCH))
PROFILE = "dynamic-warm-runtime-v3-strict"
HGS_ADMISSION_RESERVE_S = .040
HGS_STRICT_SCHEMA = "warm-hgs-execution-strict-v1"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def save(path, value):
    with path.open("x") as stream:
        stream.write(json.dumps(value, indent=2, allow_nan=False) + "\n")


def hgs_execute_strict(instance, initial_routes, directory, deadline, seed, *, execute):
    """Keep collection, admission, mapping and this receipt publication inside D."""
    started = time.monotonic()
    if type(deadline) not in (int, float) or not math.isfinite(deadline):
        raise ValueError("a finite original absolute execution deadline is required")
    directory = Path(directory)
    if directory.exists() or directory.is_symlink():
        raise ValueError("strict HGS requires a new owned execution directory")
    timing = {"schema": HGS_STRICT_SCHEMA, "status": "running", "started_at": started,
              "absolute_deadline": deadline, "collection_deadline": deadline - HGS_ADMISSION_RESERVE_S,
              "admission_reserve_s": HGS_ADMISSION_RESERVE_S}
    try:
        if started >= deadline:
            raise TimeoutError("strict HGS execution has no remaining absolute budget")
        if timing["collection_deadline"] <= started:
            raise TimeoutError("strict HGS execution has no positive collection allocation after its reserve")
        routes, underlying = execute(instance, initial_routes, directory, timing["collection_deadline"], seed)
        timing["underlying_returned_at"] = time.monotonic()
        receipt = dict(underlying)
        # The original adapter creates this directory only for nonempty dispatch.
        # The wrapper also records strict timing for a valid empty dispatch.
        directory.mkdir(parents=True, exist_ok=True)
        if directory.is_symlink():
            raise ValueError("strict HGS execution directory became a symlink")
        timing["receipt_publication_started_at"] = time.monotonic()
        save(directory / "strict-hgs-prepublication.json", {
            "timing": timing | {"status": "publication_pending"},
            "routes": routes, "execution": receipt,
        })
        finished = time.monotonic()
        timing.update(status="passed", finished_at=finished, elapsed_s=finished - started,
                      receipt_publication_checked=True, resource_valid=finished <= deadline)
        if not timing["resource_valid"]:
            raise TimeoutError("full HGS adapter and receipt publication exceeded its absolute deadline")
        # This actual post-write observation is archived by the outer controller.
        # The earlier disk record deliberately does not claim final success.
        receipt.update(strict_execution=timing, elapsed_s=timing["elapsed_s"], resource_valid=True)
        return routes, receipt
    except BaseException as error:
        timing.update(status="failed", resource_valid=False, error=f"{type(error).__name__}: {error}")
        if not directory.is_symlink():
            directory.mkdir(parents=True, exist_ok=True)
            save(directory / "strict-hgs-failure.json", timing)
        raise


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("backend", choices=("rust", "hgs"))
    parser.add_argument("temporary", type=Path)
    parser.add_argument("--plan", required=True, type=Path)
    args = parser.parse_args()
    plan = json.loads(args.plan.read_bytes())
    if plan["profile"] != PROFILE or plan["world_seed"] != 31:
        raise ValueError("wrong registered execution experiment")
    for name, digest in plan["source_sha256"].items():
        source = (LAB / name).resolve()
        if not source.is_relative_to(LAB) or sha(source) != digest:
            raise ValueError("registered execution source differs: " + name)
    estimator = Path(os.environ["DISPATCH_COLUMNS_BINARY"])
    if sha(estimator) != plan["estimator_binary_sha256"]:
        raise ValueError("cached shared planner binary differs")
    import controller
    import trajectory
    from balanced import _execute as hgs_execute
    from rust_routes import execute as rust_execute
    from runtime_v2 import prepare_runtime, runtime_identity, verify_runtime, close_runtime

    runtime = prepare_runtime()
    try:
        startup = runtime_identity(runtime)
        if startup["runtime_id"] != plan["runtime_identity"]["runtime_id"]:
            raise ValueError("startup runtime content differs from the frozen cohort")
        save(args.temporary.parent / "runtime-startup.json", startup)

        def selected_execution(instance, initial_routes, directory, deadline, seed):
            if args.backend == "rust":
                routes, receipt = rust_execute(instance, initial_routes, directory, deadline, seed, runtime=runtime)
            else:
                routes, receipt = hgs_execute_strict(instance, initial_routes, directory, deadline, seed, execute=hgs_execute)
            receipt["route_refiner"] = {"kind": args.backend, "supplied_initial_routes": initial_routes,
                                        "absolute_execution_deadline": deadline, "profile": plan["profile"]}
            return routes, receipt

        trajectory._execute = selected_execution
        save(args.temporary.parent / "routing-boundary.json", {
            "profile": plan["profile"], "backend": args.backend,
            "source_sha256": plan["source_sha256"], "estimator_binary_sha256": sha(estimator),
        })
        controller.run("lookahead", args.temporary, planning_mode="trajectory")
    finally:
        try:
            try:
                final = verify_runtime(runtime)
            except BaseException as error:
                save(args.temporary.parent / "runtime-final.json", {
                    "full_source_postflight_passed": False, "error": f"{type(error).__name__}: {error}",
                })
                raise
            save(args.temporary.parent / "runtime-final.json", final)
        finally:
            close_runtime(runtime)


if __name__ == "__main__":
    main()
