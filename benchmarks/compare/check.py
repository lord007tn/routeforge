"""Independent feasibility check and cost for every solver's routes.

Each solver returns routes as lists of customer node indices (depot excluded). The
same function scores all of them, so no solver's self-reported cost is trusted:

* every customer is visited exactly once;
* load stays within capacity (VRPTW loads are delivered from the depot; PDPTW loads
  change at each pickup and delivery);
* service starts inside each node's window (waiting is allowed), and the vehicle is
  back at the depot by the depot's closing time;
* a pickup precedes its delivery on the same route;
* at most ``instance.vehicles`` routes are used.
"""
from __future__ import annotations

from dataclasses import dataclass, field

from instances import Instance


@dataclass
class Check:
    feasible: bool
    cost: float  # in the convention's reported units
    routes: int
    errors: list[str] = field(default_factory=list)


def check(inst: Instance, routes: list[list[int]]) -> Check:
    errors: list[str] = []
    routes = [r for r in routes if r]
    seen: dict[int, int] = {}
    partner_of = {}
    for p, d in inst.pairs:
        partner_of[p] = d
        partner_of[d] = p
    total = 0
    depot_close = inst.tw[0][1]
    for ri, route in enumerate(routes):
        t = inst.tw[0][0]
        prev = 0
        if inst.kind == "vrptw":
            load = sum(inst.demand[c] for c in route)
            if load > inst.capacity:
                errors.append(f"route {ri}: load {load} > {inst.capacity}")
        else:
            load = 0
        position = {}
        for k, c in enumerate(route):
            if not 0 < c < inst.n:
                errors.append(f"route {ri}: unknown node {c}")
                continue
            if c in seen:
                errors.append(f"node {c} visited twice")
            seen[c] = ri
            position[c] = k
            total += inst.dist[prev][c]
            arrival = t + inst.dist[prev][c]
            start = max(arrival, inst.tw[c][0])
            if start > inst.tw[c][1]:
                errors.append(f"route {ri}: node {c} starts {start} after {inst.tw[c][1]}")
            t = start + inst.service[c]
            if inst.kind == "pdptw":
                load += inst.demand[c]
                if load > inst.capacity or load < 0:
                    errors.append(f"route {ri}: load {load} at node {c}")
            prev = c
        total += inst.dist[prev][0]
        if t + inst.dist[prev][0] > depot_close:
            errors.append(f"route {ri}: returns at {t + inst.dist[prev][0]} after {depot_close}")
        for p, d in inst.pairs:
            if p in position or d in position:
                if p not in position or d not in position:
                    errors.append(f"route {ri}: pair {p}-{d} split")
                elif position[p] > position[d]:
                    errors.append(f"route {ri}: delivery {d} before pickup {p}")
    missing = [c for c in range(1, inst.n) if c not in seen]
    if missing:
        errors.append(f"{len(missing)} customers unvisited")
    if len(routes) > inst.vehicles:
        errors.append(f"{len(routes)} routes > {inst.vehicles} vehicles")
    return Check(feasible=not errors, cost=total / inst.scale, routes=len(routes), errors=errors[:5])
