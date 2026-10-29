import unittest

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


if __name__ == "__main__":
    unittest.main()
