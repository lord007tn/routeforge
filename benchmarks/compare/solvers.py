"""Solver adapters. Each returns routes as lists of customer node indices.

All adapters receive the same integer arc data from ``instances.read`` (PyVRP reads
the instance file itself with the matching rounding), run single-threaded, and are
scored by ``check.check``. Settings follow each project's documented defaults for
these problem classes; see README.md for the protocol.
"""
from __future__ import annotations

import json
import os
import subprocess
import tempfile
import time
from pathlib import Path

from instances import Instance


def routeforge(inst: Instance, path: Path, seconds: float, seed: int) -> tuple[list[list[int]], dict]:
    """RouteForge CLI with its default kernel mode (`ROUTEFORGE_KERNEL=auto`)."""
    binary = os.environ.get("ROUTEFORGE_BIN", "routeforge")
    n = inst.n
    locations = [f"n{i}" for i in range(n)]
    if inst.kind == "vrptw":
        jobs = [
            {"id": f"c{i}", "initial_load": [inst.demand[i]], "activities": [{
                "id": "visit", "kind": "delivery", "load_change": [-inst.demand[i]],
                "places": [{"location": i, "service_s": inst.service[i],
                            "windows": [{"start_s": inst.tw[i][0], "end_s": inst.tw[i][1]}]}]}]}
            for i in range(1, n)
        ]
    else:
        jobs = []
        for k, (p, d) in enumerate(inst.pairs):
            jobs.append({"id": f"r{k}", "activities": [
                {"id": "pickup", "kind": "pickup", "load_change": [inst.demand[p]],
                 "places": [{"location": p, "service_s": inst.service[p],
                             "windows": [{"start_s": inst.tw[p][0], "end_s": inst.tw[p][1]}]}]},
                {"id": "delivery", "kind": "delivery", "load_change": [inst.demand[d]],
                 "places": [{"location": d, "service_s": inst.service[d],
                             "windows": [{"start_s": inst.tw[d][0], "end_s": inst.tw[d][1]}]}]}]})
    problem = {
        "locations": locations,
        "resources": ["load"],
        "travel": {"kind": "matrix", "distances_m": inst.dist, "durations_s": inst.dist},
        "vehicles": [{"id": f"v{k}", "start": 0, "end": 0, "capacity": [inst.capacity],
                      "shift": {"start_s": inst.tw[0][0], "end_s": inst.tw[0][1]}} for k in range(inst.vehicles)],
        "jobs": jobs,
        "required_job_ids": [j["id"] for j in jobs],
        "objective": {"per_distance_m": 1.0, "per_duration_s": 0.0, "per_vehicle": 0.0},
        "config": {"time_limit_ms": int(seconds * 1000), "max_iterations": 100000000,
                   "parallelism": 1, "seed": seed, "allow_partial": True},
    }
    with tempfile.TemporaryDirectory() as tmp:
        src, out = Path(tmp) / "problem.json", Path(tmp) / "solution.json"
        src.write_text(json.dumps(problem))
        env = dict(os.environ, RAYON_NUM_THREADS="1")
        env.setdefault("ROUTEFORGE_KERNEL", "auto")
        proc = subprocess.run([binary, "solve", str(src), str(out)], env=env, capture_output=True, text=True)
        if not out.exists():
            return [], {"error": proc.stderr[-500:]}
        sol = json.loads(out.read_text())
    routes = [[v["location"] for v in r["visits"] if v["kind"] == "activity"] for r in sol["routes"]]
    return routes, {"unassigned": len(sol["unassigned"]), "reported_cost": sol["objective_cost"] / inst.scale}


def ortools(inst: Instance, path: Path, seconds: float, seed: int) -> tuple[list[list[int]], dict]:
    """OR-Tools routing: guided local search after the recommended first solution."""
    from ortools.constraint_solver import pywrapcp, routing_enums_pb2

    n, k = inst.n, inst.vehicles
    manager = pywrapcp.RoutingIndexManager(n, k, 0)
    routing = pywrapcp.RoutingModel(manager)
    node = manager.IndexToNode
    dist_cb = routing.RegisterTransitCallback(lambda i, j: inst.dist[node(i)][node(j)])
    routing.SetArcCostEvaluatorOfAllVehicles(dist_cb)
    demand_cb = routing.RegisterUnaryTransitCallback(lambda i: inst.demand[node(i)])
    routing.AddDimensionWithVehicleCapacity(demand_cb, 0, [inst.capacity] * k, True, "Load")
    time_cb = routing.RegisterTransitCallback(lambda i, j: inst.service[node(i)] + inst.dist[node(i)][node(j)])
    horizon = inst.tw[0][1]
    routing.AddDimension(time_cb, horizon, horizon, False, "Time")
    time_dim = routing.GetDimensionOrDie("Time")
    for c in range(1, n):
        time_dim.CumulVar(manager.NodeToIndex(c)).SetRange(inst.tw[c][0], inst.tw[c][1])
    for v in range(k):
        time_dim.CumulVar(routing.Start(v)).SetRange(inst.tw[0][0], inst.tw[0][1])
        time_dim.CumulVar(routing.End(v)).SetRange(inst.tw[0][0], inst.tw[0][1])
    solver = routing.solver()
    for p, d in inst.pairs:
        pi, di = manager.NodeToIndex(p), manager.NodeToIndex(d)
        routing.AddPickupAndDelivery(pi, di)
        solver.Add(routing.VehicleVar(pi) == routing.VehicleVar(di))
        solver.Add(time_dim.CumulVar(pi) <= time_dim.CumulVar(di))
    # Allow dropping customers at a prohibitive price so a solution always exists;
    # dropped customers make the result infeasible in the shared check.
    penalty = 1000 * max(max(row) for row in inst.dist)
    if inst.pairs:
        for p, d in inst.pairs:
            routing.AddDisjunction([manager.NodeToIndex(p), manager.NodeToIndex(d)], penalty, 2)
    else:
        for c in range(1, n):
            routing.AddDisjunction([manager.NodeToIndex(c)], penalty)
    params = pywrapcp.DefaultRoutingSearchParameters()
    params.first_solution_strategy = (
        routing_enums_pb2.FirstSolutionStrategy.PARALLEL_CHEAPEST_INSERTION if inst.pairs
        else routing_enums_pb2.FirstSolutionStrategy.PATH_CHEAPEST_ARC)
    params.local_search_metaheuristic = routing_enums_pb2.LocalSearchMetaheuristic.GUIDED_LOCAL_SEARCH
    params.time_limit.FromMilliseconds(int(seconds * 1000))
    solution = routing.SolveWithParameters(params)
    if solution is None:
        return [], {"error": "no solution"}
    routes = []
    for v in range(k):
        i = routing.Start(v)
        route = []
        while not routing.IsEnd(i):
            if node(i) != 0:
                route.append(node(i))
            i = solution.Value(routing.NextVar(i))
        routes.append(route)
    return routes, {}


def pyvrp(inst: Instance, path: Path, seconds: float, seed: int) -> tuple[list[list[int]], dict]:
    """PyVRP's default iterated local search, reading the file with the same rounding."""
    import pyvrp as pv
    from pyvrp.stop import MaxRuntime

    data = pv.read(str(path), round_func="dimacs" if inst.kind == "vrptw" else "exact")
    result = pv.solve(data, stop=MaxRuntime(seconds), seed=seed, display=False)
    best = result.best
    shipments = data.shipments() if inst.kind == "pdptw" else []
    clients = data.clients()
    routes = []
    for route in best.routes():
        nodes = []
        for a in route.schedule():
            if a.type == pv.ActivityType.CLIENT:
                nodes.append(int(clients[a.idx].location))
            elif a.type == pv.ActivityType.PICKUP:
                nodes.append(int(shipments[a.idx].pickup.location))
            elif a.type == pv.ActivityType.DELIVERY:
                nodes.append(int(shipments[a.idx].delivery.location))
        routes.append(nodes)
    return routes, {"pyvrp_feasible": best.is_feasible(), "reported_cost": result.cost() / inst.scale}


def vroom(inst: Instance, path: Path, seconds: float, seed: int) -> tuple[list[list[int]], dict]:
    """VROOM at its highest exploration level on one thread, stopped at the budget."""
    from datetime import timedelta

    import numpy as np
    import vroom as vr

    problem = vr.Input()
    matrix = np.array(inst.dist, dtype=np.uint32)
    problem.set_durations_matrix(profile="car", matrix_input=matrix)
    problem.set_costs_matrix(profile="car", matrix_input=matrix)
    for v in range(inst.vehicles):
        problem.add_vehicle(vr.Vehicle(v + 1, start=0, end=0, capacity=[inst.capacity],
                                       time_window=vr.TimeWindow(inst.tw[0][0], inst.tw[0][1])))
    if inst.kind == "vrptw":
        for c in range(1, inst.n):
            problem.add_job(vr.Job(c, location=c, delivery=[inst.demand[c]], default_service=inst.service[c],
                                   time_windows=[vr.TimeWindow(inst.tw[c][0], inst.tw[c][1])]))
    else:
        for p, d in inst.pairs:
            problem.add_shipment(
                vr.ShipmentStep(p, location=p, default_service=inst.service[p],
                                time_windows=[vr.TimeWindow(inst.tw[p][0], inst.tw[p][1])]),
                vr.ShipmentStep(d, location=d, default_service=inst.service[d],
                                time_windows=[vr.TimeWindow(inst.tw[d][0], inst.tw[d][1])]),
                amount=vr.Amount([inst.demand[p]]))
    solution = problem.solve(exploration_level=5, nb_threads=1, timeout=timedelta(seconds=seconds))
    frame = solution.routes
    routes: dict[int, list[int]] = {}
    for row in frame.itertuples():
        if row.type in ("job", "pickup", "delivery"):
            routes.setdefault(int(row.vehicle_id), []).append(int(row.location_index))
    return list(routes.values()), {"unassigned": int(solution.summary.unassigned)}


SOLVERS = {"routeforge": routeforge, "ortools": ortools, "pyvrp": pyvrp, "vroom": vroom}


def run(name: str, inst: Instance, path: Path, seconds: float, seed: int) -> tuple[list[list[int]], dict, float]:
    start = time.perf_counter()
    routes, info = SOLVERS[name](inst, path, seconds, seed)
    return routes, info, time.perf_counter() - start
