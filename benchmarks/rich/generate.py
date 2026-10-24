"""Generate a rich city fleet problem for the cross-solver comparison.

usage: generate.py JOBS SEED OUT.json

Every constraint family RouteForge models appears with operational magnitudes:

* three depots; vans, refrigerated vans and minibuses with two load dimensions
  (kg, seats); shifts 06:00-20:00 and a 12 h route limit;
* parcels and chemicals delivered from the depot, some with split time windows;
* cold-chain deliveries: fridge equipment, 2-6 C, at most 3 h onboard; food and
  chemicals never onboard together;
* passenger trips (pickup and drop) with male/female groups, a 45 min ride
  limit, and minibuses that never mix groups;
* fuel tanks with distance, load and idle consumption and four stations;
* EU-style driving rules: 4.5 h of driving, then a 45 min break; 9 h a day;
* rush-hour traffic (x1.4 at 07:00-09:00 and 16:00-18:00).

Travel is planar at 11 m/s (about 40 km/h) with whole-metre distances. The
generator is deterministic for a given JOBS and SEED.
"""
from __future__ import annotations

import json
import math
import random
import sys

HOUR = 3600
SPEED = 11.0
SIDE = 30_000  # metres


def main() -> None:
    n, seed, out = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
    rng = random.Random(seed)
    centres = [(rng.uniform(0.15, 0.85) * SIDE, rng.uniform(0.15, 0.85) * SIDE) for _ in range(8)]

    def point() -> list[float]:
        if rng.random() < 0.8:
            cx, cy = rng.choice(centres)
            x, y = rng.gauss(cx, 2500), rng.gauss(cy, 2500)
        else:
            x, y = rng.uniform(0, SIDE), rng.uniform(0, SIDE)
        return [round(min(max(x, 0), SIDE)), round(min(max(y, 0), SIDE))]

    coords = [[0.25 * SIDE, 0.25 * SIDE], [0.75 * SIDE, 0.3 * SIDE], [0.5 * SIDE, 0.8 * SIDE]]
    names = ["depot-a", "depot-b", "depot-c"]
    stations = []
    for k, (x, y) in enumerate([(0.05, 0.5), (0.95, 0.5), (0.5, 0.05), (0.5, 0.95)]):
        coords.append([x * SIDE, y * SIDE])
        names.append(f"station-{k}")
        stations.append({"id": f"fuel-{k}", "location": len(coords) - 1, "setup_s": 300,
                         "litres_per_second": 0.8, "windows": [{"start_s": 5 * HOUR, "end_s": 22 * HOUR}]})

    def location(name: str) -> int:
        coords.append(point())
        names.append(name)
        return len(coords) - 1

    def windows() -> list[dict]:
        r = rng.random()
        if r < 0.5:  # all day
            return [{"start_s": 7 * HOUR, "end_s": 19 * HOUR}]
        if r < 0.8:  # a two-hour slot
            s = rng.randrange(8, 17) * HOUR
            return [{"start_s": s, "end_s": s + 2 * HOUR}]
        # split: morning or afternoon
        return [{"start_s": 8 * HOUR, "end_s": 11 * HOUR}, {"start_s": 14 * HOUR, "end_s": 17 * HOUR}]

    jobs = []
    for j in range(n):
        r = rng.random()
        if r < 0.45:
            kind = "parcel"
        elif r < 0.6:
            kind = "cold"
        elif r < 0.65:
            kind = "chemical"
        else:
            kind = "trip"
        if kind == "trip":
            seats = rng.choice([1, 1, 1, 2, 2, 3])
            pick_start = rng.randrange(7 * HOUR, 18 * HOUR, 300)
            jobs.append({
                "id": f"trip-{j}", "passenger_group": rng.choice(["male", "female"]),
                "max_ride_time_s": 45 * 60,
                "activities": [
                    {"id": "pickup", "kind": "pickup", "load_change": [0, seats],
                     "places": [{"location": location(f"pickup-{j}"), "service_s": 120,
                                 "windows": [{"start_s": pick_start, "end_s": pick_start + 20 * 60}]}]},
                    {"id": "drop", "kind": "delivery", "load_change": [0, -seats],
                     "places": [{"location": location(f"drop-{j}"), "service_s": 60,
                                 "windows": [{"start_s": pick_start, "end_s": pick_start + 2 * HOUR}]}]},
                ]})
            continue
        kg = rng.randint(5, 120)
        job = {"id": f"{kind}-{j}", "initial_load": [kg, 0],
               "activities": [{"id": "drop", "kind": "delivery", "load_change": [-kg, 0],
                               "places": [{"location": location(f"{kind}-{j}"),
                                           "service_s": rng.choice([180, 240, 300, 420]),
                                           "windows": windows()}]}]}
        if kind == "cold":
            job["cargo"] = {"class_id": "food", "resource": "kg", "required_equipment": ["fridge"],
                            "temperature_c": {"min_c": 2, "max_c": 6}}
            job["cargo_exposure"] = {"resource": "kg", "max_duration_s": 3 * HOUR}
        elif kind == "chemical":
            job["cargo"] = {"class_id": "chemical", "resource": "kg"}
        jobs.append(job)

    vehicles = []
    count = max(3, round(n / 11))
    rest = {"max_continuous_driving_s": 16200, "break_s": 2700,
            "max_daily_driving_s": 32400, "daily_rest_s": 39600}
    for k in range(count):
        depot = k % 3
        r = k % 10
        if r < 6:
            kind, cap, extra = "van", [900, 0], {}
        elif r < 8:
            kind, cap = "reefer", [700, 0]
            extra = {"cargo": {"equipment": ["fridge"], "temperature_c": {"min_c": 3, "max_c": 5}}}
        else:
            kind, cap, extra = "minibus", [60, 8], {"no_mixed_passengers": r == 9}
        tank = 70.0
        vehicles.append({
            "id": f"{kind}-{k}", "start": depot, "end": depot,
            "shift": {"start_s": 6 * HOUR, "end_s": 20 * HOUR}, "capacity": cap,
            "max_route_duration_s": 12 * HOUR,
            "fuel": {"tank_l": tank, "initial_l": round(rng.uniform(0.25, 0.6) * tank, 1), "reserve_l": 5,
                     "litres_per_km": 0.11 if kind != "minibus" else 0.14, "idle_litres_per_hour": 0.8,
                     "load_litres_per_km_per_unit": [0.00002, 0.002]},
            "rest": dict(rest, driven_since_break_s=float(rng.choice([0, 0, 3600, 7200]))),
            **extra,
        })
    problem = {
        "schema_version": 1,
        "locations": names,
        "resources": ["kg", "seats"],
        "travel": {"kind": "synthetic_euclidean", "coordinates_m": coords, "speed_mps": SPEED,
                   "distance_rounding_m": 1},
        "vehicles": vehicles,
        "jobs": jobs,
        "cargo_policy": {"classes": ["food", "chemical"], "incompatible_pairs": [["food", "chemical"]]},
        "fuel_stations": stations,
        "conditions": [
            {"kind": "traffic", "start_s": 7 * HOUR, "end_s": 9 * HOUR, "duration_multiplier": 1.4},
            {"kind": "traffic", "start_s": 16 * HOUR, "end_s": 18 * HOUR, "duration_multiplier": 1.4},
        ],
        "objective": {"per_distance_m": 0.001, "per_duration_s": 0.0},
        "config": {"time_limit_ms": 60000, "seed": seed, "allow_partial": True},
    }
    with open(out, "w") as f:
        json.dump(problem, f)
    print(f"{out}: {n} jobs, {count} vehicles, {len(coords)} locations")


if __name__ == "__main__":
    main()
