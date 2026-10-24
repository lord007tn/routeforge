#!/usr/bin/env python3
"""Recheck immutable saved live plans with an identified packaged verifier.

This command never reruns search or attributes historical timings to a newer
binary. It saves exact input/output hashes, verifier identity and process logs.
"""
import argparse
from datetime import datetime, timezone
from pathlib import Path
import shutil

import active_stress as bounded

LAB = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, nargs="+", required=True)
    parser.add_argument("--engine", type=Path, default=LAB / "engines/routeforge-v3/bin/routeforge")
    parser.add_argument("--expected-sha256", required=True)
    parser.add_argument("--run-name", required=True)
    parser.add_argument("--cores", default="16-19")
    args = parser.parse_args()
    digest = bounded.sha(args.engine)
    if digest != args.expected_sha256:
        raise SystemExit(f"Unexpected verifier SHA256: {digest}")
    output = LAB / "results/release" / args.run_name
    engine = output / "bin" / digest / "routeforge"
    engine.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(args.engine, engine)
    engine.chmod(0o755)
    report = {
        "created_utc": datetime.now(timezone.utc).isoformat(),
        "verifier_binary_sha256": digest,
        "cpu_affinity": args.cores,
        "search_rerun": False,
        "notes": ["Original performance measurements retain their producer binary identity.",
                  "Each saved result is checked in a new bounded validate-replan process."],
        "rows": [],
    }
    for source in args.source:
        source = source.resolve()
        producer = bounded.load(source / "summary.json")["engine_sha256"]
        for result in sorted(source.rglob("*.result.json")):
            request = result.with_name(result.name.replace(".result.json", ".request.json"))
            if not request.is_file():
                raise SystemExit(f"Missing request counterpart: {request}")
            relative = result.relative_to(source)
            prefix = output / "live-validation" / source.parent.name / source.name / relative.with_suffix("")
            prefix.parent.mkdir(parents=True, exist_ok=True)
            execution = bounded.invoke(engine, ["validate-replan", request, result], prefix, args.cores)
            row = {
                "producer_binary_sha256": producer,
                "request": str(request.relative_to(LAB)),
                "request_sha256": bounded.sha(request),
                "result": str(result.relative_to(LAB)),
                "result_sha256": bounded.sha(result),
                "verification": execution,
                "valid": execution["exit_code"] == 0,
            }
            report["rows"].append(row)
            bounded.save(output / "live-validation.json", report)
            print({"result": row["result"], "valid": row["valid"], "wall_s": execution["wall_s"]}, flush=True)
    report["total_results"] = len(report["rows"])
    report["valid_results"] = sum(row["valid"] for row in report["rows"])
    bounded.save(output / "live-validation.json", report)
    (output / "LIVE-VALIDATION.md").write_text(
        "# Packaged verifier replay\n\n"
        f"Verifier SHA256: `{digest}`.\n\n"
        f"Independently accepted saved plans: {report['valid_results']}/{report['total_results']}. "
        "No search was rerun. Performance timings remain attributed to each recorded producer binary; "
        "these receipts confirm that the packaged engine accepts the same constraints and output bytes. "
        "Raw process logs and exact request/result SHA256 identities are in live-validation.json.\n",
        encoding="utf-8",
    )
    if not report["rows"] or report["valid_results"] != report["total_results"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
