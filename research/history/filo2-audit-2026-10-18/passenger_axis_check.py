"""Finite check of exact no-mixing summaries for three integer seat groups.

Research diagnostic only. This is not wired into a solver and does not model
per-job load, precedence, time, fuel, or the production f64/EPS predicates.
"""
from dataclasses import dataclass
import hashlib
import itertools
import json
from pathlib import Path
import time


GROUPS = 3
MAX_LENGTH = 5
CAPACITIES = range(5)
ZERO = (0, 0, 0)
EVENTS = tuple(
    tuple(sign if axis == group else 0 for axis in range(GROUPS))
    for group in range(GROUPS)
    for sign in (-1, 1)
)


@dataclass(frozen=True)
class Summary:
    delta: tuple
    domains: tuple


def summarize(events, capacity):
    """Solve prefix constraints on each possible incoming group axis."""
    prefixes = [ZERO]
    for event in events:
        prefixes.append(tuple(a + b for a, b in zip(prefixes[-1], event)))
    upper = capacity - max(sum(prefix) for prefix in prefixes)
    domains = []
    for group in range(GROUPS):
        lower = max(0, max(-prefix[group] for prefix in prefixes))
        required = set()
        invalid = False
        for prefix in prefixes:
            others = [prefix[h] for h in range(GROUPS) if h != group]
            if min(others) < 0 or sum(value > 0 for value in others) > 1:
                invalid = True
                break
            if any(value > 0 for value in others):
                required.add(-prefix[group])
        if invalid or len(required) > 1 or lower > upper:
            domains.append(None)
        elif required:
            value = next(iter(required))
            domains.append((value, value) if lower <= value <= upper else None)
        else:
            domains.append((lower, upper))
    return Summary(prefixes[-1], tuple(domains))


def compose(first, second):
    """Intersect domains using the exact boundary state x*e_g + delta_A."""
    domains = []
    for group, interval in enumerate(first.domains):
        if interval is None:
            domains.append(None)
            continue
        other = [h for h in range(GROUPS) if h != group and first.delta[h] > 0]
        if other:
            if len(other) != 1 or interval != (-first.delta[group],) * 2:
                raise AssertionError("valid nonmixed segment must switch groups at a singleton")
            output_group = other[0]
            output_load = first.delta[output_group]
            target = second.domains[output_group]
            domains.append(interval if target and target[0] <= output_load <= target[1] else None)
        else:
            target = second.domains[group]
            if target is None:
                domains.append(None)
                continue
            lower = max(interval[0], target[0] - first.delta[group])
            upper = min(interval[1], target[1] - first.delta[group])
            domains.append((lower, upper) if lower <= upper else None)
    return Summary(
        tuple(a + b for a, b in zip(first.delta, second.delta)),
        tuple(domains),
    )


def replay(events, incoming, capacity):
    """Independent forward simulation: materialize each boundary load."""
    load = list(incoming)
    for event in (ZERO, *events):
        for group in range(GROUPS):
            load[group] += event[group]
        if min(load) < 0 or sum(load) > capacity or sum(value > 0 for value in load) > 1:
            return False
    return True


def admitted(summary, incoming):
    positive = [g for g, value in enumerate(incoming) if value > 0]
    if len(positive) > 1 or min(incoming) < 0:
        return False
    group = positive[0] if positive else 0
    value = incoming[group]
    interval = summary.domains[group]
    return interval is not None and interval[0] <= value <= interval[1]


def require_equal(actual, expected, context):
    if actual != expected:
        raise AssertionError({"context": context, "actual": actual, "expected": expected})


def main():
    started = time.perf_counter()
    counts = {"segments": 0, "incoming_replays": 0, "compositions": 0, "associativity_checks": 0}
    for capacity in CAPACITIES:
        # Include invalid mixed incoming states as explicit rejection checks.
        incoming_states = tuple(itertools.product(range(capacity + 1), repeat=GROUPS))
        cache = {}
        for length in range(MAX_LENGTH + 1):
            for events in itertools.product(EVENTS, repeat=length):
                summary = summarize(events, capacity)
                cache[events] = summary
                counts["segments"] += 1
                for incoming in incoming_states:
                    require_equal(admitted(summary, incoming), replay(events, incoming, capacity),
                                  (capacity, events, incoming))
                    counts["incoming_replays"] += 1
                for cut in range(length + 1):
                    joined = compose(cache[events[:cut]], cache[events[cut:]])
                    require_equal(joined, summary, (capacity, events, cut))
                    counts["compositions"] += 1
                for left in range(length + 1):
                    for right in range(left, length + 1):
                        a, b, c = cache[events[:left]], cache[events[left:right]], cache[events[right:]]
                        require_equal(compose(compose(a, b), c), compose(a, compose(b, c)),
                                      (capacity, events, left, right))
                        counts["associativity_checks"] += 1
    male_in, male_out, female_in, female_out = EVENTS[1], EVENTS[0], EVENTS[3], EVENTS[2]
    examples = {
        "sequential_groups": replay((male_in, male_out, female_in, female_out), ZERO, 2),
        "overlapping_groups": replay((male_in, female_in, male_out, female_out), ZERO, 2),
        "mixed_depot_load": replay((male_out, female_out), (1, 1, 0), 2),
        # Aggregate occupancy cannot distinguish job A's seat from job B's.
        "aggregate_accepts_wrong_job_drop_then_pickup": replay((male_out, male_in), (1, 0, 0), 2),
    }
    require_equal(examples, {
        "sequential_groups": True,
        "overlapping_groups": False,
        "mixed_depot_load": False,
        "aggregate_accepts_wrong_job_drop_then_pickup": True,
    }, "known policy examples and explicit per-job limitation")
    result = {
        "status": "passed",
        "scope": "finite exact integer three-group occupancy diagnostic; no solver integration or speed claim",
        "capacities": list(CAPACITIES),
        "maximum_segment_events": MAX_LENGTH,
        "event_alphabet": [list(event) for event in EVENTS],
        "counts": counts,
        "policy_examples": examples,
        "script_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "elapsed_s": time.perf_counter() - started,
        "excluded": ["production f64/EPS inputs", "per-job load", "precedence", "vehicle eligibility",
                     "general cargo conflict graph", "time windows", "traffic", "fuel", "solver performance"],
    }
    path = Path(__file__).with_name("passenger-axis-result.json")
    path.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
