"""Finite research checks; run by the root, never by the authoring agent."""

import itertools
import unittest

from passenger_conflict_domain import admitted, compose, replay, summarize


def graphs(groups):
    possible = tuple(itertools.combinations(range(groups), 2))
    for mask in range(1 << len(possible)):
        yield tuple(edge for bit, edge in enumerate(possible) if mask & (1 << bit))


def unit_events(groups):
    return tuple(tuple(sign if g == group else 0 for g in range(groups))
                 for group in range(groups) for sign in (-1, 1))


class ConflictDomainTests(unittest.TestCase):
    def test_sequential_overlap_initial_load_and_per_job_limit(self):
        graph = ((0, 1), (0, 2), (1, 2))
        male_in, male_out = (1, 0, 0), (-1, 0, 0)
        female_in, female_out = (0, 1, 0), (0, -1, 0)
        sequential = (male_in, male_out, female_in, female_out)
        overlap = (male_in, female_in, male_out, female_out)
        for events, initial, expected in (
                (sequential, (0, 0, 0), True),
                (overlap, (0, 0, 0), False),
                ((male_out, female_out), (1, 1, 0), False),
                # Aggregate group state cannot identify another job's seat.
                ((male_out, male_in), (1, 0, 0), True)):
            with self.subTest(events=events, initial=initial):
                self.assertEqual(replay(events, initial, graph), expected)
                self.assertEqual(admitted(summarize(events, 3, graph), initial), expected)
        self.assertEqual(summarize(sequential, 3, graph).delta,
                         summarize(overlap, 3, graph).delta)
        self.assertEqual(summarize(sequential, 3, graph).lower,
                         summarize(overlap, 3, graph).lower)
        self.assertTrue(summarize(overlap, 3, graph).empty)

    def test_arbitrary_graph_allows_nonconflicting_groups_together(self):
        graph = ((0, 1), (1, 2), (3, 4))
        events = ((2, 0, 3, 0, 0), (-2, 0, -3, 0, 0), (0, 1, 0, 0, 0))
        summary = summarize(events, 5, graph)
        for incoming in ((0, 0, 0, 0, 0), (1, 0, 2, 0, 0), (0, 0, 0, 3, 0),
                         (0, 0, 0, 3, 1), (0, 1, 0, 0, 0)):
            self.assertEqual(admitted(summary, incoming), replay(events, incoming, graph))
        self.assertTrue(admitted(summarize((), 3, ((0, 1), (1, 2))), (4, 0, 5)))
        self.assertFalse(admitted(summarize((), 3, ((0, 1), (1, 2))), (4, 1, 5)))

    def test_floor_constraints_can_require_nonzero_incoming_load(self):
        summary = summarize(((-2, 0, 0), (0, 3, 0)), 3, ((0, 1),))
        self.assertEqual(summary.lower, (2, 0, 0))
        self.assertEqual(summary.forced, (0, 1))
        self.assertEqual(summary.clauses, ())
        self.assertTrue(admitted(summary, (2, 0, 7)))
        for incoming in ((1, 0, 7), (3, 0, 7), (2, 1, 7)):
            self.assertFalse(admitted(summary, incoming))

    def test_composition_simplifies_shifted_floor_literals(self):
        graph = ((0, 1),)
        empty = summarize((), 2, graph)
        drop = summarize(((-1, 0),), 2, graph)
        joined = compose(empty, drop)
        self.assertEqual(joined, drop)
        self.assertEqual(joined.lower, (1, 0))
        self.assertEqual(joined.forced, (1,))
        self.assertEqual(joined.clauses, ())
        # A's forced x0=0 conflicts with B's new lower x0>=1.
        a = ((0, 1), (0, -1))
        b = ((-1, 0),)
        self.assertFalse(summarize(a, 2, graph).empty)
        self.assertFalse(summarize(b, 2, graph).empty)
        self.assertTrue(compose(summarize(a, 2, graph), summarize(b, 2, graph)).empty)
        self.assertEqual(compose(summarize(a, 2, graph), summarize(b, 2, graph)),
                         summarize(a + b, 2, graph))
        # B's required incoming group0 floor0 shifts to x0=-1 after A.
        a, b = ((1, 0),), ((0, 1), (0, -1))
        self.assertTrue(compose(summarize(a, 2, graph), summarize(b, 2, graph)).empty)
        self.assertEqual(compose(summarize(a, 2, graph), summarize(b, 2, graph)),
                         summarize(a + b, 2, graph))

    def test_empty_segment_is_identity_on_compatible_states_not_on_all_states(self):
        graph = ((0, 1), (1, 2))
        identity = summarize((), 3, graph)
        self.assertEqual(identity.delta, (0, 0, 0))
        self.assertEqual(identity.lower, (0, 0, 0))
        self.assertEqual(identity.clauses, graph)
        self.assertFalse(admitted(identity, (1, 1, 0)))
        self.assertTrue(admitted(identity, (1000, 0, 1000)))  # No capacity bound here.
        segment = summarize(((-1, 0, 0), (0, 2, 0), (0, -2, 0)), 3, graph)
        self.assertEqual(compose(identity, segment), segment)
        self.assertEqual(compose(segment, identity), segment)

    def test_atomic_transition_and_negative_departure_contract(self):
        graph = ((0, 1),)
        transfer = ((-1, 1),)
        pickup_first = ((0, 1), (-1, 0))
        self.assertTrue(replay(transfer, (1, 0), graph))
        self.assertTrue(admitted(summarize(transfer, 2, graph), (1, 0)))
        self.assertFalse(replay(pickup_first, (1, 0), graph))
        self.assertFalse(admitted(summarize(pickup_first, 2, graph), (1, 0)))
        # The pickup cannot repair an invalid state at boundary zero.
        self.assertFalse(replay(((1, 0),), (-1, 0), graph))
        self.assertFalse(admitted(summarize(((1, 0),), 2, graph), (-1, 0)))

    def test_exact_integer_and_fixed_simple_graph_contract(self):
        for event in ((1.0, 0), (True, 0), (1,)):
            with self.assertRaises(ValueError):
                summarize((event,), 2, ((0, 1),))
        for graph in (((0, 0),), ((0, 2),), ((False, 1),)):
            with self.assertRaises(ValueError):
                summarize((), 2, graph)
        with self.assertRaises(ValueError):
            summarize((), 0)
        with self.assertRaises(ValueError):
            compose(summarize((), 2, ()), summarize((), 2, ((0, 1),)))
        with self.assertRaises(ValueError):
            admitted(summarize((), 2), (0.0, 0))
        self.assertEqual(summarize((), 2, ((1, 0), (0, 1))),
                         summarize((), 2, ((0, 1),)))

    def test_all_small_graphs_unit_event_domains_cuts_and_associativity(self):
        # Every simple graph through4 groups; explicit finite event/load bounds.
        for groups, maximum_length in ((1, 4), (2, 3), (3, 3), (4, 2)):
            states = tuple(itertools.product(range(maximum_length + 2), repeat=groups))
            for graph in graphs(groups):
                cache = {}
                for length in range(maximum_length + 1):
                    for events in itertools.product(unit_events(groups), repeat=length):
                        expected = summarize(events, groups, graph)
                        cache[events] = expected
                        for incoming in states:
                            actual = admitted(expected, incoming)
                            original = replay(events, incoming, graph)
                            if actual != original:
                                self.fail(("domain", groups, graph, events, incoming, expected, actual, original))
                        for cut in range(length + 1):
                            self.assertEqual(compose(cache[events[:cut]], cache[events[cut:]]), expected,
                                             ("cut", groups, graph, events, cut))
                        for left in range(length + 1):
                            for right in range(left, length + 1):
                                a, b, c = cache[events[:left]], cache[events[left:right]], cache[events[right:]]
                                self.assertEqual(compose(compose(a, b), c), compose(a, compose(b, c)),
                                                 ("associativity", groups, graph, events, left, right))

    def test_atomic_multigroup_events_against_full_boundary_replay(self):
        # An event is one atomic boundary transition, not an arbitrary ordering
        # of its components. Cover every {-1,0,1} vector and every3-group graph.
        alphabet = tuple(itertools.product((-1, 0, 1), repeat=3))
        states = tuple(itertools.product(range(3), repeat=3))
        for graph in graphs(3):
            for first, second in itertools.product(alphabet, repeat=2):
                events = (first, second)
                summary = summarize(events, 3, graph)
                self.assertEqual(compose(summarize((first,), 3, graph),
                                         summarize((second,), 3, graph)), summary)
                for incoming in states:
                    if admitted(summary, incoming) != replay(events, incoming, graph):
                        self.fail(("atomic", graph, events, incoming, summary))


if __name__ == "__main__":
    unittest.main()
