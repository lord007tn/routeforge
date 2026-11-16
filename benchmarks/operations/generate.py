"""Deterministic fictional fleets with unique pickup/drop locations, no dense matrix."""
import argparse
import json
import random
from pathlib import Path


def generate(jobs, trucks, seed, budget_ms, delivery_only=False):
    if jobs < 1 or trucks < 1 or budget_ms < 1:
        raise ValueError("positive jobs, trucks and budget required")
    rng = random.Random(seed)
    names = ["depot"]
    points = [[0., 0.]]

    def place(name, point):
        names.append(name)
        points.append(point)
        return {"location": len(names) - 1, "service_s": 30,
                "windows": [{"start_s": 0, "end_s": 20000}, {"start_s": 22000, "end_s": 40000}]}

    work = []
    for i in range(jobs):
        group = i % 5
        x, y = rng.uniform(100, 25000), rng.uniform(100, 25000)
        load = [0, 0, rng.choice([1, 2])] if group < 2 else [rng.randint(20, 80), 1, 0]
        activities = []
        if not delivery_only:
            activities.append({"id": "pickup", "kind": "pickup", "load_change": load,
                "places": [place(f"pickup-{i}", [x, y])]})
        activities.append({"id": "drop", "kind": "delivery", "load_change": [-x for x in load],
            "places": [place(f"drop-{i}", [x + rng.uniform(100, 1000), y + rng.uniform(100, 1000)])]})
        job = {"id": f"job-{i}", "priority": 1 + i % 3, "activities": activities}
        if delivery_only:
            job["initial_load"] = load
        if group < 2:
            job.update(passenger_group="male" if group == 0 else "female")
            if not delivery_only:
                job["max_ride_time_s"] = 3600
        else:
            job["cargo"] = {"class_id": "chemical" if group == 2 else "food", "resource": "kg"}
            if group == 4:
                job["cargo"].update(required_equipment=["fridge"], temperature_c={"min_c": 2, "max_c": 8})
        work.append(job)
    vehicles, drivers, assignments = [], [], []
    for i in range(trucks):
        bus = i % 5 < 2
        vehicle = {"id": f"truck-{i}", "start": 0, "end": 0,
            "capacity": [0, 0, 8] if bus else [300 + 100 * (i % 3), 8, 0],
            "shift": {"start_s": 0, "end_s": 43200}, "max_stops": 32,
            "no_mixed_passengers": True,
            "fuel": {"tank_l": 80, "initial_l": 80, "reserve_l": 5, "litres_per_km": .15,
                     "idle_litres_per_hour": .5},
            "rest": {"max_continuous_driving_s": 16200, "break_s": 2700},
            "costs": {"fixed": 50 + i % 3 * 10, "per_distance_m": .001,
                      "per_duration_s": .005, "per_fuel_l": 1.8}}
        if not bus:
            vehicle["cargo"] = {"equipment": ["fridge"], "temperature_c": {"min_c": 3, "max_c": 6}}
        vehicles.append(vehicle)
        drivers.append({"id": f"driver-{i}", "working_windows": [{"start_s": 0, "end_s": 43200}],
            "allowed_passenger_groups": ["male"] if i % 5 == 0 else ["female"] if i % 5 == 1 else []})
        assignments.append({"vehicle_id": vehicle["id"], "initial_driver_id": f"driver-{i}", "handovers": []})
    return {"schema_version": 1, "locations": names, "resources": ["kg", "pallets", "seats"],
        "travel": {"kind": "synthetic_euclidean", "coordinates_m": points, "speed_mps": 12},
        "jobs": work, "vehicles": vehicles,
        "driver_policy": {"drivers": drivers, "assignments": assignments},
        "cargo_policy": {"classes": ["food", "chemical"], "incompatible_pairs": [["food", "chemical"]]},
        "required_job_ids": [j["id"] for j in work],
        "fuel_stations": [{"id": "depot-fuel", "location": 0, "setup_s": 60, "litres_per_second": 1,
                           "windows": [{"start_s": 0, "end_s": 43200}]}],
        "conditions": [{"kind": "traffic", "start_s": 3600, "end_s": 10800, "duration_multiplier": 1.4},
                       {"kind": "weather", "start_s": 12000, "end_s": 16000, "duration_multiplier": 1.2,
                        "fuel_multiplier": 1.05}],
        "objective": {"per_distance_m": .001, "per_duration_s": .005, "per_fuel_l": 1.8},
        "config": {"time_limit_ms": budget_ms, "max_iterations": 1000000, "parallelism": 1,
                   "seed": seed, "allow_partial": True}}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--jobs", type=int, required=True)
    parser.add_argument("--trucks", type=int, required=True)
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--budget-ms", type=int, default=20000)
    args = parser.parse_args()
    args.output.write_text(json.dumps(generate(args.jobs, args.trucks, args.seed, args.budget_ms)), encoding="utf-8")
