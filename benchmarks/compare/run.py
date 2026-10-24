"""Run the solver comparison: every solver on every instance, same CPU, same budget.

usage: run.py OUT.jsonl INSTANCE_DIR SET [SET ...] [--solvers a,b] [--cpus 2,6] [--seed 1]

Sets: vrptw100, vrptw200, vrptw400, vrptw600, vrptw800, vrptw1000 and the same for
pdptw. 100-customer sets are complete (56 instances each); larger sets take the first
instance of each class (C1/C2/R1/R2/RC1/RC2), plus the sixth at 200 customers.

Budget: max(10, customers / 10) seconds per run. Each instance is pinned to one CPU
and all solvers run on it one after another, so per-instance comparisons share the
same core. Results are appended; runs already in OUT are skipped (resumable).
"""
from __future__ import annotations

import argparse
import json
import queue
import subprocess
import sys
import threading
from pathlib import Path

HERE = Path(__file__).resolve().parent
CLASSES = {"vrptw": ["C1", "C2", "R1", "R2", "RC1", "RC2"], "pdptw": ["lc1", "lc2", "lr1", "lr2", "lrc1", "lrc2"]}


def instance_set(root: Path, name: str) -> list[Path]:
    kind, size = name[:5], int(name[5:])
    if kind == "vrptw" and size == 100:
        return sorted((root / "VRPTW/Solomon").glob("*.vrp"))
    if kind == "pdptw" and size == 100:
        return sorted((root / "PDPTW/Li100").glob("*.vrp"))
    tag = size // 100
    folder = {"vrptw": root / "VRPTW" / (f"GH{size}" if size < 1000 else ""),
              "pdptw": root / "PDPTW" / (f"Li{size}" if size < 1000 else "")}[kind]
    picks = [1, 6] if size == 200 else [1]
    out = []
    for c in CLASSES[kind]:
        for k in picks:
            for p in folder.glob(f"{c}_{tag}_{k}.vrp"):
                out.append(p)
            for p in folder.glob(f"{c.upper()}_{tag}_{k}.vrp"):
                if p not in out:
                    out.append(p)
    return sorted(out)


def budget(path: Path) -> float:
    n = 0
    for line in path.read_text().splitlines():
        if line.upper().startswith("DIMENSION"):
            n = int(line.split(":")[1]) - 1
            break
    return float(max(10, n // 10))


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("out", type=Path)
    ap.add_argument("root", type=Path)
    ap.add_argument("sets", nargs="+")
    ap.add_argument("--solvers", default="routeforge,ortools,pyvrp,vroom")
    ap.add_argument("--cpus", default="2,6,10,14,18,22")
    ap.add_argument("--seed", type=int, default=1)
    args = ap.parse_args()
    solvers = args.solvers.split(",")
    done = set()
    if args.out.exists():
        for line in args.out.read_text().splitlines():
            r = json.loads(line)
            done.add((r["instance"], r["solver"], r["seed"]))
    work: queue.Queue = queue.Queue()
    paths = [p for s in args.sets for p in instance_set(args.root, s)]
    # Largest first so the long runs do not trail at the end.
    for p in sorted(paths, key=budget, reverse=True):
        work.put(p)
    lock = threading.Lock()

    def lane(cpu: str) -> None:
        while True:
            try:
                path = work.get_nowait()
            except queue.Empty:
                return
            seconds = budget(path)
            for name in solvers:
                key = (path.stem, name, args.seed)
                if key in done:
                    continue
                cmd = ["taskset", "-c", cpu, sys.executable, str(HERE / "run_one.py"), name, str(path), str(seconds), str(args.seed)]
                try:
                    proc = subprocess.run(cmd, capture_output=True, text=True, timeout=3 * seconds + 120, cwd=HERE)
                    line = proc.stdout.strip().splitlines()[-1] if proc.stdout.strip() else json.dumps(
                        {"instance": path.stem, "solver": name, "seed": args.seed, "feasible": False,
                         "error": proc.stderr[-400:]})
                except subprocess.TimeoutExpired:
                    line = json.dumps({"instance": path.stem, "solver": name, "seed": args.seed,
                                       "feasible": False, "error": "timeout"})
                record = json.loads(line)
                record["cpu"] = int(cpu)
                with lock:
                    with args.out.open("a") as f:
                        f.write(json.dumps(record) + "\n")
                    print(f"{record.get('instance')} {name} feasible={record.get('feasible')} "
                          f"cost={record.get('cost')} gap={record.get('gap_pct')}", flush=True)

    threads = [threading.Thread(target=lane, args=(c,)) for c in args.cpus.split(",")]
    for t in threads:
        t.start()
    for t in threads:
        t.join()


if __name__ == "__main__":
    main()
