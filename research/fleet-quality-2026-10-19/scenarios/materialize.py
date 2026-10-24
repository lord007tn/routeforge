"""Create matched immutable requests from a saved natively verified witness.

This simulates emitted visits. It is not GPS, provider traffic or real execution.
"""
from __future__ import annotations

import argparse
import copy
import json
from pathlib import Path

from generate import act, job, sha, write


def clone_world(p: dict) -> dict:
    # Road matrix is immutable; avoid an unnecessary million-element deep copy.
    out = copy.deepcopy({k: v for k, v in p.items() if k not in ("travel", "locations")})
    out["travel"], out["locations"] = p["travel"], p["locations"]
    return out


def observe(p: dict, solution: dict) -> tuple[dict, list[dict], dict]:
    route = next(r for r in solution["routes"] if r["vehicle_id"] == "vehicle-2")
    definitions = {j["id"]: j for j in p["jobs"]}
    driver = next(a["initial_driver_id"] for a in p["driver_policy"]["assignments"] if a["vehicle_id"] == "vehicle-2")
    completed, handovers, selected = [], [], []
    distance = 0.0
    done_handover = False
    for visit in route["visits"]:
        selected.append(visit)
        distance += visit["distance_from_previous_m"]
        if visit["kind"] == "driver_handover":
            handovers.append({"vehicle_id": "vehicle-2", "handover_id": visit["handover_id"],
                "from_driver_id": driver, "to_driver_id": visit["driver_id"], "location": visit["location"],
                "service_start_s": visit["service_start_s"], "departure_s": visit["departure_s"]})
            driver = visit["driver_id"]
            done_handover = True
        if visit["kind"] == "activity":
            completed.append({"vehicle_id": "vehicle-2", "job_id": visit["job_id"],
                "activity_id": visit["activity_id"], "place_index": visit["place_index"],
                "departure_s": visit["departure_s"], "distance_consumed_m": distance})
        if len(completed) >= 2 and done_handover:
            break
    if not done_handover or len(completed) != 2 or selected[-1]["kind"] != "activity":
        raise ValueError("witness cannot produce the registered two-activity driver-2 checkpoint")
    now = selected[-1]["departure_s"] + 30.0
    loads: dict[str, list[float]] = {}
    for record in completed:
        j = definitions[record["job_id"]]
        load = loads.setdefault(j["id"], list(j.get("initial_load", [0.0] * 3)))
        a = next(a for a in j["activities"] if a["id"] == record["activity_id"])
        for d, change in enumerate(a["load_change"]):
            load[d] += change
    states = []
    assignments = {a["vehicle_id"]: a for a in p["driver_policy"]["assignments"]}
    for v in p["vehicles"]:
        fuel = v.get("fuel")
        state = {"vehicle_id": v["id"], "location": v["start"], "available_from_s": now,
            "fuel_l": None if fuel is None else fuel["initial_l"] - now * fuel.get("idle_litres_per_hour", 0.0) / 3600,
            "distance_consumed_m": 0.0, "stops_consumed": 0, "route_started_at_s": None,
            "visited_locations": [], "onboard": [], "available": True,
            "current_driver_id": assignments[v["id"]]["initial_driver_id"]}
        if v["id"] == "vehicle-2":
            state.update({"location": selected[-1]["location"], "distance_consumed_m": distance,
                "stops_consumed": len(completed), "route_started_at_s": route["visits"][0]["departure_s"],
                "visited_locations": sorted({x["location"] for x in selected if x["kind"] == "activity"}),
                "current_driver_id": driver,
                "onboard": [{"job_id": name, "load": load} for name, load in loads.items() if any(x > 1e-6 for x in load)]})
            if fuel:
                state["fuel_l"] = selected[-1]["fuel_after_l"] - 30 * fuel.get("idle_litres_per_hour", 0.0) / 3600
        if fuel and state["fuel_l"] < fuel["reserve_l"]:
            raise ValueError("simulated parked fuel observation falls below reserve")
        states.append(state)
    next_stop = next(v for v in route["visits"][len(selected):] if v["kind"] == "activity")
    locks = [{"vehicle_id": "vehicle-2", "activities": [{"job_id": next_stop["job_id"],
        "activity_id": next_stop["activity_id"], "place_index": next_stop["place_index"]}]}]
    affected = {r["job_id"] for r in completed} | {next_stop["job_id"]}
    if len(affected) / len(p["jobs"]) > 0.03:
        raise ValueError("checkpoint fixes more than 3% of original jobs")
    return {"now_s": now, "vehicle_states": states, "completed": completed,
            "completed_driver_handovers": handovers, "committed_prefixes": locks}, selected, {
        "simulated": True, "now_s": now, "observed_activity_count": len(completed),
        "observed_handover_count": len(handovers), "custody_or_prefix_jobs": len(affected),
        "original_jobs": len(p["jobs"]), "original_future_assignment_free_fraction": 1 - len(affected) / len(p["jobs"])}


def update(p: dict, solution: dict, seed: dict, observation: dict) -> tuple[dict, dict, dict]:
    current = clone_world(p)
    order = copy.deepcopy(seed)
    definitions = {j["id"]: j for j in current["jobs"]}
    chosen = None
    for route in solution["routes"]:
        v = int(route["vehicle_id"].split("-")[-1])
        if v in (0, 6) or v % 6 != 0:
            continue
        activities = [x for x in route["visits"] if x["kind"] == "activity"]
        if len(activities) < 2:
            continue
        last, previous = activities[-1], activities[-2]
        j = definitions[last["job_id"]]
        old, new = last["location"], previous["location"]
        if len(j["activities"]) != 2 or j.get("cargo", {}).get("class_id") != "parcel" or old == new:
            continue
        matrix = current["travel"]["distances_m"]
        saving = matrix[new][old] + matrix[old][0] - matrix[new][0]
        extra_return = (matrix[new][0] - matrix[old][0]) / 12 * 1.15 * 1.10
        if saving >= -1e-6 and extra_return <= 600:
            chosen = (route, last, j, old, new)
            break
    if chosen is None:
        raise ValueError("no registered safe last-parcel alternate-counter redirect; calibrate a new fixture")
    route, last, redirected, old, new = chosen
    redirected["activities"][-1]["places"][0]["location"] = new
    new_order = job(len(current["jobs"]), "parcel", new, [new])
    new_order["id"] = "live-additional-parcel"
    t = last["departure_s"] + 120.0
    new_order["activities"][0]["places"][0]["windows"] = [{"start_s": t, "end_s": t + 600}]
    new_order["activities"][1]["places"][0]["windows"] = [{"start_s": t + 45, "end_s": t + 645}]
    new_order["cargo_exposure"] = {"resource": "kg", "max_duration_s": 230.0, "max_distance_m": 0.0}
    current["jobs"].append(new_order)
    current["required_job_ids"].append(new_order["id"])
    witness_route = next(r for r in order["routes"] if r["vehicle_id"] == route["vehicle_id"])
    witness_route["stops"] += [{"job_id": new_order["id"], "activity_id": name} for name in ("pickup", "drop")]
    order["jobs"] += 1
    order["activity_stops"] += 2
    # Physical load is 12kg/2 pallets; the reduced capacity still contains it.
    current["vehicles"][2]["capacity"] = [14.0, 0.0, 2.0]
    now = observation["now_s"]
    next_drop = next(a["places"][0]["location"] for j in current["jobs"]
        if j["id"] == observation["committed_prefixes"][0]["activities"][0]["job_id"]
        for a in j["activities"] if a["kind"] == "delivery")
    current["conditions"] += [{"kind": "traffic", "start_s": now, "end_s": now + 180,
        "arc": [0, next_drop], "duration_multiplier": 1.15, "source": "synthetic-live-congestion-update"},
        {"kind": "weather", "start_s": now, "end_s": now + 180, "duration_multiplier": 1.03,
         "fuel_multiplier": 1.03, "source": "synthetic-live-rain-update"},
        {"kind": "traffic", "start_s": now, "end_s": now + 45,
         "arc": [0, next_drop], "closed": True, "source": "synthetic-live-road-closure"}]
    return current, order, {"new_required_job_id": new_order["id"],
        "stop_redirect": {"job_id": redirected["id"], "old_road_node": old, "new_road_node": new},
        "capacity_change": {"vehicle_id": "vehicle-2", "old": p["vehicles"][2]["capacity"], "new": [14.0, 0.0, 2.0]},
        "traffic_weather_changes": "synthetic 180-second conditions plus 45-second directed closure",
        "updated_witness_requires_native_replay": True}


def materialize(fixture: Path, witness_path: Path, output: Path) -> dict:
    if output.exists():
        raise ValueError("refusing to overwrite request artifacts")
    p = json.loads((fixture / "problem.json").read_text())
    witness = json.loads(witness_path.read_text())
    seed = json.loads((fixture / "seed-order.json").read_text())
    if witness.get("unassigned") or not witness.get("dispatchable"):
        raise ValueError("a complete native-verified witness is required; do not fill missing work")
    observation, _, checkpoint = observe(p, witness)
    updated, updated_seed, events = update(p, witness, seed, observation)
    request = {"schema_version": 1, "revision": 2, "previous_revision": 1,
        "problem": updated, "previous_solution": witness, **observation}
    output.mkdir(parents=True)
    for arm in ("positive-warm", "positive-cold"):
        directory = output / arm
        directory.mkdir()
        content = dict(request)
        if arm.endswith("cold"):
            content["previous_solution"] = None
        write(directory / "request.json", content)
    proof = output / "updated-witness-fixture"
    proof.mkdir()
    write(proof / "problem.json", updated)
    write(proof / "seed-order.json", updated_seed)
    # Separate valid-input unservable deadline and malformed evidence probes.
    impossible = dict(request)
    impossible["problem"] = clone_world(updated)
    urgent = job(len(updated["jobs"]), "parcel", 1, [1])
    urgent["id"] = "impossible-instant-pickup"
    urgent["activities"][0]["places"][0]["windows"] = [{"start_s": request["now_s"], "end_s": request["now_s"]}]
    impossible["problem"]["jobs"].append(urgent)
    impossible["problem"]["required_job_ids"].append(urgent["id"])
    negative = output / "unservable-deadline"
    negative.mkdir()
    write(negative / "request.json", impossible)
    malformed = copy.deepcopy({k: v for k, v in request.items() if k not in ("problem", "previous_solution")})
    malformed["problem"], malformed["previous_solution"] = updated, witness
    malformed["completed"][0].pop("distance_consumed_m")
    negative = output / "rejected-missing-odometer"
    negative.mkdir()
    write(negative / "request.json", malformed)
    manifest = {"schema_version": 1, "fixture_problem_sha256": sha(fixture / "problem.json"),
        "witness_sha256": sha(witness_path), "materializer_sha256": sha(Path(__file__)),
        "observations": checkpoint, "events": events,
        "negative_cases_are_not_positive_coverage_workloads": True,
        "deadline_proof": "all observed vehicles remain at depot 0; required pickup at distinct node1 has a zero-width now window and positive road travel",
        "requests": {arm: sha(output / arm / "request.json") for arm in
            ("positive-warm", "positive-cold", "unservable-deadline", "rejected-missing-odometer")}}
    write(output / "manifest.json", manifest)
    return manifest


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fixture", type=Path, required=True)
    parser.add_argument("--witness", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    print(json.dumps(materialize(args.fixture, args.witness, args.output)))


if __name__ == "__main__":
    main()
