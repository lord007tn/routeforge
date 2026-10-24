#!/usr/bin/env python3
"""Bounded activity-stop ladder using the existing mixed generator/frozen runner.

plan is a dry run; generate never invokes native code. run is Linux-only and is
reserved for the parent's exclusive native slot. No build, network or provider.
"""
from __future__ import annotations

import argparse
from contextlib import contextmanager
from datetime import datetime, timezone
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import time

LAB = Path(__file__).resolve().parents[1]
SCENARIOS = LAB / "research/fleet-quality-2026-10-19/scenarios"
SIZES = (1000, 5000, 10000, 25000, 50000, 100000, 250000, 500000, 1000000)
STRATA = ("synthetic-rich", "loggi-rich")
CLEANUP_SETTLEMENT_S = 5.0
FIXTURE_FILES = ("problem.json", "seed-order.json", "calibration.json", "initial-cold/request.json")
DEFAULT_BINARY = LAB / "work/fleet-coverage/bin-13h/frozen-request-benchmark"
DEFAULT_SOURCE = LAB / "work/fleet-coverage/candidate-13h-source"
UNTESTED = [
    "business portfolio/profit/cost policies and reward/settlement",
    "thermal telemetry, selectable setpoints, independent compartments, cleaning",
    "arbitrary truck groups/convoys and branching/storage/passenger transfers",
    "statutory driving/rest, qualifications and replacement-driver transport",
    "live provider/device acquisition, freshness, map matching and unique-node ingestion",
    "future equipment/capacity schedules, emergency recovery and durable host publication",
]


def module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


# materialize imports generate by its established local module name.
sys.path.insert(0, str(SCENARIOS))
import generate as mixed  # noqa: E402
import materialize as live  # noqa: E402

frozen = module("scale_frozen", LAB / "research/fleet-quality-2026-10-19/benchmark/freeze_requests.py")
quality = module("scale_quality", LAB / "tools/fleet/run-fleet-quality.py")


def sha(path: Path) -> str:
    with path.open("rb") as stream:
        digest = hashlib.sha256()
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def write(path: Path, value: object) -> None:
    with path.open("w", encoding="utf-8", newline="\n") as stream:
        json.dump(value, stream, separators=(",", ":"), allow_nan=False)
        stream.write("\n")


def load(path: Path):
    with path.open(encoding="utf-8") as stream:
        return json.load(stream)


def source_files() -> list[Path]:
    return [Path(__file__), SCENARIOS / "generate.py", SCENARIOS / "materialize.py",
            SCENARIOS / "inventory.py", LAB / "benchmarks/public_formats.py",
            LAB / "research/fleet-quality-2026-10-19/benchmark/freeze_requests.py",
            LAB / "tools/fleet/run-fleet-quality.py",
            LAB / "tools/test_fleet_scale_ladder.py",
            LAB / "research/fleet-scale-2026-10-21/PLAN.md",
            LAB / "research/fleet-scale-2026-10-21/MATHEMATICS.md",
            LAB / "research/fleet-coverage-2026-10-21/CONSTRAINT-CONTRACT.md",
            LAB / "research/fleet-business-2026-10-19/GOAL.md"]


def synthetic_base() -> dict:
    # Fixed 8x8 fictional lattice; never an activity-sized dense matrix.
    points = [(i % 8, i // 8) for i in range(64)]
    distances = [[100.0 * (abs(x - u) + abs(y - v)) for u, v in points] for x, y in points]
    return {"locations": [f"SYNTHETIC-grid-{i}" for i in range(64)],
            "travel": {"kind": "matrix", "distances_m": distances,
                       "durations_s": [[d / mixed.SPEED for d in row] for row in distances]},
            "provenance": {"matrix_source": "SYNTHETIC fixed 64-location 100m Manhattan lattice; no road data/provider"}}


def accounting(problem: dict, completed: list[dict] = ()) -> dict:
    done = {(r["job_id"], r["activity_id"]) for r in completed}
    jobs = problem["jobs"]
    required_ids = set(problem["required_job_ids"])
    residual = [j for j in jobs if any((j["id"], a["id"]) not in done for a in j["activities"])]
    used = {p["location"] for j in jobs for a in j["activities"] for p in a["places"]}
    return {"canonical_jobs": len(jobs), "canonical_activities": sum(len(j["activities"]) for j in jobs),
            "vehicles": len(problem["vehicles"]), "oracle_locations": len(problem["locations"]),
            "distinct_customer_locations": len(used), "event_stream_records": 0,
            "completed_activity_records": len(completed), "residual_jobs": len(residual),
            "residual_required_jobs": sum(j["id"] in required_ids for j in residual),
            "residual_activities": sum((j["id"], a["id"]) not in done for j in jobs for a in j["activities"])}


def generate(stops: int, stratum: str, output: Path) -> dict:
    if type(stops) is not int or stops < 200 or stops > SIZES[-1] or stops % 2:
        raise ValueError("even activity-stop count in [200,1000000] required")
    if stratum not in STRATA:
        raise ValueError("unknown stratum")
    if output.exists():
        raise ValueError("refusing to overwrite fixture")
    sources = {str(p.relative_to(LAB)): sha(p) for p in source_files()}
    originals = {}
    if stratum == "synthetic-rich":
        base, order = synthetic_base(), list(range(1, 64))
    else:
        path = LAB / "datasets/originals/public/loggi/Loggi-n1001-k31.vrp"
        base, order = mixed.loggi(path), mixed.reference(path.with_suffix(".sol"))
        originals = {str(p.relative_to(LAB)): sha(p) for p in (path, path.with_suffix(".sol"))}
    # Same canonical profile and finite horizons. Failure never disables fuel or
    # relaxes constraints. A changed fleet/oracle requires a new named experiment.
    problem, seed, calibration = mixed.assemble(base, order, stops, max(18, math.ceil(stops * .03)), True)
    if stratum == "synthetic-rich":
        problem["provenance"]["matrix_source"] = (
            base["provenance"]["matrix_source"] + "; metres; synthetic durations at12mps and synthetic operations")
        seed["kind"] = "constructed_synthetic_grid_order"
        seed["labels"]["oracle_locations"] = seed["labels"].pop("road_nodes")
        calibration["calculation"] = "synthetic lattice metres /12mps and synthetic traffic/rain; not native feasibility proof"
    counts = accounting(problem)
    if counts["canonical_activities"] != stops or sum(len(r["stops"]) for r in seed["routes"]) != stops:
        raise ValueError("canonical activity accounting mismatch")
    if any("allowed_vehicle_ids" in j or j.get("forbidden_vehicle_ids") for j in problem["jobs"]):
        raise ValueError("unexpected fixed future owner")
    output.mkdir(parents=True, exist_ok=False)
    for name, value in (("problem.json", problem), ("seed-order.json", seed), ("calibration.json", calibration)):
        write(output / name, value)
    initial = output / "initial-cold"
    initial.mkdir()
    initial_drivers = {a["vehicle_id"]: a["initial_driver_id"] for a in problem["driver_policy"]["assignments"]}
    # Fictional initial planning assumptions, not inferred execution or a witness.
    initial_states = [{"vehicle_id": v["id"], "current_driver_id": initial_drivers[v["id"]],
                       "location": v["start"], "available_from_s": max(0, v["shift"]["start_s"]),
                       "fuel_l": v.get("fuel", {}).get("initial_l"), "distance_consumed_m": 0,
                       "stops_consumed": 0, "route_started_at_s": None, "visited_locations": [],
                       "onboard": [], "available": True} for v in problem["vehicles"]]
    write(initial / "request.json", {"schema_version": 1, "revision": 1, "previous_revision": None,
          "now_s": 0, "problem": problem, "previous_solution": None, "vehicle_states": initial_states,
          "completed": [], "completed_driver_handovers": [], "committed_prefixes": []})
    manifest = {"schema_version": 1, "stratum": stratum, "target_residual_activity_stops": stops,
                "counts": counts, "fuel_requested": True, "native_feasibility": "not_run",
                "optimization": "not_run", "synthetic_operations": True,
                "road_distances": stratum == "loggi-rich", "provenance": problem["provenance"],
                "inventory": calibration["inventory"], "unmeasured_or_unsupported": UNTESTED,
                "source_sha256": sources, "original_sha256": originals,
                "initial_request": frozen.inspect(initial)[0],
                "initial_cold_scope": "unchanged full problem; declared synthetic initial states at vehicle starts, initial fuel/drivers and zero history/load; no hint/live updates; feasibility unknown until replay",
                "files": {n: sha(output / n) for n in FIXTURE_FILES}}
    write(output / "manifest.json", manifest)
    return manifest


def preflight_fixture(fixture: Path, reference: dict) -> None:
    if sha(fixture / "manifest.json") != reference["manifest_sha256"]:
        raise ValueError("original fixture manifest changed")
    files = reference["manifest"]["files"]
    if set(files) != set(FIXTURE_FILES):
        raise ValueError("original fixture file inventory mismatch")
    for name, digest in files.items():
        if sha(fixture / name) != digest:
            raise ValueError(f"original fixture file changed: {name}")


def freeze_fixture(fixture: Path) -> dict:
    reference = {"manifest_sha256": sha(fixture / "manifest.json"),
                 "manifest": load(fixture / "manifest.json")}
    preflight_fixture(fixture, reference)
    return reference


def materialize(fixture: Path, witness: Path, output: Path) -> dict:
    original = freeze_fixture(fixture)
    live.materialize(fixture, witness, output)
    preflight_fixture(fixture, original)
    warm, world = frozen.inspect(output / "positive-warm")
    cold, cold_world = frozen.inspect(output / "positive-cold")
    if world != cold_world or not warm["hint_present"] or cold["hint_present"]:
        raise ValueError("matched world/hint contract violated")
    request = load(output / "positive-cold/request.json")
    counts = accounting(request["problem"], request["completed"])
    expected = original["manifest"]["target_residual_activity_stops"]
    if counts["residual_activities"] != expected:
        raise ValueError("live add/completion accounting changed the ladder size")
    manifest = {"schema_version": 1, "backend_budget_ms": 20000, "full_budget_ms": 30000,
                "workers": 1, "matched_warm_cold_pairs": 1, "requests": [warm, cold],
                "counts": counts, "synthetic_update_operations": 6,
                "update_operations": ["new_job", "stop_redirect", "capacity_change", "traffic", "weather", "closure"],
                "completed_handover_records": len(request["completed_driver_handovers"]),
                "accepted_prefix_activities": sum(len(r["activities"]) for r in request["committed_prefixes"]),
                "onboard_job_records": sum(len(r["onboard"]) for r in request["vehicle_states"]),
                "native_replan_replay": "not_run"}
    write(output / "input-index.json", manifest)
    return manifest


def command_manifest(root: Path, binary: Path, sizes: list[int], strata: list[str]) -> dict:
    if not sizes or len(set(sizes)) != len(sizes) or any(n not in SIZES for n in sizes):
        raise ValueError("select distinct registered ladder sizes")
    if not strata or len(set(strata)) != len(strata) or any(s not in STRATA for s in strata):
        raise ValueError("select distinct registered strata")
    script, python = str(Path(__file__).resolve()), sys.executable
    cases = []
    for n in sizes:
        for stratum in strata:
            case = root / f"{stratum}-{n}"
            fixture, requests = case / "fixture", case / "requests"
            steps = [
                {"name": "generation", "argv": [python, script, "generate", "--stops", str(n), "--stratum", stratum, "--output", str(fixture)], "timeout_s": 120, "requires": []},
                {"name": "initial-cold-run", "argv": [str(binary), "run", str(fixture / "initial-cold"), str(case / "initial-cold")], "timeout_s": 45, "requires": ["generation"]},
                {"name": "initial-cold-replay", "argv": [str(binary), "replay", str(case / "initial-cold")], "timeout_s": 30, "requires": ["initial-cold-run"]},
                {"name": "initial-cold-inventory", "argv": [python, str(SCENARIOS / "inventory.py"), "--result", str(case / "initial-cold/result.json"), "--output", str(case / "initial-cold/inventory.json")], "timeout_s": 120, "requires": ["initial-cold-run"]},
                {"name": "witness", "argv": [str(binary), "witness", str(fixture), str(case / "witness.json")], "timeout_s": 45, "requires": ["generation"]},
                {"name": "materialize", "argv": [python, script, "materialize", "--fixture", str(fixture), "--witness", str(case / "witness.json"), "--output", str(requests)], "timeout_s": 120, "requires": ["witness"]},
                {"name": "updated-witness", "argv": [str(binary), "witness", str(requests / "updated-witness-fixture"), str(case / "updated-witness.json")], "timeout_s": 45, "requires": ["materialize"]}]
            # Independent arms: a warm run failure must not suppress cold.
            for arm in ("warm", "cold"):
                result = case / arm
                steps += [
                    {"name": f"{arm}-run", "argv": [str(binary), "run", str(requests / f"positive-{arm}"), str(result)], "timeout_s": 45, "requires": ["materialize", "updated-witness"]},
                    {"name": f"{arm}-replay", "argv": [str(binary), "replay", str(result)], "timeout_s": 30, "requires": [f"{arm}-run"]},
                    {"name": f"{arm}-inventory", "argv": [python, str(SCENARIOS / "inventory.py"), "--result", str(result / "result.json"), "--output", str(result / "inventory.json")], "timeout_s": 120, "requires": [f"{arm}-run"]}]
            cases.append({"name": case.name, "directory": str(case), "target_residual_activity_stops": n,
                          "stratum": stratum, "oracle_locations": 64 if stratum == "synthetic-rich" else 1001,
                          "status": "not_run", "steps": steps})
    return {"schema_version": 1, "kind": "command_manifest_not_measurement", "cases": cases,
            "backend_budget_ms": 20000, "full_budget_ms": 30000, "workers": 1,
            "cpu": 4, "memory_limit_mib_per_process": 8192, "sequential_native_arms": True,
            "source_sha256": {str(p.relative_to(LAB)): sha(p) for p in source_files()},
            "unique_node_ingestion": "unsupported; fixed oracle only; never allocate activity_count squared",
            "unmeasured_or_unsupported": UNTESTED}


def preflight_request(directory: Path, reference: dict, expected_hint: bool, common_world_sha: str) -> None:
    """Use the previously frozen digest, never a digest first taken after run."""
    # The bounded generator/materializer already parsed and canonicalized these
    # exact bytes. Streaming equality binds their world/hint without an unbounded
    # second million-activity JSON parse in the long-lived supervisor.
    if sha(directory / "request.json") != reference["input_original_byte_sha256"]:
        raise ValueError("frozen request changed: input_original_byte_sha256")
    if reference["python_canonical_world_sha256"] != common_world_sha:
        raise ValueError("frozen request changed: python_canonical_world_sha256")
    if reference["hint_present"] is not expected_hint:
        raise ValueError("frozen arm hint presence mismatch")
    if Path(reference["request_directory"]).resolve() != directory.resolve():
        raise ValueError("frozen request directory mismatch")


def group_members(group: int) -> tuple[list[int], list[int]]:
    live_pids, zombies = [], []
    for path in Path("/proc").glob("[0-9]*/stat"):
        try:
            fields = path.read_text().rsplit(") ", 1)[1].split()
            if int(fields[2]) == group:
                (zombies if fields[0] == "Z" else live_pids).append(int(path.parent.name))
        except (FileNotFoundError, ProcessLookupError):
            continue
    return live_pids, zombies


class Cancelled(BaseException):
    """Cancellation must escape the ordinary per-stage failure handlers."""

    def __init__(self, signum: int, receipt: Path | None = None, telemetry: dict | None = None):
        self.signum, self.receipt, self.telemetry = signum, receipt, telemetry
        super().__init__(f"cancelled by {signal.Signals(signum).name}")


class CleanupFailed(RuntimeError):
    """Known unconfirmed cleanup must bypass recoverable stage I/O handling."""

    def __init__(self, receipt: Path, telemetry: dict):
        self.receipt, self.telemetry = receipt, telemetry
        super().__init__("owned process cleanup not confirmed; stop all further work")


def cancel(signum: int, _frame) -> None:
    raise Cancelled(signum)


@contextmanager
def deferred_cancellation():
    # A signal during Popen must not interrupt before its child handle is saved.
    # Repeated signals must also allow cleanup and receipt publication to finish.
    pending = []

    def remember(signum, _frame):
        if not pending:
            pending.append(signum)

    previous = {sig: signal.getsignal(sig) for sig in (signal.SIGTERM, signal.SIGINT)}
    try:
        for sig in previous:
            signal.signal(sig, remember)
        yield pending
    finally:
        for sig, handler in previous.items():
            signal.signal(sig, handler)


def execute(command: list[str], directory: Path, name: str, timeout_s: float,
            memory_mib: int = 8192, pin_cpu: bool = True) -> dict:
    """The existing supervisor pattern plus AS guard and descendant cleanup.

    Linux process groups contain these known, non-daemonizing tools. Descendants
    that deliberately setsid are outside this boundary; no sandbox is claimed.
    GNU time may not flush CPU/RSS on SIGKILL: retain null, never fabricated zero.
    """
    if sys.platform != "linux" or not Path("/usr/bin/time").exists():
        raise RuntimeError("bounded execution requires Linux /usr/bin/time (use WSL Ubuntu)")
    if not math.isfinite(timeout_s) or timeout_s <= 0 or memory_mib <= 0:
        raise ValueError("positive finite limits required")
    import resource

    def limits():
        resource.setrlimit(resource.RLIMIT_AS, (memory_mib * 1024**2,) * 2)
        resource.setrlimit(resource.RLIMIT_CORE, (0, 0))

    measurement = directory / f"{name}.resource"
    actual = ["/usr/bin/time", "-f", "%e,%U,%S,%M", "-o", str(measurement)]
    if pin_cpu:
        actual += ["taskset", "-c", "4"]
    actual += command
    environment = os.environ.copy()
    environment.update({k: "1" for k in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS", "RAYON_NUM_THREADS")})
    environment["BENCH_CLK_TCK"] = str(os.sysconf("SC_CLK_TCK"))
    started = time.monotonic()
    receipt = {"command": actual, "started_at_utc": datetime.now(timezone.utc).isoformat(),
               "timeout_s": timeout_s, "memory_limit_mib": memory_mib, "outer_timeout": False,
               "external_cpu_s": None, "external_peak_rss_kib": None, "gnu_time_wall_s": None,
               "launched_pid": None, "launched_pgid": None, "cleanup_budget_s": CLEANUP_SETTLEMENT_S}
    child, failure, cleanup_errors = None, None, []
    publication_failure = None
    receipt_path = directory / f"{name}.receipt.json"
    pending = []
    try:
        with deferred_cancellation() as pending:
            try:
                with (directory / f"{name}.stdout.log").open("xb") as out, (directory / f"{name}.stderr.log").open("xb") as err:
                    if not pending:
                        child = subprocess.Popen(actual, cwd=LAB, env=environment, stdout=out, stderr=err,
                                                 start_new_session=True, preexec_fn=limits)
                        # start_new_session makes this newly launched PID its PGID.
                        receipt.update(launched_pid=child.pid, launched_pgid=child.pid)
                    while child is not None and not pending:
                        remaining_s = timeout_s - (time.monotonic() - started)
                        if remaining_s <= 0:
                            receipt["outer_timeout"] = True
                            break
                        try:
                            receipt["exit_code"] = child.wait(timeout=min(.1, remaining_s))
                            break
                        except subprocess.TimeoutExpired:
                            continue
            except BaseException as error:
                failure = error
            finally:
                cleanup_started = time.monotonic()
                cleanup_deadline = cleanup_started + CLEANUP_SETTLEMENT_S
                receipt["process_wait_wall_s"] = cleanup_started - started
                # Always clean the group, including children left by a normal exit.
                if child is not None:
                    try:
                        os.killpg(receipt["launched_pgid"], signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    except OSError as error:
                        cleanup_errors.append(f"group kill: {error}")
                remaining, zombies = [], []
                inspections = 0
                try:
                    while child is not None:
                        child.poll()  # Nonblocking reap shares the settlement deadline.
                        remaining, zombies = group_members(receipt["launched_pgid"])
                        inspections += 1
                        if inspections == 1:
                            receipt["cleanup_initial_live_pids"] = list(remaining)
                        if not remaining and child.returncode is not None:
                            break
                        remaining_s = cleanup_deadline - time.monotonic()
                        if remaining_s <= 0:
                            break
                        # Observe only: do not signal reported PIDs or re-signal a
                        # group whose original leader may already have been reaped.
                        time.sleep(min(.05, remaining_s))
                except OSError as error:
                    cleanup_errors.append(f"cleanup reap/group inspection: {error}")
                leader_reaped = child is None or child.returncode is not None
                if not leader_reaped and not cleanup_errors:
                    receipt["child_reap_timeout"] = True
                settled = not remaining and leader_reaped and not cleanup_errors
                outcome = ("error" if cleanup_errors else "not_started" if child is None
                           else "settled" if settled else "deadline_exhausted")
                receipt.setdefault("exit_code", None if child is None else child.returncode)
                receipt.update(cleanup_elapsed_s=time.monotonic() - cleanup_started,
                               cleanup_outcome=outcome, cleanup_inspections=inspections,
                               cleanup_leader_reaped=leader_reaped)
                receipt.update(owned_live_process_group_absent=settled,
                               remaining_live_pids=remaining, zombie_pids=zombies, cleanup_errors=cleanup_errors,
                               owned_process_group_absent=settled and not zombies)
                receipt["external_wall_s"] = time.monotonic() - started
                try:
                    if measurement.exists():
                        wall, user, system, rss = map(float, measurement.read_text().splitlines()[-1].split(","))
                        if not all(math.isfinite(x) and x >= 0 for x in (wall, user, system, rss)):
                            raise ValueError("invalid external counters")
                        receipt.update(gnu_time_wall_s=wall, external_cpu_s=user + system, external_peak_rss_kib=int(rss))
                except (OSError, ValueError, IndexError):
                    receipt["resource_error"] = "missing or malformed GNU time counters"
                receipt["cancelled"] = bool(pending)
                if pending:
                    receipt.update(status="cancelled", cancellation_signal=signal.Signals(pending[0]).name)
                if failure is not None:
                    receipt["process_error"] = str(failure)
                receipt["ok"] = receipt["exit_code"] == 0 and not receipt["outer_timeout"] and settled and not pending and failure is None
                try:
                    write(receipt_path, receipt)
                except OSError as error:
                    publication_failure = error
                    receipt["receipt_publication_error"] = str(error)
        if pending:
            # A signal may have arrived during serialization or handler restoration.
            # Keep cancellation terminal even if final receipt I/O itself fails.
            with deferred_cancellation():
                receipt.update(cancelled=True, status="cancelled", ok=False,
                               cancellation_signal=signal.Signals(pending[0]).name)
                try:
                    write(receipt_path, receipt)
                except OSError as error:
                    receipt["receipt_publication_retry_error"] = str(error)
            raise Cancelled(pending[0], receipt_path, receipt)
        if not settled:
            raise CleanupFailed(receipt_path, receipt)
        if publication_failure is not None:
            raise publication_failure
        if failure is not None:
            raise failure
        return receipt
    except Cancelled as error:
        # Signals can arrive while publishing or restoring handlers.
        signum = pending[0] if pending else error.signum
        receipt.update(cancelled=True, status="cancelled", ok=False,
                       cancellation_signal=signal.Signals(signum).name)
        raise Cancelled(signum, receipt_path, receipt) from error


def assess_arm(metrics: dict, expected: dict, receipt: dict, replay: dict,
               input_sha: str, binary_sha: str, build_sha: str, expected_hint: bool) -> dict:
    """Require independent replay and complete counters before any qualification."""
    if not receipt["ok"] or not replay["ok"]:
        raise ValueError("run or fresh native replay failed")
    for key, value in (("input_original_byte_sha256", input_sha), ("executable_sha256", binary_sha),
                       ("build_source_sha256", build_sha), ("workers", 1), ("backend_budget_ms", 20000),
                       ("hint_present", expected_hint)):
        if metrics[key] != value:
            raise ValueError(f"native identity/input mismatch: {key}")
    solution = metrics["solution"]
    for key, count in (("residual_jobs", "residual_jobs"), ("required_jobs", "residual_required_jobs"),
                       ("residual_activity_stops", "residual_activities")):
        if solution[key] != expected[count]:
            raise ValueError(f"native accounting mismatch: {key}")
    if solution["assigned_jobs"] + solution["unassigned_jobs"] != expected["residual_jobs"]:
        raise ValueError("assigned/unassigned accounting mismatch")
    complete = (solution["dispatchable"] is True and solution["unassigned_jobs"] == 0
                and solution["missing_required_jobs"] == 0
                and solution["assigned_activity_stops"] == expected["residual_activities"])
    if metrics["full_coverage"] is not complete:
        raise ValueError("native full coverage flag disagrees with counts")
    counters = [receipt["external_cpu_s"], receipt["external_peak_rss_kib"],
                receipt["external_wall_s"], metrics["full_elapsed_ms"]]
    if any(v is None or type(v) not in (int, float) or not math.isfinite(v) or v < 0 for v in counters):
        raise ValueError("missing/invalid timing or memory counters")
    within = receipt["external_wall_s"] <= 30 and metrics["full_elapsed_ms"] <= 30000
    # Diagnostic builds cannot qualify even when phase logging is disabled.
    admitted = ("diagnostic" not in metrics
                and metrics.get("quality_comparison_qualified") is not False)
    return {"status": "complete" if complete else "partial", "fresh_native_replay": True,
            "full_coverage": complete, "within_full_budget": within, "qualified": complete and within and admitted,
            "solution": solution, "native_timings": metrics["timings"],
            "parse_ms": None, "parse_status": "included in native full pipeline; not separately instrumented",
            "external": receipt}


def run(plan: dict, root: Path, binary: Path, source: Path) -> int:
    if sys.platform != "linux" or 4 not in os.sched_getaffinity(0):
        raise RuntimeError("run requires Linux with registered CPU4; plan/generate are portable")
    root.mkdir(parents=True, exist_ok=False)
    try:
        return run_ladder(plan, root, binary, source)
    except (Cancelled, CleanupFailed) as error:
        cancelled = isinstance(error, Cancelled)
        record = {"status": "cancelled" if cancelled else "fatal_cleanup",
                  "stage_receipt": str(error.receipt) if error.receipt is not None else None,
                  "telemetry": error.telemetry,
                  "cancelled_at_utc" if cancelled else "failed_at_utc": datetime.now(timezone.utc).isoformat(),
                  "all_requested_arms_qualified": False}
        if cancelled:
            record["signal"] = signal.Signals(error.signum).name
        error.root_record = record
        pending = []
        try:
            try:
                with deferred_cancellation() as pending:
                    write(root / ("cancellation.json" if cancelled else "cleanup-failure.json"), record)
            except OSError as publication_error:
                record["root_publication_error"] = str(publication_error)
                try:
                    print(json.dumps(record, allow_nan=False), file=sys.stderr)
                except OSError:
                    pass  # Original terminal exception still carries the record.
        except Cancelled as later:
            if cancelled:
                raise error from later
            raise Cancelled(later.signum, error.receipt, error.telemetry) from later
        if pending and not cancelled:
            raise Cancelled(pending[0], error.receipt, error.telemetry)
        raise


def run_ladder(plan: dict, root: Path, binary: Path, source: Path) -> int:
    write(root / "command-manifest.json", plan)
    for relative, digest in plan["source_sha256"].items():
        original, saved = LAB / relative, root / "harness-source" / relative
        if sha(original) != digest:
            raise ValueError(f"harness source changed before capture: {relative}")
        saved.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(original, saved)
        if sha(saved) != digest:
            raise ValueError(f"harness source changed during capture: {relative}")
    pinned = root / "frozen-request-benchmark"
    shutil.copyfile(binary, pinned)
    pinned.chmod(0o755)
    binary_sha = sha(pinned)
    pins = quality.capture(source, root / "source")
    build_sha = hashlib.sha256(json.dumps(pins, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
    write(root / "source-manifest.json", {"source_sha256": pins, "build_source_sha256": build_sha,
                                         "binary_sha256": binary_sha, "source_root": str(source)})
    identity = execute([str(pinned), "identity"], root, "identity", 10)
    if not identity["ok"]:
        raise ValueError("native identity command failed; inspect retained receipt")
    actual = load(root / "identity.stdout.log")
    if actual["executable_sha256"] != binary_sha or actual["build_source_sha256"] != build_sha:
        raise ValueError("compile-source identity mismatch; use the matching frozen source, never rebuild here")
    for case in plan["cases"]:
        for step in case["steps"]:
            if step["argv"][0] == str(binary):
                step["argv"][0] = str(pinned)
    write(root / "command-manifest.json", plan)
    results = []
    for case in plan["cases"]:
        directory = Path(case["directory"])
        directory.mkdir()
        entry = {"name": case["name"], "target_residual_activity_stops": case["target_residual_activity_stops"],
                 "stages": {}, "arms": {}, "frozen_requests": {}, "status": "attempted"}
        results.append(entry)
        for step in case["steps"]:
            failed = [name for name in step["requires"] if not entry["stages"][name]["ok"]]
            if failed:
                entry["stages"][step["name"]] = {"status": "blocked_by_failed_preparation", "ok": False, "failed_prerequisites": failed}
                continue
            receipt = None
            try:
                fixture_consumer = step["name"] in ("initial-cold-run", "witness", "materialize")
                if fixture_consumer:
                    preflight_fixture(directory / "fixture", entry["fixture_reference"])
                if step["name"].endswith("-run"):
                    arm = step["name"][:-4]
                    ref = entry["frozen_requests"][arm]
                    world_sha = entry["initial_world_sha"] if arm == "initial-cold" else entry["live_world_sha"]
                    preflight_request(Path(ref["request_directory"]), ref, arm == "warm", world_sha)
                receipt = execute(step["argv"], directory, step["name"], step["timeout_s"])
                if fixture_consumer:
                    preflight_fixture(directory / "fixture", entry["fixture_reference"])
                if receipt["ok"] and step["name"] == "generation":
                    entry["fixture_reference"] = freeze_fixture(directory / "fixture")
                    manifest = entry["fixture_reference"]["manifest"]
                    ref = manifest["initial_request"]
                    if ref["input_original_byte_sha256"] != manifest["files"]["initial-cold/request.json"]:
                        raise ValueError("initial request differs from generation manifest")
                    entry["initial_world_sha"] = ref["python_canonical_world_sha256"]
                    preflight_request(directory / "fixture/initial-cold", ref, False, entry["initial_world_sha"])
                    entry["frozen_requests"]["initial-cold"] = ref
                    entry["initial_counts"] = manifest["counts"]
                if receipt["ok"] and step["name"] == "materialize":
                    index = load(directory / "requests/input-index.json")
                    warm, cold = index["requests"]
                    if warm["python_canonical_world_sha256"] != cold["python_canonical_world_sha256"]:
                        raise ValueError("frozen live arm worlds differ")
                    entry["live_world_sha"] = warm["python_canonical_world_sha256"]
                    for arm, ref in (("warm", warm), ("cold", cold)):
                        preflight_request(directory / f"requests/positive-{arm}", ref, arm == "warm", entry["live_world_sha"])
                        entry["frozen_requests"][arm] = ref
                    entry["live_counts"] = index["counts"]
                if step["name"].endswith("-replay"):
                    arm = step["name"][:-7]
                    ref = entry["frozen_requests"][arm]
                    world_sha = entry["initial_world_sha"] if arm == "initial-cold" else entry["live_world_sha"]
                    preflight_request(Path(ref["request_directory"]), ref, arm == "warm", world_sha)
            except (OSError, ValueError, KeyError) as error:
                receipt = {**(receipt or {}), "ok": False, "status": "request_integrity_failed", "error": str(error)}
                write(directory / f"{step['name']}.receipt.json", receipt)
            entry["stages"][step["name"]] = receipt
            write(root / "summary.json", {"cases": results, "binary_sha256": binary_sha,
                                          "build_source_sha256": build_sha, "all_requested_arms_qualified": False,
                                          "unmeasured_or_unsupported": UNTESTED})
        for arm in ("initial-cold", "warm", "cold"):
            receipts = {name: value for name, value in entry["stages"].items() if name.startswith(arm + "-")}
            if "status" in receipts[f"{arm}-run"]:
                entry["arms"][arm] = {"status": "blocked_by_failed_preparation", "qualified": False, "receipts": receipts}
                continue
            try:
                if arm == "initial-cold":
                    counts = entry["initial_counts"]
                else:
                    counts = entry["live_counts"]
                ref = entry["frozen_requests"][arm]
                world_sha = entry["initial_world_sha"] if arm == "initial-cold" else entry["live_world_sha"]
                preflight_request(Path(ref["request_directory"]), ref, arm == "warm", world_sha)
                metrics = load(directory / arm / "metrics.json")
                assessment = assess_arm(metrics, counts, receipts[f"{arm}-run"],
                                        receipts[f"{arm}-replay"], ref["input_original_byte_sha256"], binary_sha,
                                        build_sha, arm == "warm")
                if not receipts[f"{arm}-inventory"]["ok"]:
                    raise ValueError("emitted feature inventory failed")
                entry["arms"][arm] = {**assessment, "counts": counts, "receipts": receipts}
            except (OSError, ValueError, KeyError) as error:
                entry["arms"][arm] = {"status": "failed", "error": str(error), "qualified": False,
                                      "receipts": receipts}
        write(root / "summary.json", {"cases": results, "binary_sha256": binary_sha,
                                      "build_source_sha256": build_sha, "unmeasured_or_unsupported": UNTESTED})
        print(json.dumps({"case": case["name"], "status": entry["status"],
                          "arms": {a: v["status"] for a, v in entry["arms"].items()}}), flush=True)
        # Continue to every requested size, including 1m, despite smaller failures.
    unchanged = sha(binary) == sha(pinned) == binary_sha and all(
        sha(source / p) == sha(root / "source" / p) == digest for p, digest in pins.items())
    unchanged = unchanged and all(sha(LAB / p) == sha(root / "harness-source" / p) == digest
                                  for p, digest in plan["source_sha256"].items())
    qualified = unchanged and all(a["qualified"] for e in results for a in e["arms"].values())
    write(root / "summary.json", {"cases": results, "binary_sha256": binary_sha, "build_source_sha256": build_sha,
                                  "source_and_binary_unchanged": unchanged, "all_requested_arms_qualified": qualified,
                                  "unmeasured_or_unsupported": UNTESTED})
    return 0 if qualified else 1


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("plan", "run"):
        p = commands.add_parser(name)
        p.add_argument("--output", type=Path, required=True)
        p.add_argument("--stops", nargs="+", type=int, default=list(SIZES))
        p.add_argument("--strata", nargs="+", choices=STRATA, default=list(STRATA))
        p.add_argument("--binary", type=Path, default=DEFAULT_BINARY)
        if name == "run":
            p.add_argument("--source", type=Path, default=DEFAULT_SOURCE)
    p = commands.add_parser("generate")
    p.add_argument("--stops", type=int, default=1000)
    p.add_argument("--stratum", choices=STRATA, default="synthetic-rich")
    p.add_argument("--output", type=Path, required=True)
    p = commands.add_parser("materialize")
    for name in ("fixture", "witness", "output"):
        p.add_argument("--" + name, type=Path, required=True)
    args = parser.parse_args()
    if args.command in ("plan", "run"):
        root, binary = args.output.resolve(), args.binary.resolve()
        plan = command_manifest(root, binary, args.stops, args.strata)
        if args.command == "plan":
            print(json.dumps(plan, indent=2))
        else:
            return run(plan, root, binary, args.source.resolve())
    elif args.command == "generate":
        print(json.dumps(generate(args.stops, args.stratum, args.output.resolve())))
    else:
        print(json.dumps(materialize(args.fixture, args.witness, args.output)))
    return 0


if __name__ == "__main__":
    for signum in (signal.SIGTERM, signal.SIGINT):
        signal.signal(signum, cancel)
    try:
        raise SystemExit(main())
    except Cancelled as error:
        print(str(error), file=sys.stderr)
        raise SystemExit(128 + error.signum)
