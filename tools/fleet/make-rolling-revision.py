"""Next live revision from a verified replan result (rolling-horizon test input).

usage: python3 tools/fleet/make-rolling-revision.py request.json result.json out.json T [seed]

Observed history up to T follows the verified plan exactly:
- visits departed by T are completed (activities with odometers, handovers);
- a vehicle between two visits at T is observed at a virtual travel node at
  that fraction of the leg (LIVE.md: a mid-road position must be an oracle
  node); a vehicle that has arrived at a visit is observed at its location;
- onboard loads, fuel, current driver, consumed stops/distance and visited
  places carry forward; the next planned activity is committed (accepted).
Partial service or refuelling is not representable: a service under way at T
is observed as finished at T (an early finish), a refuel in progress as the
fuel level on arrival. Live events at T: new bookings cloned from untouched jobs
with later windows (made required), cancellations (removed from the required
set), congestion from T+15 min, two road closures between original nodes, and
breakdowns of a few idle vehicles. Synthetic; inputs are never modified.

Environment: CONGESTION (duration multiplier, default 1.3; 1.0 disables it)
and CONGESTION_AFTER_S (start offset after T, default 900).
"""
import copy
import json
import random
import sys

req_path, res_path, out_path, T = sys.argv[1], sys.argv[2], sys.argv[3], float(sys.argv[4])
rng = random.Random(int(sys.argv[5]) if len(sys.argv) > 5 else 20261024)
r0 = json.load(open(req_path))
res = json.load(open(res_path))
p = copy.deepcopy(r0["problem"])
sol = res["solution"]
travel = p["travel"]
assert travel["kind"] == "matrix", "virtual nodes need a matrix oracle"
D, Tm = travel["distances_m"], travel["durations_s"]
n0 = len(p["locations"])
jobs = {j["id"]: j for j in p["jobs"]}
states = {s["vehicle_id"]: copy.deepcopy(s) for s in r0["vehicle_states"]}
completed = list(r0.get("completed") or [])
done = {(c["job_id"], c["activity_id"]) for c in completed}
handovers = list(r0.get("completed_driver_handovers") or [])
commitments = {c["vehicle_id"]: c for c in r0.get("committed_prefixes") or []}
assignments = {a["vehicle_id"]: a for a in (p.get("driver_policy") or {}).get("assignments", [])}
fuel_models = {v["id"]: v["fuel"] for v in p["vehicles"] if v.get("fuel")}
onboard = {vid: {o["job_id"]: list(o["load"]) for o in s.get("onboard") or []} for vid, s in states.items()}
dims = len(p["resources"])
virtual = []  # (name, from, to, fraction)
early_finish = 0
new_commits, kinds = {}, {}


def virtual_node(vid, a, b, f):
    """Location index part-way along a->b; leaving it continues through b."""
    k = n0 + len(virtual)
    virtual.append((f"virtual-{vid}", a, b, f))
    return k


def idle(vid):
    return fuel_models[vid].get("idle_litres_per_hour", 0.0) / 3600.0 if vid in fuel_models else 0.0


def fuel_on_arrival(vid, v):
    """Fuel when arriving at visit v, from its published after-visit fuel."""
    if v.get("fuel_after_l") is None:
        return None
    if v["kind"] == "refuel":
        return v["fuel_after_l"] - v["fuel_added_l"] + idle(vid) * (v["service_start_s"] - v["arrival_s"])
    if v["kind"] == "end":
        return v["fuel_after_l"]
    return v["fuel_after_l"] + idle(vid) * (v["departure_s"] - v["arrival_s"])


for route in sol["routes"]:
    vid = route["vehicle_id"]
    s = states[vid]
    visits = route["visits"]
    if visits[0]["departure_s"] > T + 1e-9:
        kinds[vid] = "not_started"
        continue
    odo = s.get("distance_consumed_m") or 0.0
    k = 1
    last = visits[0]
    in_service = lambda v: v["kind"] == "activity" and v["service_start_s"] <= T + 1e-9 < v["departure_s"]
    while k < len(visits) and (visits[k]["departure_s"] <= T + 1e-9 or in_service(visits[k])):
        v = dict(visits[k])
        if in_service(v):
            # Service under way at T is observed as finished at T (an early
            # finish); partial service is not representable.
            v["departure_s"] = T
            early_finish += 1
        odo += v["distance_from_previous_m"]
        if v["kind"] == "activity":
            completed.append({"vehicle_id": vid, "job_id": v["job_id"], "activity_id": v["activity_id"],
                              "place_index": v["place_index"], "departure_s": v["departure_s"],
                              "distance_consumed_m": odo})
            done.add((v["job_id"], v["activity_id"]))
            act = next(a for a in jobs[v["job_id"]]["activities"] if a["id"] == v["activity_id"])
            cur = onboard[vid].get(v["job_id"]) or [0.0] * dims
            cur = [x + y for x, y in zip(cur, act["load_change"])]
            if all(abs(x) <= 1e-9 for x in cur):
                onboard[vid].pop(v["job_id"], None)
            else:
                onboard[vid][v["job_id"]] = cur
            s["stops_consumed"] = s.get("stops_consumed", 0) + 1
            if v["location"] not in s["visited_locations"]:
                s["visited_locations"].append(v["location"])
        elif v["kind"] == "driver_handover":
            prev = s.get("current_driver_id") or assignments[vid]["initial_driver_id"]
            handovers.append({"vehicle_id": vid, "handover_id": v["handover_id"], "from_driver_id": prev,
                              "to_driver_id": v["driver_id"], "location": v["location"],
                              "service_start_s": v["service_start_s"], "departure_s": v["departure_s"]})
            s["current_driver_id"] = v["driver_id"]
        last = v
        k += 1
    if s.get("route_started_at_s") is None:
        s["route_started_at_s"] = visits[0]["departure_s"]
    s["available_from_s"] = T
    if k >= len(visits):  # route finished by T
        kinds[vid] = "finished"
        s["location"] = last["location"]
        s["distance_consumed_m"] = odo
        if last.get("fuel_after_l") is not None:
            s["fuel_l"] = max(fuel_models[vid]["reserve_l"], last["fuel_after_l"] - idle(vid) * (T - last["arrival_s"]))
        continue
    nxt = visits[k]
    fuel_last = last.get("fuel_after_l")
    if last["departure_s"] >= T - 1e-9:  # a service just observed as finished at T
        kinds[vid] = "finished_service_at_T"
        s["location"] = last["location"]
        s["distance_consumed_m"] = odo
        if fuel_last is not None:
            s["fuel_l"] = max(fuel_models[vid]["reserve_l"], fuel_last)
        target = nxt
    elif nxt["arrival_s"] <= T + 1e-9:  # arrived at the next visit, not yet departed
        kinds[vid] = "at_" + nxt["kind"]
        s["location"] = nxt["location"]
        s["distance_consumed_m"] = odo + nxt["distance_from_previous_m"]
        arrival_fuel = fuel_on_arrival(vid, nxt)
        if arrival_fuel is not None:
            s["fuel_l"] = max(fuel_models[vid]["reserve_l"], arrival_fuel - idle(vid) * (T - nxt["arrival_s"]))
        target = nxt
    else:  # between visits: virtual node at the elapsed fraction of the leg
        kinds[vid] = "mid_leg_to_" + nxt["kind"]
        span = nxt["arrival_s"] - last["departure_s"]
        f = 0.0 if span <= 1e-9 else min(0.999, max(0.0, (T - last["departure_s"]) / span))
        s["location"] = virtual_node(vid, last["location"], nxt["location"], f)
        s["distance_consumed_m"] = odo + f * nxt["distance_from_previous_m"]
        arrival_fuel = fuel_on_arrival(vid, nxt)
        if fuel_last is not None and arrival_fuel is not None:
            leg = fuel_last - (arrival_fuel if nxt["kind"] != "refuel" else nxt["fuel_after_l"] - nxt["fuel_added_l"])
            s["fuel_l"] = max(fuel_models[vid]["reserve_l"], fuel_last - f * max(0.0, leg))
        target = nxt
    nxt_act = next((v for v in visits[k:] if v["kind"] == "activity"), None)
    if nxt_act is not None and (target["kind"] in ("activity", "driver_wait") or kinds[vid] == "finished_service_at_T"):
        new_commits[vid] = {"vehicle_id": vid, "activities": [
            {"job_id": nxt_act["job_id"], "activity_id": nxt_act["activity_id"], "place_index": nxt_act["place_index"]}]}
for vid, s in states.items():
    s["onboard"] = [{"job_id": j, "load": load} for j, load in onboard[vid].items()]
    if s["onboard"] or s.get("route_started_at_s") is not None:
        s["available_from_s"] = T
    else:
        s["available_from_s"] = max(T, s["available_from_s"])
    if vid in fuel_models and s.get("fuel_l") is None and s.get("route_started_at_s") is not None:
        s["fuel_l"] = fuel_models[vid]["initial_l"]
# Virtual travel nodes: leaving one continues the interrupted leg through its target.
for name, a, b, f in virtual:
    p["locations"].append(name)
for M in (D, Tm):
    n = len(M)
    for row in M:
        row.extend([None] * len(virtual))
    for name, a, b, f in virtual:
        rest = (1 - f) * M[a][b]
        M.append([None if M[b][x] is None else rest + M[b][x] for x in range(n)] + [None] * len(virtual))
    for i, (name, a, b, f) in enumerate(virtual):
        k = n + i
        M[k][k] = 0.0
        for x in range(n):
            if M[x][a] is not None:
                M[x][k] = M[x][a] + f * M[a][b]
# Commitments: unfinished earlier ones, then the next planned activity.
commits = []
for vid in sorted(set(commitments) | set(new_commits)):
    old = [a for a in commitments.get(vid, {}).get("activities", []) if (a["job_id"], a["activity_id"]) not in done]
    acts = old or new_commits.get(vid, {}).get("activities", [])
    if acts:
        commits.append({"vehicle_id": vid, "activities": acts})
committed_jobs = {a["job_id"] for c in commits for a in c["activities"]}
# Live events.
touched = {c["job_id"] for c in completed} | committed_jobs | {j for o in onboard.values() for j in o}
for t in p.get("transfers") or []:
    touched |= {t["from_job_id"], t["to_job_id"]}
free = [j for j in p["jobs"] if j["id"] not in touched]
cancel = [j["id"] for j in rng.sample(free, max(1, len(free) // 200))]
cancelled = set(cancel)
templates = [j for j in free if j["id"] not in cancelled
             and all(abs(x) <= 1e-9 for x in j.get("initial_load", [])) and not j.get("cargo_exposure")]
added = []
for k, tpl in enumerate(rng.sample(templates, max(1, len(templates) // 100))):
    job = copy.deepcopy(tpl)
    job["id"] = f"rt-{k:05d}"
    earliest = min(w["start_s"] for a in job["activities"] for pl in a["places"] for w in pl["windows"])
    shift = max(0.0, T + 900.0 - earliest)
    for a in job["activities"]:
        for pl in a["places"]:
            for w in pl["windows"]:
                w["start_s"] += shift
                w["end_s"] += shift
    added.append(job)
p["jobs"].extend(added)
if p.get("required_job_ids"):
    p["required_job_ids"] = [j for j in p["required_job_ids"] if j not in cancelled] + [j["id"] for j in added]
horizon = max(v["shift"]["end_s"] for v in p["vehicles"])
p.setdefault("conditions", [])
import os
congestion = float(os.environ.get("CONGESTION", "1.3"))
if congestion != 1.0:
    delay = float(os.environ.get("CONGESTION_AFTER_S", "900"))
    p["conditions"].append({"kind": "traffic", "start_s": T + delay, "end_s": min(horizon, T + delay + 2700.0),
                            "duration_multiplier": congestion, "source": "synthetic live congestion"})
for _ in range(2):
    a, b = rng.randrange(1, n0), rng.randrange(1, n0)
    if a != b:
        p["conditions"].append({"kind": "traffic", "start_s": T, "end_s": min(horizon, T + 1800.0),
                                "arc": [a, b], "closed": True, "source": "synthetic live road closure"})
idle_vehicles = [vid for vid, s in states.items() if kinds.get(vid, "not_started") == "not_started"
                 and not s["onboard"] and vid not in commitments and s.get("route_started_at_s") is None]
broken = rng.sample(idle_vehicles, min(len(idle_vehicles), max(1, len(states) // 100)))
for vid in broken:
    states[vid]["available"] = False
r1 = {"schema_version": r0.get("schema_version", 1), "revision": r0.get("revision", 1) + 1,
      "previous_revision": r0.get("revision", 1), "now_s": T, "problem": p,
      "previous_solution": sol, "vehicle_states": [states[v["id"]] for v in p["vehicles"]],
      "completed": completed, "completed_driver_handovers": handovers,
      "cancelled_job_ids": cancel, "committed_prefixes": commits}
json.dump(r1, open(out_path, "w"))
from collections import Counter
print(json.dumps({"now_s": T, "completed_activities": len(completed), "virtual_nodes": len(virtual),
                  "services_observed_finished_at_T": early_finish,
                  "vehicle_states": dict(Counter(kinds.values())),
                  "onboard_jobs": sum(len(o) for o in onboard.values()), "commitments": len(commits),
                  "new_jobs": len(added), "cancelled": len(cancel), "broken_vehicles": len(broken)}))
