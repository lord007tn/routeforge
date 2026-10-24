"""Explicit startup proof and sealed fd17 bytes for warm execution.

Source files are hashed at preparation and final verification, not per epoch.
Only the native artifact bytes are kernel-sealed. Loaded Python objects are
bound for this process; this is not a claim that the Python heap is immutable.
"""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import sys
import time

try:
    import fcntl
except ImportError:
    fcntl = None

import rust_routes as routes

SCHEMA = "warm-execution-runtime-v2"
_TOKEN = object()
_OWN_FILES = ("runtime_v2.py", "test_runtime_v2.py", "runtime-v2-protocol.md")


class Runtime:
    """Process-owned lifetime of the sealed executable and checked functions."""

    __slots__ = ("_pid", "_fd", "_stat", "_pins", "_tools", "_rich_check",
                 "_modules", "_bindings", "_identity", "_closed")

    def __init__(self, token, fd, pins, tools, rich_check, identity):
        if token is not _TOKEN:
            raise ValueError("runtime handles must be created by prepare_runtime")
        self._pid = os.getpid()
        self._fd = fd
        stat = os.fstat(fd)
        self._stat = (stat.st_dev, stat.st_ino, stat.st_size)
        self._pins = tuple(pins.items())
        self._tools = tools
        self._rich_check = rich_check
        self._modules = tuple((name, sys.modules[name]) for name in routes.CHECKER_PINS)
        rich_module = sys.modules["rich_check"]
        self._bindings = ((tools, "lists_to_np", tools.lists_to_np),
                          (tools, "validate_static_solution", tools.validate_static_solution),
                          (rich_module, "check", rich_check),
                          (rich_module, "independent_check", rich_module.independent_check))
        self._identity = identity
        self._closed = False


def _required_seals():
    if (fcntl is None or os.name != "posix" or not hasattr(os, "memfd_create")
            or not Path("/proc/self/fd").is_dir()):
        raise RuntimeError("Linux executable sealed memfd support is required")
    return (fcntl.F_SEAL_WRITE | fcntl.F_SEAL_GROW | fcntl.F_SEAL_SHRINK | fcntl.F_SEAL_SEAL)


def _live(runtime):
    if type(runtime) is not Runtime:
        raise ValueError("an explicit prepared Runtime handle is required")
    if runtime._pid != os.getpid():
        raise ValueError("runtime belongs to another process")
    if runtime._closed:
        raise ValueError("runtime is closed")
    required = _required_seals()
    try:
        stat = os.fstat(runtime._fd)
        seals = fcntl.fcntl(runtime._fd, fcntl.F_GET_SEALS)
    except OSError as error:
        raise ValueError("runtime executable descriptor is not open") from error
    if ((stat.st_dev, stat.st_ino, stat.st_size) != runtime._stat or seals & required != required):
        raise ValueError("runtime descriptor identity or immutable seals changed")
    if any(sys.modules.get(name) is not module for name, module in runtime._modules):
        raise ValueError("loaded checker module identity changed")
    if any(getattr(module, name, None) is not function for module, name, function in runtime._bindings):
        raise ValueError("bound checker function identity changed")
    return seals


def prepare_runtime(binary=None):
    """Run once before observations, identically for both execution backends."""
    started = time.monotonic()
    required = _required_seals()
    executable = Path(binary) if binary is not None else routes.BINARY
    pins = routes.source_pins(executable)
    tools, rich_check = routes._checkers()
    for name in _OWN_FILES:
        path = Path(__file__).with_name(name)
        pins[path] = routes.sha(path)
    routes._unchanged(pins)
    raw = executable.read_bytes()
    if hashlib.sha256(raw).hexdigest() != routes.BINARY_SHA:
        raise ValueError("native bytes changed before sealed snapshot creation")
    fd = os.memfd_create("warm-fd17", os.MFD_CLOEXEC | os.MFD_ALLOW_SEALING)
    try:
        view = memoryview(raw)
        while view:
            written = os.write(fd, view)
            if written <= 0:
                raise OSError("sealed executable snapshot write made no progress")
            view = view[written:]
        os.fchmod(fd, 0o500)
        fcntl.fcntl(fd, fcntl.F_ADD_SEALS, required)
        seals = fcntl.fcntl(fd, fcntl.F_GET_SEALS)
        if seals & required != required:
            raise RuntimeError("native snapshot did not acquire all required immutable seals")
        digest = hashlib.sha256()
        offset = 0
        while chunk := os.pread(fd, 1 << 20, offset):
            digest.update(chunk)
            offset += len(chunk)
        if offset != len(raw) or digest.hexdigest() != routes.BINARY_SHA:
            raise ValueError("sealed native snapshot differs from the pinned executable")
        routes._unchanged(pins)
        content = {"schema": SCHEMA, "binary_sha256": routes.BINARY_SHA,
                   "source_sha256": {str(path): value for path, value in pins.items()}}
        runtime_id = hashlib.sha256(json.dumps(content, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
        identity = dict(content, runtime_id=runtime_id, binary_original_path=str(executable),
                        creator_pid=os.getpid(), executable=f"/proc/self/fd/{fd}", memfd=fd,
                        required_seals=required, seals=seals,
                        source_validation="startup_full_sha256_loaded_checkers_final_full_sha256_required",
                        prepared_elapsed_s=time.monotonic() - started)
        runtime = Runtime(_TOKEN, fd, pins, tools, rich_check, identity)
        _live(runtime)
        return runtime
    except BaseException:
        os.close(fd)
        raise


def runtime_identity(runtime):
    """Return a detached startup record for the external immutable plan."""
    _live(runtime)
    return json.loads(json.dumps(runtime._identity))


def borrow_runtime(runtime):
    """Check only process, loaded objects and sealed-FD identity on the epoch clock."""
    seals = _live(runtime)
    identity = runtime._identity
    receipt = {key: identity[key] for key in ("schema", "runtime_id", "binary_sha256", "creator_pid",
                                            "binary_original_path", "executable", "memfd", "required_seals")}
    receipt.update(seals=seals, source_validation=identity["source_validation"],
                   fixed_source_postflight="pending")
    return {"executable": identity["executable"], "tools": runtime._tools,
            "rich_check": runtime._rich_check, "pass_fds": (runtime._fd,), "receipt": receipt}


def verify_runtime(runtime):
    """Full fixed-file postflight, required before accepting the complete world."""
    started = time.monotonic()
    _live(runtime)
    routes._unchanged(dict(runtime._pins))
    return {"schema": SCHEMA, "runtime_id": runtime._identity["runtime_id"],
            "full_source_postflight_passed": True, "checked_files": len(runtime._pins),
            "elapsed_s": time.monotonic() - started}


def close_runtime(runtime):
    """Close once in the owning process, including final-verification failures."""
    if type(runtime) is not Runtime or runtime._pid != os.getpid():
        raise ValueError("only the owning process may close a Runtime handle")
    if not runtime._closed:
        try:
            stat = os.fstat(runtime._fd)
        except OSError:
            runtime._closed = True
            return
        if (stat.st_dev, stat.st_ino, stat.st_size) != runtime._stat:
            runtime._closed = True
            raise ValueError("runtime descriptor was replaced; unrelated descriptor was not closed")
        os.close(runtime._fd)
        runtime._closed = True
