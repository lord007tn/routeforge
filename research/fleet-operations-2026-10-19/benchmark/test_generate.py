import copy
import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location("rich_road_generate", Path(__file__).with_name("generate.py"))
generator = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(generator)


class FixtureTests(unittest.TestCase):
    def build(self, stops=200, vehicles=8):
        base = {"locations": [f"n{i}" for i in range(1001)],
                "travel": {"kind": "matrix", "distances_m": [[0.0]], "durations_s": [[0.0]]},
                "provenance": {"matrix_source": "unit-test stub, not executable travel"}}
        return generator.assemble(copy.deepcopy(base), list(range(1, 1001)), stops, vehicles)

    def test_every_activity_is_witnessed_once_and_future_assignments_are_free(self):
        p, seed = self.build()
        seen = [(s["job_id"], s["activity_id"]) for r in seed["routes"] for s in r["stops"]]
        expected = [(j["id"], a["id"]) for j in p["jobs"] for a in j["activities"]]
        self.assertCountEqual(seen, expected)
        self.assertEqual(len(seen), 200)
        self.assertTrue(all("allowed_vehicle_ids" not in j and "forbidden_vehicle_ids" not in j for j in p["jobs"]))
        self.assertTrue(all("allowed_vehicle_ids" not in place for j in p["jobs"] for a in j["activities"] for place in a["places"]))

    def test_full_variant_includes_handover_transfer_refrigeration_and_finite_exposure(self):
        p, seed = self.build()
        self.assertEqual(len(p["transfers"]), 1)
        self.assertEqual(len(p["driver_policy"]["assignments"][2]["handovers"]), 1)
        self.assertTrue(all(j["cargo_exposure"]["max_duration_s"] > 0 and j["cargo_exposure"]["max_distance_m"] > 0 for j in p["jobs"]))
        self.assertEqual(seed["routes"][0]["stops"][0]["job_id"], p["jobs"][0]["id"])
        self.assertEqual(seed["routes"][1]["stops"][0]["job_id"], p["jobs"][1]["id"])

    def test_repeated_orders_keep_the_original_1001_nodes(self):
        p, seed = self.build(10000, 300)
        self.assertEqual(len(p["locations"]), 1001)
        self.assertEqual(len(p["jobs"]), 5000)
        self.assertEqual(len(seed["routes"]), 300)
        self.assertEqual(len({j["activities"][1]["places"][0]["location"] for j in p["jobs"]}), 1000)

    def test_bad_shapes_fail(self):
        for stops, vehicles in [(39, 4), (41, 4), (40, 3), (40, 21)]:
            with self.assertRaises(ValueError):
                self.build(stops, vehicles)


if __name__ == "__main__":
    unittest.main()
