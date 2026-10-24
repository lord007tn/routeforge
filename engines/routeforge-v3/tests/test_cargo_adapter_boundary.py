"""The legacy Python replay must never certify constraints it cannot replay."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from acceptance import independent_check


class CargoReplayBoundary(unittest.TestCase):
    def test_active_cargo_fails_before_legacy_replay(self):
        for cargo in [
            {"jobs": [{"cargo": {"class_id": "food"}}], "vehicles": []},
            {"jobs": [], "vehicles": [{"cargo": {"no_mixed_classes": True}}]},
            {"jobs": [], "vehicles": [], "cargo_policy": {"classes": ["food"]}},
        ]:
            with self.subTest(cargo=cargo), self.assertRaisesRegex(ValueError, "does not support cargo"):
                independent_check(cargo, {})


if __name__ == "__main__":
    unittest.main()
