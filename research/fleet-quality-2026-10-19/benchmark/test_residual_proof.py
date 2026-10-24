"""A separately solved plan cannot certify a different or incomplete world."""
import copy
import importlib.util
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[3]
SPEC = importlib.util.spec_from_file_location("residual_proof", ROOT / "tools/fleet/prove-fleet-residual.py")
PROOF = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PROOF)


class SolvedProofTests(unittest.TestCase):
    def setUp(self):
        self.problem = {"jobs": [{"id": "parcel", "activities": [{"id": "pickup"}, {"id": "drop"}]}]}
        self.solved = {"residual_problem": copy.deepcopy(self.problem), "solution": {
            "dispatchable": True, "unassigned": [], "routes": [{"vehicle_id": "truck", "stops": [
                {"job": 0, "activity": 0}, {"job": 0, "activity": 1}]}]}}

    def test_preserves_every_source_activity_in_order(self):
        seed = PROOF.solved_seed(self.problem, self.solved)
        self.assertEqual(seed["routes"][0]["stops"], [
            {"job_id": "parcel", "activity_id": "pickup"}, {"job_id": "parcel", "activity_id": "drop"}])

    def test_changed_operational_world_is_rejected(self):
        self.solved["residual_problem"]["capacity"] = 999
        with self.assertRaisesRegex(ValueError, "exactly equal"):
            PROOF.solved_seed(self.problem, self.solved)

    def test_partial_or_nondispatchable_source_is_rejected(self):
        for change in ({"dispatchable": False}, {"unassigned": ["parcel"]}):
            solved = copy.deepcopy(self.solved)
            solved["solution"].update(change)
            with self.assertRaisesRegex(ValueError, "complete dispatchable"):
                PROOF.solved_seed(self.problem, solved)

    def test_negative_or_out_of_range_source_references_are_rejected(self):
        for change in ({"job": -1}, {"job": 1}, {"job": True}, {"activity": -1}, {"activity": 2}):
            solved = copy.deepcopy(self.solved)
            solved["solution"]["routes"][0]["stops"][0].update(change)
            with self.assertRaisesRegex(ValueError, "reference"):
                PROOF.solved_seed(self.problem, solved)


if __name__ == "__main__":
    unittest.main()
