import unittest

from roads import road_travel
from shapes import workload


class ShapeContracts(unittest.TestCase):
    def test_ten_vehicles_need_ten_occupied_routes(self):
        p, contract = workload("fleet-routes", 10, 1, 1000)
        self.assertEqual((len(p["jobs"]), len(p["vehicles"]), len(p["locations"])), (10, 10, 11))
        self.assertEqual(sum(len(j["activities"]) for j in p["jobs"]), 10)
        self.assertEqual(contract["target_occupied_routes"], 10)
        self.assertTrue(all(v["max_stops"] == 1 for v in p["vehicles"]))
        self.assertTrue(all("initial_load" in j for j in p["jobs"]))
        self.assertEqual(len(p["required_job_ids"]), 10)

    def test_single_route_keeps_positive_service_and_declares_overload(self):
        p, contract = workload("single-route-day", 10000, 1, 1000)
        self.assertEqual((len(p["vehicles"]), len(p["jobs"])), (1, 5000))
        self.assertEqual(contract["minimum_service_s"], 300000)
        self.assertTrue(contract["single_vehicle_service_bound_exceeds_shift"])
        self.assertEqual(p["vehicles"][0]["shift"]["end_s"], 43200)
        long, long_contract = workload("single-route", 10000, 1, 1000)
        self.assertEqual(long_contract["minimum_service_s"], 300000)
        self.assertFalse(long_contract["single_vehicle_service_bound_exceeds_shift"])
        self.assertEqual(long["vehicles"][0]["capacity"], [500, 8, 8])
        self.assertTrue(any("cargo_exposure" in j for j in long["jobs"]))

    def test_road_sites_share_locations_on_a_directed_matrix(self):
        p, _ = workload("balanced-fleet", 400, 1, 1000)
        q, _ = workload("balanced-fleet", 400, 1, 1000)
        self.assertEqual(road_travel(p, 60, 1), 60)
        road_travel(q, 60, 1)
        self.assertEqual(p, q)
        self.assertEqual(len(p["locations"]), 61)
        travel = p["travel"]
        self.assertEqual(travel["kind"], "matrix")
        for table in (travel["distances_m"], travel["durations_s"]):
            self.assertEqual(len(table), 61)
            self.assertTrue(all(len(row) == 61 and row[i] == 0 for i, row in enumerate(table)))
            self.assertTrue(all(x > 0 for i, row in enumerate(table) for k, x in enumerate(row) if i != k))
        self.assertTrue(any(travel["distances_m"][a][b] != travel["distances_m"][b][a]
            for a in range(61) for b in range(a)))
        for job in p["jobs"]:
            pickup, drop = (a["places"][0]["location"] for a in job["activities"])
            self.assertTrue(1 <= pickup <= 60 and 1 <= drop <= 60 and pickup != drop)
        self.assertEqual({v["start"] for v in p["vehicles"]} | {v["end"] for v in p["vehicles"]}, {0})


if __name__ == "__main__":
    unittest.main()
