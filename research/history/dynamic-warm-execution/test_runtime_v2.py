"""Sealed-runtime and per-instance validation contracts; root executes these."""
import copy
import os
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, patch

import runtime_v2 as V
from test_rust_routes import instance, solution

R = V.routes


@unittest.skipUnless(os.name == "posix" and hasattr(os, "memfd_create"), "requires Linux sealed memfd")
class RuntimeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tools, checker = R._checkers()
        cls.checker = staticmethod(checker)

    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.binary = self.root / "fd17"
        self.binary.write_bytes(b"sealed native bytes fixture; never executed")
        self.source = self.root / "fixed-source.rs"
        self.source.write_text("verified source")

    def preparing(self):
        return (patch.object(R, "source_pins", return_value={self.binary: R.sha(self.binary), self.source: R.sha(self.source)}),
                patch.object(R, "_checkers", return_value=(self.tools, self.checker)),
                patch.object(R, "BINARY_SHA", R.sha(self.binary)))

    def runtime(self):
        a, b, c = self.preparing()
        with a, b, c:
            runtime = V.prepare_runtime(self.binary)
        self.addCleanup(V.close_runtime, runtime)
        return runtime

    def test_snapshot_has_exact_bytes_and_irreversible_write_grow_shrink_seals(self):
        runtime = self.runtime()
        proof = V.runtime_identity(runtime)
        self.assertEqual(os.pread(proof["memfd"], 1000, 0), self.binary.read_bytes())
        self.assertEqual(proof["binary_sha256"], R.sha(self.binary))
        self.assertEqual(proof["seals"] & V._required_seals(), V._required_seals())
        for mutate in (lambda: os.write(proof["memfd"], b"x"),
                       lambda: os.ftruncate(proof["memfd"], 0),
                       lambda: os.ftruncate(proof["memfd"], 1000)):
            with self.assertRaises(OSError):
                mutate()
        proof["source_sha256"].clear()
        self.assertTrue(V.runtime_identity(runtime)["source_sha256"])
        sealed_bytes = os.pread(proof["memfd"], 1000, 0)
        self.binary.write_bytes(b"later replacement on disk")
        self.assertEqual(os.pread(proof["memfd"], 1000, 0), sealed_bytes)
        with self.assertRaisesRegex(ValueError, "identity changed"):
            V.verify_runtime(runtime)

    def test_seal_failure_closes_the_created_descriptor(self):
        real_create = os.memfd_create
        created = []
        def create(*args):
            fd = real_create(*args)
            created.append(fd)
            return fd
        real_fcntl = V.fcntl.fcntl
        def fail_seal(fd, operation, *args):
            if operation == V.fcntl.F_ADD_SEALS:
                raise OSError("fixture sealing refusal")
            return real_fcntl(fd, operation, *args)
        a, b, c = self.preparing()
        with a, b, c, patch.object(V.os, "memfd_create", side_effect=create), \
                patch.object(V.fcntl, "fcntl", side_effect=fail_seal):
            with self.assertRaisesRegex(OSError, "sealing refusal"):
                V.prepare_runtime(self.binary)
        self.assertEqual(len(created), 1)
        with self.assertRaises(OSError):
            os.fstat(created[0])

    def test_missing_required_seal_is_not_a_valid_snapshot(self):
        real_fcntl = V.fcntl.fcntl
        def incomplete(fd, operation, *args):
            return 0 if operation == V.fcntl.F_GET_SEALS else real_fcntl(fd, operation, *args)
        a, b, c = self.preparing()
        with a, b, c, patch.object(V.fcntl, "fcntl", side_effect=incomplete):
            with self.assertRaisesRegex(RuntimeError, "required immutable seals"):
                V.prepare_runtime(self.binary)

    def test_foreign_process_and_nonhandle_never_borrow_or_close(self):
        runtime = self.runtime()
        original_pid = os.getpid()
        with patch.object(V.os, "getpid", return_value=original_pid + 1):
            for operation in (V.borrow_runtime, V.verify_runtime, V.close_runtime):
                with self.assertRaises(ValueError):
                    operation(runtime)
        for value in (None, object(), SimpleNamespace(_fd=runtime._fd)):
            with self.assertRaises(ValueError):
                V.borrow_runtime(value)
        self.assertEqual(V.borrow_runtime(runtime)["pass_fds"], (runtime._fd,))

    def test_closed_or_replaced_descriptor_cannot_be_reused(self):
        runtime = self.runtime()
        fd = runtime._fd
        os.close(fd)
        replacement = os.open(self.source, os.O_RDONLY)
        if replacement != fd:
            os.dup2(replacement, fd)
            os.close(replacement)
        try:
            with self.assertRaisesRegex(ValueError, "descriptor identity|immutable seals|not open"):
                V.borrow_runtime(runtime)
            with self.assertRaisesRegex(ValueError, "unrelated descriptor"):
                V.close_runtime(runtime)
            self.assertTrue(os.fstat(fd))
        finally:
            os.close(fd)
        closed = self.runtime()
        V.close_runtime(closed)
        V.close_runtime(closed)
        with self.assertRaisesRegex(ValueError, "closed"):
            V.verify_runtime(closed)

    def test_borrow_does_not_hash_fixed_files_and_final_verification_detects_drift(self):
        runtime = self.runtime()
        self.source.write_text("changed after startup; final proof must fail")
        with patch.object(R, "sha", side_effect=AssertionError("fixed hash on epoch clock")), \
                patch.object(R, "source_pins", side_effect=AssertionError("lazy source proof")), \
                patch.object(R, "_checkers", side_effect=AssertionError("lazy checker import")):
            self.assertEqual(V.borrow_runtime(runtime)["receipt"]["fixed_source_postflight"], "pending")
        with self.assertRaisesRegex(ValueError, "identity changed"):
            V.verify_runtime(runtime)

    def test_rebound_checker_function_or_module_is_rejected(self):
        runtime = self.runtime()
        with patch.object(self.tools, "validate_static_solution", return_value=0):
            with self.assertRaisesRegex(ValueError, "function identity"):
                V.borrow_runtime(runtime)
        with patch.dict(V.sys.modules, {"tools": SimpleNamespace()}):
            with self.assertRaisesRegex(ValueError, "module identity"):
                V.borrow_runtime(runtime)

    def test_reused_runtime_keeps_full_instance_replay_and_no_fixed_hashes(self):
        runtime = self.runtime()
        real_sha = R.sha
        calls = []
        def instance_sha(path):
            if Path(path).name not in {"original-instance.json", "hint.json", "problem.json"}:
                raise AssertionError("a fixed runtime file was hashed per epoch")
            return real_sha(path)
        def complete(command, cutoff, directory, environment, receipt, *, pass_fds):
            calls.append((command, pass_fds))
            self.assertEqual(command[0], f"/proc/self/fd/{runtime._fd}")
            self.assertEqual(pass_fds, (runtime._fd,))
            self.assertEqual(environment["RAYON_NUM_THREADS"], "1")
            receipt.update(native_pid=123, native_pgid=123, native_reaped=True, remaining_owned_processes=[],
                           native_exit_code=0, cancelled_at_owned_deadline=False)
            R.write(directory / "solution.json", solution())
            R.write(directory / "native.stdout", {"statistics": {"supported": True}})
        with patch.object(R, "sha", side_effect=instance_sha), \
                patch.object(R, "source_pins", side_effect=AssertionError("repeated fixed source proof")), \
                patch.object(R, "_checkers", side_effect=AssertionError("repeated checker import")), \
                patch.object(R.os, "sched_getaffinity", return_value={16}), \
                patch.dict(R.os.environ, {}, clear=True), patch.object(R, "_run", side_effect=complete), \
                patch.object(R.time, "monotonic", return_value=100.):
            for ordinal in range(2):
                rows, receipt = R.execute(instance(), [[2, 1]], self.root / f"epoch-{ordinal}", 110., 1, runtime=runtime)
                native = receipt["native"]
                self.assertEqual((rows, receipt["initial_cost"], receipt["cost"]), ([[1, 2]], 31, 15))
                self.assertFalse(native["postflight_passed"])
                self.assertTrue(native["instance_postflight_passed"])
                self.assertEqual(native["fixed_source_postflight"], "pending")
                self.assertEqual(native["runtime"]["runtime_id"], V.runtime_identity(runtime)["runtime_id"])
                self.assertEqual(native["admission_reserve_s"], .040)
                self.assertEqual(native["native_finalization_reserve_s"], .150)
        self.assertEqual(len(calls), 2)
        self.assertTrue(V.verify_runtime(runtime)["full_source_postflight_passed"])

    def test_mutated_instance_file_and_bad_complete_result_still_fail(self):
        runtime = self.runtime()
        for kind in ("input", "output"):
            def corrupt(command, cutoff, directory, environment, receipt, *, pass_fds):
                receipt.update(native_pid=123, native_pgid=123, native_reaped=True, remaining_owned_processes=[],
                               native_exit_code=0, cancelled_at_owned_deadline=False)
                value = copy.deepcopy(solution())
                if kind == "output":
                    value["objective_cost"] = 14
                else:
                    (directory / "problem.json").write_text("modified after launch")
                R.write(directory / "solution.json", value)
                R.write(directory / "native.stdout", {"statistics": {"supported": True}})
            with self.subTest(kind=kind), patch.object(R.os, "sched_getaffinity", return_value={16}), \
                    patch.dict(R.os.environ, {}, clear=True), patch.object(R, "_run", side_effect=corrupt), \
                    patch.object(R.time, "monotonic", return_value=100.):
                with self.assertRaises(ValueError):
                    R.execute(instance(), [[2, 1]], self.root / kind, 110., 1, runtime=runtime)
            self.assertEqual(R.decode(self.root / kind / "native/failure.json")["status"], "failed")

    def test_explicit_handle_cannot_override_binary_or_lazily_initialize(self):
        runtime = self.runtime()
        with patch.object(V, "prepare_runtime") as prepare, patch.object(R, "_run") as launch:
            with self.assertRaisesRegex(ValueError, "override"):
                R.execute(instance(), [[1], [2]], self.root / "override", 110., 1, runtime=runtime, binary=self.binary)
            with patch.object(R.time, "monotonic", return_value=100.), \
                    patch.object(R.os, "sched_getaffinity", return_value={16}):
                with self.assertRaisesRegex(ValueError, "prepared Runtime"):
                    R.execute(instance(), [[1], [2]], self.root / "foreign", 110., 1, runtime=object())
            prepare.assert_not_called()
            launch.assert_not_called()

    def test_insufficient_paid_budget_keeps_exact_floor_without_launch(self):
        runtime = self.runtime()
        with patch.object(R.os, "sched_getaffinity", return_value={16}), \
                patch.dict(R.os.environ, {}, clear=True), patch.object(R, "_run") as launch, \
                patch.object(R.time, "monotonic", return_value=100.):
            rows, receipt = R.execute(instance(), [[2, 1]], self.root / "small-budget", 100.1, 1, runtime=runtime)
        self.assertEqual((rows, receipt["cost"]), ([[2, 1]], 31))
        self.assertEqual(receipt["native"]["status"], "verified_floor_no_launch_budget")
        self.assertEqual(receipt["native"]["search_budget_ms"], 0)
        self.assertIsNone(receipt["native"]["native_pid"])
        self.assertTrue(receipt["native"]["instance_postflight_passed"])
        self.assertFalse(receipt["native"]["postflight_passed"])
        launch.assert_not_called()

    def test_pass_fds_reaches_owned_popen_without_changing_group_lifecycle(self):
        runtime = self.runtime()
        child = Mock(pid=456, returncode=0)
        child.poll.return_value = 0
        child.wait.return_value = 0
        directory = self.root / "child"
        directory.mkdir()
        receipt = {}
        with patch.object(R.subprocess, "Popen", return_value=child) as launch, \
                patch.object(R, "_process_identity", return_value={"start_ticks": 1, "session_id": 456}), \
                patch.object(R, "group_members", return_value=[]):
            R._run([f"/proc/self/fd/{runtime._fd}", "improve"], 1000., directory,
                   {"DYNAMIC_WARM_PROCESS_LOG": str(self.root)}, receipt, pass_fds=(runtime._fd,))
        self.assertEqual(launch.call_args.kwargs["pass_fds"], (runtime._fd,))
        self.assertTrue(launch.call_args.kwargs["start_new_session"])
        self.assertTrue(receipt["native_reaped"])
        self.assertEqual(receipt["remaining_owned_processes"], [])


if __name__ == "__main__":
    unittest.main()
