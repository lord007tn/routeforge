"""Run serial rich-fleet activity ladders; generation is not completion evidence."""
import argparse
import json
import math
from pathlib import Path
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--activities", type=int, nargs="+", default=[1000, 10000, 100000, 250000, 500000, 1000000])
    parser.add_argument("--jobs-per-vehicle", type=int, default=8)
    parser.add_argument("--seeds", type=int, nargs="+", default=[1, 2, 3])
    parser.add_argument("--budget-ms", type=int, default=60000)
    parser.add_argument("--timeout", type=float, default=240)
    parser.add_argument("--parallelism", type=int, default=16)
    parser.add_argument("--cpu-set", default="2-17")
    parser.add_argument("--max-iterations", type=int, default=1000000)
    parser.add_argument("--git", default="git")
    parser.add_argument("--binary-source-revision")
    args = parser.parse_args()
    if args.jobs_per_vehicle < 1 or any(n < 2 or n % 2 for n in args.activities):
        parser.error("positive jobs-per-vehicle and even positive activity counts required")
    if len(set(args.activities)) != len(args.activities):
        parser.error("activity counts must be distinct")
    args.output.mkdir(parents=True, exist_ok=False)
    rows = []
    for activities in args.activities:
        jobs = activities // 2
        # Whole five-vehicle groups retain the declared 3:2 cargo/bus mix.
        vehicles = 5 * math.ceil(jobs / (5 * args.jobs_per_vehicle))
        directory = args.output / str(activities)
        command = [sys.executable, str(Path(__file__).with_name("run.py")), str(args.binary.resolve()), str(directory),
            "--jobs", str(jobs), "--trucks", str(vehicles), "--seeds", *map(str, args.seeds),
            "--budget-ms", str(args.budget_ms), "--timeout", str(args.timeout), "--parallelism", str(args.parallelism),
            "--cpu-set", args.cpu_set, "--max-iterations", str(args.max_iterations), "--git", args.git]
        if args.binary_source_revision:
            command += ["--binary-source-revision", args.binary_source_revision]
        row = {"activities": activities, "jobs": jobs, "vehicles": vehicles, "argv": command, "outcome": "not_run"}
        rows.append(row)
        index = args.output / "ladder.json"
        index.write_text(json.dumps(rows, indent=2))
        with (args.output / f"{activities}.stdout").open("wb") as stdout, (args.output / f"{activities}.stderr").open("wb") as stderr:
            result = subprocess.run(command, stdout=stdout, stderr=stderr)
        row.update(returncode=result.returncode, outcome="complete" if result.returncode == 0 else "failed_or_incomplete")
        index.write_text(json.dumps(rows, indent=2))
        print(json.dumps(row), flush=True)
    return 0 if all(row["returncode"] == 0 for row in rows) else 1


if __name__ == "__main__":
    raise SystemExit(main())
