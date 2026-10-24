#!/usr/bin/env python3
"""Reproduce initial planning followed by observed pickups and a live update.

All travel and events are synthetic. No live provider or customer data is used.
"""
import argparse
import copy
import json
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent


def place(location):
    return {"location": location, "service_s": 0,
            "windows": [{"start_s": 0, "end_s": 7200}]}


def rider(identifier, group, pickup, drop):
    return {"id": identifier, "passenger_group": group, "max_ride_time_s": 3600,
            "activities": [
                {"id": "board", "kind": "pickup", "load_change": [1], "places": [place(pickup)]},
                {"id": "alight", "kind": "delivery", "load_change": [-1], "places": [place(drop)]}]}


def fixtures():
    initial = {
        "problem_type": "DARPMTW",
        "locations": ["depot", "male-pickup", "male-drop", "female-pickup", "female-drop", "new-pickup", "new-drop"],
        "resources": ["seats"],
        "travel": {"kind": "synthetic_euclidean", "coordinates_m": [[0, 0], [1000, 0], [4000, 0], [0, 1000], [0, 4000], [2000, 200], [4500, 400]], "speed_mps": 10},
        "vehicles": [], "jobs": [rider("male-rider", "male", 1, 2), rider("female-rider", "female", 3, 4)],
        "config": {"time_limit_ms": 1000, "max_iterations": 20, "parallelism": 1, "seed": 42},
        "provenance": {"matrix_source": "synthetic planar fixture", "traffic_source": "synthetic event", "weather_source": "synthetic event"}}
    for group in ["male", "female"]:
        initial["vehicles"].append({"id": group + "-bus", "start": 0, "end": 0,
            "shift": {"start_s": 0, "end_s": 7200}, "capacity": [8],
            "allowed_passenger_groups": [group], "no_mixed_passengers": True,
            "max_stops": 20, "max_places": 8, "max_distance_m": 80000,
            "max_route_duration_s": 7200,
            "fuel": {"tank_l": 70, "initial_l": 60, "reserve_l": 5, "litres_per_km": 0.12,
                     "load_litres_per_km_per_unit": [0.01]}})
    updated = copy.deepcopy(initial)
    updated["jobs"].append(rider("new-male-rider", "male", 5, 6))
    updated["conditions"] = [
        {"kind": "traffic", "start_s": 100, "end_s": 1200, "duration_multiplier": 1.6, "source": "synthetic congestion event"},
        {"kind": "weather", "start_s": 100, "end_s": 1800, "duration_multiplier": 1.1, "fuel_multiplier": 1.05, "source": "synthetic rain event"}]
    update = {"revision": 2, "previous_revision": 1, "now_s": 100, "problem": updated,
              "previous_solution": None, "vehicle_states": [], "completed": [], "committed_prefixes": []}
    for group, pickup in [("male", 1), ("female", 3)]:
        job, bus = group + "-rider", group + "-bus"
        update["vehicle_states"].append({"vehicle_id": bus, "location": pickup,
            "available_from_s": 100, "fuel_l": 59.87, "distance_consumed_m": 1000,
            "stops_consumed": 1, "route_started_at_s": 0, "visited_locations": [pickup],
            "onboard": [{"job_id": job, "load": [1], "pickup_departure_s": 100}]})
        update["completed"].append({"vehicle_id": bus, "job_id": job, "activity_id": "board", "place_index": 0, "departure_s": 100})
        update["committed_prefixes"].append({"vehicle_id": bus, "activities": [{"job_id": job, "activity_id": "alight", "place_index": 0}]})
    return initial, update


def save(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8")


def run(engine, *arguments):
    subprocess.run([str(engine), *map(str, arguments)], check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", type=Path, help="Path to a built RouteForge v3 binary")
    args = parser.parse_args()
    initial, update = fixtures()
    save(HERE / "initial.problem.json", initial)
    save(HERE / "update.request.template.json", update)
    if args.engine is None:
        print("Wrote two synthetic input fixtures. Add --engine /path/to/routeforge to execute the replay.")
        return
    engine = args.engine.resolve()
    run_dir = HERE / "generated"
    run_dir.mkdir(exist_ok=True)
    initial_solution = run_dir / "initial.solution.json"
    run(engine, "solve", HERE / "initial.problem.json", initial_solution)
    run(engine, "validate", HERE / "initial.problem.json", initial_solution)
    prior = json.loads(initial_solution.read_text(encoding="utf-8"))
    assert not prior["unassigned"], "Initial fixture must have full coverage"
    for route in prior["routes"]:
        first = next(v for v in route["visits"] if v["kind"] == "activity")
        assert first["activity_id"] == "board" and abs(first["departure_s"] - 100) < 1e-6
    update["previous_solution"] = prior
    request_path, result_path = run_dir / "update.request.json", run_dir / "update.result.json"
    save(request_path, update)
    run(engine, "replan", request_path, result_path)
    run(engine, "validate-replan", request_path, result_path)
    result = json.loads(result_path.read_text(encoding="utf-8"))
    assert result["solution"]["dispatchable"] and not result["solution"]["unassigned"]
    assert result["audit"]["completed_activities"] == 2
    assert result["audit"]["retained_assignments"] == 2
    for route in result["solution"]["routes"]:
        first = next(v for v in route["visits"] if v["kind"] == "activity")
        assert first["activity_id"] == "alight", "Accepted next drop must stay first"
    print(json.dumps({"initial_requests": 2, "updated_requests": 3, "completed_pickups": 2,
                      "dispatchable": result["solution"]["dispatchable"], "audit": result["audit"]}, indent=2))


if __name__ == "__main__":
    main()
