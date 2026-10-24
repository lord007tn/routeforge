#!/usr/bin/env python3
"""Matched-budget standalone small-fleet route-pool experiments."""
import argparse
import json
import shutil
import subprocess
import sys
from pathlib import Path

LAB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(LAB / "benchmarks"))
from common import sha, write
from run import measure
from rich_check import check


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", type=Path, required=True)
    ap.add_argument("--name", required=True)
    ap.add_argument("--seconds", type=float, default=5)
    ap.add_argument("--seeds", nargs="+", type=int, default=[42,43,44])
    ap.add_argument("--cpu-offset", type=int, default=4)
    ap.add_argument("--warm", action="store_true")
    args = ap.parse_args()
    root = LAB / "results/competition-round3/root-pool" / args.name
    root.mkdir(parents=True, exist_ok=False)
    binary = root / "bin" / sha(args.binary) / "route_pool"
    binary.parent.mkdir(parents=True)
    shutil.copy2(args.binary, binary); binary.chmod(0o755)
    for name in ["src/route_pool.rs", "examples/route_pool.rs"]:
        dest = root / "source" / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(LAB / "engines/routeforge-v3" / name, dest)
    original = LAB / "results/competition-round2/final-cd714-newyork30/project-new-york--candidate--seed42"
    rows=[]
    for seed in args.seeds:
        p=json.loads((original/"input.json").read_text())
        p["config"].update(seed=seed, time_limit_ms=round(args.seconds*1000), parallelism=1)
        dest=root/f"seed{seed}";dest.mkdir()
        inp=dest/"input.json"; out=dest/"solution.json";write(inp,p)
        command=[str(binary),"solve",str(inp),str(out)]
        if args.warm: command=[str(binary),"improve",str(inp),str(original/"solution.json"),str(out)]
        row={"seed":seed,"binary_sha256":sha(binary),"input_sha256":sha(inp),
             "mode":"warm" if args.warm else "cold","budget_s":args.seconds,
             "source_observed_sha256":{str(x.relative_to(root)):sha(x) for x in (root/"source").rglob("*.rs")}}
        row.update(measure(command,dest,args.seconds+10,1,8,args.cpu_offset))
        if row["exit_code"]==0 and not row["external_timeout"]:
            s=json.loads(out.read_text()); row["validation"]=check(p,s)
            row["cost"]=s["objective_cost"];row["complete"]=not s["unassigned"]
            replay=subprocess.run([str(binary),"validate",str(inp),str(out)],capture_output=True,text=True)
            row["rust_replay_exit_code"]=replay.returncode
            assert replay.returncode==0 and row["validation"]["valid"]
            row["diagnostics"]=[json.loads(line) for line in (dest/"stdout.txt").read_text().splitlines() if line.startswith("{")]
        write(dest/"receipt.json",row);rows.append(row);write(root/"summary.json",rows)
        print(json.dumps({k:row.get(k) for k in ["seed","mode","cost","complete","wall_s","external_timeout","exit_code","diagnostics"]}),flush=True)


if __name__=="__main__": main()
