"""Exact integer boundary-load domains for a fixed incompatibility graph.

Research reference only: no solver imports or production integration. A group
quantity may change by a signed integer at each activity boundary. Per-job
identity, precedence, capacity, floating tolerances and routing are separate.
"""

from dataclasses import dataclass


def _vector(values, groups):
    result = tuple(values)
    if len(result) != groups or any(type(value) is not int for value in result):
        raise ValueError("one exact integer per group is required")
    return result


def _graph(groups, conflicts):
    if type(groups) is not int or groups < 1:
        raise ValueError("a positive integer group count is required")
    edges = set()
    for pair in conflicts:
        pair = tuple(pair)
        if len(pair) != 2 or any(type(group) is not int for group in pair):
            raise ValueError("a conflict edge needs two integer group indices")
        a, b = pair
        if not 0 <= a < groups or not 0 <= b < groups or a == b:
            raise ValueError("conflicts must form a simple undirected graph")
        edges.add((min(a, b), max(a, b)))
    return tuple(sorted(edges))


@dataclass(frozen=True)
class Summary:
    delta: tuple
    lower: tuple
    forced: tuple
    clauses: tuple
    conflicts: tuple
    empty: bool


def _normal(delta, lower, conflicts, forced, clauses, empty=False):
    """Remove clauses already satisfied by a forced floor coordinate."""
    if empty:
        return Summary(delta, lower, (), (), conflicts, True)
    forced = frozenset(forced)
    residual = tuple(sorted({edge for edge in clauses
                             if edge[0] not in forced and edge[1] not in forced}))
    return Summary(delta, lower, tuple(sorted(forced)), residual, conflicts, False)


def summarize(events, groups, conflicts=()):
    """Return the exact compatible incoming-load domain, without capacity.

    Prefix zero is included. For each coordinate lower=-minimum_prefix;
    forced coordinates must equal lower, and every residual edge (a,b)
    requires incoming[a]==lower[a] OR incoming[b]==lower[b].
    """
    graph = _graph(groups, conflicts)
    prefixes = [(0,) * groups]
    for event in events:
        event = _vector(event, groups)
        prefixes.append(tuple(a + b for a, b in zip(prefixes[-1], event)))
    lower = tuple(-min(prefix[g] for prefix in prefixes) for g in range(groups))
    forced = set()
    clauses = set()
    empty = False
    for prefix in prefixes:
        residual = tuple(prefix[g] + lower[g] for g in range(groups))
        for a, b in graph:
            if residual[a] > 0 and residual[b] > 0:
                empty = True
            elif residual[a] > 0:
                forced.add(b)
            elif residual[b] > 0:
                forced.add(a)
            else:
                clauses.add((a, b))
    return _normal(prefixes[-1], lower, graph, forced, clauses, empty)


def admitted(summary, incoming):
    """Test exact nonnegative group occupancy against a summary."""
    incoming = _vector(incoming, len(summary.delta))
    if summary.empty or any(x < floor for x, floor in zip(incoming, summary.lower)):
        return False
    return (all(incoming[g] == summary.lower[g] for g in summary.forced)
            and all(incoming[a] == summary.lower[a] or incoming[b] == summary.lower[b]
                    for a, b in summary.clauses))


def compose(first, second):
    """Exact ordered concatenation for summaries of the same fixed graph.

    B's incoming coordinate is x+delta_A. A floor literal below the new
    nonnegative-load lower bound is impossible; an OR can then become a unit
    floor constraint or an empty domain. No assignment frontier is enumerated.
    """
    if len(first.delta) != len(second.delta) or first.conflicts != second.conflicts:
        raise ValueError("composition requires the same groups and conflict graph")
    delta = tuple(a + b for a, b in zip(first.delta, second.delta))
    lower = tuple(max(a, b - change)
                  for a, b, change in zip(first.lower, second.lower, first.delta))
    if first.empty or second.empty:
        return _normal(delta, lower, first.conflicts, (), (), True)
    forced = set()
    clauses = set()

    def survives(group, target):
        if target > lower[group]:
            raise AssertionError("a translated child floor exceeds the composed lower bound")
        return target == lower[group]

    for child, shift in ((first, (0,) * len(delta)), (second, first.delta)):
        targets = tuple(floor - change for floor, change in zip(child.lower, shift))
        for group in child.forced:
            if not survives(group, targets[group]):
                return _normal(delta, lower, first.conflicts, (), (), True)
            forced.add(group)
        for a, b in child.clauses:
            live_a = survives(a, targets[a])
            live_b = survives(b, targets[b])
            if not live_a and not live_b:
                return _normal(delta, lower, first.conflicts, (), (), True)
            if not live_a:
                forced.add(b)
            elif not live_b:
                forced.add(a)
            else:
                clauses.add((a, b))
    return _normal(delta, lower, first.conflicts, forced, clauses)


def replay(events, incoming, conflicts=()):
    """Independent original-boundary oracle; it uses no summary or floors."""
    load = tuple(incoming)
    graph = _graph(len(load), conflicts)
    load = list(_vector(load, len(load)))

    def valid():
        return min(load) >= 0 and all(not (load[a] > 0 and load[b] > 0) for a, b in graph)

    if not valid():
        return False
    for event in events:
        event = _vector(event, len(load))
        for group, change in enumerate(event):
            load[group] += change
        if not valid():
            return False
    return True
