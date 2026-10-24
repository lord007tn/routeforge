"""Derive an alternative-places variant of a frozen replan request.

usage: python3 tools/fleet/make-alt-places.py in.json out.json [fraction] [seed]

A seeded `fraction` of eligible jobs gets a second delivery place: one of the
three nearest other locations, with the same windows and service. Jobs with
completed or onboard history, transfer endpoints and committed activities keep
their original definitions. The original file is never modified.
"""
import json
import random
import sys

src, dst = sys.argv[1], sys.argv[2]
fraction = float(sys.argv[3]) if len(sys.argv) > 3 else 0.2
rng = random.Random(int(sys.argv[4]) if len(sys.argv) > 4 else 20261024)
r = json.load(open(src))
p = r["problem"]
dist = p["travel"]["distances_m"]
n = len(p["locations"])
touched = {c["job_id"] for c in r.get("completed") or []}
touched |= {o["job_id"] for s in r["vehicle_states"] for o in s.get("onboard") or []}
touched |= {a["job_id"] for c in r.get("committed_prefixes") or [] for a in c["activities"]}
for t in p.get("transfers") or []:
    touched |= {t.get("from_job_id"), t.get("to_job_id")}
starts = {v["start"] for v in p["vehicles"]} | {v["end"] for v in p["vehicles"]}
nearest = {}
changed = 0
for job in p["jobs"]:
    if job["id"] in touched or rng.random() >= fraction:
        continue
    for a in job["activities"]:
        if a["kind"] != "delivery" or len(a["places"]) != 1:
            continue
        base = a["places"][0]
        loc = base["location"]
        if loc not in nearest:
            row = dist[loc]
            order = sorted((d, j) for j, d in enumerate(row) if j != loc and j not in starts and d is not None)
            nearest[loc] = [j for _, j in order[:3]]
        if not nearest[loc]:
            continue
        alt = dict(base)
        alt["location"] = rng.choice(nearest[loc])
        a["places"].append(alt)
        changed += 1
r["revision"] = r.get("revision", 1)
json.dump(r, open(dst, "w"))
print(json.dumps({"source": src, "output": dst, "jobs": len(p["jobs"]), "activities_with_alternatives": changed}))
