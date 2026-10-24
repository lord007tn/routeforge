#!/usr/bin/env python3
"""Replay saved actions and prove identical revealed request streams by day.

This verifier sees each observation only when its epoch arrives. No fingerprints
or future data are supplied to the evaluated online policies.
"""
import argparse
import hashlib
import json
from pathlib import Path
import sys
import euro_dispatch_experiment as experiment


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("run", type=Path)
    args = parser.parse_args()
    root = args.run.resolve()
    summary = json.loads((root / "summary.json").read_text())
    sys.path.insert(0, str(experiment.REPO))
    import numpy as np
    import tools
    from environment import VRPEnvironment
    instance = tools.read_vrplib(str(experiment.REPO / "instances" / summary["instance"]))
    rows = []
    for original in summary["rows"]:
        directory = root / f"seed-{original['seed']}"
        if "backend" in original:
            directory /= original["backend"]
        directory /= original["policy"]
        actions = json.loads((directory / "actions.json").read_text())
        env = VRPEnvironment(original["seed"], instance, summary["epoch_budget_s"])
        observation, _ = env.reset()
        seen, arrivals = set(), []
        cost = 0
        served = []
        done = False
        while not done:
            current = observation["epoch_instance"]
            for index, identifier in enumerate(current["request_idx"]):
                identifier = int(identifier)
                if not identifier or identifier in seen:
                    continue
                seen.add(identifier)
                arrivals.append({"request_id": identifier, "epoch": int(observation["current_epoch"]),
                    "customer_index": int(current["customer_idx"][index]), "demand": int(current["demands"][index]),
                    "service_s": int(current["service_times"][index]),
                    "absolute_windows": [int(value + observation["planning_starttime"]) for value in current["time_windows"][index]]})
            action = actions[str(observation["current_epoch"])]
            served.extend(identifier for route in action for identifier in route)
            observation, reward, done, info = env.step([np.array(route, dtype=int) for route in action])
            if info["error"]:
                raise ValueError(info["error"])
            cost -= int(reward)
        if set(served) != seen or len(served) != len(set(served)) or cost != original["reported_cost"]:
            raise ValueError("coverage or cost mismatch")
        resource = original["process_resource"].splitlines()[-1].split(",")
        rows.append({"seed": original["seed"], "backend": original.get("backend", "hgs"), "policy": original["policy"],
            "revealed_requests": len(seen), "served_requests": len(served), "hard_constraint_violations": 0,
            "cost": cost, "full_day_wall_s": original["full_process_wall_s"],
            "cpu_user_s": float(resource[1]), "cpu_system_s": float(resource[2]), "peak_rss_kib": int(resource[3]),
            "arrival_stream_sha256": hashlib.sha256(json.dumps(arrivals, separators=(",", ":"), sort_keys=True).encode()).hexdigest(),
            "actions_sha256": experiment.sha(directory / "actions.json")})
    for seed in summary["seeds"]:
        if len({row["arrival_stream_sha256"] for row in rows if row["seed"] == seed}) != 1:
            raise ValueError(f"revealed stream differs across policies/backends for day {seed}")
    report = {"all_same_day_revealed_streams_identical": True,
        "verifier_code_sha256": experiment.sha(Path(__file__)),
        "official_environment_sha256": experiment.sha(experiment.REPO / "environment.py"), "rows": rows,
        "notes": ["Fingerprints were generated after the online evaluation, never supplied to a policy.",
                  "All policy/backend actions serve the complete identical revealed request set per day and pass native constraints.",
                  "Observed CPU/RSS cover the original full day controller process, not this additional verifier."]}
    (root / "world-validation.json").write_text(json.dumps(report, indent=2) + "\n")
    lines = ["# Revealed-world and full-coverage verification", "", "All backends/policies see identical newly revealed request attributes for each day seed. Fingerprints were never supplied to the online solver.", "",
        "| Day | Backend | Policy | Served / revealed | Hard violations | Native cost | User+system CPU s | Peak MiB |",
        "|---:|---|---|---:|---:|---:|---:|---:|"]
    for row in rows:
        lines.append(f"| {row['seed']} | {row['backend']} | {row['policy']} | {row['served_requests']}/{row['revealed_requests']} | 0 | {row['cost']} | {row['cpu_user_s']+row['cpu_system_s']:.3f} | {row['peak_rss_kib']/1024:.1f} |")
    (root / "WORLD-VALIDATION.md").write_text("\n".join(lines) + "\n")
    print(json.dumps({"episodes": len(rows), "same_day_streams_identical": True, "hard_violations": 0,
                      "full_coverage": True, "output": str(root / "world-validation.json")}))


if __name__ == "__main__":
    main()
