"""Ascending, serial scale matrix. Every requested rung remains in the ledger."""
import argparse
import json
from pathlib import Path
import subprocess
import sys

from shapes import PROFILES, RUNGS


def allocation(size):
    for threshold, budget in [(100, 1000), (1000, 10000), (10000, 10000),
            (25000, 15000), (50000, 20000), (100000, 30000),
            (250000, 60000), (500000, 120000), (1000000, 240000)]:
        if size <= threshold:
            return budget
    raise ValueError("rung exceeds the registered million target")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--profiles", nargs="+", choices=PROFILES, default=list(PROFILES))
    parser.add_argument("--sizes", nargs="+", type=int, default=list(RUNGS))
    parser.add_argument("--seeds", nargs="+", type=int, default=[1, 2, 3])
    parser.add_argument("--parallelism", type=int, default=16)
    parser.add_argument("--cpu-set", default="2-17")
    parser.add_argument("--memory-mib", type=int, default=18432)
    parser.add_argument("--git", default="git")
    parser.add_argument("--binary-source-revision", required=True)
    args = parser.parse_args()
    if args.sizes != list(RUNGS[:len(args.sizes)]):
        parser.error("select an ascending prefix beginning 10, 100, 1000; rungs cannot be skipped")
    args.output.mkdir(parents=True, exist_ok=False)
    ledger = {"schema_version": 1, "kind": "serial_scale_matrix",
        "construction_only": True, "cases": []}
    for size in args.sizes:
        for profile in args.profiles:
            budget = allocation(size)
            command = [sys.executable, str(Path(__file__).with_name("run.py")), str(args.binary.resolve()),
                str(args.output / profile / str(size)), "--profile", profile, "--size", str(size),
                "--seeds", *map(str, args.seeds), "--budget-ms", str(budget),
                "--timeout", str(max(60, 2 * budget / 1000 + 60)), "--kernel", "1",
                "--parallelism", str(args.parallelism), "--cpu-set", args.cpu_set,
                "--memory-mib", str(args.memory_mib), "--max-iterations", "0", "--summary-replay",
                "--git", args.git, "--binary-source-revision", args.binary_source_revision]
            ledger["cases"].append({"profile": profile, "rung": size, "argv": command, "outcome": "not_run"})
    index = args.output / "matrix.json"
    index.write_text(json.dumps(ledger, indent=2))
    for case in ledger["cases"]:
        tag = f"{case['rung']}-{case['profile']}"
        case["outcome"] = "running"
        index.write_text(json.dumps(ledger, indent=2))
        with (args.output / f"{tag}.stdout").open("wb") as stdout, (args.output / f"{tag}.stderr").open("wb") as stderr:
            result = subprocess.run(case["argv"], stdout=stdout, stderr=stderr)
        case.update(returncode=result.returncode,
            outcome="complete" if result.returncode == 0 else "failed_or_incomplete")
        results_path = args.output / case["profile"] / str(case["rung"]) / "results.json"
        rows = json.loads(results_path.read_text()) if results_path.exists() else []
        def accepted(row):
            if case["profile"] == "single-route-day" and row.get("workload_contract", {}).get("single_vehicle_service_bound_exceeds_shift"):
                return row["verified"] and row["dispatchable"] is False and row["unassigned"] > 0 and row["used_trucks"] <= 1
            return row.get("complete") is True
        case["expectation_met"] = len(rows) == len(args.seeds) and all(accepted(row) for row in rows)
        if case["profile"] == "single-route-day" and case["expectation_met"] and result.returncode != 0:
            case["outcome"] = "verified_overload"
        index.write_text(json.dumps(ledger, indent=2))
        print(json.dumps({k: v for k, v in case.items() if k != "argv"}), flush=True)
    return 0 if all(c["expectation_met"] for c in ledger["cases"]) else 1


if __name__ == "__main__":
    raise SystemExit(main())
