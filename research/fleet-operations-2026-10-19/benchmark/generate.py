"""Generate the declared FULL rich dynamic benchmark; no solver or network calls.

Road distances are the original public Loggi LOWER_ROW matrix, decoded through
the lab's preserved public_formats.loggi parser. Repeated orders do not create
new road nodes. Durations, demand, service and operational events are synthetic.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
from pathlib import Path
import sys

LAB = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(LAB / "benchmarks"))
from public_formats import loggi  # noqa: E402

HORIZON_S = 1_000_000.0
RENDEZVOUS_S = 18_000.0


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def reference_order(path: Path) -> list[int]:
    routes = [list(map(int, row.split(":", 1)[1].split()))
              for row in path.read_text().splitlines() if row.startswith("Route #")]
    order = [node for route in routes for node in route]
    if len(order) != 1000 or set(order) != set(range(1, 1001)):
        raise ValueError("Loggi reference must cover the 1,000 customers exactly once")
    return order


def activity(kind: str, node: int, quantity: float, service: float = 15.0,
             at: float | None = None) -> dict:
    return {"id": "pickup" if kind == "pickup" else "drop", "kind": kind,
            "load_change": [quantity], "places": [{"location": node,
            "service_s": service, "windows": [{"start_s": at or 0.0,
            "end_s": HORIZON_S if at is None else at}]}]}


def pair(index: int, pickup: int, drop: int) -> dict:
    return {"id": f"order-{index:06d}", "initial_load": [0.0],
            "cargo": {"class_id": "chilled-food", "resource": "kg",
                      "required_equipment": ["certified-fridge"],
                      "temperature_c": {"min_c": 2.0, "max_c": 8.0}},
            "cargo_exposure": {"resource": "kg", "max_duration_s": 200_000.0,
                               "max_distance_m": 3_000_000.0},
            "activities": [activity("pickup", pickup, 1.0),
                           activity("delivery", drop, -1.0)]}


def assemble(base: dict, order: list[int], stops: int, vehicles: int) -> tuple[dict, dict]:
    if stops < 40 or stops % 2 or vehicles < 4 or vehicles > stops // 2:
        raise ValueError("use an even stop count >=40 and 4..jobs vehicles")
    jobs_n = stops // 2
    p = {key: base[key] for key in ("locations", "travel", "provenance")}
    p["schema_version"] = 1
    p["resources"] = ["kg"]
    p["cargo_policy"] = {"classes": ["chilled-food"]}
    p["vehicles"] = [{"id": f"vehicle-{i}", "start": 0, "end": 0,
                     "shift": {"start_s": 0.0, "end_s": HORIZON_S},
                     "capacity": [100.0], "cargo": {
                         "equipment": ["certified-fridge"],
                         "temperature_c": {"min_c": 3.0, "max_c": 6.0}}}
                    for i in range(vehicles)]
    p["jobs"] = [pair(i, 0, order[(i - 2) % len(order)]) for i in range(jobs_n)]
    # Two free-assignment legs of the same physical one-kg consignment. A fixed
    # future handling window makes the separately constructed witness provable.
    p["jobs"][0]["activities"][1] = activity("delivery", 1, -1.0, 30.0, RENDEZVOUS_S)
    p["jobs"][1]["activities"][0] = activity("pickup", 1, 1.0, 30.0, RENDEZVOUS_S)
    p["jobs"][1]["activities"][1] = activity("delivery", order[0], -1.0)
    p["transfers"] = [{"id": "cold-hub-transfer", "cargo_id": "physical-order-000000",
                       "from_job_id": p["jobs"][0]["id"], "from_activity_id": "drop",
                       "to_job_id": p["jobs"][1]["id"], "to_activity_id": "pickup",
                       "location": 1, "handling_s": 30.0}]
    drivers = [{"id": f"driver-{i}", "working_windows": [
        {"start_s": 0.0, "end_s": HORIZON_S}]} for i in range(vehicles)]
    drivers.append({"id": "driver-2-relief", "working_windows": [
        {"start_s": 0.0, "end_s": HORIZON_S}]})
    assignments = [{"vehicle_id": f"vehicle-{i}", "initial_driver_id": f"driver-{i}"}
                   for i in range(vehicles)]
    # The first driver cannot carry the complete route beyond the swap window.
    drivers[2]["working_windows"][0]["end_s"] = 120.0
    assignments[2]["handovers"] = [{"id": "depot-relief", "to_driver_id": "driver-2-relief",
        "location": 0, "window": {"start_s": 0.0, "end_s": 120.0},
        "buffer_s": 60.0, "replacement_ready_at_s": 0.0}]
    p["driver_policy"] = {"drivers": drivers, "assignments": assignments}
    p["required_job_ids"] = [j["id"] for j in p["jobs"]]
    p["config"] = {"time_limit_ms": 30_000, "max_iterations": 1_000_000,
        "seed": 42019, "parallelism": 1, "candidate_vehicles": 12,
        "insertion_positions": 12, "insertion_beam": 16, "schedule_beam": 4,
        "regret_batch": 8, "destroy_fraction": 0.03, "allow_partial": True}
    p["provenance"]["matrix_source"] += (
        "; repeated synthetic one-kg paired orders over the original nodes; "
        "FULL declared driver calendars/handover, chilled cargo lifetime and custody transfer")
    routes = [[0], [1]] + [[] for _ in range(vehicles - 2)]
    # Balanced contiguous blocks preserve the published road order as a warm
    # construction heuristic, without encoding a vehicle assignment constraint.
    for offset, job in enumerate(range(2, jobs_n)):
        bucket = min(vehicles - 3, offset * (vehicles - 2) // max(1, jobs_n - 2))
        routes[bucket + 2].append(job)
    sequences = []
    for i, jobs in enumerate(routes):
        sequences.append({"vehicle_id": f"vehicle-{i}", "stops":
            [{"job_id": p["jobs"][j]["id"], "activity_id": "pickup"} for j in jobs] +
            [{"job_id": p["jobs"][j]["id"], "activity_id": "drop"} for j in jobs]})
    witness = {"schema_version": 1, "kind": "constructed_reference_road_order",
        "cold_optimization": False, "activity_stops": stops, "jobs": jobs_n,
        "vehicles": vehicles, "routes": sequences,
        "labels": {"all_future_vehicle_assignments_free": True,
                   "real_road_nodes": 1001,
                   "unique_customer_locations": len({a["places"][0]["location"]
                       for j in p["jobs"] for a in j["activities"] if a["places"][0]["location"] != 0}),
                   "durations_measured": False, "durations_mps": 12.0,
                   "weather_and_traffic_events": "synthetic what-if updates",
                   "cargo_temperature": "declared maintained 3..6 Celsius, no telemetry",
                   "variant": "FULL"}}
    return p, witness


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stops", type=int, default=200)
    parser.add_argument("--vehicles", type=int)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.output.exists():
        raise SystemExit("output already exists; preserve the original fixture")
    vrp = LAB / "datasets/originals/public/loggi/Loggi-n1001-k31.vrp"
    sol = vrp.with_suffix(".sol")
    p, witness = assemble(loggi(vrp), reference_order(sol), args.stops,
                          args.vehicles or max(8, math.ceil(args.stops * 0.03)))
    args.output.mkdir(parents=True)
    for name, value in (("problem.json", p), ("seed-order.json", witness)):
        (args.output / name).write_text(json.dumps(value, separators=(",", ":"), allow_nan=False))
    manifest = {"source_vrp": str(vrp.relative_to(LAB)), "source_vrp_sha256": digest(vrp),
                "reference_solution": str(sol.relative_to(LAB)), "reference_solution_sha256": digest(sol),
                "generator_sha256": digest(Path(__file__)),
                "parser_sha256": digest(LAB / "benchmarks/public_formats.py"),
                "files": {n: digest(args.output / n) for n in ("problem.json", "seed-order.json")}}
    (args.output / "manifest.json").write_text(json.dumps(manifest, indent=2))
    print(json.dumps({"output": str(args.output), "stops": args.stops,
                      "vehicles": len(p["vehicles"]), "variant": "FULL"}))


if __name__ == "__main__":
    main()
