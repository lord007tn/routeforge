"""Small synthetic fixtures for evidence retention; no native engine is invoked."""
import contextlib
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch


LAB = Path(__file__).resolve().parents[3]


def load_script(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), LAB / "tools" / "fleet" / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


summarizer = load_script("summarize-fleet-quality")
packager = load_script("package-fleet-quality")


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value))


def successful_receipt(command=None):
    return {"exit_code": 0, "outer_timeout": False, "owned_process_group_absent": True,
            "command": command or []}


def synthetic_run(run, legacy=False):
    item = {"request_directory": "synthetic/request", "input_original_byte_sha256": "c" * 64}
    write_json(run / "input-index.json", {"requests": [item]})
    sources = {"engine.rs": "d" * 64}
    source_hash = hashlib.sha256(json.dumps(sources, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
    engines = {}
    arms = {}
    for name, binary_hash in (("baseline", "a" * 64), ("candidate", "b" * 64)):
        engine = {"binary": str(run / f"{name}-runner"), "binary_sha256": binary_hash,
                  "sources_sha256": sources}
        metrics = {"executable_sha256": binary_hash, "request_sha256": "c" * 64,
            "full_coverage": True, "within_full_budget": True, "quality_comparison_qualified": True,
            "full_elapsed_ms": 1000, "physical_replay_violations": 0,
            "solution": {"dispatchable": True, "unassigned_jobs": 0, "missing_required_jobs": 0,
                         "assigned_jobs": 1, "required_jobs": 1, "distance_m": 100.0}}
        if not legacy:
            engine["build_source_sha256"] = source_hash
            metrics["build_source_sha256"] = source_hash
            write_json(run / f"{name}-identity.stdout.log", {"optimizer_executed": False,
                       "executable_sha256": binary_hash, "build_source_sha256": source_hash})
            write_json(run / f"{name}-identity.receipt.json", successful_receipt(
                ["taskset", "-c", "4", engine["binary"], "identity"]))
        engines[name] = engine
        write_json(run / "case-00" / name / "metrics.json", metrics)
        write_json(run / "case-00" / f"{name}.receipt.json", successful_receipt())
        write_json(run / "case-00" / f"{name}-replay.receipt.json", successful_receipt())
        (run / "case-00" / f"{name}.resource").write_text(
            "User time (seconds): 1.00\nSystem time (seconds): 0.00\n"
            "Elapsed (wall clock) time (h:mm:ss or m:ss): 0:01.00\n"
            "Maximum resident set size (kbytes): 1024\n")
        arms[name] = {"exit_code": 0, "fresh_replay_exit_code": 0, "metrics": metrics}
    write_json(run / "plan.json", {"engines": engines,
               "index_sha256": summarizer.digest(run / "input-index.json")})
    summary = {"plan_sha256": summarizer.digest(run / "plan.json"), "results": [
        {"case": 0, "input": item, "arms": arms, "comparison_exit_code": 0}]}
    write_json(run / "summary.json", summary)
    write_json(run / "case-00/comparison.stdout.log", {"same_original_request_bytes": True,
        "same_canonical_world_and_hint": True, "qualified_complete_coverage_comparison": True,
        "distance_improvement_percent": 0.0})
    write_json(run / "case-00/comparison.receipt.json", successful_receipt())
    return summary


class EvidenceSummaryTests(unittest.TestCase):
    def test_complete_source_identity_qualifies(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary)
            synthetic_run(run)
            row, = summarizer.summarize_run(run)
            self.assertTrue(row["qualified"])
            self.assertEqual(row["distance_improvement_percent"], 0.0)

    def test_timeout_without_metrics_is_retained_with_unknown_replay(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary)
            summary = synthetic_run(run)
            arm = summary["results"][0]["arms"]["baseline"]
            arm.update(exit_code=-9, fresh_replay_exit_code=None, metrics=None)
            summary["results"][0]["comparison_exit_code"] = None
            write_json(run / "summary.json", summary)
            (run / "case-00/baseline/metrics.json").unlink()
            (run / "case-00/baseline-replay.receipt.json").unlink()
            write_json(run / "case-00/baseline.receipt.json", {
                "exit_code": -9, "outer_timeout": True, "owned_process_group_absent": True})
            write_json(run / "case-00/baseline/failure.json", {"error": "synthetic timeout"})
            (run / "case-00/comparison.stdout.log").unlink()
            (run / "case-00/comparison.receipt.json").unlink()
            row, = summarizer.summarize_run(run)
            self.assertFalse(row["qualified"])
            self.assertIsNone(row["distance_improvement_percent"])
            self.assertIsNone(row["arms"]["baseline"]["physical_replay_violations"])
            self.assertTrue(row["arms"]["baseline"]["execution_receipt"]["outer_timeout"])
            self.assertEqual(row["arms"]["baseline"]["failure"]["error"], "synthetic timeout")
            self.assertTrue(row["arms"]["baseline"]["evidence_errors"])

    def test_missing_raw_metrics_does_not_drop_existing_comparison(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary)
            synthetic_run(run)
            (run / "case-00/baseline/metrics.json").unlink()
            row, = summarizer.summarize_run(run)
            self.assertFalse(row["qualified"])
            self.assertIsNone(row["distance_improvement_percent"])
            self.assertIsNone(row["arms"]["baseline"]["physical_replay_violations"])
            self.assertTrue(row["native_comparison"]["qualified_complete_coverage_comparison"])

    def test_legacy_native_qualification_is_exploratory(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary)
            synthetic_run(run, legacy=True)
            row, = summarizer.summarize_run(run)
            self.assertTrue(row["physical_time_qualified"])
            self.assertFalse(row["source_identity_qualified"])
            self.assertFalse(row["qualified"])
            self.assertIsNone(row["distance_improvement_percent"])
            self.assertEqual(row["evidence_status"], "exploratory_source_identity_unqualified")

    def test_optimizer_identity_is_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary)
            synthetic_run(run)
            identity = json.loads((run / "candidate-identity.stdout.log").read_text())
            identity["optimizer_executed"] = True
            write_json(run / "candidate-identity.stdout.log", identity)
            row, = summarizer.summarize_run(run)
            self.assertFalse(row["qualified"])
            self.assertIsNone(row["distance_improvement_percent"])

    def test_missing_summary_preserves_every_indexed_case(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary)
            synthetic_run(run)
            (run / "summary.json").unlink()
            row, = summarizer.summarize_run(run)
            self.assertFalse(row["qualified"])
            self.assertTrue(row["run_errors"])
            self.assertEqual(set(row["arms"]), {"baseline", "candidate"})


class EvidencePackageTests(unittest.TestCase):
    def test_missing_file_and_empty_roots_are_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            valid = root / "valid"
            valid.mkdir()
            (valid / "tiny.log").write_text("synthetic evidence")
            empty = root / "empty"
            empty.mkdir()
            with patch.object(packager, "LAB", root):
                for invalid in (root / "missing", valid / "tiny.log", empty):
                    with self.subTest(root=invalid), self.assertRaises(ValueError):
                        packager.collect_files([valid, invalid])

    def test_archive_records_root_counts_and_full_readback(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            evidence = root / "run"
            evidence.mkdir()
            (evidence / "tiny.log").write_text("synthetic evidence")
            with patch.object(packager, "LAB", root), patch.object(packager, "ROOT", root / "output"), \
                    patch.object(sys, "argv", ["package-fleet-quality", "small", str(evidence)]), \
                    contextlib.redirect_stdout(io.StringIO()):
                packager.main()
            receipt = json.loads((root / "output/evidence/small/ARCHIVE.json").read_text())
            self.assertEqual(receipt["roots"], [{"root": "run", "files": 1}])
            self.assertEqual(receipt["files"], receipt["archive_readback_inventory"])
            self.assertEqual(receipt["verified_entries"], 1)


if __name__ == "__main__":
    unittest.main()
