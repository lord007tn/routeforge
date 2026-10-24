#!/usr/bin/env python3
"""Regenerate plans against immutable archived live requests after an engine fix.

The raw request bytes and their predecessor hints are preserved. Initial-plan
timings remain explicitly attributed to the archived engine, not this replay.
"""
import argparse
from datetime import datetime, timezone
from pathlib import Path
import shutil
import time
import live_stress as replay


def archived_origin(report, case=None):
    """Preserve the producing engine when replaying an already replayed archive."""
    if case is not None:
        return case.get("initial_run_engine_sha256", report["engine_sha256"])
    return report.get("archived_predecessor_hint_engine_sha256", report["engine_sha256"])


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source",type=Path,required=True)
    parser.add_argument("--engine",type=Path,default=replay.LAB/"engines/routeforge-v3/bin/routeforge")
    parser.add_argument("--run-name",required=True)
    parser.add_argument("--cores",default="16-19")
    args=parser.parse_args()
    source=args.source.resolve()
    old=replay.load(source/"summary.json")
    root=replay.LAB/"results/live-stress"/args.run_name
    root.mkdir(parents=True,exist_ok=True)
    digest=replay.sha(args.engine)
    engine=root/"bin"/digest/"routeforge"
    engine.parent.mkdir(parents=True,exist_ok=True)
    shutil.copy2(args.engine,engine);engine.chmod(0o755)
    report={"created_utc":datetime.now(timezone.utc).isoformat(),"engine_sha256":digest,
        "cpu_affinity":args.cores,"initial_budget_ms":old["initial_budget_ms"],
        "replan_budget_ms":old["replan_budget_ms"],"simulation":old["simulation"],
        "archived_request_source":str(source.relative_to(replay.LAB)),
        "archived_predecessor_hint_engine_sha256":archived_origin(old),
        "notes":["Request bytes are identical to archived snapshots. Predecessor plans are scheduling hints from the archived engine; only newly regenerated and independently validated outputs count here.",
                 "Initial solve metrics below retain their explicit archived-engine attribution; initial solves were not rerun."],
        "cases":[],"observed_latency":{}}
    latencies=[]
    for old_case in old["cases"]:
        case={key:value for key,value in old_case.items() if key!="waves"}
        case["initial_run_engine_sha256"]=archived_origin(old,old_case)
        case["waves"]=[];report["cases"].append(case)
        for old_wave in old_case["waves"]:
            row={key:value for key,value in old_wave.items() if key not in {"modes","same_residual_constraints"}}
            row["modes"]={};case["waves"].append(row)
            directory=root/case["name"]/f"wave-{row['wave']:02d}"
            directory.mkdir(parents=True,exist_ok=True)
            warm=None
            for mode in ["warm","cold"]:
                original=source/case["name"]/f"wave-{row['wave']:02d}"/f"{mode}.request.json"
                request_path,result_path=directory/f"{mode}.request.json",directory/f"{mode}.result.json"
                started=time.perf_counter();shutil.copyfile(original,request_path)
                copied=time.perf_counter()-started
                execution=replay.invoke(engine,["replan",request_path,result_path],directory/f"{mode}-run",60,args.cores)
                if execution["exit_code"]!=0:
                    row["modes"][mode]={"process":execution,"input_write_s":copied}
                    continue
                result=replay.load(result_path)
                validation=replay.invoke(engine,["validate-replan",request_path,result_path],directory/f"{mode}-validation",60,args.cores)
                values=replay.metrics(result,execution,validation)
                values.update({"input_write_s":copied,"input_sha256":replay.sha(request_path),
                    "input_matches_archived_sha256":replay.sha(request_path)==replay.sha(original),
                    "timings":result.get("timings",{})})
                row["modes"][mode]=values;latencies.append(execution["wall_s"])
                if mode=="warm":warm=result
                elif warm:row["same_residual_constraints"]=warm["residual_problem"]==result["residual_problem"]
            print({"case":case["name"],"wave":row["wave"],"valid":{mode:v.get("constraint_replay_valid") for mode,v in row["modes"].items()}},flush=True)
            replay.save(root/"summary.json",report)
    report["observed_latency"]={"samples":len(latencies),"min_wall_s":min(latencies,default=None),
        "max_wall_s":max(latencies,default=None),"nearest_rank_p95_wall_s":replay.percentile(latencies,.95),
        "includes":"Request read, residual compilation, solving, internal verification, output write; external verification reported separately.",
        "interpretation":"Small archived-event replay sample, not a production SLO."}
    replay.save(root/"summary.json",report);replay.write_markdown(root,report)
    with (root/"REPORT.md").open("a",encoding="utf-8") as stream:
        origins=sorted({case["initial_run_engine_sha256"] for case in report["cases"]})
        stream.write("\nArchived predecessor hints came from engine `"+archived_origin(old)+"`; inherited initial-solve metrics retain their producing engines: `"+"`, `".join(origins)+"`. The immediate request archive is `"+report["archived_request_source"]+"`. Raw requests were replayed byte-for-byte; newly produced results use the engine SHA above.\n")
    print(root/"summary.json",flush=True)


if __name__=="__main__":main()
