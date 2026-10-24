"""Known directed cold-route values and isolated process/identity failure tests."""
import copy
from fractions import Fraction
import importlib.util
import json
from pathlib import Path
import signal
import subprocess
import tempfile
import time
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("warm_rust_routes", Path(__file__).with_name("rust_routes.py"))
R = importlib.util.module_from_spec(spec)
spec.loader.exec_module(R)


def instance():
    return {"is_depot": [True, False, False], "customer_idx": [0, 7, 8], "request_idx": [0, 101, 202],
            "coords": [[0, 0], [1, 1], [2, 2]], "demands": [0, 2, 3], "capacity": 6,
            "time_windows": [[3, 100], [8, 80], [12, 90]], "service_times": [0, 2, 1],
            "duration_matrix": [[0, 5, 4], [7, 0, 2], [8, 20, 0]], "must_dispatch": [False, True, False]}


def solution():
    # Independent literal schedule: depart3,5s→1,2sservice,2s→2,1sservice,8s→0.
    visits = []
    for kind, loc, job, arrival, departure, load, distance in [
        ("start", 0, None, 3, 3, 5, 0), ("activity", 1, "request-101", 8, 10, 3, 5),
        ("activity", 2, "request-202", 12, 13, 0, 2), ("end", 0, None, 21, 21, 0, 8)]:
        visits.append({"kind": kind, "location": loc, "job_id": job, "activity_id": "drop" if job else None,
                       "station_id": None, "place_index": 0 if job else None, "arrival_s": arrival,
                       "service_start_s": arrival, "departure_s": departure, "load_after": [load],
                       "fuel_after_l": None, "fuel_added_l": 0, "distance_from_previous_m": distance,
                       "driving_from_previous_s": distance, "closure_wait_from_previous_s": 0})
    return {"schema_version": 1, "status": "complete_feasible", "dispatchable": True, "termination": "experimental_dynamic_memetic",
            "routes": [{"vehicle_id": "depot-vehicle-0", "stops": [{"job": 0, "activity": 0}, {"job": 1, "activity": 0}],
                        "visits": visits, "distance_m": 15, "duration_s": 18, "fuel_used_l": 0, "fuel_added_l": 0, "objective_cost": 15}],
            "unassigned": [], "total_distance_m": 15, "total_duration_s": 18, "total_fuel_used_l": 0, "objective_cost": 15,
            "unassigned_priority": 0, "statistics": {"elapsed_ms": 1, "search_elapsed_ms": 0, "iterations": 0,
                                                    "candidate_evaluations": 0, "workers": 1, "seed": 1}, "data": {}, "warnings": []}


class AdapterTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # These current literal-pinned checkers execute only when root runs QA.
        cls.tools, canonical = R._checkers()
        cls.canonical = staticmethod(canonical)

    def test_original_matrix_and_warm_hint_preserve_order_identity_and_departure_floor(self):
        original, floor = R.normalize(instance(), [[2, 1]])
        p, hint = R.convert(original, floor, 1)
        self.assertEqual(hint["routes"][0]["stops"], [{"job": 1, "activity": 0}, {"job": 0, "activity": 0}])
        self.assertEqual([j["id"] for j in p["jobs"]], ["request-101", "request-202"])
        self.assertEqual(p["vehicles"][0]["shift"], {"start_s": 3, "end_s": 100})
        self.assertEqual(p["travel"]["distances_m"], [[0, 5, 4], [7, 0, 2], [8, 20, 0]])
        self.assertEqual(p["jobs"][1]["activities"][0]["places"][0]["service_s"], 1)
        self.assertFalse(hint["dispatchable"])

    def test_repeated_catalogue_identity_does_not_merge_distinct_requests(self):
        raw = instance()
        raw["customer_idx"][2] = 7
        raw["coords"][2] = raw["coords"][1]
        raw["duration_matrix"] = [[0, 5, 5], [7, 0, 0], [7, 0, 0]]
        p, _ = R.convert(*R.normalize(raw, [[1, 2]]), 1)
        self.assertEqual(len(set(p["locations"])), 3)
        self.assertEqual(len(p["jobs"]), 2)
        self.assertEqual(p["travel"]["durations_s"][1][2], 0)

    def test_refuses_unknown_rich_or_future_fields_and_numeric_coercion(self):
        for field in ("release_times", "conditions", "onboard", "vehicles", "locked_prefix", "gender", "future_requests"):
            raw = instance()
            raw[field] = []
            with self.assertRaises(ValueError):
                R.normalize(raw, [[1], [2]])
        for mutate in (lambda x: x["demands"].__setitem__(1, True),
                       lambda x: x["duration_matrix"][1].__setitem__(2, 2.0),
                       lambda x: x["service_times"].__setitem__(0, 1),
                       lambda x: x["request_idx"].__setitem__(1, 0),
                       lambda x: x["time_windows"][1].__setitem__(1, 7)):
            raw = instance()
            mutate(raw)
            with self.assertRaises(ValueError):
                R.normalize(raw, [[1], [2]])
        for floor in (None, [[1], [1]], [[True], [2]], [[0, 1, 2]], [[1], []]):
            with self.assertRaises(ValueError):
                R.normalize(instance(), floor)

    def test_exact_independent_original_and_canonical_known_schedule(self):
        original, floor = R.normalize(instance(), [[1], [2]])
        p, _ = R.convert(original, floor, 1)
        rows, cost, check = R.admit(original, p, solution(), self.tools, self.canonical)
        self.assertEqual((rows, cost), ([[1, 2]], 15))
        self.assertEqual(check["served_jobs"], 2)
        self.assertEqual(int(self.tools.validate_static_solution(self.tools.lists_to_np(original), floor)), 24)

    def test_bad_complete_outputs_cannot_become_verified_floors(self):
        original, floor = R.normalize(instance(), [[1], [2]])
        p, _ = R.convert(original, floor, 1)
        for mutate in (lambda s: s["routes"][0]["stops"][0].__setitem__("job", False),
                       lambda s: s.__setitem__("objective_cost", 14),
                       lambda s: s["routes"][0]["visits"][1].__setitem__("departure_s", True),
                       lambda s: s["routes"][0]["visits"][2].__setitem__("service_start_s", 91),
                       lambda s: s["statistics"].__setitem__("seed", 2),
                       lambda s: s["routes"][0]["stops"].pop()):
            s = solution()
            mutate(s)
            with self.assertRaises((ValueError, AssertionError)):
                R.admit(original, p, s, self.tools, self.canonical)

    def _run_adapter(self, mode="complete", *, public=False, raw=None, floor=None, budget=10):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name)
        binary = root / "fd17"
        binary.write_bytes(b"unit fixture; never executed")
        directory = root / "execution"
        clock = [100.]
        if not public:
            directory.mkdir()
        def fake_run(command, cutoff, work, env, receipt):
            self.assertEqual(command[1], "improve")
            self.assertEqual(command[-10:], R.PROFILE_ARGS)
            self.assertEqual(env["RAYON_NUM_THREADS"], "1")
            receipt.update(native_pid=123, native_pgid=123, native_reaped=True, remaining_owned_processes=[],
                           native_exit_code=0, cancelled_at_owned_deadline=mode.startswith("cancel"))
            if mode == "nonzero":
                receipt["native_exit_code"] = 3
                return
            if mode in ("cancel", "cancel_empty", "cancel_whitespace"):
                receipt["native_exit_code"] = -signal.SIGKILL
                (work / "solution.json").write_text('{"schema_version":1,' if mode == "cancel" else " \n\t" if mode == "cancel_whitespace" else "")
                return
            if mode == "malformed":
                (work / "solution.json").write_text("garbage")
            elif mode == "cancel_empty_extra":
                (work / "solution.json").write_text("{}garbage")
            else:
                value = solution()
                if mode == "cancel_bad":
                    value["objective_cost"] = 14
                R.write(work / "solution.json", value)
                if mode == "cancel_extra":
                    with (work / "solution.json").open("a") as stream:
                        stream.write("garbage")
            R.write(work / "native.stdout", {"statistics": {"supported": mode != "unsupported"}})
            if mode == "drift":
                (work / "problem.json").write_text("changed native input")
            if mode == "late":
                clock[0] = cutoff + .001
        patches = (patch.object(R, "source_pins", return_value={binary: R.sha(binary)}),
                   patch.object(R, "_checkers", return_value=(self.tools, self.canonical)),
                   patch.object(R.os, "sched_getaffinity", return_value={16}, create=True),
                   patch.dict(R.os.environ, {}, clear=True), patch.object(R, "_run", side_effect=fake_run),
                   patch.object(R.time, "monotonic", side_effect=lambda: clock[0]))
        with patches[0], patches[1], patches[2], patches[3], patches[4], patches[5]:
            callback = R.execute if public else R.native_routes
            if public:
                answer = callback(raw or instance(), floor or [[1], [2]], directory, time.monotonic() + budget, 1, binary=binary)
            else:
                answer = callback(raw or instance(), time.monotonic() + budget, directory, 1,
                                  initial_solution=floor or [[1], [2]], binary=binary)
        return directory, answer

    def test_complete_warm_invocation_and_original_mapping(self):
        directory, (rows, receipt) = self._run_adapter(public=True)
        self.assertEqual(rows, [[1, 2]])
        self.assertEqual((receipt["initial_cost"], receipt["cost"], receipt["selected_original_nodes"]), (24, 15, [1, 2]))
        self.assertTrue(receipt["native"]["postflight_passed"])
        self.assertFalse(receipt["native"]["floor_retained"])
        mapping = R.decode(directory / "selected-mapping.json")
        self.assertEqual(mapping[2], {"local_node": 2, "epoch_node": 2, "request_id": 202, "catalogue_id": 8})
        self.assertEqual(R.decode(directory / "native/hint.json")["routes"][1]["stops"], [{"job": 1, "activity": 0}])

    def test_subset_keeps_epoch_request_and_catalogue_maps_separate(self):
        raw = instance()
        raw.update(is_depot=[True, False, False, False], customer_idx=[0, 7, 99, 8], request_idx=[0, 101, 150, 202],
                   coords=[[0, 0], [1, 1], [9, 9], [2, 2]], demands=[0, 2, 1, 3], service_times=[0, 2, 0, 1],
                   time_windows=[[3, 100], [8, 80], [0, 90], [12, 90]], must_dispatch=[False, True, False, False],
                   duration_matrix=[[0, 5, 9, 4], [7, 0, 9, 2], [9, 9, 0, 9], [8, 20, 9, 0]])
        _, (rows, receipt) = self._run_adapter(public=True, raw=raw, floor=[[1], [3]])
        self.assertEqual(rows, [[1, 3]])
        self.assertEqual(receipt["selected_original_nodes"], [1, 3])
        self.assertEqual(receipt["native"]["selected_request_ids"], [101, 202])

    def test_owned_deadline_keeps_supplied_floor_and_retains_partial_bytes(self):
        directory, (snapshots, receipt) = self._run_adapter("cancel")
        self.assertEqual(snapshots, [[[1], [2]]])
        self.assertEqual(receipt["status"], "verified_floor_owned_deadline")
        self.assertTrue(receipt["partial_output_retained_only"])
        self.assertEqual((directory / "solution.json").read_text(), '{"schema_version":1,')
        self.assertEqual(receipt["cutoff_output_status"], "unfinished_prefix")
        directory, (snapshots, receipt) = self._run_adapter("cancel_empty")
        self.assertEqual(snapshots, [[[1], [2]]])
        self.assertEqual(receipt["cutoff_output_status"], "empty")
        self.assertEqual((directory / "solution.json").read_bytes(), b"")
        _, (snapshots, receipt) = self._run_adapter("cancel_whitespace")
        self.assertEqual(snapshots, [[[1], [2]]])
        self.assertEqual(receipt["cutoff_output_status"], "empty")

    def test_normal_zero_exit_observed_after_cutoff_validates_but_cannot_select(self):
        _, (snapshots, receipt) = self._run_adapter("late")
        self.assertEqual(snapshots, [[[1], [2]]])
        self.assertEqual((receipt["cost"], receipt["candidate_cost"]), (24, 15))
        self.assertEqual(receipt["status"], "observed_late_complete_floor")
        self.assertTrue(receipt["observed_exit_after_cutoff"])
        self.assertFalse(receipt["cancelled_at_owned_deadline"])
        self.assertEqual(receipt["native_exit_code"], 0)
        self.assertTrue(receipt["canonical_replay"]["valid"])
        self.assertTrue(receipt["resource_valid"])

    def test_paid_native_finalization_and_admission_reserves_reduce_search_grant(self):
        directory, (_, receipt) = self._run_adapter()
        # Fixed observation100, deadline110: 40ms admission +150ms native
        # publication leave9.810s for the unchanged native configured timer.
        exact_ms = int((Fraction(110) - Fraction(40, 1000) - Fraction(150, 1000) - Fraction(100)) * 1000)
        self.assertEqual(exact_ms, 9810)
        self.assertGreaterEqual(receipt["search_budget_ms"], exact_ms - 1)
        self.assertLessEqual(receipt["search_budget_ms"], exact_ms)
        self.assertEqual(receipt["child_cutoff"], 109.96)
        self.assertEqual(receipt["allocation_observed_at"], 100.)
        self.assertEqual(receipt["native_finalization_reserve_s"], .150)
        self.assertEqual(receipt["admission_reserve_s"], .040)
        self.assertEqual(R.decode(directory / "problem.json")["config"]["time_limit_ms"], receipt["search_budget_ms"])
        _, (snapshots, short) = self._run_adapter(budget=.1)
        self.assertEqual(snapshots, [[[1], [2]]])
        self.assertEqual(short["status"], "verified_floor_no_launch_budget")
        self.assertIsNone(short["native_pid"])
        self.assertEqual(short["search_budget_ms"], 0)

    def test_nonzero_malformed_complete_bad_late_unsupported_and_drift_raise(self):
        for mode in ("nonzero", "malformed", "cancel_bad", "cancel_extra", "cancel_empty_extra", "unsupported", "drift"):
            with self.subTest(mode=mode), self.assertRaises((RuntimeError, ValueError)):
                self._run_adapter(mode)

    def test_real_frozen_source_and_binary_identity_are_read_only(self):
        identity = R.native_identity()
        self.assertEqual(identity["binary_sha256"], R.BINARY_SHA)
        self.assertEqual((identity["ordinary_source_files"], identity["compiled_rust_sources"]), (28, 24))
        self.assertFalse(identity["original_cargo_argv_retained"])

    def test_compiler_paths_are_normalized_to_exact_package_source_root(self):
        prefix = R.RECORDED_LAB_PREFIX
        package = "results/competition-round5/dynamic-empty-pair-ordinary01/source/"
        self.assertEqual(R._record_relative(prefix + package + "engines/routeforge-v3/src/model.rs"),
                         "engines/routeforge-v3/src/model.rs")
        for name in (prefix + "engines/routeforge-v3/src/model.rs",
                     prefix + package + "../../elsewhere.rs", "/foreign/model.rs"):
            with self.assertRaises(ValueError):
                R._record_relative(name)

    def test_full_source_fixture_rejects_wrong_compiler_digest_and_source_body(self):
        # A fake build receipt tests path/digest admission without executing code.
        with tempfile.TemporaryDirectory() as temporary:
            lab = Path(temporary)
            package = lab / "results/competition-round5/dynamic-empty-pair-ordinary01"
            names = ["engines/routeforge-v3/" + suffix for suffix in (
                "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "examples/stall_nomination_memetic.rs",
                "src/dynamic_empty_pair_v1_tests.rs", *(f"src/unit{i}.rs" for i in range(23)))]
            inventory = {}
            for name in names:
                path = package / "source" / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("fixture source " + name)
                inventory[name] = R.sha(path)
            binary = package / "target/release/examples/stall_nomination_memetic"
            binary.parent.mkdir(parents=True)
            binary.write_bytes(b"nonexecuted binary fixture")
            digest = R.sha(binary)
            prefix = R.RECORDED_LAB_PREFIX
            relative = (package / "source").relative_to(lab).as_posix() + "/"
            flat = {prefix + relative + name: value for name, value in inventory.items()
                    if name.endswith(".rs") and not name.endswith("/dynamic_empty_pair_v1_tests.rs")}
            binding = {"binary_sha256": digest, "actual_source_sha256": {"flat": flat}}
            for name, value in (("BUILD-BINDING.json", binding), ("DECLARATION.json", {"applied_source_inventory": inventory}),
                                ("RECEIPT.json", {"status": "passed", "all_attempted_children_reaped_and_groups_empty": True})):
                R.write(package / name, value)
            records = {name: R.sha(package / name) for name in R.RECORD_PINS}
            with patch.object(R, "LAB", lab), patch.object(R, "PACKAGE", package), \
                 patch.object(R, "BINARY_SHA", digest), patch.object(R, "RECORD_PINS", records), patch.object(R, "CHECKER_PINS", {}):
                pins = R.source_pins(binary)
                self.assertEqual(len(inventory), 28)
                self.assertEqual(len(flat), 24)
                self.assertIn(package / "source" / names[-1], pins)
                wrong = copy.deepcopy(binding)
                wrong["actual_source_sha256"]["flat"][next(iter(flat))] = "0" * 64
                (package / "BUILD-BINDING.json").write_text(json.dumps(wrong))
                records["BUILD-BINDING.json"] = R.sha(package / "BUILD-BINDING.json")
                with self.assertRaises(ValueError):
                    R.source_pins(binary)
                (package / "BUILD-BINDING.json").write_text(json.dumps(binding))
                records["BUILD-BINDING.json"] = R.sha(package / "BUILD-BINDING.json")
                (package / "source" / names[-1]).write_text("unrecorded source body")
                with self.assertRaises(ValueError):
                    R.source_pins(binary)

    def test_duplicate_json_and_nonfinite_are_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "response"
            for text in ('{"x":1,"x":2}', '{"cost":NaN}'):
                path.write_text(text)
                with self.assertRaises(ValueError):
                    R.decode(path)

    def test_selected_256_guard_does_not_truncate_a_larger_observation(self):
        n = 257
        raw = {"is_depot": [True] + [False] * n, "customer_idx": list(range(n + 1)),
               "request_idx": [j * 10 for j in range(n + 1)], "coords": [[j, 0] for j in range(n + 1)],
               "demands": [0] + [1] * n, "capacity": n, "time_windows": [[0, 10000]] * (n + 1),
               "service_times": [0] * (n + 1), "duration_matrix": [[int(i != j) for j in range(n + 1)] for i in range(n + 1)],
               "must_dispatch": [False] * (n + 1)}
        with self.assertRaises(ValueError):
            R.normalize(raw, [[j] for j in range(1, n + 1)])
        with tempfile.TemporaryDirectory() as temporary:
            def local(filtered, deadline, directory, seed, initial_solution, binary):
                self.assertEqual(filtered["request_idx"], [0, 10, 2570])
                self.assertEqual(initial_solution, [[1], [2]])
                return [initial_solution], {"skipped": True, "initial_cost": 4, "cost": 4}
            with patch.object(R, "native_routes", side_effect=local):
                rows, receipt = R.execute(raw, [[1], [257]], Path(temporary) / "execution", time.monotonic() + 10, 1)
            self.assertEqual((rows, receipt["selected_original_nodes"]), ([[1], [257]], [1, 257]))

    def test_cutoff_kills_reaps_and_proves_group_absent(self):
        class Child:
            pid = 456
            returncode = None
            calls = 0
            def wait(self, timeout=None):
                self.calls += 1
                if self.calls == 1:
                    raise subprocess.TimeoutExpired("fixture", timeout)
                self.returncode = -signal.SIGKILL
                return self.returncode
            def poll(self):
                return self.returncode
        child = Child()
        receipt = {"cancelled_at_owned_deadline": False}
        with tempfile.TemporaryDirectory() as temporary, patch.object(R.subprocess, "Popen", return_value=child) as launch, \
             patch.object(R.os, "killpg", create=True) as kill, patch.object(R, "group_members", return_value=[]), \
             patch.object(R, "_process_identity", return_value={"start_ticks": 123, "session_id": 456}), \
             patch.object(R.os, "getpgrp", return_value=789, create=True):
            R._run(["fixture"], time.monotonic(), Path(temporary), {"DYNAMIC_WARM_PROCESS_LOG": temporary}, receipt)
            self.assertTrue(launch.call_args.kwargs["start_new_session"])
            kill.assert_called_once_with(456, signal.SIGKILL)
            self.assertEqual(child.calls, 2)
            self.assertTrue(receipt["native_reaped"])
            self.assertTrue(receipt["cancelled_at_owned_deadline"])
            self.assertTrue(Path(receipt["persistent_process_marker"]).is_file())

    def test_missing_persistent_ownership_ledger_refuses_before_launch(self):
        with tempfile.TemporaryDirectory() as temporary, patch.object(R.subprocess, "Popen") as launch:
            with self.assertRaises(ValueError):
                R._run(["fixture"], time.monotonic(), Path(temporary), {}, {})
            launch.assert_not_called()


if __name__ == "__main__":
    unittest.main()
