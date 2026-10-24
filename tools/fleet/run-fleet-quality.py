"""Serial, pinned, byte-identical engine comparison; preserve unsuccessful arms."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import time

LAB = Path(__file__).resolve().parents[1]
TOOL_FILES = [f"work/{name}" for name in (
    "run-fleet-quality.py", "summarize-fleet-quality.py", "package-fleet-quality.py",
    "prove-fleet-residual.py", "build-fleet-quality.sh")]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")


def execute(command, root, name, timeout):
    started_at = datetime.now(timezone.utc).isoformat()
    started = time.monotonic()
    with (root / f"{name}.stdout.log").open("xb") as out, (root / f"{name}.stderr.log").open("xb") as err:
        child = subprocess.Popen(command, cwd=LAB, stdout=out, stderr=err, start_new_session=True)
        timed_out = False
        try:
            code = child.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            timed_out = True
            os.killpg(child.pid, signal.SIGKILL)
            code = child.wait()
    try:
        os.killpg(child.pid, 0)
        absent = False
    except ProcessLookupError:
        absent = True
    receipt = {"command": command, "started_at_utc": started_at,
               "completed_at_utc": datetime.now(timezone.utc).isoformat(),
               "exit_code": code, "outer_timeout": timed_out,
               "elapsed_s": time.monotonic() - started, "owned_process_group_absent": absent}
    write(root / f"{name}.receipt.json", receipt)
    if not absent:
        raise RuntimeError("owned native process group remains after execution")
    return code


def capture(source_root, destination):
    sources = set((source_root / "engines/routeforge-v3/src").rglob("*.rs"))
    sources.update(source_root / p for p in TOOL_FILES)
    sources.update(source_root / p for p in ["engines/routeforge-v3/Cargo.toml", "engines/routeforge-v3/Cargo.lock"])
    sources.update(p for p in (source_root / "research/fleet-quality-2026-10-19/benchmark").rglob("*")
                   if p.is_file() and "__pycache__" not in p.parts)
    for source in list(sources):
        if source.suffix == ".rs":
            for relative in re.findall(r'#\[path\s*=\s*"([^"]+)"\]', source.read_text()):
                sources.add((source.parent / relative).resolve())
    hashes = {}
    for source in sorted(sources):
        relative = source.relative_to(source_root)
        target = destination / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, target)
        hashes[relative.as_posix()] = sha(source)
        if sha(target) != hashes[relative.as_posix()]:
            raise RuntimeError("source changed during capture")
    return hashes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("index", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--baseline-binary", type=Path, default=LAB / ".cache/fleet-quality-baseline-target/release/frozen-request-benchmark")
    parser.add_argument("--candidate-binary", type=Path, default=LAB / ".cache/fleet-business-target/release/frozen-request-benchmark")
    parser.add_argument("--baseline-source", type=Path, default=LAB / "work/fleet-quality/baseline-source")
    parser.add_argument("--candidate-source", type=Path, default=LAB)
    args = parser.parse_args()
    if 4 not in os.sched_getaffinity(0):
        raise RuntimeError("registered Linux CPU4 unavailable")
    index = json.loads(args.index.read_text())
    if (index["backend_budget_ms"], index["full_budget_ms"], index["workers"]) != (20000, 30000, 1):
        raise RuntimeError("unregistered benchmark budgets")
    args.output.mkdir(parents=True, exist_ok=False)
    shutil.copyfile(args.index, args.output / "input-index.json")
    engines = {}
    for label, binary, source in [
        ("baseline", args.baseline_binary, args.baseline_source.resolve()),
        ("candidate", args.candidate_binary, args.candidate_source.resolve()),
    ]:
        pinned = args.output / f"{label}-runner"
        shutil.copyfile(binary, pinned)
        pinned.chmod(0o755)
        engines[label] = {"binary_sha256": sha(pinned), "binary": str(pinned.resolve()),
                          "sources_sha256": capture(source, args.output / "source" / label)}
        source_hash = hashlib.sha256(json.dumps(engines[label]["sources_sha256"], sort_keys=True,
                                                separators=(",", ":")).encode()).hexdigest()
        engines[label]["build_source_sha256"] = source_hash
        if execute(["taskset", "-c", "4", str(pinned.resolve()), "identity"], args.output, f"{label}-identity", 10) != 0:
            raise RuntimeError("binary build identity unavailable")
        identity = json.loads((args.output / f"{label}-identity.stdout.log").read_text())
        if identity["executable_sha256"] != engines[label]["binary_sha256"] or identity["build_source_sha256"] != source_hash:
            raise RuntimeError("binary compile-time source hash differs from frozen source capture")
    os.environ["BENCH_CLK_TCK"] = str(os.sysconf("SC_CLK_TCK"))
    for variable in ["OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS", "RAYON_NUM_THREADS"]:
        os.environ[variable] = "1"
    shutil.copyfile(__file__, args.output / "supervisor.py")
    plan = {"started_at_utc": datetime.now(timezone.utc).isoformat(),
            "engines": engines, "supervisor_sha256": sha(args.output / "supervisor.py"),
            "index_sha256": sha(args.index), "cpu_affinity": "4", "workers": 1,
            "backend_budget_ms": 20000, "full_budget_ms": 30000, "outer_safety_timeout_s": 45,
            "version_order": "alternate baseline-first/candidate-first by indexed request",
            "machine": dict(zip(["system", "node", "release", "version", "machine"], os.uname())),
            "cpu_model": next((r.split(":", 1)[1].strip() for r in Path("/proc/cpuinfo").read_text().splitlines()
                               if r.startswith("model name")), None)}
    write(args.output / "plan.json", plan)
    results = []
    for number, item in enumerate(index["requests"]):
        source = Path(item["request_directory"])
        if sha(source / "request.json") != item["input_original_byte_sha256"]:
            raise RuntimeError("frozen request input changed")
        case = args.output / f"case-{number:02d}"
        case.mkdir()
        arms = {}
        for label in (["baseline", "candidate"] if number % 2 == 0 else ["candidate", "baseline"]):
            arm = case / label
            binary = engines[label]["binary"]
            code = execute(["/usr/bin/time", "-v", "-o", str(case / f"{label}.resource"),
                            "taskset", "-c", "4", binary, "run", str(source), str(arm)], case, label, 45)
            fresh = execute(["taskset", "-c", "4", binary, "replay", str(arm)], case, f"{label}-replay", 30) if code == 0 else None
            metrics = json.loads((arm / "metrics.json").read_text()) if (arm / "metrics.json").exists() else None
            if metrics is not None and (metrics["executable_sha256"] != engines[label]["binary_sha256"]
                    or metrics["build_source_sha256"] != engines[label]["build_source_sha256"]
                    or metrics["input_original_byte_sha256"] != item["input_original_byte_sha256"]):
                raise RuntimeError("runtime binary/input hash does not match frozen plan")
            arms[label] = {"exit_code": code, "fresh_replay_exit_code": fresh, "metrics": metrics}
            print(json.dumps({"case": number, "arm": label, "exit_code": code, "replay": fresh,
                              "coverage": metrics.get("full_coverage") if metrics else None,
                              "assigned_jobs": metrics["solution"]["assigned_jobs"] if metrics else None,
                              "required_jobs": metrics["solution"]["required_jobs"] if metrics else None,
                              "distance_m": metrics["solution"]["distance_m"] if metrics else None,
                              "full_elapsed_ms": metrics.get("full_elapsed_ms") if metrics else None}), flush=True)
        comparison_code = None
        if all(a["exit_code"] == 0 and a["fresh_replay_exit_code"] == 0 for a in arms.values()):
            comparison_code = execute(["taskset", "-c", "4", engines["candidate"]["binary"], "compare",
                                       str(case / "baseline"), str(case / "candidate")], case, "comparison", 45)
        results.append({"case": number, "input": item, "arms": arms, "comparison_exit_code": comparison_code})
        write(args.output / "summary.json", {"plan_sha256": sha(args.output / "plan.json"), "results": results})
    print(json.dumps({"complete": True, "cases": len(results), "output": str(args.output)}), flush=True)


if __name__ == "__main__":
    main()
