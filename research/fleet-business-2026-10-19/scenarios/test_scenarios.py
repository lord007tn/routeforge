"""Research stream contract checks and small independent business-policy witnesses.

These are not Rust solver acceptance tests. They falsify bad scenario data and
check the stated hard-policy intent using explicit local arithmetic witnesses.
"""
import hashlib
import io
import itertools
import json
import unittest

from generate import CASES, Config, EVENT_KINDS, emit, records


def rows(config, kind):
    return [record["payload"] for record in records(config) if record["record_type"] == kind]


def temperature_allowed(job, maintained_range):
    """Independent robust interval containment, including additional obligations."""
    requirements = job["requirements"]
    allowed = [requirements[key] for key in ("temperature_c", "also_requires_temperature_c") if key in requirements]
    return all(low <= maintained_range[0] <= maintained_range[1] <= high for low, high in allowed)


def passenger_assignment_allowed(vehicle, jobs):
    groups = {job["requirements"]["passenger_group"] for job in jobs}
    return groups <= set(vehicle["allowed_passenger_groups"]) and (not vehicle["no_mixed_passengers"] or len(groups) <= 1)


class ScenarioTests(unittest.TestCase):
    def test_byte_reproducibility_count_and_seed_separation(self):
        config = Config(jobs=37, events=29, vehicles=8, seed=17)
        first, second = io.StringIO(), io.StringIO()
        receipt = emit(config, first)
        self.assertEqual(receipt, emit(config, second))
        self.assertEqual(first.getvalue(), second.getvalue())
        raw = first.getvalue().encode("utf-8")
        self.assertEqual(receipt["utf8_bytes"], len(raw))
        self.assertEqual(receipt["sha256"], hashlib.sha256(raw).hexdigest())
        decoded = [json.loads(line) for line in first.getvalue().splitlines()]
        self.assertEqual(receipt["record_count"], len(decoded))
        self.assertNotEqual(receipt["sha256"], emit(Config(jobs=37, events=29, vehicles=8, seed=18), None)["sha256"])
        self.assertEqual(receipt, emit(config, None))

    def test_exact_counts_and_contract_parts_for_every_case(self):
        for case in CASES:
            with self.subTest(case=case):
                config = Config(jobs=29, events=25, vehicles=9, case=case)
                stream = list(records(config))
                self.assertEqual(len([r for r in stream if r["record_type"] == "job"]), 29)
                self.assertEqual(len([r for r in stream if r["record_type"] == "event"]), 25)
                self.assertEqual(len([r for r in stream if r["record_type"] == "vehicle"]), 9)
                self.assertEqual(len([r for r in stream if r["record_type"] == "driver"]), 18)
                contracts = {r["payload"]["id"]: [] for r in stream if r["record_type"] == "contract"}
                for job in rows(config, "job"):
                    if job["contract_id"] is not None:
                        contracts[job["contract_id"]].append(job["contract_part"])
                for parts in contracts.values():
                    self.assertEqual(parts, ["A", "B"])
                if case == "split-contract":
                    self.assertEqual(len(contracts), 14)

    def test_references_precede_use_and_event_channels_are_contiguous(self):
        # Enough cycles to revisit multiple channels and each driver/vehicle.
        known = set()
        revisions = {}
        last_time = -1
        for sequence, record in enumerate(records(Config(jobs=5, events=len(EVENT_KINDS) * 23, vehicles=3)), 1):
            self.assertEqual(record["stream_revision"], sequence)
            kind, payload = record["record_type"], record["payload"]
            for field, entity_type in (("home_site_id", "site"), ("site_id", "site"),
                                       ("driver_id", "driver"), ("contract_id", "contract")):
                if payload.get(field) is not None:
                    self.assertIn((entity_type, payload[field]), known)
            for activity in payload.get("activities", []):
                if "site_id" in activity:
                    self.assertIn(("site", activity["site_id"]), known)
            if kind == "event":
                target = payload["target"]
                self.assertIn((target["type"], target["id"]), known)
                channel = (target["type"], target["id"], payload["channel"])
                self.assertEqual(payload["expected_channel_revision"], revisions.get(channel, 0))
                self.assertEqual(payload["channel_revision"], revisions.get(channel, 0) + 1)
                revisions[channel] = payload["channel_revision"]
                self.assertGreater(payload["occurred_at_s"], last_time)
                last_time = payload["occurred_at_s"]
                changed = payload["payload"]
                for field, entity_type in (("new_driver_id", "driver"), ("handover_site_id", "site"), ("corridor_id", "corridor")):
                    if field in changed:
                        self.assertIn((entity_type, changed[field]), known)
                if payload["kind"] == "job_requested":
                    new_job = changed["job"]
                    self.assertNotIn(("job", new_job["id"]), known)
                    self.assertEqual(new_job["release_s"], payload["occurred_at_s"])
                    self.assertTrue(changed["not_visible_before_release"])
                    for activity in new_job["activities"]:
                        if "site_id" in activity:
                            self.assertIn(("site", activity["site_id"]), known)
                    known.add(("job", new_job["id"]))
            self.assertNotIn((kind, payload["id"]), known)
            known.add((kind, payload["id"]))

    def test_lazy_prefix_does_not_expand_trillion_entities(self):
        # If the producer materialises the fleet/jobs/events, this cannot finish.
        stream = records(Config(jobs=10**12, events=10**12, vehicles=10**12))
        prefix = list(itertools.islice(stream, 50))
        self.assertEqual(len(prefix), 50)
        self.assertEqual(prefix[0]["payload"]["config"]["jobs"], 10**12)
        self.assertEqual(prefix[-1]["record_type"], "driver")

    def test_research_boundary_has_no_provider_or_solver_success_claim(self):
        stream = list(records(Config(jobs=1, events=12, vehicles=1)))
        manifest = stream[0]["payload"]
        self.assertFalse(manifest["solver_schema_compatible"])
        self.assertEqual(manifest["status"], "research_proposal")
        self.assertIn("no_full_problem_or_solver_capacity_claim", manifest["scale_claim"])
        for record in stream:
            self.assertEqual(record["provenance"], "synthetic_invented_research_not_observed_operations")
            if record["record_type"] == "feed":
                self.assertFalse(record["payload"]["live_provider_connected"])

    def test_all_disruption_types_present_and_preserve_physical_obligations(self):
        events = rows(Config(jobs=20, vehicles=8, events=len(EVENT_KINDS)), "event")
        by_kind = {event["kind"]: event for event in events}
        self.assertEqual(set(by_kind), set(EVENT_KINDS))
        self.assertFalse(by_kind["job_cancelled"]["payload"]["drop_existing_physical_load"])
        self.assertTrue(by_kind["capacity_changed"]["payload"]["capacity_is_total_not_free"])
        self.assertEqual(by_kind["stop_relocated"]["payload"]["committed_prefix_policy"], "reject_if_already_executed_or_committed")
        for event in events:
            self.assertEqual(event["knowledge"], "revealed_at_event_time_only")
        traffic = by_kind["traffic_updated"]
        self.assertLess(traffic["payload"]["observed_at_s"], traffic["occurred_at_s"])
        self.assertGreater(traffic["payload"]["valid_until_s"], traffic["occurred_at_s"])

    def test_passenger_eligibility_and_nonmix_are_different_hard_rules(self):
        config = Config(jobs=2, vehicles=8, events=0, case="passenger")
        female, male = rows(config, "job")
        fleet = {vehicle["kind"]: vehicle for vehicle in rows(config, "vehicle")}
        self.assertTrue(passenger_assignment_allowed(fleet["female_bus"], [female]))
        self.assertFalse(passenger_assignment_allowed(fleet["female_bus"], [male]))
        self.assertTrue(passenger_assignment_allowed(fleet["nonmixed_bus"], [female]))
        self.assertTrue(passenger_assignment_allowed(fleet["nonmixed_bus"], [male]))
        self.assertFalse(passenger_assignment_allowed(fleet["nonmixed_bus"], [female, male]))
        self.assertTrue(passenger_assignment_allowed(fleet["mixed_bus"], [female, male]))
        # These witnesses refer to simultaneous onboard occupancy; sequential
        # nonoverlapping trips remain legal on the nonmixed vehicle.
        self.assertTrue(all(passenger_assignment_allowed(fleet["nonmixed_bus"], [job]) for job in [female, male]))

    def test_cold_chain_time_distance_and_conflicting_requirements(self):
        cold = rows(Config(jobs=1, events=0, vehicles=8, case="cold-chain"), "job")[0]
        self.assertTrue(temperature_allowed(cold, [2, 8]))
        self.assertFalse(temperature_allowed(cold, [-25, -18]))
        self.assertFalse(temperature_allowed(cold, [2, 9]))
        limit = cold["requirements"]
        # A 2400 s / 20 km loaded trip fits; a 3000 s / 20 km trip and a
        # 2400 s / 26 km trip fail independently, even at positive profit.
        fits = lambda seconds, metres: seconds <= limit["max_onboard_s"] and metres <= limit["max_onboard_distance_m"]
        self.assertTrue(fits(2400, 20000))
        self.assertFalse(fits(3000, 20000))
        self.assertFalse(fits(2400, 26000))
        conflict = rows(Config(jobs=1, events=0, case="infeasible"), "job")[0]
        self.assertTrue(conflict["mandatory"])
        for temperature in ([-25, -18], [2, 8], [-25, 8], [5, 5]):
            self.assertFalse(temperature_allowed(conflict, temperature))

    def test_food_hazard_conflict_scope_allows_verified_isolation(self):
        hazardous, food = rows(Config(jobs=2, events=0, case="cargo-compatibility"), "job")
        self.assertIn(food["requirements"]["cargo_type"], hazardous["requirements"]["incompatible_with"])
        self.assertIn(hazardous["requirements"]["cargo_type"], food["requirements"]["incompatible_with"])
        self.assertEqual(food["requirements"]["mixing_rule"], "no_shared_unisolated_compartment_while_onboard")
        # Conflict is about simultaneous shared-compartment carriage, not a
        # permanent ban on a vehicle carrying different types on separate trips.
        policy = rows(Config(jobs=1, events=0), "policy")[0]
        self.assertEqual(policy["cargo_conflict_scope"], "shared_unisolated_compartment_while_onboard")
        fleet = {vehicle["kind"]: vehicle for vehicle in rows(Config(jobs=1, events=0, vehicles=9), "vehicle")}
        segregated = fleet["segregated_truck"]
        self.assertTrue({"food", "hazardous"} <= set(segregated["allowed_cargo_types"]))
        food_zone, hazardous_zone = segregated["compartments"]
        self.assertTrue(food_zone["isolated"] and hazardous_zone["isolated"])
        self.assertNotEqual(food_zone["id"], hazardous_zone["id"])
        self.assertNotIn("hazardous", food_zone["allowed_cargo_types"])
        self.assertNotIn("food", hazardous_zone["allowed_cargo_types"])

    def test_contract_revenue_is_once_for_full_multi_vehicle_completion(self):
        config = Config(jobs=2, vehicles=8, events=0, case="split-contract")
        contract = rows(config, "contract")[0]
        jobs = rows(config, "job")
        self.assertEqual(sum(job["revenue_cents"] for job in jobs), 0)
        self.assertEqual(contract["revenue_cents"], 50000)
        self.assertEqual(contract["distinct_vehicles_min"], 2)
        self.assertEqual(contract["revenue_rule"], "all_parts_delivered_then_count_once_else_zero")
        def revenue(completed):
            parts = {part for part, vehicle, time in completed}
            vehicles = {vehicle for part, vehicle, time in completed}
            times = [time for part, vehicle, time in completed]
            return contract["revenue_cents"] if parts == {"A", "B"} and len(vehicles) >= 2 and max(times) <= contract["latest_completion_s"] and max(times) - min(times) <= contract["completion_spread_max_s"] else 0
        self.assertEqual(revenue([("A", "v1", 30000)]), 0)
        self.assertEqual(revenue([("A", "v1", 30000), ("B", "v1", 30500)]), 0)
        self.assertEqual(revenue([("A", "v1", 30000), ("B", "v2", 30500)]), 50000)
        self.assertEqual(revenue([("A", "v1", 30000), ("B", "v2", 32000)]), 0)

    def test_driver_buffers_service_and_work_blackout_are_nonzero(self):
        config = Config(jobs=3, events=12, vehicles=8)
        handover = next(event for event in rows(config, "event") if event["kind"] == "driver_changed")
        self.assertEqual(handover["payload"]["available_from_s"] - handover["occurred_at_s"], 900)
        self.assertTrue(handover["payload"]["requires_both_drivers_present"])
        driver = rows(config, "driver")[0]
        self.assertEqual(driver["unavailable"], [{"start_s": 43200, "end_s": 45000}])
        self.assertEqual(driver["max_work_s"], 28800)
        for job in rows(config, "job"):
            self.assertGreater(sum(activity["service_s"] for activity in job["activities"]), 0)
            self.assertEqual(len(job["activities"][0]["windows"]), 2)

    def test_objective_modes_do_not_relax_hard_rules(self):
        for objective in ("profit", "time", "cost"):
            policy = rows(Config(jobs=1, events=0, objective=objective), "policy")[0]
            self.assertTrue(policy["hard_constraints_never_trade_for_profit"])
            self.assertEqual(policy["objective"]["priorities"][0], "hard_feasibility")
        profit = rows(Config(jobs=1, events=0, objective="profit"), "policy")[0]
        self.assertEqual(profit["objective"]["priorities"][1], "served_contract_net_profit_cents")

    def test_invalid_counts_fail_before_first_record(self):
        for config in (Config(jobs=0), Config(events=-1), Config(vehicles=0), Config(seed=-1),
                       Config(jobs=True), Config(case="unknown"), Config(objective="unknown")):
            with self.subTest(config=config), self.assertRaises(ValueError):
                next(records(config))


if __name__ == "__main__":
    unittest.main()
