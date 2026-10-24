"""Common startup runtime proof; identical dispatch with an explicit refiner."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import sys

LAB = Path(__file__).resolve().parents[2]
DISPATCH = LAB / "engines/dispatch-search"
sys.path.insert(0, str(DISPATCH))


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def save(path, value):
    with path.open("x") as stream:
        stream.write(json.dumps(value, indent=2, allow_nan=False) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("backend", choices=("rust", "hgs"))
    parser.add_argument("temporary", type=Path)
    parser.add_argument("--plan", required=True, type=Path)
    args = parser.parse_args()
    plan = json.loads(args.plan.read_bytes())
    if plan["profile"] != "dynamic-warm-runtime-v2" or plan["world_seed"] != 31:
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

    # Both arms pay the same fixed startup and final proof; no input is read here.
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
                routes, receipt = hgs_execute(instance, initial_routes, directory, deadline, seed)
            receipt["route_refiner"] = {
                "kind": args.backend,
                "supplied_initial_routes": initial_routes,
                "absolute_execution_deadline": deadline,
                "profile": plan["profile"],
            }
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
