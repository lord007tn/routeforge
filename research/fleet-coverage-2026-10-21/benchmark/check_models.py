"""Post-run residual-model comparison; never invokes an engine or qualifies gains."""
from __future__ import annotations

import argparse
from decimal import Decimal
import hashlib
import itertools
import json
from pathlib import Path
import re


ARMS = ("baseline", "candidate")


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def saved_hash(path, errors):
    try:
        return sha256(path)
    except OSError as error:
        errors.append(f"{path}: {error}")
        return None


def unique_object(pairs):
    value = {}
    for key, item in pairs:
        if key in value:
            raise ValueError(f"duplicate JSON field {key!r}")
        value[key] = item
    return value


def reject_constant(value):
    raise ValueError(f"nonfinite JSON number {value}")


def read_json(path, errors, optional=False):
    if optional and not path.exists():
        return None
    try:
        return json.loads(path.read_text(encoding="utf-8"), parse_float=Decimal,
                          object_pairs_hook=unique_object, parse_constant=reject_constant)
    except (OSError, ValueError) as error:
        errors.append(f"{path}: {error}")
        return None


def object_json(path, errors, optional=False):
    value = read_json(path, errors, optional)
    if value is not None and not isinstance(value, dict):
        errors.append(f"{path}: expected a JSON object")
        return None
    return value


def differences(left, right, path="$"):
    """Exact decimal values, object key sets and array order; bool is not 0/1."""
    numeric = (int, Decimal)
    if (type(left) in numeric and type(right) in numeric):
        if left != right:
            yield path
    elif type(left) is not type(right):
        yield path
    elif isinstance(left, dict):
        for key in sorted(left.keys() | right.keys()):
            child = f"{path}[{json.dumps(key)}]"
            if key not in left or key not in right:
                yield child
            else:
                yield from differences(left[key], right[key], child)
    elif isinstance(left, list):
        if len(left) != len(right):
            yield path + ".length"
        for position, (a, b) in enumerate(zip(left, right)):
            yield from differences(a, b, f"{path}[{position}]")
    elif left != right:
        yield path


def equal_json(left, right):
    return next(differences(left, right), None) is None


def integer(value):
    if type(value) is int and value >= 0:
        return value
    return None


def boolean(value):
    return value if type(value) is bool else None


def agreement(values):
    """Contradictions remain false even if other evidence is missing."""
    if any(value is False for value in values):
        return False
    return True if all(value is True for value in values) else None


def receipt_status(receipt):
    if receipt is None:
        return None
    fields = (receipt.get("exit_code"), receipt.get("outer_timeout"),
              receipt.get("owned_process_group_absent"))
    if (type(fields[0]) is int and fields[0] != 0) or fields[1] is True or fields[2] is False:
        return False
    if type(fields[0]) is int and fields[0] == 0 and fields[1] is False and fields[2] is True:
        return True
    return None


def match_field(record, key, expected, errors):
    actual = record.get(key) if record else None
    if actual is None or expected is None:
        errors.append(f"missing {key} or its expected binding")
        return None
    matches = equal_json(actual, expected)
    if not matches:
        errors.append(f"{key} does not match its saved binding")
    return matches


def coverage(model, solution, errors):
    values = dict.fromkeys(("required_jobs", "residual_jobs", "assigned_jobs", "unassigned_jobs", "missing_required_jobs",
                            "assigned_activity_stops", "residual_activity_stops", "dispatchable", "full_coverage"))
    values["coverage_accounting_consistent"] = None
    if model is None or not isinstance(solution, dict):
        return values
    try:
        jobs, required, omitted, routes = (model.get("jobs"), model.get("required_job_ids"),
                                           solution.get("unassigned"), solution.get("routes"))
        if not all(isinstance(value, list) for value in (jobs, required, omitted, routes)):
            raise ValueError("missing job/required/unassigned/route arrays")
        if not all(isinstance(job, dict) and isinstance(job.get("id"), str)
                   and isinstance(job.get("activities"), list) for job in jobs):
            raise ValueError("invalid model job IDs or activities")
        job_ids = {job["id"] for job in jobs}
        if len(job_ids) != len(jobs) or not all(isinstance(job, str) for job in required):
            raise ValueError("invalid or duplicate model job IDs")
        if len(set(required)) != len(required) or not set(required) <= job_ids:
            raise ValueError("invalid required job IDs")
        if not all(isinstance(job, dict) and isinstance(job.get("job_id"), str) for job in omitted):
            raise ValueError("invalid unassigned job IDs")
        omitted_ids = {job["job_id"] for job in omitted}
        if len(omitted_ids) != len(omitted) or not omitted_ids <= job_ids:
            raise ValueError("duplicate or unknown unassigned job IDs")
        seen, owners = set(), {}
        vehicles = model.get("vehicles")
        if not isinstance(vehicles, list) or not all(isinstance(v, dict) and isinstance(v.get("id"), str) for v in vehicles):
            raise ValueError("invalid model vehicle IDs")
        vehicle_ids = {v["id"] for v in vehicles}
        route_owners = set()
        for route in routes:
            if (not isinstance(route, dict) or not isinstance(route.get("vehicle_id"), str)
                    or route["vehicle_id"] not in vehicle_ids
                    or route["vehicle_id"] in route_owners or not isinstance(route.get("stops"), list)):
                raise ValueError("invalid or duplicate route owner, or missing stops")
            route_owners.add(route["vehicle_id"])
            for stop in route["stops"]:
                job = integer(stop.get("job")) if isinstance(stop, dict) else None
                activity = integer(stop.get("activity")) if isinstance(stop, dict) else None
                if job is None or job >= len(jobs) or activity is None or activity >= len(jobs[job]["activities"]):
                    raise ValueError("unknown job/activity stop index")
                pair = (job, activity)
                if pair in seen or job in owners and owners[job] != route["vehicle_id"]:
                    raise ValueError("duplicate activity or job split across vehicles")
                seen.add(pair)
                owners[job] = route["vehicle_id"]
        expected = {(job, activity) for job, entry in enumerate(jobs) if entry["id"] not in omitted_ids
                    for activity in range(len(entry["activities"]))}
        if seen != expected or {jobs[job]["id"] for job in owners} != job_ids - omitted_ids:
            raise ValueError("assigned job/activity accounting differs from routes and unassigned jobs")
        dispatchable = boolean(solution.get("dispatchable"))
        if dispatchable is None:
            raise ValueError("missing boolean dispatchable flag")
        missing = len(set(required) & omitted_ids)
        values.update(required_jobs=len(required), residual_jobs=len(jobs), assigned_jobs=len(owners), unassigned_jobs=len(omitted_ids),
                      missing_required_jobs=missing, assigned_activity_stops=len(seen),
                      residual_activity_stops=sum(len(job["activities"]) for job in jobs),
                      dispatchable=dispatchable, full_coverage=not omitted_ids and dispatchable,
                      coverage_accounting_consistent=not (missing and dispatchable))
        if missing and dispatchable:
            errors.append("dispatchable=true despite missing required jobs")
    except ValueError as error:
        errors.append(f"coverage accounting: {error}")
        values["coverage_accounting_consistent"] = False
    return values


def inspect_arm(run, number, name, item, record):
    case = run / f"case-{number:02d}"
    directory = case / name
    errors = []
    metrics = object_json(directory / "metrics.json", errors)
    result = object_json(directory / "result.json", errors)
    execution = object_json(case / f"{name}.receipt.json", errors)
    replay = object_json(case / f"{name}-replay.receipt.json", errors)
    replay_output = object_json(case / f"{name}-replay.stdout.log", errors)
    failure = object_json(directory / "failure.json", errors, optional=True)
    expected = item.get("input_original_byte_sha256")
    if not isinstance(expected, str) or re.fullmatch(r"[0-9a-f]{64}", expected) is None:
        errors.append("index has no valid original request SHA256")
        expected = None
    request_hash = saved_hash(directory / "request.json", errors)
    request_matches = request_hash == expected if request_hash and expected else None
    if request_matches is False:
        errors.append("saved request bytes differ from index")
    request_metrics = agreement([match_field(metrics, key, expected, errors) for key in
                                 ("request_sha256", "input_original_byte_sha256")])
    result_hash = saved_hash(directory / "result.json", errors) if result is not None else None
    result_matches = match_field(metrics, "result_sha256", result_hash, errors)
    summary_metrics = record.get("metrics") if isinstance(record, dict) else None
    summary_matches = (equal_json(metrics, summary_metrics)
                       if metrics is not None and isinstance(summary_metrics, dict) else None)
    if summary_matches is not True:
        errors.append("summary/raw metrics mismatch or missing summary metrics")

    model = result.get("residual_problem") if result else None
    if not isinstance(model, dict):
        model = None
        errors.append("missing residual_problem object")
    solution = result.get("solution") if result else None
    counts = coverage(model, solution, errors)
    consistency = [counts["coverage_accounting_consistent"]]
    metrics_solution = metrics.get("solution") if metrics else None
    if isinstance(metrics_solution, dict):
        for key, actual in counts.items():
            if key in ("coverage_accounting_consistent", "full_coverage"):
                continue
            if actual is not None:
                consistency.append(match_field(metrics_solution, key, actual, errors))
    else:
        errors.append("missing metrics solution summary")
        consistency.append(None)
    if counts["full_coverage"] is not None:
        consistency.append(match_field(metrics, "full_coverage", counts["full_coverage"], errors))

    summary_exit = record.get("exit_code") if isinstance(record, dict) else None
    summary_replay = record.get("fresh_replay_exit_code") if isinstance(record, dict) else None
    executed = agreement([receipt_status(execution), summary_exit == 0 if type(summary_exit) is int else None])
    fresh = agreement([receipt_status(replay), summary_replay == 0 if type(summary_replay) is int else None,
                       boolean(replay_output.get("fresh_process_saved_replay")) if replay_output else None,
                       match_field(replay_output, "request_sha256", expected, errors)])
    if executed is not True:
        errors.append("native execution failed, timed out or lacks complete receipt evidence")
    if fresh is not True:
        errors.append("fresh native replay failed or lacks complete receipt/output evidence")
    reported_violations = integer(metrics.get("physical_replay_violations")) if metrics else None
    if reported_violations is None:
        errors.append("missing or invalid reported physical replay count")
    elapsed = metrics.get("full_elapsed_ms") if metrics else None
    within_budget = (elapsed <= 30000 if type(elapsed) in (int, Decimal) and elapsed >= 0 else None)
    if within_budget is not None:
        consistency.append(match_field(metrics, "within_full_budget", within_budget, errors))
    else:
        errors.append("missing or invalid full pipeline elapsed time")
        consistency.append(None)
    artifact_consistency = agreement(consistency)
    physical = reported_violations if agreement([executed, fresh, request_matches, request_metrics,
                       result_matches, summary_matches, artifact_consistency]) is True else None
    fuel_present = (any(vehicle.get("fuel") is not None for vehicle in model["vehicles"])
                    if model is not None and isinstance(model.get("vehicles"), list)
                    and all(isinstance(vehicle, dict) for vehicle in model["vehicles"]) else None)
    values = {"request_sha256": request_hash, "request_sha_matches_index": request_matches,
              "metrics_request_sha_matches_index": request_metrics, "result_sha256": result_hash,
              "result_sha_matches_metrics": result_matches, "summary_metrics_match": summary_matches,
              **counts, "artifact_consistency": artifact_consistency,
              "canonical_world_sha256": metrics.get("canonical_world_sha256") if metrics else None,
              "execution_exit_code": execution.get("exit_code") if execution else None,
              "execution_success": executed, "native_fresh_replay": fresh,
              "reported_physical_replay_violations": reported_violations,
              "physical_replay_violations": physical, "within_full_budget": within_budget,
              "reported_within_full_budget": boolean(metrics.get("within_full_budget")) if metrics else None,
              "fuel_model_present": fuel_present, "execution_receipt": execution,
              "fresh_replay_receipt": replay, "failure": failure, "errors": errors}
    return values, model, metrics


def check_run(run):
    run = Path(run)
    run_errors = []
    index = object_json(run / "input-index.json", run_errors)
    summary = object_json(run / "summary.json", run_errors)
    plan = object_json(run / "plan.json", run_errors)
    requests = index.get("requests") if index else None
    if not isinstance(requests, list):
        return {"run": str(run), "indexed_rows": None, "rows": [],
                "errors": run_errors + ["cannot enumerate indexed requests"]}
    if not requests:
        run_errors.append("index contains no requests")
    index_binding = match_field(plan, "index_sha256", saved_hash(run / "input-index.json", run_errors), run_errors)
    plan_binding = match_field(summary, "plan_sha256", saved_hash(run / "plan.json", run_errors) if plan else None, run_errors)
    records = {}
    summary_results = summary.get("results") if summary else None
    summary_index_consistent = True if isinstance(summary_results, list) else None
    if not isinstance(summary_results, list):
        run_errors.append("missing summary results array")
    for record in summary_results if isinstance(summary_results, list) else []:
        number = integer(record.get("case")) if isinstance(record, dict) else None
        if number is None or number >= len(requests) or number in records:
            run_errors.append("duplicate, invalid or out-of-index summary case")
            summary_index_consistent = False
        else:
            records[number] = record
    rows = []
    for number, item in enumerate(requests):
        errors = []
        record = records.get(number)
        item_valid = isinstance(item, dict)
        if not item_valid:
            errors.append("indexed request is not an object")
            item = {}
        joined = equal_json(record.get("input"), item) if record is not None else None
        if joined is not True:
            errors.append("summary case/input join mismatch or missing indexed summary row")
        raw_arms = record.get("arms") if record else None
        arms, models, metrics = {}, {}, {}
        for name in ARMS:
            arm_record = raw_arms.get(name) if isinstance(raw_arms, dict) else None
            arms[name], models[name], metrics[name] = inspect_arm(run, number, name, item, arm_record)
        paths = (list(itertools.islice(differences(models["baseline"], models["candidate"]), 21))
                 if all(model is not None for model in models.values()) else None)
        models_equal = not paths if paths is not None else None
        worlds = [metrics[name].get("canonical_world_sha256") if metrics[name] else None for name in ARMS]
        world_equal = (worlds[0] == worlds[1] if all(isinstance(value, str) and
                       re.fullmatch(r"[0-9a-f]{64}", value) for value in worlds) else None)
        if world_equal is not True:
            errors.append("canonical metrics world hashes differ or are missing")
        checks = [index_binding, plan_binding, summary_index_consistent, joined, item_valid, models_equal, world_equal]
        for arm in arms.values():
            checks.extend(arm[key] for key in ("request_sha_matches_index", "metrics_request_sha_matches_index",
                                              "result_sha_matches_metrics", "summary_metrics_match", "artifact_consistency"))
        persisted = agreement(checks)
        rows.append({"case": number, "request_directory": item.get("request_directory"),
                     "expected_request_sha256": item.get("input_original_byte_sha256"),
                     "summary_record_present": record is not None, "residual_models_equal": models_equal,
                     "model_difference_paths": paths[:20] if paths is not None else None,
                     "difference_paths_truncated": len(paths) > 20 if paths is not None else None,
                     "metrics_world_equal": world_equal, "constraint_persistence_verified": persisted,
                     "status": "verified" if persisted is True else "mismatch" if persisted is False else "unknown",
                     "arms": arms, "errors": errors, "distance_improvement_percent": None})
    return {"run": str(run), "indexed_rows": len(requests), "rows": rows, "errors": run_errors}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("run", type=Path)
    args = parser.parse_args(argv)
    if args.output.exists():
        raise FileExistsError("preserve existing model-check output")
    report = check_run(args.run)
    report.update({"schema_version": 1, "all_prior_capabilities_certified": False,
                   "scope": ["Whole residual-model equality compares every nested field, not the solutions.",
                             "Exact decimal JSON numbers; object keys unordered; array order and boolean types retained.",
                             "Native verify_replan remains authoritative for request-to-residual and physical correctness.",
                             "Absent fuel is not fuel validation; business-contract objectives are outside this pure-core benchmark.",
                             "A successful model audit may still describe partial coverage or a pipeline overrun; inspect separate flags.",
                             "Source identity qualification is separate; this tool never qualifies a distance gain."]})
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with args.output.open("x", encoding="utf-8") as stream:
        json.dump(report, stream, indent=2, allow_nan=False, default=str)
        stream.write("\n")
    clean = (not report["errors"] and bool(report["rows"]) and all(
        row["status"] == "verified" and not row["errors"]
        and all(not arm["errors"] for arm in row["arms"].values()) for row in report["rows"]))
    return 0 if clean else 1


if __name__ == "__main__":
    raise SystemExit(main())
