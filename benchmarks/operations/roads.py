"""Turn a generated planar fleet into a directed travel-matrix request.

Stops snap to a fixed number of shared sites, as on a real road network where
many orders share an address or a street corner. Travel between sites is a
fictional directed matrix: 1.2 to 1.5 times the straight line, different in
each direction, at 9 to 13 m/s. It is not a road network and violates the
triangle inequality in places, as provider matrices do.
"""
import math
import random


def _unit(a, b, salt):
    """Deterministic value in [0, 1] for the ordered pair (a, b)."""
    x = (a * 2654435761 + b * 40503 + salt * 97) & 0xFFFFFFFF
    x ^= x >> 15
    x = (x * 2246822519) & 0xFFFFFFFF
    x ^= x >> 13
    return (x % 1000) / 999


def road_travel(problem, sites, seed):
    """Replace `problem`'s planar travel in place; returns the site count used."""
    if sites < 2:
        raise ValueError("at least two sites required")
    points = problem["travel"]["coordinates_m"]
    low = [min(p[d] for p in points[1:]) for d in (0, 1)]
    high = [max(p[d] for p in points[1:]) for d in (0, 1)]
    rng = random.Random(seed + 910000)
    site_points = [[rng.uniform(low[0], high[0]), rng.uniform(low[1], high[1])] for _ in range(sites)]
    # Bucket the sites so that snapping a stop reads a few cells, not all sites.
    side = max(high[0] - low[0], high[1] - low[1], 1.) / max(1, int(math.sqrt(sites / 2)))
    cells = {}
    for i, (x, y) in enumerate(site_points):
        cells.setdefault((int((x - low[0]) // side), int((y - low[1]) // side)), []).append(i)

    def nearest(point, exclude=None):
        cx, cy = int((point[0] - low[0]) // side), int((point[1] - low[1]) // side)
        best, radius = None, 0
        while True:
            for gx in range(cx - radius, cx + radius + 1):
                for gy in range(cy - radius, cy + radius + 1):
                    if max(abs(gx - cx), abs(gy - cy)) != radius:
                        continue
                    for i in cells.get((gx, gy), ()):
                        if i == exclude:
                            continue
                        d = math.hypot(site_points[i][0] - point[0], site_points[i][1] - point[1])
                        if best is None or d < best[0]:
                            best = (d, i)
            # A site in a farther ring cannot beat one closer than the ring.
            if best is not None and best[0] <= radius * side:
                return best[1]
            radius += 1
            if radius > 4 * int(math.sqrt(sites)) + 4:
                return best[1]

    # Location 0 stays the depot; site i becomes location i + 1.
    for job in problem["jobs"]:
        previous = None
        for activity in job["activities"]:
            for place in activity["places"]:
                site = nearest(points[place["location"]], exclude=previous)
                place["location"] = site + 1
                previous = site
    registry = [points[0]] + site_points
    n = len(registry)
    distances, durations = [], []
    for a in range(n):
        ax, ay = registry[a]
        d_row, t_row = [0.] * n, [0.] * n
        for b in range(n):
            if a != b:
                line = math.hypot(ax - registry[b][0], ay - registry[b][1])
                metres = round(line * (1.2 + 0.3 * _unit(a, b, seed)))
                d_row[b] = metres
                t_row[b] = round(metres / (9. + 4. * _unit(b, a, seed + 1)), 1)
        distances.append(d_row)
        durations.append(t_row)
    problem["locations"] = ["depot"] + [f"site-{i}" for i in range(sites)]
    problem["travel"] = {"kind": "matrix", "distances_m": distances, "durations_s": durations}
    return sites
