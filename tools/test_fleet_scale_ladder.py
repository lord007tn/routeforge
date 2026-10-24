"""Small structural/receipt tests; no engine, build, provider or scale benchmark."""
import copy
from contextlib import contextmanager, redirect_stderr
import io
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import Mock, patch

import fleet_scale_ladder as ladder


class ScaleLadder(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.problem, cls.seed, cls.calibration = ladder.mixed.assemble(
            ladder.synthetic_base(), list(range(1, 64)), 1000, 30, True)

    def test_exact_counts_rich_mix_and_free_future_owners(self):
        counts = ladder.accounting(self.problem)
        self.assertEqual((counts["canonical_jobs"], counts["canonical_activities"],
                          counts["vehicles"], counts["oracle_locations"]), (487, 1000, 30, 64))
        self.assertEqual(counts["event_stream_records"], 0)
        self.assertEqual(counts["residual_required_jobs"], 487)
        self.assertEqual(sum(len(r["stops"]) for r in self.seed["routes"]), 1000)
        inventory = self.calibration["inventory"]
        self.assertEqual(inventory["four_activity_jobs"], 13)
        self.assertEqual(inventory["fuel_vehicles"], 5)
        self.assertEqual(set(j.get("passenger_group") for j in self.problem["jobs"]), {None, "male", "female"})
        self.assertEqual({j["cargo"]["class_id"] for j in self.problem["jobs"] if j.get("cargo")},
                         {"chilled-food", "parcel", "chemical"})
        for job in self.problem["jobs"]:
            self.assertNotIn("allowed_vehicle_ids", job)
            self.assertNotIn("forbidden_vehicle_ids", job)
            for activity in job["activities"]:
                self.assertNotIn("allowed_vehicle_ids", activity["places"][0])

    def test_deterministic_reused_generator_and_constant_oracle(self):
        other = ladder.mixed.assemble(ladder.synthetic_base(), list(range(1, 64)), 1000, 30, True)
        self.assertEqual(other, (self.problem, self.seed, self.calibration))
        travel = self.problem["travel"]
        self.assertEqual(len(travel["distances_m"]), 64)
        self.assertTrue(all(len(row) == 64 for row in travel["distances_m"]))
        self.assertEqual(travel["distances_m"][0][63], 1400)

    def test_generated_initial_cold_keeps_problem_and_declares_each_initial_state(self):
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / "fixture"
            manifest = ladder.generate(1000, "synthetic-rich", output)
            request = ladder.load(output / "initial-cold/request.json")
            self.assertEqual(request["problem"], ladder.load(output / "problem.json"))
            self.assertIsNone(request["previous_solution"])
            for key in ("completed", "committed_prefixes", "completed_driver_handovers"):
                self.assertEqual(request[key], [])
            self.assertEqual(len(request["vehicle_states"]), 30)
            states = {s["vehicle_id"]: s for s in request["vehicle_states"]}
            self.assertEqual(len(states), 30)
            assignments = {a["vehicle_id"]: a["initial_driver_id"]
                           for a in request["problem"]["driver_policy"]["assignments"]}
            for vehicle in request["problem"]["vehicles"]:
                state = states[vehicle["id"]]
                self.assertEqual(state["location"], vehicle["start"])
                self.assertEqual(state["available_from_s"], vehicle["shift"]["start_s"])
                self.assertEqual(state["fuel_l"], vehicle.get("fuel", {}).get("initial_l"))
                self.assertEqual(state["current_driver_id"], assignments[vehicle["id"]])
                self.assertEqual((state["distance_consumed_m"], state["stops_consumed"]), (0, 0))
                self.assertEqual((state["visited_locations"], state["onboard"]), ([], []))
                self.assertIsNone(state["route_started_at_s"])
                self.assertTrue(state["available"])
            self.assertEqual(states["vehicle-1"]["fuel_l"], 1.1)
            self.assertEqual(states["vehicle-2"]["current_driver_id"], "driver-2")
            self.assertIn("declared synthetic initial states", manifest["initial_cold_scope"])
            self.assertFalse(manifest["road_distances"])
            self.assertNotIn("original10m", request["problem"]["provenance"]["matrix_source"])
            self.assertEqual(manifest["native_feasibility"], "not_run")
            for name, digest in manifest["files"].items():
                self.assertEqual(ladder.sha(output / name), digest)
            with self.assertRaisesRegex(ValueError, "overwrite"):
                ladder.generate(1000, "synthetic-rich", output)

    def test_live_accounting_and_matched_world_using_structural_stub_only(self):
        # Existing unit-test serializer fixture. No native feasibility is claimed.
        stubs = ladder.module("scale_scenario_test_helpers", ladder.SCENARIOS / "test_scenarios.py")
        witness = stubs.structural_visit_stub(self.problem, self.seed, self.calibration)
        witness.update(dispatchable=True, unassigned=[])
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            fixture = root / "fixture"
            ladder.generate(1000, "synthetic-rich", fixture)
            ladder.write(root / "unit-test-stub.json", witness)
            index = ladder.materialize(fixture, root / "unit-test-stub.json", root / "requests")
            counts = index["counts"]
            self.assertEqual((counts["canonical_activities"], counts["completed_activity_records"],
                              counts["residual_activities"]), (1002, 2, 1000))
            self.assertEqual((counts["canonical_jobs"], counts["residual_jobs"]), (488, 488))
            warm, warm_world = ladder.frozen.inspect(root / "requests/positive-warm")
            cold, cold_world = ladder.frozen.inspect(root / "requests/positive-cold")
            self.assertEqual(warm_world, cold_world)
            self.assertTrue(warm["hint_present"])
            self.assertFalse(cold["hint_present"])
            self.assertEqual(index["synthetic_update_operations"], 6)
            self.assertEqual(index["completed_handover_records"], 1)

    def test_preflight_rejects_mutated_hint_or_constraints_against_original_manifest(self):
        with tempfile.TemporaryDirectory() as temp:
            fixture = Path(temp) / "fixture"
            manifest = ladder.generate(1000, "synthetic-rich", fixture)
            directory = fixture / "initial-cold"
            path = directory / "request.json"
            original = ladder.load(path)
            reference, _ = ladder.frozen.inspect(directory)
            world_sha = reference["python_canonical_world_sha256"]
            self.assertEqual(reference["input_original_byte_sha256"], manifest["files"]["initial-cold/request.json"])
            ladder.preflight_request(directory, reference, False, world_sha)
            changed_hint = copy.deepcopy(original)
            changed_hint["previous_solution"] = {"unverified": "injected"}
            changed_constraint = copy.deepcopy(original)
            changed_constraint["problem"]["vehicles"][0]["capacity"][0] += 1
            for changed in (changed_hint, changed_constraint):
                ladder.write(path, changed)
                # Same job/activity counts cannot hide byte/world/hint changes.
                self.assertEqual(ladder.accounting(changed["problem"]), manifest["counts"])
                with self.assertRaisesRegex(ValueError, "frozen request changed"):
                    ladder.preflight_request(directory, reference, False, world_sha)
            ladder.write(path, original)
            with self.assertRaisesRegex(ValueError, "hint presence"):
                ladder.preflight_request(directory, reference, True, world_sha)
            wrong_world = reference | {"python_canonical_world_sha256": "different"}
            with self.assertRaisesRegex(ValueError, "canonical_world"):
                ladder.preflight_request(directory, wrong_world, False, world_sha)

    def test_manifest_includes_million_initial_cold_independent_of_witness(self):
        plan = ladder.command_manifest(Path("unused"), Path("native"), list(ladder.SIZES), list(ladder.STRATA))
        self.assertEqual(len(plan["cases"]), 18)
        self.assertEqual({c["target_residual_activity_stops"] for c in plan["cases"]}, set(ladder.SIZES))
        for case in plan["cases"]:
            steps = {s["name"]: s for s in case["steps"]}
            self.assertEqual(steps["initial-cold-run"]["requires"], ["generation"])
            self.assertIn("updated-witness", steps["cold-run"]["requires"])
            self.assertEqual(steps["cold-run"]["timeout_s"], 45)
            self.assertEqual(case["status"], "not_run")
        with self.assertRaises(ValueError):
            ladder.command_manifest(Path("unused"), Path("native"), [123], ["synthetic-rich"])

    def test_original_fixture_mutations_and_refreshed_manifest_are_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            fixture = Path(temp) / "fixture"
            manifest = ladder.generate(1000, "synthetic-rich", fixture)
            original = ladder.freeze_fixture(fixture)
            saved = {name: (fixture / name).read_bytes() for name in ladder.FIXTURE_FILES}
            for name in ladder.FIXTURE_FILES:
                content = ladder.load(fixture / name)
                if name == "problem.json":
                    content["vehicles"][0]["capacity"][0] = 19
                    self.assertEqual(ladder.accounting(content), manifest["counts"])
                elif name == "seed-order.json":
                    content["routes"][0]["stops"].reverse()
                elif name == "calibration.json":
                    content["routes"][0]["finish_s"] += 1
                else:
                    content["problem"]["vehicles"][0]["capacity"][0] = 19
                ladder.write(fixture / name, content)
                with self.subTest(file=name), self.assertRaisesRegex(ValueError, "original fixture file changed"):
                    ladder.preflight_fixture(fixture, original)
                (fixture / name).write_bytes(saved[name])
            changed = ladder.load(fixture / "problem.json")
            changed["vehicles"][0]["capacity"][0] = 19
            ladder.write(fixture / "problem.json", changed)
            with patch.object(ladder.live, "materialize") as consumer:
                with self.assertRaisesRegex(ValueError, "original fixture file changed"):
                    ladder.materialize(fixture, Path(temp) / "unused-witness", Path(temp) / "requests")
                consumer.assert_not_called()
            refreshed = ladder.load(fixture / "manifest.json")
            refreshed["files"]["problem.json"] = ladder.sha(fixture / "problem.json")
            ladder.write(fixture / "manifest.json", refreshed)
            self.assertEqual(original["manifest"]["files"], manifest["files"])
            with self.assertRaisesRegex(ValueError, "original fixture manifest changed"):
                ladder.preflight_fixture(fixture, original)

    def test_materialize_checks_original_fixture_again_after_consumer(self):
        with tempfile.TemporaryDirectory() as temp:
            fixture = Path(temp) / "fixture"
            ladder.generate(1000, "synthetic-rich", fixture)

            def mutate(*_args):
                problem = ladder.load(fixture / "problem.json")
                problem["vehicles"][0]["capacity"][0] = 19
                ladder.write(fixture / "problem.json", problem)

            with patch.object(ladder.live, "materialize", side_effect=mutate) as consumer:
                with self.assertRaisesRegex(ValueError, "original fixture file changed"):
                    ladder.materialize(fixture, Path(temp) / "unused-witness", Path(temp) / "requests")
                consumer.assert_called_once()


class StrictReceipts(unittest.TestCase):
    def setUp(self):
        self.expected = {"residual_jobs": 2, "residual_required_jobs": 2, "residual_activities": 4}
        self.receipt = {"ok": True, "external_cpu_s": .1, "external_peak_rss_kib": 1000, "external_wall_s": .3}
        self.metrics = {"input_original_byte_sha256": "input", "executable_sha256": "binary",
                        "build_source_sha256": "source", "workers": 1, "backend_budget_ms": 20000,
                        "full_elapsed_ms": 100, "full_coverage": True, "timings": {}, "hint_present": False,
                        "solution": {"residual_jobs": 2, "required_jobs": 2, "residual_activity_stops": 4,
                                     "assigned_jobs": 2, "unassigned_jobs": 0, "missing_required_jobs": 0,
                                     "assigned_activity_stops": 4, "dispatchable": True}}

    def assess(self, **changes):
        arguments = {"metrics": self.metrics, "expected": self.expected, "receipt": self.receipt,
                     "replay": {"ok": True}, "input_sha": "input", "binary_sha": "binary", "build_sha": "source",
                     "expected_hint": False}
        return ladder.assess_arm(**(arguments | changes))

    def test_partial_exit_zero_and_overbudget_cannot_qualify(self):
        self.assertTrue(self.assess()["qualified"])
        self.receipt["external_wall_s"] = 31
        self.assertFalse(self.assess()["qualified"])
        self.metrics["full_coverage"] = False
        self.metrics["solution"].update(dispatchable=False, assigned_jobs=1, unassigned_jobs=1,
                                        missing_required_jobs=1, assigned_activity_stops=2)
        result = self.assess()
        self.assertEqual(result["status"], "partial")
        self.assertFalse(result["qualified"])

    def test_missing_metrics_replay_and_bad_identity_fail_closed(self):
        for field in ("external_cpu_s", "external_peak_rss_kib", "external_wall_s"):
            receipt = self.receipt | {field: None}
            with self.assertRaisesRegex(ValueError, "counters"):
                self.assess(receipt=receipt)
        with self.assertRaisesRegex(ValueError, "replay failed"):
            self.assess(replay={"ok": False})
        with self.assertRaisesRegex(ValueError, "mismatch"):
            self.assess(binary_sha="different")
        with self.assertRaisesRegex(ValueError, "hint_present"):
            self.assess(expected_hint=True)
        with self.assertRaises(KeyError):
            self.assess(metrics={})

    def test_coverage_counts_and_flags_must_agree(self):
        wrong = copy.deepcopy(self.metrics)
        wrong["solution"]["residual_activity_stops"] = 3
        with self.assertRaisesRegex(ValueError, "accounting mismatch"):
            self.assess(metrics=wrong)
        wrong = copy.deepcopy(self.metrics)
        wrong["solution"]["assigned_activity_stops"] = 3
        with self.assertRaisesRegex(ValueError, "coverage flag"):
            self.assess(metrics=wrong)


    def test_complete_diagnostic_cannot_qualify_with_logging_enabled_or_disabled(self):
        for enabled in (True, False):
            with self.subTest(phase_logging_enabled=enabled):
                metrics = copy.deepcopy(self.metrics)
                metrics.update(quality_comparison_qualified=False, diagnostic={
                    "diagnostic_build": "fleet-phase-diagnostic-r1", "nonqualifying": True,
                    "quality_comparison_qualified": False, "phase_logging_enabled": enabled})
                before = copy.deepcopy(metrics)
                result = self.assess(metrics=metrics, receipt=self.receipt, replay={"ok": True})
                self.assertEqual(result["status"], "complete")
                self.assertTrue(result["full_coverage"])
                self.assertTrue(result["within_full_budget"])
                self.assertTrue(result["fresh_native_replay"])
                self.assertTrue(result["solution"]["dispatchable"])
                self.assertEqual(result["solution"]["assigned_jobs"], 2)
                self.assertEqual(result["solution"]["assigned_activity_stops"], 4)
                self.assertFalse(result["qualified"])
                self.assertEqual(metrics, before)

    def test_diagnostic_marker_alone_vetoes_missing_or_positive_native_claim(self):
        for claim in (None, True):
            with self.subTest(native_qualification_claim=claim):
                metrics = copy.deepcopy(self.metrics)
                metrics["diagnostic"] = {"diagnostic_build": "fleet-phase-diagnostic-r1",
                                         "nonqualifying": True, "phase_logging_enabled": False}
                if claim is not None:
                    metrics["quality_comparison_qualified"] = claim
                result = self.assess(metrics=metrics, receipt=self.receipt, replay={"ok": True})
                self.assertTrue(result["full_coverage"])
                self.assertTrue(result["within_full_budget"])
                self.assertTrue(result["solution"]["dispatchable"])
                self.assertFalse(result["qualified"])

    def test_unmarked_native_veto_preserves_legacy_and_positive_claim_behavior(self):
        self.assertTrue(self.assess()["qualified"])
        for claim, expected_qualified in ((True, True), (False, False)):
            with self.subTest(native_qualification_claim=claim):
                metrics = copy.deepcopy(self.metrics)
                metrics["quality_comparison_qualified"] = claim
                result = self.assess(metrics=metrics, receipt=self.receipt, replay={"ok": True})
                self.assertTrue(result["full_coverage"])
                self.assertTrue(result["within_full_budget"])
                self.assertTrue(result["solution"]["dispatchable"])
                self.assertEqual(result["qualified"], expected_qualified)


@unittest.skipUnless(sys.platform == "linux", "Linux process supervision; run this file in WSL Ubuntu")
class LinuxSupervisor(unittest.TestCase):
    @contextmanager
    def publication_root(self, temp, unsettled):
        """Real root/stage/error flow; native identity and process calls are stubs."""
        root = Path(temp) / "run"
        binary = Path(temp) / "never-executed-binary"
        binary.write_bytes(b"not an executable; native calls are stubbed")
        case = root / "case"
        plan = {"source_sha256": {}, "cases": [{"name": "publication-case", "directory": str(case),
                "target_residual_activity_stops": 1000, "steps": [
                    {"name": name, "argv": ["stub-command"], "timeout_s": 1, "requires": []}
                    for name in ("probe", "later")]}]}
        calls = []
        original_execute = ladder.execute

        def invoke(command, directory, name, timeout):
            calls.append(name)
            if name == "identity":
                ladder.write(directory / "identity.stdout.log", {
                    "executable_sha256": ladder.sha(root / "frozen-request-benchmark"),
                    "build_source_sha256": ladder.hashlib.sha256(b"{}").hexdigest()})
                return {"ok": True}
            if name == "later":
                raise RuntimeError("independent later stage reached")
            return original_execute(command, directory, name, timeout, 128, False)

        child = Mock(pid=24680, returncode=-9)
        child.wait.return_value = -9
        with patch.object(ladder.os, "sched_getaffinity", return_value={4}), \
                patch.object(ladder.quality, "capture", return_value={}), \
                patch.object(ladder, "execute", side_effect=invoke), \
                patch.object(ladder.subprocess, "Popen", return_value=child), \
                patch.object(ladder.os, "killpg"), \
                patch.object(ladder, "group_members", return_value=([987654321], []) if unsettled else ([], [])), \
                patch.object(ladder, "CLEANUP_SETTLEMENT_S", .02):
            yield root, binary, plan, calls

    def test_unconfirmed_cleanup_and_one_shot_publication_failure_stop_actual_root(self):
        with tempfile.TemporaryDirectory() as temp, self.publication_root(temp, True) as (root, binary, plan, calls):
            original_write = ladder.write
            failed = False

            def one_shot(path, value):
                nonlocal failed
                if path.name == "probe.receipt.json" and not failed:
                    failed = True
                    raise OSError("one-shot stage receipt publication failure")
                original_write(path, value)

            with patch.object(ladder, "write", side_effect=one_shot):
                with self.assertRaises(ladder.CleanupFailed) as caught:
                    ladder.run(plan, root, binary, Path(temp))
            self.assertEqual(calls, ["identity", "probe"])
            self.assertFalse((root / "case/probe.receipt.json").exists())
            record = ladder.load(root / "cleanup-failure.json")
            self.keep_receipt(record)
            self.assertEqual(record["status"], "fatal_cleanup")
            self.assertIn("failed_at_utc", record)
            self.assertEqual(record["telemetry"], caught.exception.telemetry)
            self.assertEqual(record["telemetry"]["remaining_live_pids"], [987654321])
            self.assertEqual(record["telemetry"]["launched_pgid"], 24680)
            self.assertEqual(record["telemetry"]["cleanup_outcome"], "deadline_exhausted")
            self.assertIn("one-shot", record["telemetry"]["receipt_publication_error"])
            self.assertFalse(record["all_requested_arms_qualified"])

    def test_settled_publication_failure_still_allows_actual_independent_successor(self):
        with tempfile.TemporaryDirectory() as temp, self.publication_root(temp, False) as (root, binary, plan, calls):
            original_write = ladder.write
            failed = False

            def one_shot(path, value):
                nonlocal failed
                if path.name == "probe.receipt.json" and not failed:
                    failed = True
                    raise OSError("settled one-shot publication failure")
                original_write(path, value)

            with patch.object(ladder, "write", side_effect=one_shot):
                with self.assertRaisesRegex(RuntimeError, "independent later stage reached"):
                    ladder.run(plan, root, binary, Path(temp))
            self.assertEqual(calls, ["identity", "probe", "later"])
            receipt = ladder.load(root / "case/probe.receipt.json")
            self.keep_receipt(receipt)
            self.assertEqual(receipt["status"], "request_integrity_failed")
            self.assertFalse((root / "cleanup-failure.json").exists())

    def test_cancellation_with_publication_failure_never_advances_actual_root(self):
        for signum in (signal.SIGTERM, signal.SIGINT):
            with self.subTest(signal=signum), tempfile.TemporaryDirectory() as temp, \
                    self.publication_root(temp, True) as (root, binary, plan, calls):
                original_write = ladder.write

                def cancel_publication(path, value):
                    if path.name == "probe.receipt.json":
                        signal.raise_signal(signum)
                        raise OSError("persistent cancelled receipt publication failure")
                    original_write(path, value)

                with patch.object(ladder, "write", side_effect=cancel_publication):
                    with self.assertRaises(ladder.Cancelled) as caught:
                        ladder.run(plan, root, binary, Path(temp))
                self.assertEqual(calls, ["identity", "probe"])
                self.assertEqual(caught.exception.signum, signum)
                record = ladder.load(root / "cancellation.json")
                self.assertIn("cancelled_at_utc", record)
                self.keep_receipt(record, f"-{signal.Signals(signum).name}")
                self.assertEqual(record["telemetry"]["remaining_live_pids"], [987654321])
                self.assertIn("publication", record["telemetry"]["receipt_publication_error"])
                self.assertTrue(record["telemetry"]["cancelled"])
                self.assertFalse(record["all_requested_arms_qualified"])

    def test_cancellation_during_handler_restoration_retains_original_telemetry(self):
        with tempfile.TemporaryDirectory() as temp, self.publication_root(temp, True) as (root, binary, plan, calls):
            original_context = ladder.deferred_cancellation
            original_write = ladder.write
            first = True

            @contextmanager
            def interrupt_restoration():
                nonlocal first
                interrupt = first
                first = False
                with original_context() as pending:
                    yield pending
                if interrupt:
                    raise ladder.Cancelled(signal.SIGINT)

            def failed_stage_write(path, value):
                if path.name == "probe.receipt.json":
                    raise OSError("publication failed before restoration cancellation")
                original_write(path, value)

            with patch.object(ladder, "write", side_effect=failed_stage_write), \
                    patch.object(ladder, "deferred_cancellation", side_effect=interrupt_restoration):
                with self.assertRaises(ladder.Cancelled) as caught:
                    ladder.run(plan, root, binary, Path(temp))
            self.assertEqual(calls, ["identity", "probe"])
            self.assertEqual(caught.exception.telemetry["remaining_live_pids"], [987654321])
            self.assertIn("publication failed", caught.exception.telemetry["receipt_publication_error"])
            self.keep_receipt(ladder.load(root / "cancellation.json"))

    def test_root_publication_failure_keeps_terminal_exception_and_stderr_evidence(self):
        with tempfile.TemporaryDirectory() as temp, self.publication_root(temp, True) as (root, binary, plan, calls):
            original_write = ladder.write
            diagnostics = io.StringIO()

            def fail_both(path, value):
                if path.name in ("probe.receipt.json", "cleanup-failure.json"):
                    raise OSError("stage/root publication unavailable")
                original_write(path, value)

            with patch.object(ladder, "write", side_effect=fail_both), redirect_stderr(diagnostics):
                with self.assertRaises(ladder.CleanupFailed) as caught:
                    ladder.run(plan, root, binary, Path(temp))
            self.assertEqual(calls, ["identity", "probe"])
            self.assertEqual(caught.exception.telemetry["remaining_live_pids"], [987654321])
            record = json.loads(diagnostics.getvalue())
            self.assertEqual(record["status"], "fatal_cleanup")
            self.assertIn("unavailable", record["root_publication_error"])
            self.assertEqual(caught.exception.root_record, record)
            self.assertEqual(record["telemetry"], caught.exception.telemetry)
            self.keep_receipt(record)

    def keep_receipt(self, receipt, suffix=""):
        directory = os.environ.get("FLEET_SCALE_TEST_RECEIPTS")
        if directory:
            ladder.write(Path(directory) / f"{self._testMethodName}{suffix}.json", receipt)

    def test_cleanup_settles_after_former_half_second_window(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            first_observation = None
            reported_pid = 987654321  # Synthetic observation; never a signal target.

            def delayed_observation(_group):
                nonlocal first_observation
                if first_observation is None:
                    first_observation = time.monotonic()
                return ([reported_pid], []) if time.monotonic() - first_observation < .75 else ([], [])

            real_killpg = os.killpg
            with patch.object(ladder, "group_members", side_effect=delayed_observation), \
                    patch.object(ladder.os, "killpg", wraps=real_killpg) as killed:
                receipt = ladder.execute([sys.executable, "-c", "import time; time.sleep(30)"],
                                         root, "delayed-settlement", .1, 128, False)
            self.keep_receipt(receipt)
            self.assertTrue(receipt["outer_timeout"])
            self.assertFalse(receipt["ok"])
            self.assertEqual(receipt["cleanup_outcome"], "settled")
            self.assertGreaterEqual(receipt["cleanup_elapsed_s"], .75)
            self.assertLess(receipt["cleanup_elapsed_s"], receipt["cleanup_budget_s"])
            self.assertEqual(receipt["cleanup_initial_live_pids"], [reported_pid])
            self.assertTrue(receipt["cleanup_leader_reaped"])
            self.assertTrue(receipt["owned_live_process_group_absent"])
            self.assertEqual(receipt["launched_pid"], receipt["launched_pgid"])
            self.assertIsNotNone(receipt["launched_pgid"])
            killed.assert_called_once_with(receipt["launched_pgid"], signal.SIGKILL)

    def test_cleanup_deadline_exhaustion_remains_terminal_with_receipt(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            later = root / "later-stage"
            # Shorten only this unit test's cleanup bound; production uses5s.
            with patch.object(ladder, "CLEANUP_SETTLEMENT_S", .2), \
                    patch.object(ladder, "group_members", return_value=([987654321], [])):
                with self.assertRaisesRegex(RuntimeError, "cleanup not confirmed"):
                    ladder.execute([sys.executable, "-c", "import time; time.sleep(30)"],
                                   root, "exhausted-settlement", .1, 128, False)
                    later.write_text("must not run")
            receipt = ladder.load(root / "exhausted-settlement.receipt.json")
            self.keep_receipt(receipt)
            self.assertEqual(receipt["cleanup_outcome"], "deadline_exhausted")
            self.assertEqual(receipt["cleanup_budget_s"], .2)
            self.assertGreaterEqual(receipt["cleanup_elapsed_s"], .2)
            self.assertLess(receipt["cleanup_elapsed_s"], 1.5)
            self.assertEqual(receipt["remaining_live_pids"], [987654321])
            self.assertFalse(receipt["owned_live_process_group_absent"])
            self.assertFalse(receipt["ok"])
            self.assertTrue(receipt["outer_timeout"])
            self.assertFalse(later.exists())

    def test_cleanup_error_is_terminal_before_earlier_execution_oserror(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            child = Mock(pid=24680, returncode=-9)
            child.wait.side_effect = OSError("synthetic execution wait failure")
            with patch.object(ladder.subprocess, "Popen", return_value=child), \
                    patch.object(ladder.os, "killpg") as killed, \
                    patch.object(ladder, "group_members", side_effect=OSError("synthetic proc inspection failure")):
                with self.assertRaisesRegex(RuntimeError, "cleanup not confirmed"):
                    ladder.execute(["synthetic-command-not-executed"], root, "cleanup-error", 1, 128, False)
            receipt = ladder.load(root / "cleanup-error.receipt.json")
            self.keep_receipt(receipt)
            killed.assert_called_once_with(24680, signal.SIGKILL)
            self.assertEqual(receipt["cleanup_outcome"], "error")
            self.assertIn("synthetic execution wait failure", receipt["process_error"])
            self.assertIn("synthetic proc inspection failure", receipt["cleanup_errors"][0])
            self.assertFalse(receipt["ok"])
            self.assertFalse(receipt["owned_live_process_group_absent"])

    def test_real_sigterm_cleans_child_and_descendant_and_stops_supervisor(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            marker = root / "owned-pids.json"
            later = root / "later-stage"
            command = ("import os,time,pathlib,json\n"
                       "descendant=os.fork()\n"
                       "if descendant==0: time.sleep(30)\n"
                       f"else: pathlib.Path({str(marker)!r}).write_text(json.dumps([os.getpid(),descendant,os.getpgrp()]))\n"
                       "time.sleep(30)\n")
            supervisor_code = (f"import sys,pathlib\nsys.path.insert(0,{str(ladder.LAB / 'tools')!r})\n"
                               "import fleet_scale_ladder as f\n"
                               "try:\n"
                               f" f.execute({[sys.executable, '-c', command]!r}, pathlib.Path({str(root)!r}), 'sigterm',30,128,False)\n"
                               f" pathlib.Path({str(later)!r}).write_text('must not run')\n"
                               "except f.Cancelled as error: raise SystemExit(128+error.signum)\n")
            supervisor = subprocess.Popen([sys.executable, "-B", "-c", supervisor_code],
                                          stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                                          start_new_session=True)
            tracked = None
            try:
                deadline = time.monotonic() + 5
                while not marker.exists() and supervisor.poll() is None and time.monotonic() < deadline:
                    time.sleep(.02)
                self.assertTrue(marker.exists(), "owned child/descendant readiness was not reached")
                tracked = json.loads(marker.read_text())
                self.assertTrue(all(Path(f"/proc/{pid}").exists() for pid in tracked[:2]))
                started = time.monotonic()
                os.kill(supervisor.pid, signal.SIGTERM)
                supervisor.wait(timeout=4)
                self.assertEqual(supervisor.returncode, 143)
                self.assertLess(time.monotonic() - started, 4)
                receipt = ladder.load(root / "sigterm.receipt.json")
                self.keep_receipt(receipt)
                self.assertEqual(receipt["status"], "cancelled")
                self.assertEqual(receipt["cancellation_signal"], "SIGTERM")
                self.assertTrue(receipt["cancelled"])
                self.assertFalse(receipt["ok"])
                self.assertFalse(receipt["outer_timeout"])
                self.assertTrue(receipt["owned_live_process_group_absent"])
                self.assertEqual(receipt["launched_pgid"], tracked[2])
                self.assertEqual(receipt["cleanup_outcome"], "settled")
                self.assertFalse(later.exists())
                self.assertEqual(ladder.group_members(tracked[2])[0], [])
            finally:
                if tracked is not None:
                    try:
                        os.killpg(tracked[2], signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                if supervisor.poll() is None:
                    os.killpg(supervisor.pid, signal.SIGKILL)
                    supervisor.wait(timeout=3)
                supervisor.stderr.close()

    def test_nonzero_process_keeps_failure_receipt(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            receipt = ladder.execute([sys.executable, "-c", "raise SystemExit(7)"], root, "failure", 3, 128, False)
            self.keep_receipt(receipt)
            self.assertEqual(receipt["exit_code"], 7)
            self.assertFalse(receipt["ok"])
            self.assertFalse(receipt["outer_timeout"])
            self.assertIsNotNone(receipt["external_cpu_s"])
            self.assertEqual(json.loads((root / "failure.receipt.json").read_text())["exit_code"], 7)

    def test_timeout_kills_parent_and_descendant_and_retains_unknown_metrics(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            marker = root / "grandchild.pid"
            code = ("import os,time,pathlib\n"
                    "child=os.fork()\n"
                    f"if child==0: pathlib.Path({str(marker)!r}).write_text(str(os.getpid()))\n"
                    "time.sleep(30)\n")
            receipt = ladder.execute([sys.executable, "-c", code], root, "timeout", .4, 128, False)
            self.keep_receipt(receipt)
            self.assertTrue(marker.exists(), "descendant must exist before testing cleanup")
            self.assertTrue(receipt["outer_timeout"])
            self.assertFalse(receipt["ok"])
            self.assertTrue(receipt["owned_live_process_group_absent"])
            self.assertIsNotNone(receipt["launched_pid"])
            self.assertEqual(receipt["launched_pid"], receipt["launched_pgid"])
            self.assertEqual(receipt["cleanup_outcome"], "settled")
            pid = int(marker.read_text())
            status = Path(f"/proc/{pid}/stat")
            self.assertTrue(not status.exists() or status.read_text().rsplit(") ", 1)[1].split()[0] == "Z")
            self.assertLess(receipt["external_wall_s"], 3)


if __name__ == "__main__":
    unittest.main()
