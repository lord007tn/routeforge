"""Synthetic mixed operations over preserved Loggi road distances; no solver calls."""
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

MAX_SHIFT = 16 * 3600.0
SPEED = 12.0
TRAFFIC = 1.15
RAIN = 1.10
ROLES = ("flex-cargo", "cold-cargo", "chemical", "male-bus", "female-bus", "nonmixed-bus")


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(path: Path, value: object) -> None:
    path.write_text(json.dumps(value, separators=(",", ":"), allow_nan=False), encoding="utf-8")


def reference(path: Path) -> list[int]:
    order = [int(node) for line in path.read_text().splitlines() if line.startswith("Route #")
             for node in line.split(":", 1)[1].split()]
    if len(order) != 1000 or set(order) != set(range(1, 1001)):
        raise ValueError("published reference must cover the 1,000 road customers once")
    return order


def act(name: str, kind: str, node: int, load: list[float], service: float) -> dict:
    return {"id": name, "kind": kind, "load_change": load, "places": [{"location": node,
        "service_s": service, "windows": [{"start_s": 0.0, "end_s": MAX_SHIFT}]}]}


def cargo(kind: str) -> dict:
    return {"class_id": kind, "resource": "kg",
        "required_equipment": ["certified-fridge"] if kind == "chilled-food" else ["sealed"] if kind == "chemical" else [],
        "temperature_c": {"min_c": 2.0, "max_c": 8.0} if kind == "chilled-food" else None}


def job(index: int, kind: str, pickup: int, drops: list[int], multi: bool = False) -> dict:
    passenger = kind in ("male", "female")
    amount = [0.0, 2.0, 0.0] if passenger else [6.0 if kind == "chemical" else 4.0 if kind == "chilled-food" else 2.0, 0.0, 1.0 if kind != "parcel" else 0.0]
    j = {"id": f"mixed-{index:06d}", "priority": 1, "initial_load": [0.0] * 3,
         "required_skills": ["passengers" if passenger else "cargo"], "activities": []}
    if passenger:
        j["passenger_group"] = kind
        j["activities"] = [act("pickup", "pickup", pickup, amount, 25.0),
            act("drop", "delivery", drops[0], [-x for x in amount], 20.0)]
    else:
        j["cargo"] = cargo(kind)
        if multi:
            half = [x / 2 for x in amount]
            j["activities"] = [act("pickup-a", "pickup", pickup, half, 45.0),
                act("pickup-b", "pickup", drops[0], half, 45.0),
                act("drop-a", "delivery", drops[1], [-x for x in half], 90.0),
                act("drop-b", "delivery", drops[2], [-x for x in half], 90.0)]
        else:
            j["activities"] = [act("pickup", "pickup", pickup, amount, 45.0),
                act("drop", "delivery", drops[0], [-x for x in amount], 90.0)]
    return j


def vehicle(index: int) -> dict:
    role = ROLES[index % 6]
    passenger = index % 6 >= 3
    v = {"id": f"vehicle-{index}", "start": 0, "end": 0, "fixed_start": True,
        "shift": {"start_s": 0.0, "end_s": MAX_SHIFT},
        "capacity": [0.0, 4.0 if index % 2 else 8.0, 0.0] if passenger else [12.0 if index % 2 else 18.0, 0.0, 2.0 if index % 2 else 3.0],
        "skills": ["passengers" if passenger else "cargo"]}
    if passenger:
        v["allowed_passenger_groups"] = ["male"] if role == "male-bus" else ["female"] if role == "female-bus" else ["male", "female"]
        v["no_mixed_passengers"] = True
    else:
        v["cargo"] = {"equipment": ["sealed", "certified-fridge"] if role == "flex-cargo" else ["certified-fridge", "dedicated-cold-compartment"] if role == "cold-cargo" else ["sealed"],
            "temperature_c": {"min_c": 3.0, "max_c": 6.0} if role != "chemical" else None,
            "no_mixed_classes": role != "flex-cargo"}
    return v


def work_start(t: float, duration: float, rest: tuple[float, float] | None) -> float:
    if rest and t < rest[1] and t + duration > rest[0]:
        return rest[1]
    return t


def timeline(p: dict, sequence: list[tuple[int, int]], start: float,
             rest: tuple[float, float] | None, fixed: dict[tuple[int, int], float]) -> tuple[list[dict], float, float]:
    distance = 0.0
    t = start
    node = 0
    out = []
    for j, a in sequence:
        place = p["jobs"][j]["activities"][a]["places"][0]
        target = place["location"]
        metres = p["travel"]["distances_m"][node][target]
        travel = metres / SPEED * TRAFFIC * RAIN
        departure = work_start(t, travel, rest)
        # One actual first-traversal closure; this is a synthetic forecast.
        if node == 0 and target == p["scenario_closure_target"] and departure < 300.0:
            departure = work_start(300.0, travel, rest)
        arrival = departure + travel
        service = work_start(max(arrival, fixed.get((j, a), 0.0)), place["service_s"], rest)
        distance += metres
        t = service + place["service_s"]
        out.append({"job": j, "activity": a, "start_s": service, "departure_s": t,
                    "distance_m": distance, "location": target})
        node = target
    metres = p["travel"]["distances_m"][node][0]
    t = work_start(t, metres / SPEED * TRAFFIC * RAIN, rest) + metres / SPEED * TRAFFIC * RAIN
    return out, t, distance + metres


def exposure_bounds(p: dict, trace: list[dict]) -> None:
    by_job: dict[int, list[dict]] = {}
    for event in trace:
        by_job.setdefault(event["job"], []).append(event)
    for index, events in by_job.items():
        j = p["jobs"][index]
        if j.get("cargo"):
            batches = []
            maximum_time = maximum_distance = 0.0
            for event in events:
                change = j["activities"][event["activity"]]["load_change"][0]
                if change > 0:
                    batches.append([change, event["start_s"], event["distance_m"]])
                elif change < 0:
                    remaining = -change
                    while remaining > 1e-8:
                        batch = batches[0]
                        maximum_time = max(maximum_time, event["departure_s"] - batch[1])
                        maximum_distance = max(maximum_distance, event["distance_m"] - batch[2])
                        take = min(batch[0], remaining)
                        remaining -= take
                        batch[0] -= take
                        if batch[0] <= 1e-8:
                            batches.pop(0)
            j["cargo_exposure"] = {"resource": "kg", "max_duration_s": math.ceil(maximum_time * 1.25 + 60),
                "max_distance_m": math.ceil(maximum_distance * 1.25 + 100)}
        elif len(events) == 2:
            j["max_ride_time_s"] = math.ceil((events[1]["start_s"] - events[0]["departure_s"]) * 1.25 + 60)


def assemble(base: dict, order: list[int], stops: int, count: int, fuel: bool) -> tuple[dict, dict, dict]:
    if stops < 200 or stops % 2 or count < 18 or count > (stops - 4) // 4:
        raise ValueError("even stops>=200; 18..(stops-4)/4 vehicles ensure repeated roles and a free mixed-cargo truck")
    p = {"schema_version": 1, "locations": base["locations"], "travel": base["travel"],
        "provenance": dict(base["provenance"]), "resources": ["kg", "seats", "pallets"],
        "vehicles": [vehicle(i) for i in range(count)], "jobs": [],
        "cargo_policy": {"classes": ["chilled-food", "chemical", "parcel"],
                         "incompatible_pairs": [["chilled-food", "chemical"], ["parcel", "chemical"]]},
        "objective": {"per_distance_m": 1.0, "per_duration_s": 0.02, "per_fuel_l": 1.0, "per_vehicle": 100.0}}
    sequences: list[list[tuple[int, int]]] = [[] for _ in range(count)]
    source = job(0, "chilled-food", 0, [order[0]])
    receiver = job(1, "chilled-food", order[0], [order[1]])
    source["activities"][1]["places"][0]["service_s"] = 30.0
    receiver["activities"][0]["places"][0]["service_s"] = 30.0
    p["jobs"] += [source, receiver]
    sequences[0] = [(0, 0), (0, 1)]
    sequences[6] = [(1, 0), (1, 1)]
    p["transfers"] = [{"id": "cold-crossdock", "cargo_id": "physical-cold-consignment", "from_job_id": source["id"],
        "from_activity_id": "drop", "to_job_id": receiver["id"], "to_activity_id": "pickup", "location": order[0], "handling_s": 30.0}]
    cursor = 2
    available = [i for i in range(count) if i not in (0, 6)]
    units = (stops - 4) // 2
    for offset, v in enumerate(available):
        remaining = units // len(available) + (offset < units % len(available))
        previous = 0
        block = 0
        while remaining:
            role = v % 6
            kinds = ["male"] if role == 3 else ["female"] if role == 4 else ["male" if block % 2 == 0 else "female"] if role == 5 else ["chilled-food"] if role == 1 else ["chemical"] if role == 2 else ["chilled-food", "parcel"] if block % 3 == 0 else ["chemical"] if block % 3 == 1 else ["parcel"]
            multi = role < 3 and block % 8 == 1 and remaining >= 2
            batch = []
            if multi:
                nodes = [order[(cursor + k) % len(order)] for k in range(3)]
                cursor += 3
                j = len(p["jobs"])
                p["jobs"].append(job(j, kinds[0], previous, nodes, True))
                if role == 1:
                    p["jobs"][j]["cargo"]["required_equipment"].append("dedicated-cold-compartment")
                sequences[v] += [(j, a) for a in range(4)]
                previous = nodes[-1]
                remaining -= 2
            else:
                for k in range(min(2, remaining)):
                    node = order[cursor % len(order)]
                    cursor += 1
                    j = len(p["jobs"])
                    p["jobs"].append(job(j, kinds[k % len(kinds)], previous, [node]))
                    if role == 1:
                        p["jobs"][j]["cargo"]["required_equipment"].append("dedicated-cold-compartment")
                    batch.append(j)
                sequences[v] += [(j, 0) for j in batch] + [(j, 1) for j in batch]
                previous = p["jobs"][batch[-1]]["activities"][1]["places"][0]["location"]
                remaining -= len(batch)
            block += 1
    p["scenario_closure_target"] = p["jobs"][sequences[3][2][0]]["activities"][sequences[3][2][1]]["places"][0]["location"]
    rendezvous = math.ceil(45.0 + p["travel"]["distances_m"][0][order[0]] / SPEED * TRAFFIC * RAIN + 300.0)
    fixed = {(0, 1): rendezvous, (1, 0): rendezvous}
    plans, rests, fuel_offsets = [], {}, {}
    for v, sequence in enumerate(sequences):
        initial, _, metres = timeline(p, sequence, 60.0 if v == 2 else 0.0, None, fixed)
        if fuel and v % 6 == 1:
            tank = max(20.0, math.ceil((metres / 1000 * 0.2 * 1.3 + 1.0) / 5) * 5.0)
            if tank > 60:
                raise ValueError("cold witness exceeds 300km tank profile; increase fleet or use --fuel off")
            p["vehicles"][v]["fuel"] = {"tank_l": tank, "initial_l": 1.1, "reserve_l": 1.0,
                "litres_per_km": 0.2, "idle_litres_per_hour": 0.3,
                "load_litres_per_km_per_unit": [0.001, 0.0, 0.002]}
            fuel_offsets[v] = 90.0 + (tank - 1.1) / 0.5
        if v % 12 == 5:
            point = initial[len(initial) // 2]["departure_s"] + 1.0
            rests[v] = (point, point + 600.0)
        trace, finish, metres = timeline(p, sequence, fuel_offsets.get(v, 60.0 if v == 2 else 0.0), rests.get(v), fixed)
        if finish > 14 * 3600:
            raise ValueError(f"witness vehicle-{v} needs {finish / 3600:.2f}h; increase fleet, do not inflate horizon")
        shift = min(MAX_SHIFT, max(8 * 3600, math.ceil((finish + 2 * 3600) / 3600) * 3600))
        p["vehicles"][v]["shift"]["end_s"] = shift
        p["vehicles"][v]["max_distance_m"] = math.ceil(metres * 1.15 + 500)
        for event in trace:
            place = p["jobs"][event["job"]]["activities"][event["activity"]]["places"][0]
            t = event["start_s"]
            place["windows"] = [{"start_s": t, "end_s": min(t + 600.0, shift - place["service_s"])},
                {"start_s": t + 1800.0, "end_s": min(t + 2400.0, shift - place["service_s"])}]
            if (event["job"], event["activity"]) in fixed:
                place["windows"] = [{"start_s": rendezvous, "end_s": rendezvous}]
        exposure_bounds(p, trace)
        plans.append({"vehicle_id": f"vehicle-{v}", "events": trace, "finish_s": finish, "distance_m": metres})
    whole_time = plans[6]["events"][-1]["departure_s"] - plans[0]["events"][0]["start_s"]
    whole_distance = plans[0]["events"][-1]["distance_m"] + plans[6]["events"][-1]["distance_m"] - plans[6]["events"][0]["distance_m"]
    for j in (source, receiver):
        j["cargo_exposure"] = {"resource": "kg", "max_duration_s": math.ceil(whole_time * 1.25 + 60),
            "max_distance_m": math.ceil(whole_distance * 1.25 + 100)}
    p["driver_policy"] = {"drivers": [], "assignments": []}
    for v, data in enumerate(p["vehicles"]):
        driver = {"id": f"driver-{v}", "working_windows": [{"start_s": 0.0, "end_s": data["shift"]["end_s"]}]}
        if v in rests:
            driver["forbidden_windows"] = [{"start_s": rests[v][0], "end_s": rests[v][1]}]
        assignment = {"vehicle_id": data["id"], "initial_driver_id": driver["id"]}
        if v == 2:
            driver["working_windows"][0]["end_s"] = 60.0
            relief = {"id": "driver-2-relief", "working_windows": [{"start_s": 0.0, "end_s": data["shift"]["end_s"]}]}
            p["driver_policy"]["drivers"].append(relief)
            assignment["handovers"] = [{"id": "depot-relief", "to_driver_id": relief["id"], "location": 0,
                "window": {"start_s": 0.0, "end_s": 60.0}, "buffer_s": 60.0, "replacement_ready_at_s": 0.0}]
        p["driver_policy"]["drivers"].append(driver)
        p["driver_policy"]["assignments"].append(assignment)
    closure = p.pop("scenario_closure_target")
    p["conditions"] = [{"kind": "traffic", "start_s": 0.0, "end_s": MAX_SHIFT,
        "duration_multiplier": TRAFFIC, "source": "synthetic-congestion-baseline"},
        {"kind": "weather", "start_s": 0.0, "end_s": MAX_SHIFT, "duration_multiplier": RAIN,
         "source": "synthetic-rain-baseline"}, {"kind": "traffic", "start_s": 0.0, "end_s": 300.0,
        "arc": [0, closure], "closed": True, "source": "synthetic-short-road-closure"}]
    if fuel_offsets:
        p["fuel_stations"] = [{"id": "depot-fuel", "location": 0, "setup_s": 90.0,
            "litres_per_second": 0.5, "windows": [{"start_s": 0.0, "end_s": MAX_SHIFT}]}]
    p["required_job_ids"] = [j["id"] for j in p["jobs"]]
    p["config"] = {"time_limit_ms": 20_000, "max_iterations": 1_000_000, "parallelism": 1,
        "seed": 42019, "candidate_vehicles": 12, "insertion_positions": 12,
        "insertion_beam": 16, "schedule_beam": 8, "regret_batch": 8, "allow_partial": True}
    p["provenance"]["matrix_source"] = base["provenance"]["matrix_source"].split(";", 1)[0] + (
        "; original10m units converted to metres; durations synthetic12mps; "
        "mixed synthetic fleet/orders on repeated original nodes with finite8-16h shifts")
    seed = {"schema_version": 1, "kind": "constructed_reference_road_order", "cold_optimization": False,
        "activity_stops": stops, "jobs": len(p["jobs"]), "vehicles": count,
        "routes": [{"vehicle_id": f"vehicle-{v}", "stops": [{"job_id": p["jobs"][j]["id"],
            "activity_id": p["jobs"][j]["activities"][a]["id"]} for j, a in seq]} for v, seq in enumerate(sequences)],
        "labels": {"future_assignments_free": True, "road_nodes": len(p["locations"]), "synthetic_durations": True,
            "fuel_profile": fuel, "witness_is_optimization": False}}
    calibration = {"schema_version": 1, "calculation": "road distances /12mps, multiplicative synthetic traffic/rain; not native feasibility proof",
        "routes": plans, "rests": rests, "fuel_offsets": fuel_offsets, "rendezvous_s": rendezvous,
        "inventory": {"role_counts": {role: sum(v % 6 == i for v in range(count)) for i, role in enumerate(ROLES)},
            "cargo_jobs": sum("cargo" in j for j in p["jobs"]), "passenger_jobs": sum("passenger_group" in j for j in p["jobs"]),
            "four_activity_jobs": sum(len(j["activities"]) == 4 for j in p["jobs"]),
            "fuel_vehicles": len(fuel_offsets), "all_future_allowlists_absent": True,
            "unique_used_road_nodes": len({a["places"][0]["location"] for j in p["jobs"] for a in j["activities"]})}}
    return p, seed, calibration


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stops", type=int, default=200)
    parser.add_argument("--vehicles", type=int)
    parser.add_argument("--fuel", choices=("smoke", "on", "off"), default="smoke")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.output.exists():
        raise SystemExit("refusing to overwrite fixture")
    path = LAB / "datasets/originals/public/loggi/Loggi-n1001-k31.vrp"
    p, seed, calibration = assemble(loggi(path), reference(path.with_suffix(".sol")), args.stops,
        args.vehicles or max(18, math.ceil(args.stops * 0.03)), args.fuel == "on" or args.fuel == "smoke" and args.stops == 200)
    args.output.mkdir(parents=True)
    for name, value in (("problem.json", p), ("seed-order.json", seed), ("calibration.json", calibration)):
        write(args.output / name, value)
    write(args.output / "manifest.json", {"source_sha256": sha(path), "reference_sha256": sha(path.with_suffix(".sol")),
        "generator_sha256": sha(Path(__file__)), "parser_sha256": sha(LAB / "benchmarks/public_formats.py"),
        "files": {name: sha(args.output / name) for name in ("problem.json", "seed-order.json", "calibration.json")}})
    print(json.dumps({"output": str(args.output), "stops": args.stops, "jobs": len(p["jobs"]), "vehicles": len(p["vehicles"]),
        "native_witness_replay_required": True, "inventory": calibration["inventory"]}))


if __name__ == "__main__":
    main()
