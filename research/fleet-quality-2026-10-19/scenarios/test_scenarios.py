"""Structural generator checks. Native witness replay is a separate root step."""
import copy
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from generate import assemble
from materialize import observe, update


def base():
    distances = [[abs(i - j) * 100.0 for j in range(16)] for i in range(16)]
    return {"locations": [f"toy-{i}" for i in range(16)],
        "travel": {"kind": "matrix", "distances_m": distances,
                   "durations_s": [[d / 12 for d in row] for row in distances]},
        "provenance": {"matrix_source": "toy matrix for structural tests; nonbinding horizon"}}


def eligible(p, j, v):
    if not set(j["required_skills"]) <= set(v["skills"]):
        return False
    if any(abs(a["load_change"][d]) > v["capacity"][d] for a in j["activities"] for d in range(3)):
        return False
    if j.get("passenger_group") not in v.get("allowed_passenger_groups", [None]):
        return False
    c = j.get("cargo")
    if c:
        cap = v.get("cargo", {})
        if not set(c["required_equipment"]) <= set(cap.get("equipment", [])):
            return False
        if c["temperature_c"] and not (cap.get("temperature_c") and
            cap["temperature_c"]["min_c"] >= c["temperature_c"]["min_c"] and
            cap["temperature_c"]["max_c"] <= c["temperature_c"]["max_c"]):
            return False
    return True


def structural_visit_stub(p, seed, calibration):
    """Unit-test serializer fixture only; deliberately makes no feasibility claim."""
    routes = []
    for plan in calibration["routes"]:
        visits = [{"kind": "start", "location": 0, "departure_s": 0.0, "distance_from_previous_m": 0.0}]
        if plan["vehicle_id"] == "vehicle-2":
            visits.append({"kind": "driver_handover", "handover_id": "depot-relief", "driver_id": "driver-2-relief",
                "location": 0, "service_start_s": 0.0, "departure_s": 60.0, "distance_from_previous_m": 0.0})
        previous = 0.0
        for event in plan["events"]:
            j = p["jobs"][event["job"]]
            visits.append({"kind": "activity", "job_id": j["id"], "activity_id": j["activities"][event["activity"]]["id"],
                "place_index": 0, "location": event["location"], "service_start_s": event["start_s"],
                "departure_s": event["departure_s"], "distance_from_previous_m": event["distance_m"] - previous})
            previous = event["distance_m"]
        routes.append({"vehicle_id": plan["vehicle_id"], "visits": visits})
    return {"routes": routes}


class MixedScenarios(unittest.TestCase):
    def setUp(self):
        self.p, self.seed, self.calibration = assemble(base(), list(range(1, 16)), 200, 18, True)

    def test_exact_activity_count_conservation_and_free_assignments(self):
        self.assertEqual(sum(len(j["activities"]) for j in self.p["jobs"]), 200)
        self.assertEqual(sum(len(r["stops"]) for r in self.seed["routes"]), 200)
        for j in self.p["jobs"]:
            self.assertNotIn("allowed_vehicle_ids", j)
            self.assertNotIn("forbidden_vehicle_ids", j)
            self.assertGreaterEqual(sum(eligible(self.p, j, v) for v in self.p["vehicles"]), 2)
            for d in range(3):
                self.assertAlmostEqual(sum(a["load_change"][d] for a in j["activities"]), 0)
            for a in j["activities"]:
                self.assertNotIn("allowed_vehicle_ids", a["places"][0])

    def test_feature_mix_is_present_and_horizons_are_operational(self):
        inventory = self.calibration["inventory"]
        self.assertGreater(inventory["four_activity_jobs"], 0)
        self.assertGreater(inventory["passenger_jobs"], 0)
        self.assertEqual(set(j.get("passenger_group") for j in self.p["jobs"]), {None, "male", "female"})
        self.assertEqual({j["cargo"]["class_id"] for j in self.p["jobs"] if j.get("cargo")}, {"chilled-food", "chemical", "parcel"})
        self.assertGreater(inventory["fuel_vehicles"], 0)
        self.assertTrue(all(8 * 3600 <= v["shift"]["end_s"] <= 16 * 3600 for v in self.p["vehicles"]))
        self.assertEqual(self.p["jobs"][0]["cargo_exposure"], self.p["jobs"][1]["cargo_exposure"])
        self.assertNotIn("nonbinding horizon", self.p["provenance"]["matrix_source"])
        for v, trace in zip(self.p["vehicles"], self.calibration["routes"]):
            self.assertLess(trace["finish_s"], v["shift"]["end_s"])
            self.assertGreaterEqual(v["max_distance_m"], trace["distance_m"])

    def test_deterministic_source_and_fuel_profile(self):
        other = assemble(base(), list(range(1, 16)), 200, 18, True)
        self.assertEqual((self.p, self.seed, self.calibration), other)
        unfueled, _, c = assemble(base(), list(range(1, 16)), 200, 18, False)
        self.assertEqual(c["inventory"]["fuel_vehicles"], 0)
        self.assertNotIn("fuel_stations", unfueled)
        for v in self.p["vehicles"]:
            if "fuel" in v:
                self.assertGreaterEqual(v["fuel"]["tank_l"] / v["fuel"]["litres_per_km"], 100)
                self.assertLessEqual(v["fuel"]["tank_l"] / v["fuel"]["litres_per_km"], 300)

    def test_sparse_observations_include_real_emitted_handover_prefix(self):
        stub = structural_visit_stub(self.p, self.seed, self.calibration)
        observation, _, metadata = observe(self.p, stub)
        self.assertEqual(len(observation["completed"]), 2)
        self.assertEqual(len(observation["completed_driver_handovers"]), 1)
        self.assertGreaterEqual(metadata["original_future_assignment_free_fraction"], 0.97)
        self.assertTrue(all(s["location"] == 0 for s in observation["vehicle_states"]))
        active = next(s for s in observation["vehicle_states"] if s["vehicle_id"] == "vehicle-2")
        self.assertEqual(sum(j["load"][0] for j in active["onboard"]), 12)

    def test_updates_retain_original_world_and_keep_observed_load_inside_capacity(self):
        original = copy.deepcopy(self.p)
        stub = structural_visit_stub(self.p, self.seed, self.calibration)
        observation, _, _ = observe(self.p, stub)
        p, seed, metadata = update(self.p, stub, self.seed, observation)
        self.assertEqual(self.p, original)
        self.assertIs(p["travel"], self.p["travel"])
        self.assertEqual(seed["activity_stops"], 202)
        self.assertEqual(p["vehicles"][2]["capacity"], [14.0, 0.0, 2.0])
        self.assertEqual(metadata["new_required_job_id"], "live-additional-parcel")
        self.assertTrue(metadata["updated_witness_requires_native_replay"])
        self.assertEqual(p["jobs"][-1]["cargo_exposure"]["max_distance_m"], 0)


if __name__ == "__main__":
    unittest.main()
