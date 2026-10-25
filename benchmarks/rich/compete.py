"""Solve a rich RouteForge problem with another solver on the subset it models.

usage: compete.py SOLVER PROBLEM.json SECONDS PLAN_OUT.json

SOLVER is ortools, vroom or pyvrp. Every adapter receives the common subset:

* vehicles: start and end depot, shift, capacity in every resource, maximum
  route duration, per-vehicle cost rates when declared (fixed, per metre, per
  second; arc-based, so waiting is not priced), and a `fridge` skill on
  refrigerated vans (PyVRP's open-source edition has no skills; its adapter
  emulates this one with routing profiles); PyVRP also takes reloads at the
  vehicle's depot;
* jobs: depot deliveries and pickup-and-drop trips with service times and every
  time window (PyVRP takes one window per stop: the hull of the windows);
* travel: free-flow integer matrices, durations rounded up so the other solver
  never assumes a faster leg than RouteForge's model.

Not modelled by these adapters: passenger groups and no-mixing, ride-time
limits, cargo classes, cargo age, fuel and refuelling, driving and rest rules
(and so rest areas), rush-hour traffic, and reloads in OR-Tools and VROOM. OR-Tools could express some of them with extra
dimensions and constraints; these adapters use each solver's direct features.
Every job is optional with a large penalty, so each solver serves what it can.
The plan lists stop sequences; `score_plan` times them under the full problem.
"""
from __future__ import annotations

import json
import math
import sys
import time
from datetime import timedelta

import numpy as np

PENALTY = 10_000_000
# PyVRP treats capacity and windows as penalised soft constraints during search;
# a prize far above its maximum penalty makes infeasible service look cheaper
# than dropping a job. 100 km of distance per job keeps the trade-off sound.
PRIZE = 100_000
# Integer scales for declared per-vehicle cost rates (cost units are small
# decimals): OR-Tools and VROOM arc costs, PyVRP unit costs and prizes.
COST_SCALE = {"ortools": 1000, "vroom": 100, "pyvrp": 10_000}
# With costs every job must stay worth serving: above any job's priced detour.
PRIZE_PRICED = 20_000_000


def rates(p: dict, v: dict) -> tuple[float, float, float]:
    """(fixed, per metre, per second) of vehicle `v`, as RouteForge prices it."""
    o = {"per_distance_m": 1.0, "per_duration_s": 0.0, "per_vehicle": 0.0, **p.get("objective", {})}
    c = v.get("costs") or {}
    return (c.get("fixed", o["per_vehicle"]), c.get("per_distance_m", o["per_distance_m"]),
            c.get("per_duration_s", o["per_duration_s"]))


def priced(p: dict) -> bool:
    return any("costs" in v for v in p["vehicles"])


def load(path: str) -> dict:
    with open(path) as f:
        p = json.load(f)
    t = p["travel"]
    assert t["kind"] == "synthetic_euclidean"
    xy = np.array(t["coordinates_m"], dtype=float)
    d = np.sqrt(((xy[:, None, :] - xy[None, :, :]) ** 2).sum(-1))
    step = t.get("distance_rounding_m") or 0
    if step:
        d = np.round(d / step) * step
    p["_dist"] = d.round().astype(np.int64)
    p["_time"] = np.ceil(d / t["speed_mps"] - 1e-9).astype(np.int64)
    return p


def stops(p: dict) -> list[dict]:
    """Every activity as a node: job index, activity index, location, service, windows, demand."""
    out = []
    for j, job in enumerate(p["jobs"]):
        for a, act in enumerate(job["activities"]):
            place = act["places"][0]
            out.append({"job": j, "act": a, "loc": place["location"], "service": int(math.ceil(place["service_s"])),
                        "windows": [(int(w["start_s"]), int(w["end_s"])) for w in place["windows"]],
                        "change": [int(round(x)) for x in act["load_change"]],
                        "initial": [int(round(x)) for x in job.get("initial_load", [0] * len(p["resources"]))],
                        "skill": "fridge" in (job.get("cargo") or {}).get("required_equipment", []),
                        "kind": act["kind"]})
    return out


def vehicle_skill(v: dict) -> bool:
    return "fridge" in (v.get("cargo") or {}).get("equipment", [])


# ----------------------------------------------------------------- OR-Tools
def ortools(p: dict, seconds: float) -> list[dict]:
    from ortools.constraint_solver import pywrapcp, routing_enums_pb2

    nodes = stops(p)
    vehicles = p["vehicles"]
    depots = sorted({v["start"] for v in vehicles} | {v["end"] for v in vehicles})
    # Index: one node per depot, then one per activity.
    locs = depots + [s["loc"] for s in nodes]
    k = len(vehicles)
    starts = [depots.index(v["start"]) for v in vehicles]
    ends = [depots.index(v["end"]) for v in vehicles]
    manager = pywrapcp.RoutingIndexManager(len(locs), k, starts, ends)
    routing = pywrapcp.RoutingModel(manager)
    D, T = p["_dist"], p["_time"]
    loc = np.array(locs)
    dist = D[np.ix_(loc, loc)]
    service = np.array([0] * len(depots) + [s["service"] for s in nodes])
    transit = T[np.ix_(loc, loc)] + service[:, None]
    dist_l, transit_l = dist.tolist(), transit.tolist()
    if priced(p):
        scale = COST_SCALE["ortools"]
        for v, veh in enumerate(vehicles):
            fixed, per_m, per_s = rates(p, veh)
            arc = (dist * per_m + transit * per_s) * scale
            arc_l = np.rint(arc).astype(np.int64).tolist()
            cb = routing.RegisterTransitCallback(
                lambda i, j, a=arc_l: a[manager.IndexToNode(i)][manager.IndexToNode(j)])
            routing.SetArcCostEvaluatorOfVehicle(cb, v)
            routing.SetFixedCostOfVehicle(int(round(fixed * scale)), v)
    else:
        cost_cb = routing.RegisterTransitCallback(
            lambda i, j: dist_l[manager.IndexToNode(i)][manager.IndexToNode(j)])
        routing.SetArcCostEvaluatorOfAllVehicles(cost_cb)
    time_cb = routing.RegisterTransitCallback(
        lambda i, j: transit_l[manager.IndexToNode(i)][manager.IndexToNode(j)])
    horizon = max(int(v["shift"]["end_s"]) for v in vehicles)
    routing.AddDimension(time_cb, horizon, horizon, False, "Time")
    tdim = routing.GetDimensionOrDie("Time")
    for dim, name in enumerate(p["resources"]):
        delta = [0] * len(depots)
        for s in nodes:
            # Depot deliveries load at the start: model as a pickup-free demand
            # counted from the depot (positive at the stop, cumulated).
            delta.append(s["initial"][dim] if s["kind"] == "delivery" and s["initial"][dim] else s["change"][dim])
        cb = routing.RegisterUnaryTransitCallback(lambda i, d=delta: d[manager.IndexToNode(i)])
        routing.AddDimensionWithVehicleCapacity(cb, 0, [int(v["capacity"][dim]) for v in vehicles], True, name)
    for n, s in enumerate(nodes):
        index = manager.NodeToIndex(len(depots) + n)
        lo = min(w[0] for w in s["windows"])
        hi = max(w[1] for w in s["windows"])
        cumul = tdim.CumulVar(index)
        cumul.SetRange(lo, hi)
        ws = sorted(s["windows"])
        for (a0, a1), (b0, b1) in zip(ws, ws[1:]):
            if b0 > a1 + 1:
                cumul.RemoveInterval(a1 + 1, b0 - 1)
        if s["skill"]:
            # SetAllowedVehiclesForIndex rejects Python lists in this binding.
            routing.VehicleVar(index).RemoveValues(
                [v for v, veh in enumerate(vehicles) if not vehicle_skill(veh)])
    for v, veh in enumerate(vehicles):
        tdim.CumulVar(routing.Start(v)).SetRange(int(veh["shift"]["start_s"]), int(veh["shift"]["end_s"]))
        tdim.CumulVar(routing.End(v)).SetRange(int(veh["shift"]["start_s"]), int(veh["shift"]["end_s"]))
        if veh.get("max_route_duration_s"):
            tdim.SetSpanUpperBoundForVehicle(int(veh["max_route_duration_s"]), v)
    solver = routing.solver()
    by_job: dict[int, list[int]] = {}
    for n, s in enumerate(nodes):
        by_job.setdefault(s["job"], []).append(len(depots) + n)
    for job, ns in by_job.items():
        idx = [manager.NodeToIndex(x) for x in ns]
        if len(idx) == 2:
            routing.AddPickupAndDelivery(idx[0], idx[1])
            solver.Add(routing.VehicleVar(idx[0]) == routing.VehicleVar(idx[1]))
            solver.Add(tdim.CumulVar(idx[0]) <= tdim.CumulVar(idx[1]))
        routing.AddDisjunction(idx, PENALTY, len(idx))
    params = pywrapcp.DefaultRoutingSearchParameters()
    params.first_solution_strategy = routing_enums_pb2.FirstSolutionStrategy.PARALLEL_CHEAPEST_INSERTION
    params.local_search_metaheuristic = routing_enums_pb2.LocalSearchMetaheuristic.GUIDED_LOCAL_SEARCH
    params.time_limit.FromMilliseconds(int(seconds * 1000))
    solution = routing.SolveWithParameters(params)
    routes = []
    if solution is None:
        return routes
    for v, veh in enumerate(vehicles):
        i = routing.Start(v)
        seq = []
        while not routing.IsEnd(i):
            node = manager.IndexToNode(i)
            if node >= len(depots):
                s = nodes[node - len(depots)]
                seq.append({"job": s["job"], "activity": s["act"]})
            i = solution.Value(routing.NextVar(i))
        routes.append({"vehicle_id": veh["id"], "stops": seq})
    return routes


# -------------------------------------------------------------------- VROOM
def vroom(p: dict, seconds: float) -> list[dict]:
    import vroom as vr

    nodes = stops(p)
    vehicles = p["vehicles"]
    T, D = p["_time"], p["_dist"]
    problem = vr.Input()
    problem.set_durations_matrix(profile="car", matrix_input=T.astype(np.uint32))
    if priced(p):
        problem.set_distances_matrix(profile="car", matrix_input=D.astype(np.uint32))
    else:
        problem.set_costs_matrix(profile="car", matrix_input=D.astype(np.uint32))
    for v, veh in enumerate(vehicles):
        kwargs = {}
        if priced(p):
            fixed, per_m, per_s = rates(p, veh)
            scale = COST_SCALE["vroom"]
            kwargs["costs"] = vr.VehicleCosts(fixed=int(round(fixed * scale)), per_hour=int(round(per_s * 3600 * scale)),
                                              per_km=int(round(per_m * 1000 * scale)))
        if veh.get("max_route_duration_s"):
            kwargs["max_travel_time"] = int(veh["max_route_duration_s"])
        problem.add_vehicle(vr.Vehicle(
            v + 1, start=veh["start"], end=veh["end"], capacity=[int(c) for c in veh["capacity"]],
            skills={1} if vehicle_skill(veh) else set(),
            time_window=vr.TimeWindow(int(veh["shift"]["start_s"]), int(veh["shift"]["end_s"])), **kwargs))
    ids = {}
    by_job: dict[int, list[dict]] = {}
    for s in nodes:
        by_job.setdefault(s["job"], []).append(s)
    for job, ss in by_job.items():
        if len(ss) == 1:
            s = ss[0]
            ids[job * 2 + 1] = (job, s["act"])
            problem.add_job(vr.Job(job * 2 + 1, location=s["loc"], delivery=s["initial"], default_service=s["service"],
                                   skills={1} if s["skill"] else set(),
                                   time_windows=[vr.TimeWindow(a, b) for a, b in s["windows"]]))
        else:
            pick, drop = ss
            ids[job * 2 + 1], ids[job * 2 + 2] = (job, pick["act"]), (job, drop["act"])
            problem.add_shipment(
                vr.ShipmentStep(job * 2 + 1, location=pick["loc"], default_service=pick["service"],
                                time_windows=[vr.TimeWindow(a, b) for a, b in pick["windows"]]),
                vr.ShipmentStep(job * 2 + 2, location=drop["loc"], default_service=drop["service"],
                                time_windows=[vr.TimeWindow(a, b) for a, b in drop["windows"]]),
                amount=vr.Amount([abs(x) for x in pick["change"]]))
    solution = problem.solve(exploration_level=5, nb_threads=1, timeout=timedelta(seconds=seconds))
    routes: dict[int, list] = {v + 1: [] for v in range(len(vehicles))}
    for row in solution.routes.itertuples():
        if row.type in ("job", "pickup", "delivery"):
            job, act = ids[int(row.id)]
            routes[int(row.vehicle_id)].append({"job": job, "activity": act})
    return [{"vehicle_id": vehicles[v - 1]["id"], "stops": seq} for v, seq in routes.items()]


# -------------------------------------------------------------------- PyVRP
def pyvrp(p: dict, seconds: float) -> list[dict]:
    import pyvrp as pv
    from pyvrp.stop import MaxRuntime

    nodes = stops(p)
    vehicles = p["vehicles"]
    T, D = p["_time"], p["_dist"]
    coords = p["travel"]["coordinates_m"]
    m = pv.Model()
    used = sorted({s["loc"] for s in nodes} | {v["start"] for v in vehicles} | {v["end"] for v in vehicles}
                  | {v["reload"].get("location", v["start"]) for v in vehicles if v.get("reload")})
    location = {i: m.add_location(x=coords[i][0], y=coords[i][1]) for i in used}
    depot_of = {i: m.add_depot(location[i]) for i in sorted({v["start"] for v in vehicles} | {v["end"] for v in vehicles})}
    # PyVRP charges a depot's service duration at the start of every trip from
    # it: reloads use their own depot at the same place, with the loading time,
    # so first trips and vehicles that never reload start without it.
    reload_depot: dict[tuple[int, int], object] = {}
    for v in vehicles:
        if v.get("reload"):
            key = (v["reload"].get("location", v["start"]), int(math.ceil(v["reload"].get("service_s", 0))))
            if key not in reload_depot:
                reload_depot[key] = m.add_depot(location[key[0]], service_duration=key[1])
    # No skills in the open-source edition: emulate the fridge skill with two
    # routing profiles. Vehicles without a fridge use a profile whose edges into
    # cold-delivery locations take longer than any shift.
    every, plain = m.add_profile(name="fridge"), m.add_profile(name="plain")
    key_of = lambda v: (v["start"], v["end"], tuple(v["capacity"]), v["shift"]["start_s"], v["shift"]["end_s"],
                        v.get("max_route_duration_s"), vehicle_skill(v), rates(p, v),
                        (v["reload"].get("max_trips", 0), v["reload"].get("location", v["start"]),
                         int(math.ceil(v["reload"].get("service_s", 0)))) if v.get("reload") else None)
    groups: dict[tuple, int] = {}
    for veh in vehicles:
        groups[key_of(veh)] = groups.get(key_of(veh), 0) + 1
    types = []
    scale = COST_SCALE["pyvrp"] if priced(p) else 1
    for (start, end, cap, s0, s1, dur, fridge, (fixed, per_m, per_s), trips), count in groups.items():
        extra = {}
        if priced(p):
            extra = {"fixed_cost": int(round(fixed * scale)), "unit_distance_cost": int(round(per_m * scale)),
                     "unit_duration_cost": int(round(per_s * scale))}
        if trips is not None:
            max_trips, at, loading = trips
            extra["reload_depots"] = [reload_depot[(at, loading)]]
            if max_trips:
                extra["max_reloads"] = max_trips - 1
        types.append(m.add_vehicle_type(
            num_available=count, capacity=[int(c) for c in cap], start_depot=depot_of[start], end_depot=depot_of[end],
            tw_early=int(s0), tw_late=int(s1), shift_duration=int(dur) if dur else int(s1 - s0),
            profile=every if fridge else plain, **extra))
    prize = PRIZE_PRICED if priced(p) else PRIZE
    activity_of = {}
    by_job: dict[int, list[dict]] = {}
    for s in nodes:
        by_job.setdefault(s["job"], []).append(s)
    for job, ss in by_job.items():
        hull = lambda s: (min(w[0] for w in s["windows"]), max(w[1] for w in s["windows"]))
        if len(ss) == 1:
            s = ss[0]
            lo, hi = hull(s)
            c = m.add_client(location[s["loc"]], delivery=s["initial"], service_duration=s["service"],
                             tw_early=lo, tw_late=hi, required=False, prize=prize)
            activity_of[("client", id(c))] = (job, s["act"])
            ss[0]["_obj"] = c
        else:
            pick, drop = ss
            (plo, phi), (dlo, dhi) = hull(pick), hull(drop)
            sh = m.add_shipment(location[pick["loc"]], location[drop["loc"]], pickup_tw_early=plo, pickup_tw_late=phi,
                                pickup_service_duration=pick["service"], delivery_tw_early=dlo, delivery_tw_late=dhi,
                                delivery_service_duration=drop["service"], amount=[abs(x) for x in pick["change"]],
                                required=False, prize=prize)
            pick["_obj"] = sh
    cold = {s["loc"] for s in nodes if s["skill"]}
    far = 2 * 24 * 3600  # beyond any shift: the edge can never be on a feasible route
    for a in used:
        for b in used:
            if a != b:
                m.add_edge(location[a], location[b], distance=int(D[a, b]), duration=int(T[a, b]), profile=every)
                if b in cold:
                    m.add_edge(location[a], location[b], distance=int(D[a, b]) + 10_000_000, duration=far,
                               profile=plain)
                else:
                    m.add_edge(location[a], location[b], distance=int(D[a, b]), duration=int(T[a, b]),
                               profile=plain)
    # Start from the empty plan (feasible: every job is optional) and let the
    # penalties grow far enough to price out capacity and window violations.
    from pyvrp.PenaltyManager import PenaltyParams

    data = m.data()
    params = pv.SolveParams(penalty=PenaltyParams(max_penalty=1e8))
    result = m.solve(stop=MaxRuntime(seconds), seed=1, display=False, params=params,
                     initial_solution=pv.Solution(data, []))
    if not result.best.is_feasible():
        print("pyvrp: best solution is infeasible in PyVRP's own model", file=sys.stderr)
    # Map PyVRP's client and shipment indices back to jobs, in insertion order.
    singles = [job for job, ss in by_job.items() if len(ss) == 1]
    pairs = [job for job, ss in by_job.items() if len(ss) == 2]
    routes = []
    type_vehicles = [[v["id"] for v in vehicles if key_of(v) == key] for key in groups]
    taken = [0] * len(type_vehicles)
    for route in result.best.routes():
        seq, reloads = [], []
        schedule = list(route.schedule())
        for n, a in enumerate(schedule):
            if a.type == pv.ActivityType.DEPOT:
                # A depot visit inside the route is a reload.
                if 0 < n < len(schedule) - 1 and seq and (not reloads or reloads[-1] != len(seq)):
                    reloads.append(len(seq))
                continue
            if a.type == pv.ActivityType.CLIENT:
                seq.append({"job": singles[a.idx], "activity": 0})
            elif a.type == pv.ActivityType.PICKUP:
                seq.append({"job": pairs[a.idx], "activity": 0})
            elif a.type == pv.ActivityType.DELIVERY:
                seq.append({"job": pairs[a.idx], "activity": 1})
        t = route.vehicle_type()
        routes.append({"vehicle_id": type_vehicles[t][taken[t]], "stops": seq,
                       **({"reload_before": reloads} if reloads else {})})
        taken[t] += 1
    return routes


def main() -> None:
    solver, path, seconds, out = sys.argv[1], sys.argv[2], float(sys.argv[3]), sys.argv[4]
    p = load(path)
    started = time.perf_counter()
    routes = {"ortools": ortools, "vroom": vroom, "pyvrp": pyvrp}[solver](p, seconds)
    wall = time.perf_counter() - started
    with open(out, "w") as f:
        json.dump({"solver": solver, "wall_s": round(wall, 2), "routes": routes}, f)
    print(json.dumps({"solver": solver, "wall_s": round(wall, 2),
                      "assigned": sum(len({s["job"] for s in r["stops"]}) for r in routes)}))


if __name__ == "__main__":
    main()
