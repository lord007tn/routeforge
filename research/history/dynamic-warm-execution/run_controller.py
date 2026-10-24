"""Identical cached dispatch planner, with an explicit execution-only backend."""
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("backend", choices=("rust", "hgs"))
    parser.add_argument("temporary", type=Path)
    parser.add_argument("--plan", required=True, type=Path)
    args = parser.parse_args()
    plan = json.loads(args.plan.read_bytes())
    if plan["profile"] != "dynamic-warm-execution-v1" or plan["world_seed"] != 31:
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
    from rust_routes import _checkers, execute as rust_execute

    # Fixed validator imports are common startup work, before any observation.
    # Instance conversion, replay and optimizer work remain on the epoch clock.
    _checkers()

    execution = rust_execute if args.backend == "rust" else hgs_execute

    def selected_execution(instance, initial_routes, directory, deadline, seed):
        routes, receipt = execution(instance, initial_routes, directory, deadline, seed)
        receipt["route_refiner"] = {
            "kind": args.backend,
            "supplied_initial_routes": initial_routes,
            "absolute_execution_deadline": deadline,
            "profile": plan["profile"],
        }
        return routes, receipt

    # trajectory imports this function by value, so patch that actual call site.
    # The shared planner, its native estimator and dispatch choices are unchanged.
    trajectory._execute = selected_execution
    with (args.temporary.parent / "routing-boundary.json").open("x") as stream:
        stream.write(json.dumps({"profile": plan["profile"], "backend": args.backend,
                                 "source_sha256": plan["source_sha256"],
                                 "estimator_binary_sha256": sha(estimator)}, indent=2) + "\n")
    controller.run("lookahead", args.temporary, planning_mode="trajectory")


if __name__ == "__main__":
    main()
