"""Explicit scale dimensions. Every profile is fictional and keeps its own contract."""
import math
import random

from generate import generate

PROFILES = ("balanced-fleet", "fleet-routes", "single-route", "single-route-day")
RUNGS = (10, 100, 1000, 10000, 25000, 50000, 100000, 250000, 500000, 1000000)


def workload(profile, size, seed, budget_ms):
    if profile not in PROFILES or size < 10 or size % 2:
        raise ValueError("registered profile and even size >= 10 required")
    if profile == "balanced-fleet":
        jobs = size // 2
        vehicles = 5 * math.ceil(jobs / 40)
        problem = generate(jobs, vehicles, seed, budget_ms)
    elif profile == "fleet-routes":
        # One mandatory delivery per route. All vehicles must be occupied for
        # complete coverage because each vehicle can visit only one customer.
        problem = generate(size, size, seed, budget_ms, delivery_only=True)
        for vehicle in problem["vehicles"]:
            vehicle["max_stops"] = 1
    else:
        jobs = size // 2
        problem = generate(jobs, 1, seed, budget_ms)
        horizon = 43200 if profile == "single-route-day" else size * 120 + 86400
        vehicle = problem["vehicles"][0]
        vehicle.update(capacity=[500, 8, 8], max_stops=size,
            shift={"start_s": 0, "end_s": horizon},
            cargo={"equipment": ["fridge"], "temperature_c": {"min_c": 3, "max_c": 6}})
        driver = problem["driver_policy"]["drivers"][0]
        driver.update(allowed_passenger_groups=["male", "female"],
            working_windows=[{"start_s": 0, "end_s": horizon}])
        for i, job in enumerate(problem["jobs"]):
            x, y = 1 + (i % 1000) * 10, 1 + (i // 1000) * 10
            for a, point in zip(job["activities"], ([x, y], [x + 1, y])):
                place = a["places"][0]
                problem["travel"]["coordinates_m"][place["location"]] = point
                place["windows"] = [{"start_s": 0, "end_s": horizon - 30}]
            if "cargo" in job:
                job["cargo_exposure"] = {"resource": "kg", "max_duration_s": 3600, "max_distance_m": 10000}
        station_nodes = [0] + [1 + 2 * i for i in range(jobs)
            if i % 1000 % 100 == 0 and i // 1000 % 50 == 0]
        problem["fuel_stations"] = [{"id": f"fuel-{i}", "location": location,
            "setup_s": 60, "litres_per_second": 1,
            "windows": [{"start_s": 0, "end_s": horizon}]}
            for i, location in enumerate(station_nodes)]
        # Neither input order nor IDs supply an execution witness.
        random.Random(seed + 70000).shuffle(problem["jobs"])
    service = sum(min(p["service_s"] for p in a["places"])
        for j in problem["jobs"] for a in j["activities"])
    single = profile.startswith("single-route")
    horizon = problem["vehicles"][0]["shift"]["end_s"]
    return problem, {"profile": profile, "rung": size,
        "rung_unit": "vehicles_and_routes" if profile == "fleet-routes" else "activity_stops",
        "target_occupied_routes": size if profile == "fleet-routes" else 1 if single else None,
        "minimum_service_s": service,
        "single_vehicle_service_bound_exceeds_shift": single and service > horizon,
        "hypothetical_long_horizon": profile == "single-route",
        "shift_horizon_s": horizon}
