import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location("freeze_requests", Path(__file__).with_name("freeze_requests.py"))
module = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(module)


class FrozenInputTests(unittest.TestCase):
    def test_mixed_positive_arm_names_share_the_same_pairing_rules(self):
        self.assertEqual(module.arm_name(Path("case/positive-warm")), "warm")
        self.assertEqual(module.arm_name(Path("case/positive-cold")), "cold")
        self.assertEqual(module.arm_name(Path("case/warm")), "warm")
        self.assertEqual(module.arm_name(Path("case/cold")), "cold")
        self.assertIsNone(module.arm_name(Path("case/negative")))

    def test_common_world_ignores_only_optimization_hint(self):
        request = {"revision": 2, "now_s": 20, "problem": {"capacity": 2}, "previous_solution": None}
        changed = dict(request, previous_solution={"routes": ["a"]})
        self.assertEqual(module.canonical_world(request), module.canonical_world(changed))
        changed["now_s"] = 21
        self.assertNotEqual(module.canonical_world(request), module.canonical_world(changed))

    def test_input_bytes_preserved_and_registered_budget_enforced(self):
        request = {"revision": 2, "now_s": 20, "problem": {
            "config": {"time_limit_ms": 20_000, "parallelism": 1}, "jobs": [], "vehicles": []}}
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "request.json"
            raw = json.dumps(request, indent=4).encode()
            path.write_bytes(raw)
            entry, _ = module.inspect(Path(directory))
            self.assertEqual(path.read_bytes(), raw)
            self.assertFalse(entry["hint_present"])
            request["problem"]["config"]["time_limit_ms"] = 30_000
            path.write_text(json.dumps(request))
            with self.assertRaises(ValueError):
                module.inspect(Path(directory))


if __name__ == "__main__":
    unittest.main()
