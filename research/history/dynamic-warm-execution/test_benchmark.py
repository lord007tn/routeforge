"""Isolated execution comparison gates; no native program is launched here."""
import copy
import importlib.util
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("warm_benchmark", Path(__file__).with_name("benchmark.py"))
BENCH = importlib.util.module_from_spec(spec)
spec.loader.exec_module(BENCH)


def rows():
    return [{"size": size, "backend": backend, "validated": True, "world_valid": True,
             "native_execution_exercised": True, "reported_cost": 98 if backend == "rust" else 99,
             "world_validation_sha256": "a" * 64,
             "execution_signatures": [{"epoch": 0, "dispatch": [41, 42], "supplied_initial_routes": [[41], [42]], "floor_cost": 12,
                                       "observed_instance_sha256": "b" * 64}]}
            for size, _, arms in BENCH.CASES for backend in arms]


def observation():
    return {"current_epoch": 0, "epoch_instance": {"is_depot": [True, False], "customer_idx": [0, 5], "request_idx": [0, 41],
        "coords": [[0, 0], [3, 0]], "demands": [0, 1], "capacity": 2, "time_windows": [[0, 100], [0, 100]],
        "service_times": [0, 0], "duration_matrix": [[0, 3], [3, 0]], "must_dispatch": [False, True]}}


def receipt(backend="hgs"):
    return {"epoch": 0, "planning_elapsed_s": .10, "execution_budget_remaining_at_start_s": 2.55,
        "cost": 6, "native_execution_cost": 6, "execution": {"initial_cost": 6, "cost": 6, "selected_original_nodes": [1],
        "route_refiner": {"kind": backend, "profile": BENCH.PROFILE, "supplied_initial_routes": [[1]], "absolute_execution_deadline": 100.}}}


TOOLS = SimpleNamespace(lists_to_np=lambda value: value, validate_static_solution=lambda *args, **kwargs: 6,
                        validate_dynamic_epoch_solution=lambda *args, **kwargs: 6)


class WarmBenchmarkTests(unittest.TestCase):
    def test_fixed_four_outcomes_require_strict_rust_wins_on_both_days(self):
        self.assertEqual([(size, arms) for size, _, arms in BENCH.CASES], [(258, ("rust", "hgs")), (458, ("hgs", "rust"))])
        self.assertEqual(BENCH.decision(rows(), True)[0], "review_only_no_automatic_expansion")
        for index in (0, 3):
            wrong = rows()
            wrong[index]["reported_cost"] = 99
            self.assertEqual(BENCH.decision(wrong, True)[0], "stop_no_both_day_routing_quality_win")

    def test_missing_failed_unexercised_world_or_postflight_cannot_promote(self):
        for field in ("validated", "world_valid", "native_execution_exercised"):
            wrong = rows()
            wrong[0][field] = False
            self.assertEqual(BENCH.decision(wrong, True)[0], "failed_declared_screen_no_expansion")
        for value, passed in ((rows()[:-1], True), (list(reversed(rows())), True), (rows(), False)):
            self.assertEqual(BENCH.decision(value, passed)[0], "failed_declared_screen_no_expansion")
        wrong = rows()
        wrong[0].pop("world_validation_sha256")
        self.assertEqual(BENCH.decision(wrong, True)[0], "failed_declared_screen_no_expansion")

    def test_actual_dispatch_ordered_floor_and_observation_must_match(self):
        for change in ({"dispatch": [41]}, {"supplied_initial_routes": [[42], [41]]},
                       {"observed_instance_sha256": "c" * 64}, {"floor_cost": 13}):
            wrong = rows()
            wrong[0]["execution_signatures"][0].update(change)
            result = BENCH.decision(wrong, True)
            self.assertEqual(result[0], "stop_dispatch_or_floor_divergence")
            self.assertFalse(result[2])

    def test_backend_coverage_floor_cost_and_original_request_mapping_are_bound(self):
        value = receipt()
        proof = BENCH.boundary_signature(observation(), value, [[41]], "hgs", TOOLS)
        self.assertEqual(proof["dispatch"], [41])
        for mutate in (lambda item: item["execution"]["route_refiner"].update(kind="rust"),
                       lambda item: item["execution"]["route_refiner"].update(supplied_initial_routes=[[1, 1]]),
                       lambda item: item["execution"].update(selected_original_nodes=[]),
                       lambda item: item["execution"].update(initial_cost=5),
                       lambda item: item.update(execution_budget_remaining_at_start_s=2.65)):
            wrong = copy.deepcopy(value)
            mutate(wrong)
            with self.assertRaises(ValueError):
                BENCH.boundary_signature(observation(), wrong, [[41]], "hgs", TOOLS)
        with self.assertRaises(ValueError):
            BENCH.boundary_signature(observation(), value, [[42]], "hgs", TOOLS)

    def test_all_submissions_include_flush_and_gnu_resources_are_finite(self):
        values = [{"submission": 0, "strict_limit_s": 3, "within_limit": True, "elapsed_s": 2.9}]
        BENCH.submissions_valid(values, [{"epoch": 0}])
        for change in ({"elapsed_s": 3.000001}, {"elapsed_s": True}, {"within_limit": False}, {"submission": False}):
            with self.assertRaises(ValueError):
                BENCH.submissions_valid([values[0] | change], [{"epoch": 0}])
        with self.assertRaises(ValueError):
            BENCH.submissions_valid([], [{"epoch": 0}])
        self.assertEqual(BENCH.process_usage("20.0,18.0,0.2,1000")["peak_rss_kib"], 1000)
        for text in ("", "20,nan,1,1000", "20,-1,1,1000", "20,1,1,-1", "20,1,1"):
            with self.assertRaises(ValueError):
                BENCH.process_usage(text)

    def test_actual_warm_hint_and_invocation_cannot_be_replaced_by_a_flag(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            native_dir = directory / "execution/native"
            native_dir.mkdir(parents=True)
            obs, value = observation(), receipt("rust")
            original = obs["epoch_instance"]
            original.update(is_depot=[True, False, False], customer_idx=[0, 5, 6], request_idx=[0, 41, 42],
                coords=[[0, 0], [3, 0], [4, 0]], demands=[0, 1, 1], time_windows=[[0, 100]] * 3,
                service_times=[0, 0, 0], duration_matrix=[[0, 3, 4], [3, 0, 1], [4, 1, 0]], must_dispatch=[False, True, True])
            value.update(cost=8, native_execution_cost=8)
            value["execution"].update(initial_cost=8, cost=8, selected_original_nodes=[1, 2])
            value["execution"]["route_refiner"]["supplied_initial_routes"] = [[1, 2]]
            BENCH.save(directory / "execution/original-instance.json", original)
            BENCH.save(native_dir / "original-instance.json", original)
            adapter = BENCH.module("warm_test_native_adapter", Path(__file__).with_name("rust_routes.py"))
            grant = BENCH.math.floor(1000 * (100. - .040 - .150 - 99.5))
            problem, hint = adapter.convert(original, [[1, 2]], 1)
            problem["config"]["time_limit_ms"] = grant
            BENCH.save(native_dir / "problem.json", problem)
            BENCH.save(native_dir / "hint.json", hint)
            native = {"binary_sha256": adapter.BINARY_SHA, "postflight_passed": True, "resource_valid": True,
                "initial_routes": [[1, 2]], "selected_request_ids": [41, 42], "physical_catalogue_ids": [5, 6],
                "command": [str(adapter.BINARY), "improve", "/scratch/native/problem.json", "/scratch/native/hint.json", "/scratch/native/solution.json", *adapter.PROFILE_ARGS],
                "search_budget_ms": grant, "native_pid": 10, "native_pgid": 10, "native_reaped": True, "remaining_owned_processes": [],
                "admission_reserve_s": .040, "native_finalization_reserve_s": .150, "absolute_deadline": 100.,
                "child_cutoff": 100. - .040, "allocation_observed_at": 99.5, "observed_native_return_at": 100.,
                "observed_exit_after_cutoff": True, "cutoff_output_status": "missing",
                "status": "verified_floor_owned_deadline", "cancelled_at_owned_deadline": True, "native_exit_code": -9,
                "floor_retained": True, "routes": [[1, 2]], "cost": 8, "initial_cost": 8}
            value["execution"].update(schema=adapter.SCHEMA, backend="independent_fd17_rust", resource_valid=True,
                elapsed_s=.02, original_instance_sha256=BENCH.sha(directory / "execution/original-instance.json"), native=native)
            self.assertEqual(BENCH.rust_execution(directory, obs, value, [[41, 42]], adapter, TOOLS),
                             {"attempted": 1, "completed": 0, "fallback": 1, "warm_hint_verified": 1})
            for path in (directory / "execution/failure.json", native_dir / "failure.json"):
                BENCH.save(path, {"error": "retained execution failure"})
                with self.assertRaises(ValueError):
                    BENCH.rust_execution(directory, obs, value, [[41, 42]], adapter, TOOLS)
                path.unlink()
            with patch.object(adapter, "MAX_JOBS", 1), self.assertRaises(ValueError):
                BENCH.rust_execution(directory, obs, value, [[41, 42]], adapter, TOOLS)
            zero_grant = copy.deepcopy(value)
            zero_grant["execution"]["native"]["search_budget_ms"] = 0
            no_grant_problem = copy.deepcopy(problem)
            no_grant_problem["config"]["time_limit_ms"] = 0
            BENCH.save(native_dir / "problem.json", no_grant_problem)
            with self.assertRaises(ValueError):
                BENCH.rust_execution(directory, obs, zero_grant, [[41, 42]], adapter, TOOLS)
            no_child = copy.deepcopy(value)
            no_child["execution"].update(skipped=True)
            no_child["execution"]["native"].update(command=None, search_budget_ms=0, native_pid=None,
                native_pgid=None, native_reaped=None, native_exit_code=None, cancelled_at_owned_deadline=False,
                observed_exit_after_cutoff=False, status="verified_floor_no_launch_budget", allocation_observed_at=100.)
            self.assertEqual(BENCH.rust_execution(directory, obs, no_child, [[41, 42]], adapter, TOOLS),
                             {"attempted": 0, "completed": 0, "fallback": 1, "warm_hint_verified": 0})
            for change in ({"status": "verified_floor_small_instance"}, {"allocation_observed_at": 99.5}):
                wrong = copy.deepcopy(no_child)
                wrong["execution"]["native"].update(change)
                with self.assertRaises(ValueError):
                    BENCH.rust_execution(directory, obs, wrong, [[41, 42]], adapter, TOOLS)
            BENCH.save(native_dir / "problem.json", problem)
            for mutate in (lambda item: item["execution"]["native"].update(native_reaped=False),
                           lambda item: item["execution"]["native"].update(native_pid=True),
                           lambda item: item["execution"]["native"].update(selected_request_ids=[42])):
                wrong = copy.deepcopy(value)
                mutate(wrong)
                with self.assertRaises(ValueError):
                    BENCH.rust_execution(directory, obs, wrong, [[41, 42]], adapter, TOOLS)
            for mutate in (lambda item: item["config"].update(seed=2),
                           lambda item: item["config"].update(seed=True),
                           lambda item: item["config"].update(seed=1.0),
                           lambda item: item["vehicles"][0].update(capacity=[3]),
                           lambda item: item["jobs"][0]["activities"][0]["places"][0]["windows"][0].update(end_s=99),
                           lambda item: item["jobs"][0]["activities"][0]["places"][0].update(service_s=1)):
                changed = copy.deepcopy(problem)
                mutate(changed)
                BENCH.save(native_dir / "problem.json", changed)
                with self.assertRaises(ValueError):
                    BENCH.rust_execution(directory, obs, value, [[41, 42]], adapter, TOOLS)
            BENCH.save(native_dir / "problem.json", problem)
            changed = copy.deepcopy(hint)
            changed["status"] = "complete_feasible"
            BENCH.save(native_dir / "hint.json", changed)
            with self.assertRaises(ValueError):
                BENCH.rust_execution(directory, obs, value, [[41, 42]], adapter, TOOLS)
            BENCH.save(native_dir / "hint.json", hint)
            one_original = {key: item if key == "capacity" else [row[:2] for row in item[:2]]
                            if key == "duration_matrix" else item[:2] for key, item in original.items()}
            one_value = copy.deepcopy(value)
            one_value["execution"].update(selected_original_nodes=[1])
            one_value["execution"]["route_refiner"]["supplied_initial_routes"] = [[1]]
            one_value["execution"]["native"].update(initial_routes=[[1]], selected_request_ids=[41],
                physical_catalogue_ids=[5], routes=[[1]])
            BENCH.save(directory / "execution/original-instance.json", one_original)
            BENCH.save(native_dir / "original-instance.json", one_original)
            one_value["execution"]["original_instance_sha256"] = BENCH.sha(directory / "execution/original-instance.json")
            one_problem, one_hint = adapter.convert(one_original, [[1]], 1)
            one_problem["config"]["time_limit_ms"] = grant
            BENCH.save(native_dir / "problem.json", one_problem)
            BENCH.save(native_dir / "hint.json", one_hint)
            with self.assertRaisesRegex(ValueError, "actual Rust invocation"):
                BENCH.rust_execution(directory, {"epoch_instance": one_original}, one_value, [[41]], adapter, TOOLS)
            BENCH.save(directory / "execution/original-instance.json", original)
            BENCH.save(native_dir / "original-instance.json", original)
            BENCH.save(native_dir / "problem.json", problem)
            hint["routes"][0]["stops"][0]["job"] = 1
            BENCH.save(native_dir / "hint.json", hint)
            with self.assertRaises(ValueError):
                BENCH.rust_execution(directory, obs, value, [[41, 42]], adapter, TOOLS)

    def test_source_bound_real_child_readiness_is_required(self):
        value = {"schema": "dynamic-warm-real-child-v1", "passed": True, "binary_sha256": "f" * 64,
            "estimator_binary_sha256": BENCH.ESTIMATOR_SHA, "adapter_source_sha256": "c" * 64,
            "run_controller_source_sha256": "d" * 64, "native_invoked": True, "reaped": True,
            "hint_coverage_verified": True, "native_status": "verified_native_complete"}
        BENCH.readiness(value, "f" * 64, "d" * 64, "c" * 64)
        for change in ({"passed": False}, {"native_invoked": False}, {"reaped": False}, {"hint_coverage_verified": False},
                       {"adapter_source_sha256": "changed"}, {"native_status": "verified_floor_owned_deadline"}):
            with self.assertRaises(ValueError):
                BENCH.readiness(value | change, "f" * 64, "d" * 64, "c" * 64)

    def test_source_or_copy_drift_stops_before_importing_changed_code(self):
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "module.py"
            path.write_text("raise RuntimeError('must not run')")
            with patch.object(BENCH.importlib.util, "spec_from_file_location", side_effect=AssertionError("unexpected import")), \
                 self.assertRaises(ValueError):
                BENCH.module("untrusted", path, "0" * 64)
            pins = {path: BENCH.sha(path)}
            BENCH.unchanged(pins)
            path.write_text("changed")
            with self.assertRaises(ValueError):
                BENCH.unchanged(pins)

    def test_completed_failures_are_retained_but_unknown_owned_work_stops(self):
        def run(size, backend):
            return {"size": size, "backend": backend, "validated": False, "validation_error": "retained invalid output"}
        snapshots = []
        result = BENCH.execute_declared(run, lambda value: snapshots.append(list(value)))
        self.assertEqual(len(result), 4)
        self.assertEqual([len(value) for value in snapshots], [1, 2, 3, 4])
        result = BENCH.execute_declared(lambda size, backend: run(size, backend) | {"cleanup_error": "private group unknown"}, lambda value: None)
        self.assertEqual(len(result), 1)


if __name__ == "__main__":
    unittest.main()
