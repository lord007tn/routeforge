"""Saved-visit accounting checks; these fixtures are not native solver evidence."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from inventory import inventory


def fixture(seats=False):
    amount = [0.0, 1.0] if seats else [1.0, 0.0]
    jobs = [{"id": name, "initial_load": [], "activities": [
        {"id": "pickup", "load_change": amount, "places": [{"windows": [{"start_s": 0.0, "end_s": 100.0}]}]},
        {"id": "drop", "load_change": [-x for x in amount], "places": [{"windows": [{"start_s": 0.0, "end_s": 100.0}]}]}]}
        for name in ("a", "b")]
    if not seats:
        for j, cls in zip(jobs, ("food", "parcel")):
            j["cargo"] = {"class_id": cls, "resource": "kg"}
    p = {"jobs": jobs, "resources": ["kg", "seats"], "vehicles": [{"id": "v", "capacity": [10.0, 10.0], "cargo": None}]}
    visits = [{"kind": "start", "driver_id": "old"}]
    for n, (name, activity, quantity) in enumerate((("a", "pickup", 1), ("b", "pickup", 2), ("a", "drop", 1), ("b", "drop", 0))):
        visits.append({"kind": "activity", "job_id": name, "activity_id": activity, "driver_id": "old",
            "arrival_s": float(n), "service_start_s": float(n), "departure_s": float(n + 1),
            "load_after": [0.0, quantity] if seats else [quantity, 0.0]})
    return p, {"routes": [{"vehicle_id": "v", "visits": visits}], "unassigned": []}


class InventoryAccounting(unittest.TestCase):
    def test_vehicle_nonmixing_is_included_in_compatible_cargo_count(self):
        p, s = fixture()
        result = inventory(p, s)
        self.assertEqual(result["compatible_mixed_cargo_prefixes"], 1)
        self.assertEqual(result["incompatible_cargo_prefixes"], 0)
        # Intentionally conflicting prefix, to test a diagnostic counter.
        p["vehicles"][0]["cargo"] = {"no_mixed_classes": True}
        result = inventory(p, s)
        self.assertEqual(result["compatible_mixed_cargo_prefixes"], 0)
        self.assertEqual(result["incompatible_cargo_prefixes"], 1)

    def test_unspecified_groups_and_null_exposure_match_canonical_meaning(self):
        p, s = fixture(True)
        p["jobs"][0]["passenger_group"] = None
        p["jobs"][1]["passenger_group"] = "unspecified"
        for j in p["jobs"]:
            j["cargo_exposure"] = None
        result = inventory(p, s)
        self.assertEqual(result["mixed_passenger_prefixes"], 0)
        self.assertEqual(result["served_passenger_jobs"], 2)
        self.assertEqual(result["served_exposure_limited_jobs"], 0)
        p["jobs"][0]["cargo_exposure"] = {"resource": "seats", "max_duration_s": 50.0}
        self.assertEqual(inventory(p, s)["served_exposure_limited_jobs"], 1)

    def test_wait_overlap_unions_forbidden_intervals_and_counts_activity_wait(self):
        p, s = fixture()
        p["driver_policy"] = {"assignments": [{"vehicle_id": "v", "initial_driver_id": "old"}], "drivers": [
            {"id": "old", "forbidden_windows": [{"start_s": 10.0, "end_s": 20.0},
             {"start_s": 15.0, "end_s": 25.0}, {"start_s": 35.0, "end_s": 38.0}]}]}
        s["routes"][0]["visits"].insert(1, {"kind": "driver_wait", "driver_id": "old", "arrival_s": 5.0, "departure_s": 26.0})
        activity = s["routes"][0]["visits"][2]
        activity.update({"arrival_s": 30.0, "service_start_s": 40.0, "departure_s": 41.0})
        for n, visit in enumerate(s["routes"][0]["visits"][3:]):
            visit.update({"arrival_s": 42.0 + n, "service_start_s": 42.0 + n, "departure_s": 43.0 + n})
        result = inventory(p, s)
        self.assertEqual(result["driver_wait_s"], 21.0)
        self.assertEqual(result["forbidden_window_wait_overlap_s"], 18.0)

    def test_handover_wait_uses_old_driver_then_updates_control(self):
        p, s = fixture()
        p["driver_policy"] = {"assignments": [{"vehicle_id": "v", "initial_driver_id": "old"}], "drivers": [
            {"id": "old", "forbidden_windows": [{"start_s": 10.0, "end_s": 20.0}]},
            {"id": "new", "forbidden_windows": [{"start_s": 30.0, "end_s": 35.0}]}]}
        s["routes"][0]["visits"][1:1] = [
            {"kind": "driver_handover", "driver_id": "new", "arrival_s": 8.0, "service_start_s": 21.0, "departure_s": 22.0},
            {"kind": "driver_wait", "arrival_s": 25.0, "departure_s": 40.0}]
        for n, visit in enumerate(s["routes"][0]["visits"][3:]):
            visit.update({"driver_id": "new", "arrival_s": 42.0 + n, "service_start_s": 42.0 + n, "departure_s": 43.0 + n})
        result = inventory(p, s)
        self.assertEqual(result["forbidden_window_wait_overlap_s"], 15.0)


if __name__ == "__main__":
    unittest.main()
