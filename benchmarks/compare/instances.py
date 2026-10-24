"""Read VRPTW and PDPTW benchmark instances under their published conventions.

Instances come from the PyVRP benchmark repository (https://github.com/PyVRP/Instances,
MIT), which ships Solomon, Gehring & Homberger and Li & Lim instances in VRPLIB form:

* VRPTW follows the DIMACS 2021 convention: Euclidean distances truncated to one
  decimal; travel time equals distance. We store tenths as integers, so every solver
  sees the same exact integer arc data and costs are divided by 10 when reported.
* PDPTW follows PyVRP's ``exact`` convention: every value (distances, times, service)
  is scaled by 1000 and rounded to the nearest integer.

The objective in both families is the total distance travelled (not the classical
hierarchical vehicles-then-distance objective).
"""
from __future__ import annotations

import math
from dataclasses import dataclass, field
from pathlib import Path


@dataclass
class Instance:
    name: str
    kind: str  # "vrptw" or "pdptw"
    coords: list[tuple[float, float]]  # node 0 is the depot
    demand: list[int]  # signed for PDPTW (pickups > 0)
    tw: list[tuple[int, int]]  # scaled integer windows on service start
    service: list[int]  # scaled integer service times
    vehicles: int
    capacity: int
    scale: int  # divide integer costs by this to report the convention's cost
    pairs: list[tuple[int, int]] = field(default_factory=list)  # (pickup, delivery)
    dist: list[list[int]] = field(default_factory=list)

    @property
    def n(self) -> int:
        return len(self.coords)


def _sections(path: Path) -> tuple[dict[str, str], dict[str, list[list[str]]]]:
    header: dict[str, str] = {}
    sections: dict[str, list[list[str]]] = {}
    current = None
    for raw in path.read_text().splitlines():
        line = raw.strip()
        if not line or line == "EOF":
            continue
        if line.endswith("SECTION"):
            current = line
            sections[current] = []
        elif ":" in line and current is None:
            key, value = line.split(":", 1)
            header[key.strip().upper()] = value.strip()
        elif current is not None:
            sections[current].append(line.split())
    return header, sections


def read(path: str | Path) -> Instance:
    path = Path(path)
    header, sec = _sections(path)
    kind = "pdptw" if header.get("TYPE", "").upper() == "PDPTW" else "vrptw"
    coords = [(float(r[1]), float(r[2])) for r in sec["NODE_COORD_SECTION"]]
    n = len(coords)
    if kind == "vrptw":
        scale = 10
        demand = [int(r[1]) for r in sec["DEMAND_SECTION"]]
        tw = [(int(round(float(r[1]) * scale)), int(round(float(r[2]) * scale))) for r in sec["TIME_WINDOW_SECTION"]]
        base_service = int(round(float(header.get("SERVICE_TIME", "0")) * scale))
        service = [0] + [base_service] * (n - 1)
        if "SERVICE_TIME_SECTION" in sec:
            service = [int(round(float(r[1]) * scale)) for r in sec["SERVICE_TIME_SECTION"]]
        dist = [[int(math.floor(10 * math.dist(a, b) + 1e-9)) for b in coords] for a in coords]
        pairs: list[tuple[int, int]] = []
    else:
        scale = 1000
        rows = sec["PICKUP_AND_DELIVERY_SECTION"]
        demand = [int(r[1]) for r in rows]
        tw = [(int(round(float(r[2]) * scale)), int(round(float(r[3]) * scale))) for r in rows]
        service = [int(round(float(r[4]) * scale)) for r in rows]
        pairs = []
        for i, r in enumerate(rows):
            delivery = int(r[6])
            if int(r[1]) > 0 and delivery > 0:
                pairs.append((i, delivery - 1))  # file node ids are 1-based
        dist = [[int(round(scale * math.dist(a, b))) for b in coords] for a in coords]
    return Instance(
        name=header.get("NAME", path.stem),
        kind=kind,
        coords=coords,
        demand=demand,
        tw=tw,
        service=service,
        vehicles=int(header.get("VEHICLES", n)),
        capacity=int(header["CAPACITY"]),
        scale=scale,
        pairs=pairs,
        dist=dist,
    )


def read_bks(path: str | Path, kind: str) -> float | None:
    """Reference cost of a VRPLIB solution file in reported units.

    VRPTW files state the truncated decimal distance (827.3); PDPTW files state the
    x1000 integer (828937), reported here as 828.937.
    """
    path = Path(path)
    if not path.exists():
        return None
    for line in path.read_text().splitlines():
        if line.lower().startswith("cost"):
            value = float(line.split()[1])
            return value / 1000 if kind == "pdptw" else value
    return None
