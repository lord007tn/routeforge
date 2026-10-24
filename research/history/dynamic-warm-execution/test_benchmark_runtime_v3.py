"""Strict full HGS publication timing and opt-in saved-evidence gates."""
import copy
import importlib.util
from pathlib import Path
import tempfile
import unittest
from unittest.mock import Mock, patch

HERE = Path(__file__).resolve().parent


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    value = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(value)
    return value


D = module("strict_hgs_driver_tests", HERE / "run_controller_v3.py")
V = module("strict_hgs_screen_tests", HERE / "benchmark_runtime_v3.py")
B = V.BASE


class StrictHgsTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)

    def fixture(self, label="valid", *, empty=False, finish=102.60, publication_finish=None):
        directory = self.root / label / "execution"
        directory.parent.mkdir()
        clock = [100.]
        routes = [] if empty else [[1, 2]]
        underlying = {"skipped": empty, "initial_cost": 0 if empty else 31, "cost": 0 if empty else 15,
                      "selected_original_nodes": [] if empty else [1, 2],
                      "native": None if empty else {"command": ["/frozen/hgs", "problem", "3"],
                                                     "collection_timings_s": {"deadline_overrun_s": .002},
                                                     "snapshots": 2}}
        def execute(instance, initial, work, cutoff, seed):
            self.assertEqual(cutoff, 102.65 - .040)
            self.assertEqual((initial, seed), ([] if empty else [[2, 1]], 1))
            if not empty:
                work.mkdir()
            clock[0] = finish
            return routes, copy.deepcopy(underlying)
        real_save = D.save
        def save(path, value):
            real_save(path, value)
            if path.name == "strict-hgs-prepublication.json" and publication_finish is not None:
                clock[0] = publication_finish
        with patch.object(D.time, "monotonic", side_effect=lambda: clock[0]), patch.object(D, "save", side_effect=save):
            result, receipt = D.hgs_execute_strict({}, [] if empty else [[2, 1]], directory, 102.65, 1, execute=execute)
        receipt["route_refiner"] = {"absolute_execution_deadline": 102.65}
        return directory.parent, result, {"execution": receipt}, underlying

    def test_full_result_and_receipt_are_published_before_the_observed_finish(self):
        directory, routes, receipt, underlying = self.fixture(publication_finish=102.62)
        proof = receipt["execution"]["strict_execution"]
        self.assertEqual(routes, [[1, 2]])
        self.assertEqual(proof["finished_at"], 102.62)
        published = B.load(directory / "execution/strict-hgs-prepublication.json")
        self.assertEqual(published["execution"], underlying)
        self.assertEqual(published["routes"], routes)
        self.assertEqual(published["timing"]["status"], "publication_pending")
        self.assertNotIn("finished_at", published["timing"])
        self.assertEqual(B.strict_hgs_execution(directory, {"epoch_instance": {"request_idx": [0, 101, 202]}},
                                               receipt, [[101, 202]]), proof)

    def test_empty_dispatch_still_gets_full_strict_publication_proof(self):
        directory, routes, receipt, _ = self.fixture(empty=True)
        self.assertEqual(routes, [])
        self.assertTrue(receipt["execution"]["skipped"])
        self.assertIsNone(receipt["execution"]["native"])
        self.assertTrue(B.strict_hgs_execution(directory, {"epoch_instance": {"request_idx": [0]}}, receipt, [])["resource_valid"])

    def test_late_underlying_return_or_full_publication_is_a_retained_failure(self):
        for label, finish, published in (("late-return", 102.651, None), ("late-publication", 102.60, 102.651)):
            with self.subTest(label=label), self.assertRaises(TimeoutError):
                self.fixture(label, finish=finish, publication_finish=published)
            failed = B.load(self.root / label / "execution/strict-hgs-failure.json")
            self.assertFalse(failed["resource_valid"])
            self.assertEqual(failed["status"], "failed")
            self.assertGreater(failed["finished_at"], failed["absolute_deadline"])

    def test_underlying_failure_is_not_replaced_with_a_supplied_floor(self):
        execute = Mock(side_effect=ValueError("bad complete HGS output"))
        directory = self.root / "bad"
        with patch.object(D.time, "monotonic", return_value=100.), self.assertRaisesRegex(ValueError, "bad complete"):
            D.hgs_execute_strict({}, [[1]], directory, 102.65, 1, execute=execute)
        self.assertEqual(B.load(directory / "strict-hgs-failure.json")["status"], "failed")

    def test_no_positive_collection_allocation_is_a_retained_failure(self):
        execute = Mock()
        with patch.object(D.time, "monotonic", return_value=100.), self.assertRaisesRegex(TimeoutError, "collection allocation"):
            D.hgs_execute_strict({}, [[1]], self.root / "short", 100.02, 1, execute=execute)
        execute.assert_not_called()
        failure = B.load(self.root / "short/strict-hgs-failure.json")
        self.assertFalse(failure["resource_valid"])
        self.assertLess(failure["collection_deadline"], failure["started_at"])

    def test_missing_old_v2_receipt_and_typed_or_late_clock_corruption_are_rejected(self):
        directory, _, receipt, _ = self.fixture()
        observed, action = {"epoch_instance": {"request_idx": [0, 101, 202]}}, [[101, 202]]
        legacy = copy.deepcopy(receipt)
        legacy["execution"].pop("strict_execution")
        with self.assertRaisesRegex(ValueError, "timing is missing"):
            B.strict_hgs_execution(directory, observed, legacy, action)
        for change in ({"finished_at": 102.651}, {"finished_at": True}, {"elapsed_s": float("nan")},
                       {"admission_reserve_s": .039}, {"collection_deadline": 102.65},
                       {"receipt_publication_checked": False}, {"resource_valid": False}):
            wrong = copy.deepcopy(receipt)
            wrong["execution"]["strict_execution"].update(change)
            with self.subTest(change=change), self.assertRaises(ValueError):
                B.strict_hgs_execution(directory, observed, wrong, action)

    def test_full_body_routes_native_cost_and_selected_set_are_bound(self):
        directory, _, receipt, _ = self.fixture()
        path = directory / "execution/strict-hgs-prepublication.json"
        original = B.load(path)
        observed, action = {"epoch_instance": {"request_idx": [0, 101, 202]}}, [[101, 202]]
        for mutate in (lambda value: value.update(routes=[[2, 1]]),
                       lambda value: value["execution"].update(cost=14),
                       lambda value: value["execution"].update(selected_original_nodes=[2]),
                       lambda value: value["execution"]["native"].update(snapshots=3),
                       lambda value: value["timing"].update(status="passed")):
            wrong = copy.deepcopy(original)
            mutate(wrong)
            B.save(path, wrong)
            with self.assertRaises(ValueError):
                B.strict_hgs_execution(directory, observed, receipt, action)
        B.save(path, original)
        B.save(directory / "execution/strict-hgs-failure.json", {"error": "retained late failure"})
        with self.assertRaisesRegex(ValueError, "cannot be superseded"):
            B.strict_hgs_execution(directory, observed, receipt, action)

    def test_invalid_deadline_or_existing_directory_never_invokes_hgs(self):
        execute = Mock()
        for deadline in (True, float("nan"), float("inf")):
            with self.assertRaises(ValueError):
                D.hgs_execute_strict({}, [], self.root / "invalid", deadline, 1, execute=execute)
        with patch.object(D.time, "monotonic", return_value=100.), self.assertRaises(TimeoutError):
            D.hgs_execute_strict({}, [], self.root / "expired", 100., 1, execute=execute)
        with self.assertRaises(ValueError):
            D.hgs_execute_strict({}, [], self.root, 102.65, 1, execute=execute)
        execute.assert_not_called()

    def test_only_the_new_profile_enables_strict_hgs_gate(self):
        old_base = module("legacy_base_default_tests", HERE / "benchmark.py")
        old_v2 = module("legacy_v2_default_tests", HERE / "benchmark_runtime_v2.py")
        self.assertFalse(old_base.STRICT_HGS_EXECUTION)
        self.assertFalse(old_v2.BASE.STRICT_HGS_EXECUTION)
        self.assertTrue(B.STRICT_HGS_EXECUTION)
        self.assertEqual(V.PROFILE, "dynamic-warm-runtime-v3-strict")
        self.assertEqual(V.ROOT.name, "development-runtime-v3-strict-31")
        self.assertIn("runtime-v3-protocol.md", V.RUNTIME_FILES)
        self.assertEqual(B.CONTROLLER.name, "run_controller_v3.py")
        self.assertEqual([(n, arms) for n, _, arms in B.CASES], [(258, ("rust", "hgs")), (458, ("hgs", "rust"))])

    def test_readiness_requires_real_both_backend_cutoffs_and_hgs_full_elapsed(self):
        result = {"schema": "dynamic-warm-runtime-real-child-v3-strict", "passed": True,
                  "binary_sha256": "f" * 64, "estimator_binary_sha256": B.ESTIMATOR_SHA, "hgs_binary_sha256": B.HGS_SHA,
                  "adapter_source_sha256": "a" * 64, "run_controller_source_sha256": "c" * 64,
                  "runtime_id": V.EXPECTED_RUNTIME_ID, "runtime_source_sha256": B.sha(HERE / "runtime_v2.py"),
                  "native_status": "verified_native_complete", "warm_elapsed_s": 2.61, "hgs_elapsed_s": 2.62}
        positives = ("native_invoked", "reaped", "hint_coverage_verified", "real_cutoff_killed_and_reaped",
                     "persistent_groups_absent", "postflight_passed", "runtime_full_source_postflight",
                     "hgs_preflight_passed", "real_hgs_invoked", "hgs_full_execution_resource_valid", "real_hgs_cutoff_reaped")
        for key in positives:
            result[key] = True
        expected = {"runtime_id": V.EXPECTED_RUNTIME_ID}
        V.readiness(result, "f" * 64, "c" * 64, "a" * 64, expected_runtime=expected)
        for change in ({"schema": "dynamic-warm-runtime-real-child-v2"}, {"hgs_elapsed_s": True},
                       {"hgs_elapsed_s": 2.650001}, {"hgs_binary_sha256": "b" * 64},
                       *({key: False} for key in positives)):
            with self.assertRaises(ValueError):
                V.readiness(result | change, "f" * 64, "c" * 64, "a" * 64, expected_runtime=expected)

    def raw_readiness_fixture(self):
        # Synthetic saved bytes exercise admission only; no HGS process is run.
        from test_rust_routes import R, instance
        tools, _ = R._checkers()
        root = self.root / "raw-readiness"
        root.mkdir()
        hgs = self.root / "third_party/euro-neurips-vrp-2022-quickstart/baselines/hgs_vrptw/genvrp"
        hgs.parent.mkdir(parents=True)
        hgs.write_bytes(b"never executed unit artifact")
        hgs_sha = B.sha(hgs)
        original, floor = instance(), [[2, 1]]
        B.save(root / "plan.json", {"instance": original, "supplied_floor": floor, "expected_floor_cost": 31,
            "known_optimum": 15, "hgs_execution_seconds": 2.65, "hgs_cutoff_execution_seconds": .120, "cpu": 16})
        children = []
        warm_elapsed = None
        for index, (label, started, deadline, finished) in enumerate((("hgs-warm", 100., 102.65, 102.62),
                                                                   ("hgs-cutoff", 200., 200.12, 200.09))):
            stage = root / label
            stage.mkdir()
            for name in ("current.vrptw", "hgs.stdout", "hgs.stderr"):
                (stage / name).write_text("saved fixture bytes " + name)
            command = [str(hgs), str(stage / "current.vrptw"), "3" if index == 0 else "1",
                       "-seed", "1", "-veh", "-1", "-useWallClockTime", "1", "-initialSolution", "2 1"]
            underlying = {"skipped": False, "initial_cost": 31, "cost": 15, "selected_original_nodes": [1, 2],
                          "native": {"command": command, "skipped": False, "exit_code": -15,
                                     "cancelled_and_reaped": True, "snapshots": 2}}
            timing = {"schema": D.HGS_STRICT_SCHEMA, "status": "publication_pending", "started_at": started,
                      "absolute_deadline": deadline, "collection_deadline": deadline - .040, "admission_reserve_s": .040,
                      "underlying_returned_at": finished - .01, "receipt_publication_started_at": finished - .005}
            B.save(stage / "strict-hgs-prepublication.json", {"timing": timing, "routes": [[1, 2]], "execution": underlying})
            elapsed = finished - started
            proof = timing | {"status": "passed", "finished_at": finished, "elapsed_s": elapsed,
                              "receipt_publication_checked": True, "resource_valid": True}
            receipt = underlying | {"strict_execution": proof, "elapsed_s": elapsed, "resource_valid": True,
                "route_refiner": {"kind": "hgs", "profile": V.PROFILE, "supplied_initial_routes": floor,
                                  "absolute_execution_deadline": deadline}}
            B.save(root / (label + "-boundary.json"), {"routes": [[1, 2]], "receipt": receipt})
            children.append({"pid": 700 + index, "command": command, "returncode": -15, "reaped_and_absent": True})
            if index == 0:
                warm_elapsed = elapsed
        B.save(root / "hgs-child-lifecycle.json", {"children": children, "scope": "unit saved-data fixture"})
        report = {"hgs_binary_sha256": hgs_sha, "hgs_elapsed_s": warm_elapsed}
        return root, report, tools, hgs_sha

    def refresh_artifacts(self, root, report):
        report["artifact_sha256"] = {path.relative_to(root).as_posix(): B.sha(path)
                                     for path in root.rglob("*") if path.is_file() and path != root / "summary.json"}

    def test_raw_hgs_readiness_requires_full_inventory_and_independent_both_boundary_proofs(self):
        root, report, tools, hgs_sha = self.raw_readiness_fixture()
        self.refresh_artifacts(root, report)
        with patch.object(B, "LAB", self.root), patch.object(B, "HGS_SHA", hgs_sha):
            proof, watched = V.readiness_hgs_proof(root, report, tools)
            self.assertTrue(proof["passed"])
            self.assertEqual([child["cost"] for child in proof["children"]], [15, 15])
            self.assertEqual(len(watched), len(report["artifact_sha256"]))
            self.assertEqual(set(watched), {root / name for name in report["artifact_sha256"]})
            missing = copy.deepcopy(report)
            missing["artifact_sha256"].pop("hgs-cutoff/hgs.stderr")
            with self.assertRaisesRegex(ValueError, "inventory"):
                V.readiness_hgs_proof(root, missing, tools)
            (root / "hgs-warm/hgs.stdout").write_text("changed after artifact pinning")
            with self.assertRaisesRegex(ValueError, "artifact changed"):
                V.readiness_hgs_proof(root, report, tools)

    def test_rehashed_raw_hgs_pid_command_reaping_body_and_cutoff_forgery_are_rejected(self):
        root, report, tools, hgs_sha = self.raw_readiness_fixture()
        lifecycle_path = root / "hgs-child-lifecycle.json"
        original = B.load(lifecycle_path)
        with patch.object(B, "LAB", self.root), patch.object(B, "HGS_SHA", hgs_sha):
            for mutate in (lambda value: value["children"][0].update(pid=True),
                           lambda value: value["children"][1].update(pid=700),
                           lambda value: value["children"][1].update(returncode=0),
                           lambda value: value["children"][0].update(reaped_and_absent=False),
                           lambda value: value["children"][0]["command"].__setitem__(0, "/another/hgs")):
                changed = copy.deepcopy(original)
                mutate(changed)
                B.save(lifecycle_path, changed)
                self.refresh_artifacts(root, report)
                with self.assertRaises(ValueError):
                    V.readiness_hgs_proof(root, report, tools)
            B.save(lifecycle_path, original)
            cutoff_path = root / "hgs-cutoff-boundary.json"
            cutoff = B.load(cutoff_path)
            for mutate in (lambda value: value["receipt"].pop("strict_execution"),
                           lambda value: value["receipt"]["strict_execution"].update(finished_at=200.121),
                           lambda value: value["receipt"].update(cost=14),
                           lambda value: value.update(routes=[[True, 2]])):
                changed = copy.deepcopy(cutoff)
                mutate(changed)
                B.save(cutoff_path, changed)
                self.refresh_artifacts(root, report)
                with self.assertRaises(ValueError):
                    V.readiness_hgs_proof(root, report, tools)

    def test_gate_rejects_old_missing_hgs_timing_even_with_runtime_and_3s_success(self):
        rows = [{"size": size, "backend": backend, "validated": True, "world_valid": True,
                 "native_execution_exercised": True, "reported_cost": 98 if backend == "rust" else 99,
                 "world_validation_sha256": "a" * 64, "execution_signatures": [{"dispatch": [41], "floor": [[41]]}],
                 "runtime_proof": {"runtime_id": V.EXPECTED_RUNTIME_ID, "creator_pid": 77,
                                   "full_source_postflight_passed": True}, "max_submission_s": 2.9}
                for size, _, arms in B.CASES for backend in arms]
        self.assertEqual(V.decision(rows, True)[0], "failed_declared_screen_no_expansion")
        for row in rows:
            if row["backend"] == "hgs":
                row["strict_hgs_execution"] = {"epochs": 1, "all_within_absolute_deadline": True, "max_elapsed_s": 2.6}
        self.assertEqual(V.decision(rows, True)[0], "review_only_no_automatic_expansion")
        for index in (1, 2):
            wrong = copy.deepcopy(rows)
            wrong[index]["strict_hgs_execution"]["max_elapsed_s"] = 2.650001
            self.assertEqual(V.decision(wrong, True)[0], "failed_declared_screen_no_expansion")


if __name__ == "__main__":
    unittest.main()
