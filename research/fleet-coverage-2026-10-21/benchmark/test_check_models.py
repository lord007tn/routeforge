"""Tiny artifact-level regressions; no native process or large fixture is used."""
import copy
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest


SPEC = importlib.util.spec_from_file_location("check_models", Path(__file__).with_name("check_models.py"))
CHECKER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECKER)


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value), encoding="utf-8")


def fixture(run):
    request = b'{"problem":{"config":{"time_limit_ms":20000,"parallelism":1}}}'
    model = {"vehicles": [{"id": "truck", "capacity": [4], "fuel": None}],
             "jobs": [{"id": "cargo", "cargo": {"class_id": "food", "required_equipment": ["cold"]},
                       "cargo_exposure": {"max_duration_s": 90}, "activities": [{"id": "drop"}]}],
             "required_job_ids": ["cargo"], "driver_policy": {"drivers": [{"id": "driver",
                "working_windows": [{"start_s": 0, "end_s": 120}], "forbidden_windows": []}]},
             "transfers": [], "conditions": [{"closed": False, "duration_multiplier": 2}]}
    arms = {}
    for name in ("baseline", "candidate"):
        arm = run / "case-00" / name
        arm.mkdir(parents=True)
        (arm / "request.json").write_bytes(request)
        solution = {"dispatchable": True, "unassigned": [], "routes": [{"vehicle_id": "truck",
                    "stops": [{"job": 0, "activity": 0}], "distance_m": 20 if name == "baseline" else 10}]}
        write(arm / "result.json", {"residual_problem": model, "solution": solution})
        metrics = {"request_sha256": CHECKER.sha256(arm / "request.json"),
                   "input_original_byte_sha256": CHECKER.sha256(arm / "request.json"),
                   "result_sha256": CHECKER.sha256(arm / "result.json"),
                   "canonical_world_sha256": "a" * 64, "full_elapsed_ms": 1000,
                   "within_full_budget": True, "full_coverage": True, "physical_replay_violations": 0,
                   "solution": {"required_jobs": 1, "residual_jobs": 1, "assigned_jobs": 1, "unassigned_jobs": 0,
                                "assigned_activity_stops": 1, "residual_activity_stops": 1,
                                "missing_required_jobs": 0, "dispatchable": True}}
        write(arm / "metrics.json", metrics)
        receipt = {"exit_code": 0, "outer_timeout": False, "owned_process_group_absent": True}
        write(run / "case-00" / f"{name}.receipt.json", receipt)
        write(run / "case-00" / f"{name}-replay.receipt.json", receipt)
        write(run / "case-00" / f"{name}-replay.stdout.log", {
            "fresh_process_saved_replay": True, "request_sha256": metrics["request_sha256"]})
        arms[name] = {"exit_code": 0, "fresh_replay_exit_code": 0, "metrics": metrics}
    item = {"request_directory": "/original/request", "input_original_byte_sha256": arms["baseline"]["metrics"]["request_sha256"]}
    write(run / "input-index.json", {"requests": [item]})
    write(run / "plan.json", {"index_sha256": CHECKER.sha256(run / "input-index.json")})
    write(run / "summary.json", {"plan_sha256": CHECKER.sha256(run / "plan.json"),
                                "results": [{"case": 0, "input": item, "arms": arms}]})


def refresh_arm(run, name, result):
    arm = run / "case-00" / name
    write(arm / "result.json", result)
    metrics = json.loads((arm / "metrics.json").read_text())
    metrics["result_sha256"] = CHECKER.sha256(arm / "result.json")
    write(arm / "metrics.json", metrics)
    summary = json.loads((run / "summary.json").read_text())
    summary["results"][0]["arms"][name]["metrics"] = metrics
    write(run / "summary.json", summary)


class ModelChecks(unittest.TestCase):
    def test_equal_nested_models_pass_with_different_solutions(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary)
            fixture(run)
            row, = CHECKER.check_run(run)["rows"]
            self.assertTrue(row["constraint_persistence_verified"])
            self.assertTrue(row["residual_models_equal"])
            self.assertEqual(row["arms"]["candidate"]["physical_replay_violations"], 0)
            self.assertIsNone(row["distance_improvement_percent"])
            self.assertFalse(row["arms"]["candidate"]["fuel_model_present"])

    def test_nested_removal_capacity_cargo_and_driver_changes_are_detected(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary)
            fixture(run)
            original = json.loads((run / "case-00/candidate/result.json").read_text())
            for mutation in ("removed", "capacity", "cargo", "driver"):
                with self.subTest(mutation=mutation):
                    result = copy.deepcopy(original)
                    model = result["residual_problem"]
                    if mutation == "removed":
                        del model["jobs"][0]["cargo_exposure"]
                    elif mutation == "capacity":
                        model["vehicles"][0]["capacity"] = [5]
                    elif mutation == "cargo":
                        model["jobs"][0]["cargo"]["required_equipment"] = []
                    else:
                        model["driver_policy"]["drivers"][0]["working_windows"][0]["end_s"] = 121
                    refresh_arm(run, "candidate", result)
                    row, = CHECKER.check_run(run)["rows"]
                    self.assertFalse(row["residual_models_equal"])
                    self.assertFalse(row["constraint_persistence_verified"])
                    self.assertTrue(row["model_difference_paths"])

    def test_missing_result_keeps_indexed_row_and_unknown_physical_metrics(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary)
            fixture(run)
            (run / "case-00/candidate/result.json").unlink()
            row, = CHECKER.check_run(run)["rows"]
            self.assertIsNone(row["residual_models_equal"])
            self.assertIsNone(row["constraint_persistence_verified"])
            self.assertIsNone(row["arms"]["candidate"]["required_jobs"])
            self.assertIsNone(row["arms"]["candidate"]["physical_replay_violations"])
            self.assertTrue(row["arms"]["candidate"]["errors"])

    def test_request_byte_change_is_detected_without_changing_model(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary)
            fixture(run)
            with (run / "case-00/candidate/request.json").open("ab") as stream:
                stream.write(b"\n")
            row, = CHECKER.check_run(run)["rows"]
            self.assertTrue(row["residual_models_equal"])
            self.assertFalse(row["arms"]["candidate"]["request_sha_matches_index"])
            self.assertFalse(row["constraint_persistence_verified"])

    def test_decimal_precision_and_boolean_types_are_not_lost(self):
        left = json.loads('{"limit":1.0000000000000000001}', parse_float=CHECKER.Decimal)
        right = json.loads('{"limit":1.0000000000000000002}', parse_float=CHECKER.Decimal)
        self.assertFalse(CHECKER.equal_json(left, right))
        self.assertFalse(CHECKER.equal_json({"closed": False}, {"closed": 0}))

    def test_dropped_or_unknown_activity_cannot_pass_coverage_accounting(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary)
            fixture(run)
            original = json.loads((run / "case-00/candidate/result.json").read_text())
            for stops in ([], [{"job": 0, "activity": 9}]):
                with self.subTest(stops=stops):
                    result = copy.deepcopy(original)
                    result["solution"]["routes"][0]["stops"] = stops
                    refresh_arm(run, "candidate", result)
                    row, = CHECKER.check_run(run)["rows"]
                    self.assertTrue(row["residual_models_equal"])
                    self.assertFalse(row["arms"]["candidate"]["coverage_accounting_consistent"])
                    self.assertFalse(row["constraint_persistence_verified"])
                    self.assertIsNone(row["arms"]["candidate"]["physical_replay_violations"])

    def test_partial_physical_output_has_separate_coverage_and_no_gain(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary)
            fixture(run)
            result = json.loads((run / "case-00/candidate/result.json").read_text())
            result["solution"].update(dispatchable=False, unassigned=[{"job_id": "cargo"}], routes=[])
            metrics_path = run / "case-00/candidate/metrics.json"
            metrics = json.loads(metrics_path.read_text())
            metrics["full_coverage"] = False
            metrics["solution"].update(assigned_jobs=0, unassigned_jobs=1, missing_required_jobs=1,
                                       assigned_activity_stops=0, dispatchable=False)
            write(metrics_path, metrics)
            refresh_arm(run, "candidate", result)
            row, = CHECKER.check_run(run)["rows"]
            arm = row["arms"]["candidate"]
            self.assertTrue(row["constraint_persistence_verified"])
            self.assertTrue(arm["native_fresh_replay"])
            self.assertEqual(arm["physical_replay_violations"], 0)
            self.assertFalse(arm["full_coverage"])
            self.assertFalse(arm["dispatchable"])
            self.assertEqual(arm["missing_required_jobs"], 1)
            self.assertTrue(arm["within_full_budget"])
            self.assertIsNone(row["distance_improvement_percent"])
            result["solution"]["dispatchable"] = True
            refresh_arm(run, "candidate", result)
            row, = CHECKER.check_run(run)["rows"]
            self.assertFalse(row["arms"]["candidate"]["coverage_accounting_consistent"])
            self.assertFalse(row["constraint_persistence_verified"])

    def test_missing_summary_arm_does_not_drop_a_case(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary)
            fixture(run)
            summary = json.loads((run / "summary.json").read_text())
            del summary["results"][0]["arms"]["candidate"]
            write(run / "summary.json", summary)
            row, = CHECKER.check_run(run)["rows"]
            self.assertIsNone(row["constraint_persistence_verified"])
            self.assertIsNone(row["arms"]["candidate"]["physical_replay_violations"])

    def test_existing_cli_output_is_preserved(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary) / "report.json"
            output.write_text("retained", encoding="utf-8")
            with self.assertRaises(FileExistsError):
                CHECKER.main(["--output", str(output), str(Path(temporary) / "unused")])
            self.assertEqual(output.read_text(), "retained")


if __name__ == "__main__":
    unittest.main()
