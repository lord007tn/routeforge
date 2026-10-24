"""Feature-use inventory of saved emitted visits; run native replay separately."""
from __future__ import annotations
import argparse
import json
from pathlib import Path


def merged_intervals(windows: list[dict]) -> list[tuple[float, float]]:
    result = []
    for a, b in sorted((w["start_s"], w["end_s"]) for w in windows):
        if result and a <= result[-1][1]:
            result[-1] = (result[-1][0], max(result[-1][1], b))
        else:
            result.append((a, b))
    return result


def inventory(problem: dict, solution: dict) -> dict:
    jobs = {j["id"]: j for j in problem["jobs"]}
    vehicles = {v["id"]: v for v in problem["vehicles"]}
    resource = {name: d for d, name in enumerate(problem["resources"])}
    policy = problem.get("driver_policy", {})
    initial_driver = {a["vehicle_id"]: a["initial_driver_id"] for a in policy.get("assignments", [])}
    forbidden = {d["id"]: merged_intervals(d.get("forbidden_windows", [])) for d in policy.get("drivers", [])}
    result = {"native_replay_required_separately": True, "served_jobs": 0,
        "unassigned_jobs": len(solution.get("unassigned", [])), "activity_visits": 0,
        "positive_service_visits": 0, "refuel_visits": 0, "fuel_added_l": 0.0,
        "driver_handovers": 0, "driver_wait_visits": 0, "driver_wait_s": 0.0,
        "forbidden_window_wait_overlap_s": 0.0,
        "closure_wait_s": 0.0, "compatible_mixed_cargo_prefixes": 0,
        "incompatible_cargo_prefixes": 0, "mixed_passenger_prefixes": 0,
        "routes_reusing_vehicle_for_both_passenger_groups": 0,
        "capacity_binding_visits": {r: 0 for r in resource}, "served_jobs_with_multiple_windows": 0,
        "served_four_activity_jobs": 0, "served_exposure_limited_jobs": 0, "served_passenger_jobs": 0,
        "served_cargo_classes": {}, "served_transfer_endpoint_visits": 0}
    endpoints = {(t[key + "_job_id"], t[key + "_activity_id"]) for t in problem.get("transfers", []) for key in ("from", "to")}
    served = set()
    banned = [set(pair) for pair in problem.get("cargo_policy", {}).get("incompatible_pairs", [])]
    for route in solution["routes"]:
        members = {v["job_id"] for v in route["visits"] if v["kind"] == "activity"}
        own = {j: list(jobs[j].get("initial_load") or [0.0] * len(resource)) for j in members}
        seen_groups = set()
        driver = route["visits"][0].get("driver_id") or initial_driver.get(route["vehicle_id"])
        for visit in route["visits"]:
            kind = visit["kind"]
            # Handover metadata names the replacement; before handling starts,
            # the old driver controls the vehicle's parked interval.
            waiting_driver = driver if kind == "driver_handover" else visit.get("driver_id") or driver
            if kind in ("activity", "refuel", "driver_wait", "driver_handover"):
                end = visit["departure_s"] if kind == "driver_wait" else visit["service_start_s"]
                result["forbidden_window_wait_overlap_s"] += sum(max(0.0, min(end, b) - max(visit["arrival_s"], a))
                    for a, b in forbidden.get(waiting_driver, []))
            result["closure_wait_s"] += visit.get("closure_wait_from_previous_s", 0.0)
            if kind == "refuel":
                result["refuel_visits"] += 1
                result["fuel_added_l"] += visit["fuel_added_l"]
            elif kind == "driver_handover":
                result["driver_handovers"] += 1
                driver = visit.get("driver_id") or driver
            elif kind == "driver_wait":
                result["driver_wait_visits"] += 1
                result["driver_wait_s"] += visit["departure_s"] - visit["arrival_s"]
            if kind != "activity":
                continue
            result["activity_visits"] += 1
            result["positive_service_visits"] += visit["departure_s"] > visit["service_start_s"]
            j = jobs[visit["job_id"]]
            served.add(j["id"])
            a = next(a for a in j["activities"] if a["id"] == visit["activity_id"])
            for d, delta in enumerate(a["load_change"]):
                own[j["id"]][d] += delta
            if (j["id"], a["id"]) in endpoints:
                result["served_transfer_endpoint_visits"] += 1
            classes = {jobs[name]["cargo"]["class_id"] for name, load in own.items()
                if jobs[name].get("cargo") and load[resource[jobs[name]["cargo"]["resource"]]] > 1e-6}
            incompatible = any(pair <= classes for pair in banned) or (len(classes) > 1 and
                (vehicles[route["vehicle_id"]].get("cargo") or {}).get("no_mixed_classes", False))
            result["compatible_mixed_cargo_prefixes"] += len(classes) > 1 and not incompatible
            result["incompatible_cargo_prefixes"] += incompatible
            groups = {jobs[name].get("passenger_group") or "unspecified" for name, load in own.items()
                if "seats" in resource and load[resource["seats"]] > 1e-6}
            result["mixed_passenger_prefixes"] += len(groups) > 1
            seen_groups |= groups
            for name, d in resource.items():
                cap = vehicles[route["vehicle_id"]]["capacity"][d]
                result["capacity_binding_visits"][name] += cap > 0 and abs(visit["load_after"][d] - cap) <= 1e-6
        result["routes_reusing_vehicle_for_both_passenger_groups"] += {"male", "female"} <= seen_groups
    result["served_jobs"] = len(served)
    for name in served:
        j = jobs[name]
        result["served_jobs_with_multiple_windows"] += any(len(place["windows"]) > 1 for a in j["activities"] for place in a["places"])
        result["served_four_activity_jobs"] += len(j["activities"]) == 4
        result["served_exposure_limited_jobs"] += j.get("cargo_exposure") is not None
        result["served_passenger_jobs"] += "seats" in resource and (
            (j.get("initial_load") or [0.0] * len(resource))[resource["seats"]] > 1e-6 or
            any(abs(a["load_change"][resource["seats"]]) > 1e-6 for a in j["activities"]))
        if j.get("cargo"):
            cls = j["cargo"]["class_id"]
            result["served_cargo_classes"][cls] = result["served_cargo_classes"].get(cls, 0) + 1
    return result


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--problem", type=Path)
    parser.add_argument("--solution", type=Path)
    parser.add_argument("--result", type=Path, help="saved ReplanResult; use its residual model and solution together")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.output.exists():
        raise SystemExit("refusing to overwrite inventory")
    if args.result:
        if args.problem or args.solution:
            parser.error("--result cannot be combined with --problem/--solution")
        result = json.loads(args.result.read_text())
        problem, solution = result["residual_problem"], result["solution"]
    else:
        if not args.problem or not args.solution:
            parser.error("supply --result or both --problem and --solution")
        problem, solution = json.loads(args.problem.read_text()), json.loads(args.solution.read_text())
    args.output.write_text(json.dumps(inventory(problem, solution), indent=2))


if __name__ == "__main__":
    main()
