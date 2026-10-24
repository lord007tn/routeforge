"""Publish matched evidence, retaining unsuccessful and legacy arms explicitly."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import re


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def optional_json(path, errors):
    try:
        return json.loads(path.read_text())
    except (OSError, ValueError) as error:
        errors.append(f"{path.name}: {error}")
        return None


def successful(receipt):
    return (isinstance(receipt, dict) and receipt.get("exit_code") == 0
            and receipt.get("outer_timeout") is False
            and receipt.get("owned_process_group_absent") is True)


def source_identity(run, name, engine, metrics):
    errors = []
    source_hash = engine.get("build_source_sha256")
    binary_hash = engine.get("binary_sha256")
    if not isinstance(binary_hash, str) or re.fullmatch(r"[0-9a-fA-F]{64}", binary_hash) is None:
        errors.append("missing or invalid frozen executable digest")
    if not isinstance(source_hash, str) or re.fullmatch(r"[0-9a-fA-F]{64}", source_hash) is None:
        errors.append("missing or invalid compile-time source digest; exploratory evidence only")
    elif metrics is None or metrics.get("build_source_sha256") != source_hash:
        errors.append("metrics compile-time source digest does not match plan")
    else:
        source_map = engine.get("sources_sha256")
        if not isinstance(source_map, dict) or not source_map or hashlib.sha256(json.dumps(
                source_map, sort_keys=True, separators=(",", ":")).encode()).hexdigest() != source_hash:
            errors.append("frozen source-map digest does not match plan")
    identity = optional_json(run / f"{name}-identity.stdout.log", errors)
    receipt = optional_json(run / f"{name}-identity.receipt.json", errors)
    command = ["taskset", "-c", "4", engine.get("binary"), "identity"]
    if not successful(receipt) or receipt.get("command") != command:
        errors.append("successful pinned non-optimizing identity receipt required")
    if (not isinstance(identity, dict) or identity.get("optimizer_executed") is not False
            or identity.get("executable_sha256") != engine.get("binary_sha256")
            or identity.get("build_source_sha256") != source_hash):
        errors.append("non-optimizing identity does not match frozen binary/source")
    return {"qualified": not errors, "errors": errors, "identity": identity, "receipt": receipt}


def resources(path):
    resource = path.read_text()
    def field(pattern):
        match = re.search(pattern, resource)
        if match is None:
            raise ValueError("missing external process resource field")
        return match.group(1)
    elapsed = field(r"Elapsed \(wall clock\) time \(h:mm:ss or m:ss\):\s*([\d:.]+)")
    wall_seconds = 0.0
    for component in elapsed.split(":"):
        wall_seconds = wall_seconds * 60 + float(component)
    return {"wall_s": wall_seconds,
            "user_cpu_s": float(field(r"User time \(seconds\):\s*([\d.]+)")),
            "system_cpu_s": float(field(r"System time \(seconds\):\s*([\d.]+)")),
            "peak_rss_kib": int(field(r"Maximum resident set size \(kbytes\):\s*(\d+)"))}


def summarize_run(run):
    plan = json.loads((run / "plan.json").read_text())
    run_errors = []
    summary = optional_json(run / "summary.json", run_errors)
    if summary is not None and summary["plan_sha256"] != digest(run / "plan.json"):
        raise ValueError("plan hash changed")
    index_path = run / "input-index.json"
    if digest(index_path) != plan["index_sha256"]:
        raise ValueError("frozen index hash changed")
    index = json.loads(index_path.read_text())
    records = {}
    for record in summary["results"] if summary is not None else []:
        number = record["case"]
        if (number in records or not 0 <= number < len(index["requests"])
                or record["input"] != index["requests"][number]):
            raise ValueError("summary case/index join mismatch")
        records[number] = record
    rows = []
    for number, item in enumerate(index["requests"]):
        record = records.get(number, {"arms": {}, "comparison_exit_code": None})
        case = run / f"case-{number:02d}"
        arms = {}
        for name in ("baseline", "candidate"):
            errors = []
            arm = record["arms"].get(name, {})
            m = optional_json(case / name / "metrics.json", errors)
            if m is not None and not isinstance(m, dict):
                errors.append("metrics must be a JSON object")
                m = None
            if m is not None and arm.get("metrics") is not None and m != arm["metrics"]:
                raise ValueError("summary differs from raw metrics")
            if arm.get("metrics") is None:
                errors.append("indexed arm has no saved summary metrics")
            receipt = optional_json(case / f"{name}.receipt.json", errors)
            replay = optional_json(case / f"{name}-replay.receipt.json", errors)
            failure_path = case / name / "failure.json"
            failure = optional_json(failure_path, errors) if failure_path.exists() else None
            executed = (successful(receipt) and successful(replay)
                        and arm.get("exit_code") == 0 and arm.get("fresh_replay_exit_code") == 0)
            if not executed:
                errors.append("execution or fresh replay failed, timed out, or is missing")
            engine = plan["engines"][name]
            source = source_identity(run, name, engine, m)
            values = {key: m.get(key) if isinstance(m, dict) else None for key in (
                "full_coverage", "within_full_budget", "quality_comparison_qualified", "full_elapsed_ms",
                "cpu_seconds", "peak_rss_kib_this_process", "physical_replay_violations", "input_constraints",
                "residual_constraints", "observations", "solution", "timings", "audit")}
            if m is not None and (m.get("executable_sha256") != engine["binary_sha256"]
                    or m.get("request_sha256") != item["input_original_byte_sha256"]):
                raise ValueError("runtime input/binary does not match frozen plan")
            resource_path = case / f"{name}.resource"
            try:
                external = resources(resource_path)
            except (OSError, ValueError) as error:
                external = None
                errors.append(f"{resource_path.name}: {error}")
            solution = values["solution"] or {}
            elapsed = values["full_elapsed_ms"]
            native_qualified = (values["full_coverage"] is True and solution.get("dispatchable") is True
                and solution.get("unassigned_jobs") == 0 and solution.get("missing_required_jobs") == 0
                and values["physical_replay_violations"] == 0
                and isinstance(elapsed, (int, float)) and math.isfinite(elapsed) and 0 <= elapsed <= 30000)
            if m is not None and native_qualified != m.get("quality_comparison_qualified"):
                raise ValueError("qualification contradicts coverage/timing/replay")
            values["reported_physical_replay_violations"] = values["physical_replay_violations"]
            if not executed or m is None or arm.get("metrics") is None:
                values["physical_replay_violations"] = None
            values.update({"execution_receipt": receipt, "fresh_replay_receipt": replay,
                "failure": failure, "evidence_errors": errors, "metrics_present": m is not None,
                "source_identity": source, "native_physical_time_qualified": native_qualified,
                "physical_time_qualified": native_qualified and executed and not errors,
                "whole_process_resource_receipt": str(resource_path), "whole_process_resources": external})
            arms[name] = values
        errors = []
        compare = optional_json(case / "comparison.stdout.log", errors)
        compare_receipt = optional_json(case / "comparison.receipt.json", errors)
        native_qualified = all(a["native_physical_time_qualified"] for a in arms.values())
        metrics_available = all(a["metrics_present"] for a in arms.values())
        if compare is not None:
            if (not compare.get("same_original_request_bytes") or not compare.get("same_canonical_world_and_hint")
                    or (metrics_available and native_qualified != compare.get("qualified_complete_coverage_comparison"))):
                raise ValueError("native comparison contradicts matched bytes/world or physical/time qualification")
            baseline_distance = (arms["baseline"]["solution"] or {}).get("distance_m")
            candidate_distance = (arms["candidate"]["solution"] or {}).get("distance_m")
            expected_gain = ((baseline_distance - candidate_distance) / baseline_distance * 100
                             if native_qualified and baseline_distance > 0 else None)
            if metrics_available and expected_gain != compare.get("distance_improvement_percent"):
                raise ValueError("distance comparison differs from independent aggregate")
        else:
            expected_gain = None
        physical_time_qualified = (all(a["physical_time_qualified"] for a in arms.values())
            and successful(compare_receipt) and record.get("comparison_exit_code") == 0 and not errors)
        source_qualified = all(a["source_identity"]["qualified"] for a in arms.values())
        qualified = physical_time_qualified and source_qualified
        rows.append({"run": str(run), "case": number, "input": item, "arms": arms,
            "run_errors": run_errors,
            "native_comparison": compare, "comparison_receipt": compare_receipt, "comparison_errors": errors,
            "physical_time_qualified": physical_time_qualified, "source_identity_qualified": source_qualified,
            "qualified": qualified, "evidence_status": "final_qualified" if qualified else (
                "exploratory_source_identity_unqualified" if physical_time_qualified else "unqualified"),
            "distance_improvement_percent": expected_gain if qualified else None})
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("runs", nargs="+", type=Path)
    args = parser.parse_args()
    if args.output.exists():
        raise FileExistsError("preserve previous summary")
    rows = [row for run in args.runs for row in summarize_run(run)]
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps({"schema_version": 2, "rows": rows}, indent=2, allow_nan=False) + "\n")
    for row in rows:
        a, b = row["arms"]["baseline"], row["arms"]["candidate"]
        print(json.dumps({"input": row["input"]["request_directory"], "qualified": row["qualified"],
            "evidence_status": row["evidence_status"], "baseline_jobs": (a["solution"] or {}).get("assigned_jobs"),
            "candidate_jobs": (b["solution"] or {}).get("assigned_jobs"), "required": (b["solution"] or {}).get("required_jobs"),
            "baseline_m": (a["solution"] or {}).get("distance_m"), "candidate_m": (b["solution"] or {}).get("distance_m"),
            "improvement_percent": row["distance_improvement_percent"], "candidate_full_ms": b["full_elapsed_ms"]}), flush=True)


if __name__ == "__main__":
    main()
