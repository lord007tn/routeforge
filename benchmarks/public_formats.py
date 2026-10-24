"""Preserved pure v2 corpus converters. Source SHA256: f939541d180d7ca028e908d04b1923e4eba816f37e3d26851565ffb6cba7c763
Explicit public benchmark unit mappings; no network or solver execution.
"""
import math
import re
from pathlib import Path

def configuration(ms=30000, workers=1):
    return {'time_limit_ms': ms, 'max_iterations': 1000000, 'parallelism': workers, 'seed': 42, 'candidate_vehicles': 12, 'insertion_positions': 16, 'insertion_beam': 24, 'regret_batch': 8}

def geometric(path, paired=False):
    lines = Path(path).read_text().splitlines()
    rows = []
    fleet = None
    capacity = None
    for line in lines:
        try:
            values = list(map(float, line.split()))
        except ValueError:
            continue
        if len(values) in [2, 3] and fleet is None:
            fleet, capacity = (int(values[0]), values[1])
        if len(values) == (9 if paired else 7):
            rows.append(values)
    assert fleet and capacity and rows and (int(rows[0][0]) == 0)
    byid = {int(r[0]): r for r in rows}
    indices = {int(r[0]): i for i, r in enumerate(rows)}
    depot = rows[0]

    def activity(row, kind, q):
        return {'id': kind, 'kind': kind, 'load_change': [q], 'places': [{'location': indices[int(row[0])], 'service_s': row[6] * 60, 'windows': [{'start_s': row[4] * 60, 'end_s': row[5] * 60}]}]}
    jobs = []
    if paired:
        for r in rows[1:]:
            if r[3] <= 0:
                continue
            drop = byid[int(r[8])]
            assert drop[3] == -r[3] and int(drop[7]) == int(r[0])
            jobs.append({'id': f'shipment-{int(r[0])}', 'activities': [activity(r, 'pickup', r[3]), activity(drop, 'delivery', drop[3])]})
    else:
        for r in rows[1:]:
            jobs.append({'id': f'customer-{int(r[0])}', 'initial_load': [r[3]], 'activities': [activity(r, 'delivery', -r[3])]})
    return {'locations': [f'node-{int(r[0])}' for r in rows], 'resources': ['load'], 'travel': {'kind': 'synthetic_euclidean', 'coordinates_m': [[r[1] * 1000, r[2] * 1000] for r in rows], 'speed_mps': 1000 / 60}, 'vehicles': [{'id': f'vehicle-{i}', 'start': 0, 'end': 0, 'capacity': [capacity], 'shift': {'start_s': depot[4] * 60, 'end_s': depot[5] * 60}} for i in range(fleet)], 'jobs': jobs, 'config': configuration(), 'provenance': {'matrix_source': f'SINTEF benchmark {Path(path).name}; abstract distance unit mapped to1000m and timeunit to60s; NOT real road data'}}

def loggi(path):
    text = Path(path).read_text()
    header = text.split('EDGE_WEIGHT_SECTION')[0]
    n = int(re.search('DIMENSION\\s*:\\s*(\\d+)', header)[1])
    cap = float(re.search('CAPACITY\\s*:\\s*([\\d.]+)', header)[1])
    assert 'LOWER_ROW' in header
    data = text.split('EDGE_WEIGHT_SECTION', 1)[1].split('NODE_COORD_SECTION', 1)[0]
    data = data.split('DEMAND_SECTION', 1)[0]
    weights = list(map(float, data.split()))
    assert len(weights) == n * (n - 1) // 2
    dist = [[0.0] * n for _ in range(n)]
    offset = 0
    for i in range(n):
        for j in range(i):
            dist[i][j] = dist[j][i] = weights[offset] * 10
            offset += 1
    section = text.split('DEMAND_SECTION', 1)[1].split('DEPOT_SECTION', 1)[0]
    demands = {int(row.split()[0]) - 1: float(row.split()[1]) for row in section.splitlines() if len(row.split()) == 2}
    fleet = int(re.search('-k(\\d+)', Path(path).stem)[1])
    horizon = 60000000
    return {'locations': [f'node-{i + 1}' for i in range(n)], 'resources': ['load'], 'travel': {'kind': 'matrix', 'distances_m': dist, 'durations_s': [[d / 12 for d in row] for row in dist]}, 'vehicles': [{'id': f'vehicle-{i}', 'start': 0, 'end': 0, 'capacity': [cap], 'shift': {'start_s': 0, 'end_s': horizon}} for i in range(fleet)], 'jobs': [{'id': f'customer-{i}', 'initial_load': [demands[i]], 'activities': [{'id': 'delivery', 'kind': 'delivery', 'load_change': [-demands[i]], 'places': [{'location': i, 'service_s': 0, 'windows': [{'start_s': 0, 'end_s': horizon}]}]}]} for i in range(1, n)], 'config': configuration(), 'provenance': {'matrix_source': f'DIMACS Loggi actual symmetrized roadway distances {Path(path).name}; original10m unit converted to metres; durations synthetic12m/s and nonbinding horizon'}}

def node_coordinates(path):
    section = Path(path).read_text().split('NODE_COORD_SECTION', 1)[1].split('DEMAND_SECTION', 1)[0]
    rows = [list(map(float, line.split())) for line in section.splitlines() if len(line.split()) == 3]
    return [[20 + r[2] / 1000, 20 + r[1] / 1000] for r in rows]

def ghent(path, vehicles=500, customers=None):
    text = Path(path).read_text()
    n = int(re.search('DIMENSION\\s*:\\s*(\\d+)', text)[1])
    cap = float(re.search('CAPACITY\\s*:\\s*([\\d.]+)', text)[1])
    section = text.split('NODE_COORD_SECTION', 1)[1].split('DEMAND_SECTION', 1)[0]
    coordinates = [list(map(float, line.split()[1:])) for line in section.splitlines() if len(line.split()) == 3]
    section = text.split('DEMAND_SECTION', 1)[1].split('DEPOT_SECTION', 1)[0]
    demands = {int(row.split()[0]) - 1: float(row.split()[1]) for row in section.splitlines() if len(row.split()) == 2}
    assert len(coordinates) == n
    if customers is not None:
        coordinates = coordinates[:customers + 1]
        n = len(coordinates)
    horizon = 60000000
    return {'locations': [f'node-{i + 1}' for i in range(n)], 'resources': ['load'], 'travel': {'kind': 'synthetic_euclidean', 'coordinates_m': coordinates, 'speed_mps': 12.0, 'distance_rounding_m': 1.0}, 'vehicles': [{'id': f'vehicle-{i}', 'start': 0, 'end': 0, 'capacity': [cap], 'shift': {'start_s': 0, 'end_s': horizon}} for i in range(vehicles)], 'jobs': [{'id': f'customer-{i}', 'initial_load': [demands[i]], 'activities': [{'id': 'delivery', 'kind': 'delivery', 'load_change': [-demands[i]], 'places': [{'location': i, 'service_s': 0, 'windows': [{'start_s': 0, 'end_s': horizon}]}]}]} for i in range(1, n)], 'config': configuration(30000, 4), 'provenance': {'matrix_source': f'Published Ghent1 EUC_2D benchmark; nearest-integer edge costs; {n - 1} customers and {vehicles} available vehicles; baseline12m/s durations synthetic, nonbinding windows'}}

