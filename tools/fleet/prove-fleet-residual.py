"""Prepare a separate residual witness; never provide its order to a cold run."""
import argparse
import hashlib
import json
from pathlib import Path


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def solved_seed(problem, solved):
    if solved["residual_problem"] != problem:
        raise ValueError("solved and cold residual models must be exactly equal")
    solution = solved["solution"]
    if not solution["dispatchable"] or solution["unassigned"]:
        raise ValueError("a complete dispatchable source solution is required")
    jobs = problem["jobs"]
    routes = []
    for route in solution["routes"]:
        stops = []
        for stop in route["stops"]:
            j, a = stop["job"], stop["activity"]
            if type(j) is not int or not 0 <= j < len(jobs):
                raise ValueError("invalid solved job reference")
            if type(a) is not int or not 0 <= a < len(jobs[j]["activities"]):
                raise ValueError("invalid solved activity reference")
            stops.append({"job_id": jobs[j]["id"], "activity_id": jobs[j]["activities"][a]["id"]})
        routes.append({"vehicle_id": route["vehicle_id"], "stops": stops})
    return {"routes": routes}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("requests", type=Path)
    parser.add_argument("result", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--late-free-vehicles", action="store_true",
                        help="restrict free witness jobs to their last original window; original replay remains mandatory")
    parser.add_argument("--schedule-beam", type=int, help="untimed witness precision; never changes the cold request")
    parser.add_argument("--solved-result", type=Path,
                        help="use a separately solved identical residual; native witness replay is still mandatory")
    args = parser.parse_args()
    if args.output.exists():
        raise FileExistsError("preserve previous proof fixture")
    result = json.loads(args.result.read_text())
    problem = result["residual_problem"]
    original = args.solved_result or args.requests / "updated-witness-fixture/seed-order.json"
    source = json.loads(original.read_text())
    seed = solved_seed(problem, source) if args.solved_result else source
    remaining = {(j["id"], a["id"]) for j in problem["jobs"] for a in j["activities"]}
    seen = set()
    for route in seed["routes"]:
        route["stops"] = [s for s in route["stops"] if (s["job_id"], s["activity_id"]) in remaining]
        for stop in route["stops"]:
            key = stop["job_id"], stop["activity_id"]
            if key in seen:
                raise ValueError("duplicate residual witness activity")
            seen.add(key)
    if seen != remaining:
        raise ValueError("original updated order does not contain every residual activity")
    seed["jobs"] = len(problem["jobs"])
    seed["activity_stops"] = len(remaining)
    seed["kind"] = "separate_post_run_residual_feasibility_witness"
    args.output.mkdir(parents=True)
    if args.late_free_vehicles or args.schedule_beam is not None:
        (args.output / "verification-problem.json").write_text(json.dumps(problem, separators=(",", ":"), allow_nan=False))
    if args.late_free_vehicles:
        jobs = {j["id"]: j for j in problem["jobs"]}
        vehicles = {v["id"]: v for v in problem["vehicles"]}
        transfer_jobs = {t[key] for t in problem.get("transfers", [])
                         for key in ("from_job_id", "to_job_id")}
        for route in seed["routes"]:
            members = {s["job_id"] for s in route["stops"]}
            if (vehicles[route["vehicle_id"]].get("locked_prefix") or members & transfer_jobs
                    or any(jobs[j].get("already_onboard") for j in members)):
                continue
            for name in members:
                for activity in jobs[name]["activities"]:
                    for place in activity["places"]:
                        place["windows"] = place["windows"][-1:]
        # This is untimed scheduling precision, never an optimization budget or
        # operational limit change. The emitted visits must replay under the
        # untouched residual problem as well as this stricter witness problem.
        problem["config"]["schedule_beam"] = 64
    if args.schedule_beam is not None:
        if args.schedule_beam < 1:
            raise ValueError("positive witness beam required")
        problem["config"]["schedule_beam"] = args.schedule_beam
    for name, value in [("problem.json", problem), ("seed-order.json", seed)]:
        (args.output / name).write_text(json.dumps(value, separators=(",", ":"), allow_nan=False))
    (args.output / "manifest.json").write_text(json.dumps({
        "result_sha256": sha(args.result),
        "source_order_kind": "separately_solved_identical_residual" if args.solved_result else "updated_reference_order",
        "source_solved_result_sha256" if args.solved_result else "updated_seed_sha256": sha(original),
        "same_exact_residual": bool(args.solved_result),
        "preparer_sha256": sha(Path(__file__)), "cold_optimizer_consumed_witness": False,
        "native_scheduling_and_replay_required": True, "activity_stops": len(remaining),
        "last_original_windows_only_for_free_witness_jobs": args.late_free_vehicles,
        "transfer_routes_keep_original_windows": True,
        "witness_only_schedule_beam": problem["config"]["schedule_beam"],
        "files_sha256": {name: sha(args.output / name) for name in ["problem.json", "seed-order.json", "verification-problem.json"]
                         if (args.output / name).exists()}
    }, indent=2))


if __name__ == "__main__":
    main()
