"""Saved runtime proof, fixed schedule and explicit v1/v2 admission tests."""
import copy
import importlib.util
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, patch

spec = importlib.util.spec_from_file_location("warm_runtime_measurement_tests", Path(__file__).with_name("benchmark_runtime_v2.py"))
V = importlib.util.module_from_spec(spec)
spec.loader.exec_module(V)
B = V.BASE


def identity(binary_sha="f" * 64, binary_path="/frozen/fd17"):
    value = {"schema": "warm-execution-runtime-v2", "binary_sha256": binary_sha,
             "source_sha256": {"/frozen/source.rs": "a" * 64}, "binary_original_path": binary_path,
             "creator_pid": 77, "memfd": 9, "executable": "/proc/self/fd/9", "required_seals": 15, "seals": 15,
             "source_validation": "startup_full_sha256_loaded_checkers_final_full_sha256_required", "prepared_elapsed_s": .1}
    value["runtime_id"] = B.digest_json({key: value[key] for key in ("schema", "binary_sha256", "source_sha256")})
    return value


def final_proof(startup):
    return {"schema": startup["schema"], "runtime_id": startup["runtime_id"], "full_source_postflight_passed": True,
            "checked_files": len(startup["source_sha256"]), "elapsed_s": .1}


def compact(startup):
    keys = ("schema", "runtime_id", "binary_sha256", "creator_pid", "binary_original_path",
            "executable", "memfd", "required_seals", "seals", "source_validation")
    return {key: startup[key] for key in keys} | {"fixed_source_postflight": "pending"}


class RuntimeBenchmarkTests(unittest.TestCase):
    def test_registered_schedule_driver_root_and_pinned_actual_readiness(self):
        self.assertEqual(B.PROFILE, "dynamic-warm-runtime-v2")
        self.assertEqual(B.SEED, 31)
        self.assertEqual(B.CONTROLLER.name, "run_controller_v2.py")
        self.assertEqual(B.ROOT.name, "development-runtime-v2-31")
        self.assertEqual([(size, arms) for size, _, arms in B.CASES], [(258, ("rust", "hgs")), (458, ("hgs", "rust"))])
        self.assertEqual(V.READINESS_SHA, "59dcdf66081f40401c901a0cc4374b2011e1c0a1f9fb46e520170ab54dfb86ca")
        self.assertEqual(V.READINESS.parent.name, "real-child-runtime-v2-preflight-01")

    def test_startup_content_map_seals_fd_pid_and_scope_are_exact(self):
        expected = identity()
        actual = copy.deepcopy(expected)
        actual.update(creator_pid=88, memfd=11, executable="/proc/self/fd/11", prepared_elapsed_s=.2)
        self.assertEqual(B.runtime_startup(actual, expected), actual)
        for change in ({"runtime_id": "0" * 64}, {"source_sha256": {"/frozen/source.rs": "b" * 64}},
                       {"creator_pid": True}, {"memfd": False}, {"executable": "/mutable/fd17"},
                       {"seals": 7}, {"seals": True}, {"required_seals": 7}, {"prepared_elapsed_s": float("nan")},
                       {"source_validation": "per_epoch_unchanged"}, {"extra": 1}):
            with self.subTest(change=change), self.assertRaises(ValueError):
                B.runtime_startup(actual | change, expected)
        forged = copy.deepcopy(actual)
        forged["source_sha256"]["/frozen/source.rs"] = "b" * 64
        forged["runtime_id"] = B.digest_json({key: forged[key] for key in ("schema", "binary_sha256", "source_sha256")})
        with self.assertRaises(ValueError):
            B.runtime_startup(forged, expected)

    def test_both_backends_require_complete_final_source_inventory(self):
        expected = identity()
        with tempfile.TemporaryDirectory() as temporary:
            for backend in ("rust", "hgs"):
                directory = Path(temporary) / backend
                directory.mkdir()
                B.save(directory / "runtime-startup.json", expected)
                B.save(directory / "runtime-final.json", final_proof(expected))
                self.assertEqual(B.runtime_world_proof(directory, expected), expected)
                for change in ({"full_source_postflight_passed": False}, {"checked_files": 0}, {"checked_files": True},
                               {"runtime_id": "b" * 64}, {"elapsed_s": float("inf")}, {"error": "drift"}):
                    wrong = final_proof(expected) | change
                    if change.get("elapsed_s") == float("inf"):
                        with patch.object(B, "load", side_effect=[expected, wrong]), self.assertRaises(ValueError):
                            B.runtime_world_proof(directory, expected)
                    else:
                        B.save(directory / "runtime-final.json", wrong)
                        with self.assertRaises(ValueError):
                            B.runtime_world_proof(directory, expected)
                (directory / "runtime-final.json").unlink()
                with self.assertRaises(OSError):
                    B.runtime_world_proof(directory, expected)

    def test_routing_qualification_does_not_skip_hgs_runtime_final(self):
        expected = identity()
        plan = {"source_sha256": {}, "runtime_identity": expected}
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            helpers = SimpleNamespace(benchmark=SimpleNamespace(trajectory_timebox_receipts=lambda *args: {}),
                                      euro=SimpleNamespace(REPO=directory), rust=None)
            for backend in ("rust", "hgs"):
                B.save(directory / "routing-boundary.json", {"profile": B.PROFILE, "backend": backend,
                    "source_sha256": {}, "estimator_binary_sha256": B.ESTIMATOR_SHA})
                B.save(directory / "runtime-startup.json", expected)
                with self.subTest(backend=backend), self.assertRaises(OSError):
                    B.routing_proof(directory, backend, {}, {"epochs": []}, helpers, plan)

    def _native_fixture(self, directory):
        adapter = B.module("runtime_v2_fixture_adapter", Path(__file__).with_name("rust_routes.py"))
        original = {"is_depot": [True, False, False], "customer_idx": [0, 5, 6], "request_idx": [0, 41, 42],
            "coords": [[0, 0], [3, 0], [4, 0]], "demands": [0, 1, 1], "capacity": 2,
            "time_windows": [[0, 100]] * 3, "service_times": [0, 0, 0],
            "duration_matrix": [[0, 3, 4], [3, 0, 1], [4, 1, 0]], "must_dispatch": [False, True, True]}
        startup = identity(adapter.BINARY_SHA, str(adapter.BINARY))
        native_dir = directory / "execution/native"
        native_dir.mkdir(parents=True)
        B.save(directory / "execution/original-instance.json", original)
        B.save(native_dir / "original-instance.json", original)
        grant = B.math.floor(1000 * (100. - .040 - .150 - 99.5))
        problem, hint = adapter.convert(original, [[1, 2]], 1)
        problem["config"]["time_limit_ms"] = grant
        B.save(native_dir / "problem.json", problem)
        B.save(native_dir / "hint.json", hint)
        command = [startup["executable"], "improve", "/scratch/native/problem.json", "/scratch/native/hint.json",
                   "/scratch/native/solution.json", *adapter.PROFILE_ARGS]
        native = {"binary_sha256": adapter.BINARY_SHA, "postflight_passed": False, "instance_postflight_passed": True,
            "fixed_source_postflight": "pending", "runtime": compact(startup), "resource_valid": True,
            "initial_routes": [[1, 2]], "selected_request_ids": [41, 42], "physical_catalogue_ids": [5, 6],
            "command": command, "search_budget_ms": grant, "native_pid": 10, "native_pgid": 10,
            "native_reaped": True, "remaining_owned_processes": [], "admission_reserve_s": .040,
            "native_finalization_reserve_s": .150, "absolute_deadline": 100., "child_cutoff": 100. - .040,
            "allocation_observed_at": 99.5, "observed_native_return_at": 100., "observed_exit_after_cutoff": True,
            "cutoff_output_status": "missing", "status": "verified_floor_owned_deadline",
            "cancelled_at_owned_deadline": True, "native_exit_code": -9, "floor_retained": True,
            "routes": [[1, 2]], "cost": 8, "initial_cost": 8}
        B.save(native_dir / "native-process.json", {"pid": 10, "pgid": 10, "parent_pid": 77, "command": command})
        receipt = {"execution": {"schema": adapter.SCHEMA, "backend": "independent_fd17_rust", "resource_valid": True,
            "elapsed_s": .02, "selected_original_nodes": [1, 2], "native": native,
            "original_instance_sha256": B.sha(directory / "execution/original-instance.json"),
            "route_refiner": {"supplied_initial_routes": [[1, 2]], "absolute_execution_deadline": 100.}}}
        tools = SimpleNamespace()
        return adapter, {"epoch_instance": original}, receipt, startup, tools

    def test_runtime_admission_binds_fd_command_pending_proof_and_actual_parent(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            adapter, observed, receipt, startup, tools = self._native_fixture(directory)
            expected = {"attempted": 1, "completed": 0, "fallback": 1, "warm_hint_verified": 1}
            self.assertEqual(B.rust_execution(directory, observed, receipt, [[41, 42]], adapter, tools, expected_runtime=startup), expected)
            for mutate in (lambda x: x.update(postflight_passed=True), lambda x: x.update(instance_postflight_passed=False),
                           lambda x: x.update(fixed_source_postflight="passed"),
                           lambda x: x["runtime"].update(memfd=True),
                           lambda x: x["runtime"].update(runtime_id="0" * 64),
                           lambda x: x["command"].__setitem__(0, str(adapter.BINARY))):
                wrong = copy.deepcopy(receipt)
                mutate(wrong["execution"]["native"])
                with self.assertRaises(ValueError):
                    B.rust_execution(directory, observed, wrong, [[41, 42]], adapter, tools, expected_runtime=startup)
            marker = B.load(directory / "execution/native/native-process.json")
            B.save(directory / "execution/native/native-process.json", marker | {"parent_pid": 78})
            with self.assertRaisesRegex(ValueError, "validated runtime creator"):
                B.rust_execution(directory, observed, receipt, [[41, 42]], adapter, tools, expected_runtime=startup)

    def test_explicit_runtime_does_not_make_legacy_default_accept_pending_source_proof(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            adapter, observed, receipt, startup, tools = self._native_fixture(directory)
            with self.assertRaisesRegex(ValueError, "legacy Rust fixed-source"):
                B.rust_execution(directory, observed, receipt, [[41, 42]], adapter, tools)
            legacy = copy.deepcopy(receipt)
            native = legacy["execution"]["native"]
            native["postflight_passed"] = True
            native["command"][0] = str(adapter.BINARY)
            for key in ("runtime", "instance_postflight_passed", "fixed_source_postflight"):
                native.pop(key)
            self.assertEqual(B.rust_execution(directory, observed, legacy, [[41, 42]], adapter, tools)["attempted"], 1)

    def test_persistent_ledger_is_bound_to_exact_runtime_creator_and_executable(self):
        expected = identity()
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            ledger = directory / "private-processes"
            ledger.mkdir()
            marker = {"pid": 10, "pgid": 10, "session_id": 10, "start_ticks": 21,
                      "parent_pid": 77, "parent_pgid": 88, "command": [expected["executable"], "improve"]}
            B.save(ledger / "native.json", marker)
            adapter = SimpleNamespace(BINARY="/frozen/fd17")
            with patch.object(B, "group_members", return_value=[]), patch.object(B.os, "killpg") as kill:
                proof = B.private_cleanup(directory, "rust", 88, adapter, False, expected_runtime=expected)
                self.assertEqual(len(proof), 1)
                kill.assert_not_called()
                for change in ({"parent_pid": 78}, {"command": ["/other/fd", "improve"]}, {"parent_pgid": 99}):
                    B.save(ledger / "native.json", marker | change)
                    with self.assertRaises(ValueError):
                        B.private_cleanup(directory, "rust", 88, adapter, False, expected_runtime=expected)

    def test_readiness_requires_actual_v2_source_timing_and_full_final_proof(self):
        expected = {"runtime_id": V.EXPECTED_RUNTIME_ID}
        result = {"schema": "dynamic-warm-runtime-real-child-v2", "passed": True,
                  "binary_sha256": "f" * 64, "estimator_binary_sha256": B.ESTIMATOR_SHA,
                  "adapter_source_sha256": "a" * 64, "run_controller_source_sha256": "c" * 64,
                  "runtime_id": V.EXPECTED_RUNTIME_ID, "runtime_source_sha256": B.sha(V.HERE / "runtime_v2.py"),
                  "native_status": "verified_native_complete", "warm_elapsed_s": 2.61}
        for field in ("native_invoked", "reaped", "hint_coverage_verified", "real_cutoff_killed_and_reaped",
                      "persistent_groups_absent", "postflight_passed", "runtime_full_source_postflight"):
            result[field] = True
        V.readiness(result, "f" * 64, "c" * 64, "a" * 64, expected_runtime=expected)
        for change in ({"schema": "dynamic-warm-real-child-v1"}, {"runtime_full_source_postflight": False},
                       {"runtime_source_sha256": "b" * 64}, {"runtime_id": "c" * 64},
                       {"warm_elapsed_s": 2.650001}, {"warm_elapsed_s": True}, {"persistent_groups_absent": False}):
            with self.assertRaises(ValueError):
                V.readiness(result | change, "f" * 64, "c" * 64, "a" * 64, expected_runtime=expected)

    def test_runtime_preflight_closes_handle_before_base_preflight_even_on_failure(self):
        startup = identity()
        runtime = SimpleNamespace()
        api = Mock()
        api.prepare_runtime.return_value = runtime
        api.runtime_identity.return_value = startup
        api.verify_runtime.return_value = final_proof(startup)
        with patch.object(V, "EXPECTED_RUNTIME_ID", startup["runtime_id"]), \
                patch.object(V, "_base_preflight", side_effect=ValueError("fixture base failure")):
            with self.assertRaisesRegex(ValueError, "base failure"):
                V.preflight(SimpleNamespace(runtime=api))
        api.verify_runtime.assert_called_once_with(runtime)
        api.close_runtime.assert_called_once_with(runtime)

    def test_preflight_captures_runtime_files_and_binds_actual_readiness_producer(self):
        with tempfile.TemporaryDirectory() as temporary:
            lab = Path(temporary)
            here = lab / "research/dynamic-warm-execution"
            here.mkdir(parents=True)
            for name in V.RUNTIME_FILES:
                (here / name).write_text("fixture " + name)
            fixed = lab / "fixed-source.rs"
            fixed.write_text("fixed source")
            startup = identity()
            startup["source_sha256"] = {str(fixed): B.sha(fixed)}
            startup["runtime_id"] = B.digest_json({key: startup[key] for key in ("schema", "binary_sha256", "source_sha256")})
            proof_root = lab / "proof"
            proof_root.mkdir()
            readiness = proof_root / "summary.json"
            executed = proof_root / "preflight-as-executed.py"
            executed.write_text("known producer")
            B.save(readiness, {"watched_sha256": {"work/warm-runtime-v2-preflight.py": B.sha(executed)}})
            B.save(proof_root / "runtime-startup.json", startup)
            B.save(proof_root / "runtime-final.json", final_proof(startup))
            api = Mock()
            api.runtime_identity.return_value = startup
            api.verify_runtime.return_value = final_proof(startup)
            def base_preflight(_):
                return {"notes": []}, {readiness: B.sha(readiness)}, {}, {}
            with patch.object(V, "HERE", here), patch.object(V, "READINESS", readiness), \
                    patch.object(V, "EXPECTED_RUNTIME_ID", startup["runtime_id"]), patch.object(B, "LAB", lab), \
                    patch.object(V, "_base_preflight", side_effect=base_preflight):
                plan, watched, _, _ = V.preflight(SimpleNamespace(runtime=api))
                self.assertEqual(plan["runtime_identity"], startup)
                self.assertTrue(all(here / name in watched for name in V.RUNTIME_FILES))
                self.assertIn("proof/runtime-final.json", plan["source_sha256"])
                executed.write_text("unrecorded producer")
                with self.assertRaisesRegex(ValueError, "producer differs"):
                    V.preflight(SimpleNamespace(runtime=api))
            self.assertEqual(api.close_runtime.call_count, 2)

    def test_four_world_gate_requires_each_runtime_final_and_original_comparability(self):
        rows = [{"size": size, "backend": backend, "validated": True, "world_valid": True,
                 "native_execution_exercised": True, "reported_cost": 98 if backend == "rust" else 99,
                 "world_validation_sha256": "a" * 64, "execution_signatures": [{"dispatch": [41], "floor": [[41]]}],
                 "runtime_proof": {"runtime_id": V.EXPECTED_RUNTIME_ID, "creator_pid": 77,
                                   "full_source_postflight_passed": True}}
                for size, _, arms in B.CASES for backend in arms]
        self.assertEqual(V.decision(rows, True)[0], "review_only_no_automatic_expansion")
        for index in range(4):
            wrong = copy.deepcopy(rows)
            wrong[index].pop("runtime_proof")
            self.assertEqual(V.decision(wrong, True)[0], "failed_declared_screen_no_expansion")
        wrong = copy.deepcopy(rows)
        wrong[0]["execution_signatures"][0]["floor"] = [[42]]
        self.assertEqual(V.decision(wrong, True)[0], "stop_dispatch_or_floor_divergence")
        self.assertEqual(V.decision(rows[:-1], True)[0], "failed_declared_screen_no_expansion")


if __name__ == "__main__":
    unittest.main()
