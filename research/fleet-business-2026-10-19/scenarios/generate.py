#!/usr/bin/env python3
"""Stream synthetic research fleet entities/events; never invoke a solver/provider."""
from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
import json
import sys
from typing import Iterator, TextIO

SCHEMA = "fleet-business-research-jsonl-v1"
CASES = ("mixed-fleet", "cold-chain", "passenger", "cargo-compatibility",
         "split-contract", "disruption", "infeasible")
EVENT_KINDS = ("stop_relocated", "capacity_changed", "traffic_updated",
               "weather_updated", "gps_observed", "driver_changed",
               "job_cancelled", "objective_changed", "service_delay_reported",
               "refrigeration_failed", "driver_unavailable", "job_window_changed", "job_requested")
VEHICLE_KINDS = ("chilled_truck", "frozen_truck", "food_van", "hazmat_truck",
                 "female_bus", "male_bus", "nonmixed_bus", "mixed_bus", "segregated_truck")
POLICIES = {
    "profit": {"mode": "lexicographic", "priorities": ["hard_feasibility", "served_contract_net_profit_cents", "completion_s"],
               "directions": ["required", "maximize", "minimize"]},
    "time": {"mode": "lexicographic", "priorities": ["hard_feasibility", "mandatory_completion", "completion_s", "operating_cost_cents"],
             "directions": ["required", "maximize", "minimize", "minimize"]},
    "cost": {"mode": "lexicographic", "priorities": ["hard_feasibility", "mandatory_completion", "operating_cost_cents", "completion_s"],
             "directions": ["required", "maximize", "minimize", "minimize"]},
}


@dataclass(frozen=True)
class Config:
    jobs: int = 300
    events: int = 120
    vehicles: int = 40
    seed: int = 20261019
    case: str = "mixed-fleet"
    objective: str = "profit"

    def validate(self) -> None:
        for name, low in (("jobs", 1), ("events", 0), ("vehicles", 1), ("seed", 0)):
            value = getattr(self, name)
            if type(value) is not int or not low <= value <= 10**12:
                raise ValueError(f"{name} must be an integer in [{low}, 1000000000000]")
        if self.case not in CASES or self.objective not in POLICIES:
            raise ValueError("unknown case or objective")


def number(seed: int, index: int, salt: int) -> int:
    """Stateless SplitMix64-derived synthetic sampling, independent of iteration."""
    value = (seed + 0x9E3779B97F4A7C15 * (index + 1) + salt * 0xD1B54A32D192ED03) & ((1 << 64) - 1)
    value = ((value ^ (value >> 30)) * 0xBF58476D1CE4E5B9) & ((1 << 64) - 1)
    value = ((value ^ (value >> 27)) * 0x94D049BB133111EB) & ((1 << 64) - 1)
    return value ^ (value >> 31)


def identifier(kind: str, index: int) -> str:
    return f"{kind}-{index:012d}"


def point(seed: int, index: int, salt: int) -> dict:
    zone = index % 20
    return {"x_m": (zone % 5) * 8000 + number(seed, index, salt) % 3000,
            "y_m": (zone // 5) * 8000 + number(seed, index, salt + 1) % 3000}


def vehicle(index: int) -> dict:
    kind = VEHICLE_KINDS[index % len(VEHICLE_KINDS)]
    passenger = kind.endswith("bus")
    allowed = ["female"] if kind == "female_bus" else ["male"] if kind == "male_bus" else ["male", "female", "unspecified"]
    compartments = []
    if kind in {"chilled_truck", "frozen_truck"}:
        compartments = [{"id": "cold", "capacity_kg": 1000,
                         "temperature_c": [-25, -18] if kind == "frozen_truck" else [2, 8],
                         "isolated": True},
                        {"id": "ambient", "capacity_kg": 400, "temperature_c": [10, 30], "isolated": True}]
    elif kind == "segregated_truck":
        compartments = [{"id": "food-zone", "capacity_kg": 700, "temperature_c": [10, 30],
                         "isolated": True, "allowed_cargo_types": ["food", "general"]},
                        {"id": "hazmat-zone", "capacity_kg": 700, "temperature_c": [10, 30],
                         "isolated": True, "allowed_cargo_types": ["hazardous"]}]
    if passenger:
        cargo_types, skills = [], ["passenger"]
    elif kind == "segregated_truck":
        cargo_types, skills = ["food", "general", "hazardous"], ["hazmat"]
    elif kind == "hazmat_truck":
        cargo_types, skills = ["hazardous", "general"], ["hazmat"]
    else:
        cargo_types, skills = ["food", "general"], ["cold_chain"] if compartments else []
    return {"id": identifier("vehicle", index), "kind": kind, "home_site_id": identifier("site", index % 20),
            "driver_id": identifier("driver", 2 * index),
            "capacity": {"seats": 24 if passenger else 0, "weight_kg": 0 if passenger else 1400},
            "allowed_passenger_groups": allowed if passenger else [],
            "no_mixed_passengers": passenger and kind != "mixed_bus",
            "allowed_cargo_types": cargo_types, "skills": skills,
            "compartments": compartments,
            "shift": {"start_s": 6 * 3600, "end_s": 16 * 3600},
            "max_distance_m": 250000, "fuel": {"tank_l": 80, "initial_l": 60, "reserve_l": 8,
                                                               "litres_per_km": 0.24 if passenger else 0.18},
            "operating_cost": {"per_km_cents": 42, "per_hour_cents": 1800, "activation_cents": 1500}}


def category(config: Config, index: int) -> str:
    if config.case in {"mixed-fleet", "disruption"}:
        return ("cold-chain", "passenger", "cargo-compatibility", "cargo-compatibility", "split-contract", "infeasible")[index % 6]
    return config.case


def split_start(config: Config, index: int) -> int | None:
    """Complete two-part contracts only; a trailing odd job remains standalone."""
    if config.case == "split-contract":
        first = index - index % 2
    elif config.case in {"mixed-fleet", "disruption"} and index % 12 in {4, 5}:
        first = index - (index % 12 - 4)
    else:
        return None
    return first if first + 1 < config.jobs else None


def job(config: Config, index: int) -> dict:
    kind = category(config, index)
    contract = split_start(config, index)
    # Paired split jobs override the mixed case's deliberate-infeasibility slot.
    if contract is not None:
        kind = "split-contract"
    weight = 30 + number(config.seed, index, 3) % 171
    pickup_s = (7 + (index // 20) % 6) * 3600
    window = [{"start_s": pickup_s, "end_s": pickup_s + 1800},
              {"start_s": pickup_s + 2400, "end_s": pickup_s + 3600}]
    requirements = {"hard": True, "cargo_type": "general", "required_skills": [],
                    "max_onboard_s": 7200, "max_onboard_distance_m": 80000}
    if kind == "cold-chain":
        requirements.update(cargo_type="food", required_skills=["cold_chain"],
                            temperature_c=[2, 8], max_onboard_s=2700, max_onboard_distance_m=25000,
                            thermal_exposure_budget_degree_seconds=0)
    elif kind == "passenger":
        group_index = index // 6 if config.case in {"mixed-fleet", "disruption"} else index
        requirements.update(cargo_type=None, passenger_group="female" if group_index % 2 == 0 else "male",
                            max_onboard_s=3600, max_onboard_distance_m=30000)
    elif kind == "cargo-compatibility":
        requirements.update(cargo_type="hazardous" if index % 2 == 0 else "food",
                            incompatible_with=["food"] if index % 2 == 0 else ["hazardous"],
                            mixing_rule="no_shared_unisolated_compartment_while_onboard")
    elif kind == "infeasible":
        requirements.update(cargo_type="food", temperature_c=[2, 8],
                            also_requires_temperature_c=[-25, -18],
                            deliberate_conflict="one_indivisible_item_requires_disjoint_temperature_intervals")
    return {"id": identifier("job", index), "category": kind,
            "contract_id": identifier("contract", contract) if contract is not None else None,
            "contract_part": "A" if contract == index else "B" if contract is not None else None,
            "mandatory": kind == "infeasible" or index % 11 == 0,
            "revenue_cents": 0 if contract is not None else 1800 + number(config.seed, index, 4) % 12000,
            "load": {"seats": 1 if kind == "passenger" else 0,
                     "weight_kg": 0 if kind == "passenger" else weight},
            "requirements": requirements,
            "activities": [{"id": "pickup", "kind": "pickup",
                            "location": {"x_m": (index % 20) % 5 * 8000, "y_m": (index % 20) // 5 * 8000},
                            "site_id": identifier("site", index % 20), "service_s": 180, "windows": window},
                           {"id": "delivery", "kind": "delivery", "location": point(config.seed, index, 7),
                            "service_s": 300 + number(config.seed, index, 9) % 601,
                            "windows": [{"start_s": pickup_s + 600, "end_s": pickup_s + 7200}]}],
            "precedence": [["pickup", "delivery"]]}


def event(config: Config, index: int) -> dict:
    position = index % len(EVENT_KINDS)
    cycle = index // len(EVENT_KINDS)
    kind = EVENT_KINDS[position]
    count = config.jobs if kind in {"stop_relocated", "job_cancelled", "service_delay_reported", "job_window_changed"} else config.vehicles
    if kind in {"traffic_updated", "weather_updated", "objective_changed", "job_requested"}:
        count = 1
    target = (cycle + number(config.seed, position, 31) % count) % count
    expected = cycle // count
    # Spread the stream over at most eight hours through one million events.
    # The 1 ms floor is a representation bound, not an event-processing claim.
    tick_ms = min(5000, max(1, 8 * 3600 * 1000 // max(1, config.events)))
    at = ((6 * 3600 + 600) * 1000 + index * tick_ms) / 1000
    payload: dict
    entity_type = "job" if kind in {"stop_relocated", "job_cancelled", "service_delay_reported", "job_window_changed"} else "vehicle"
    entity_id = identifier(entity_type, target)
    if kind == "stop_relocated":
        payload = {"activity_id": "delivery", "location": point(config.seed, target, 50 + cycle),
                   "committed_prefix_policy": "reject_if_already_executed_or_committed"}
    elif kind == "capacity_changed":
        base = vehicle(target)["capacity"]
        payload = {"capacity": {key: value // 2 for key, value in base.items()},
                   "capacity_is_total_not_free": True,
                   "onboard_overload_policy": "hold_and_escalate_before_next_departure"}
    elif kind == "traffic_updated":
        entity_type, entity_id = "feed", "synthetic-traffic"
        payload = {"corridor_id": identifier("corridor", cycle % 20), "duration_multiplier_ppm": 1600000,
                   "closed": cycle % 3 == 0, "valid_from_s": at, "valid_until_s": at + 900,
                   "provider": "synthetic", "observed_at_s": at - 5, "stale_after_s": 120}
    elif kind == "weather_updated":
        entity_type, entity_id = "feed", "synthetic-weather"
        payload = {"hazard": "heavy_rain", "duration_multiplier_ppm": 1300000,
                   "ambient_temperature_c": 36, "valid_from_s": at, "valid_until_s": at + 1800,
                   "provider": "synthetic", "observed_at_s": at - 60, "stale_after_s": 600}
    elif kind == "gps_observed":
        payload = {"position": point(config.seed, target, 70 + cycle), "observed_at_s": at - 2,
                   "accuracy_radius_m": 15, "uncertainty_policy": "map_match_or_hold", "provider": "synthetic"}
    elif kind == "driver_changed":
        payload = {"new_driver_id": identifier("driver", 2 * target + 1),
                   "handover_site_id": identifier("site", target % 20),
                   "service_buffer_s": 900, "available_from_s": at + 900,
                   "requires_both_drivers_present": True}
    elif kind == "job_cancelled":
        payload = {"reason": "customer_cancelled", "onboard_policy": "return_or_safe_disposal_obligation",
                   "refund_cents": 0, "drop_existing_physical_load": False}
    elif kind == "objective_changed":
        entity_type, entity_id = "policy", "dispatch-objective"
        payload = POLICIES[("profit", "time", "cost")[cycle % 3]]
    elif kind == "service_delay_reported":
        payload = {"activity_id": "delivery", "additional_service_s": 600,
                   "reveal_policy": "observed_now_not_known_at_initial_planning"}
    elif kind == "refrigeration_failed":
        payload = {"compartment_id": "cold", "if_compartment_absent": "no_effect",
                   "new_temperature_c": [15, 30], "policy": "quarantine_incompatible_load_and_escalate"}
    elif kind == "driver_unavailable":
        entity_type, entity_id = "driver", identifier("driver", 2 * target)
        payload = {"unavailable": [{"start_s": at, "end_s": at + 1800}],
                   "policy": "safe_stop_or_verified_replacement_required"}
    elif kind == "job_window_changed":
        payload = {"activity_id": "delivery", "windows": [{"start_s": at + 300, "end_s": at + 600}],
                   "infeasibility_policy": "report_unserved_or_contract_conflict_without_relaxing_hard_rules"}
    else:
        entity_type, entity_id = "manifest", "scenario"
        new_config = Config(jobs=config.jobs, events=config.events, vehicles=config.vehicles, seed=config.seed,
                            case="passenger" if cycle % 2 else "cold-chain", objective=config.objective)
        new_job = job(new_config, config.jobs + cycle)
        new_job["release_s"] = at
        new_job["activities"][0]["windows"] = [{"start_s": at + 300, "end_s": at + 900}]
        new_job["activities"][1]["windows"] = [{"start_s": at + 600, "end_s": at + 3600}]
        payload = {"job": new_job, "not_visible_before_release": True}
    return {"id": identifier("event", index), "kind": kind, "occurred_at_s": at,
            "target": {"type": entity_type, "id": entity_id}, "channel": kind,
            "expected_channel_revision": expected, "channel_revision": expected + 1,
            "payload": payload, "knowledge": "revealed_at_event_time_only"}


def records(config: Config) -> Iterator[dict]:
    """Retain only current record; counts do not allocate arrays or state maps."""
    config.validate()
    sequence = 0

    def wrap(record_type: str, payload: dict) -> dict:
        nonlocal sequence
        sequence += 1
        return {"schema": SCHEMA, "stream_revision": sequence, "record_type": record_type,
                "provenance": "synthetic_invented_research_not_observed_operations", "payload": payload}

    yield wrap("manifest", {"id": "scenario", "status": "research_proposal", "solver_schema_compatible": False,
                            "config": vars(config), "time_origin": "synthetic-day-start-seconds",
                            "count_semantics": "jobs_are_initial_definitions_job_requested_events_each_add_one_job",
                            "geometry": "synthetic_planar_metres_not_road_or_geodesic", "zone_count": 20,
                            "reveal_semantics": "definitions_known_initially_events_revealed_only_at_occurred_at_s",
                            "entity_base_revision": 0, "event_revision_scope": "target_type_target_id_channel",
                            "feasibility_claim": "not_guaranteed_includes_deliberate_conflicts",
                            "scale_claim": "stream_generation_only_no_full_problem_or_solver_capacity_claim"})
    yield wrap("policy", {"id": "dispatch-objective", "objective": POLICIES[config.objective],
                          "cargo_conflicts": [["food", "hazardous"]],
                          "cargo_conflict_scope": "shared_unisolated_compartment_while_onboard",
                          "hard_constraints_never_trade_for_profit": True})
    yield wrap("feed", {"id": "synthetic-traffic", "kind": "traffic", "live_provider_connected": False})
    yield wrap("feed", {"id": "synthetic-weather", "kind": "weather", "live_provider_connected": False})
    for index in range(20):
        yield wrap("site", {"id": identifier("site", index), "location": {"x_m": index % 5 * 8000, "y_m": index // 5 * 8000},
                            "kind": "hub_with_handover_bay", "service_s": 300})
        yield wrap("corridor", {"id": identifier("corridor", index), "site_id": identifier("site", index),
                                "scope": "synthetic_zone_not_real_road_segments"})
    for index in range(2 * config.vehicles):
        reserve = index % 2 == 1
        yield wrap("driver", {"id": identifier("driver", index), "home_site_id": identifier("site", index // 2 % 20),
                              "availability": [{"start_s": 6 * 3600 if not reserve else 7 * 3600, "end_s": 16 * 3600}],
                              "unavailable": [{"start_s": 12 * 3600, "end_s": 12 * 3600 + 1800}],
                              "max_work_s": 8 * 3600, "max_continuous_driving_s": 4 * 3600,
                              "required_break_s": 1800, "skills": ["cold_chain", "hazmat", "passenger"]})
    for index in range(config.vehicles):
        yield wrap("vehicle", vehicle(index))
    for index in range(config.jobs):
        contract = split_start(config, index)
        if contract == index:
            yield wrap("contract", {"id": identifier("contract", index), "required_parts": ["A", "B"],
                                    "distinct_vehicles_min": 2, "revenue_cents": 50000,
                                    "revenue_rule": "all_parts_delivered_then_count_once_else_zero",
                                    "latest_completion_s": 17 * 3600, "completion_spread_max_s": 1800,
                                    "mandatory": False})
        yield wrap("job", job(config, index))
    for index in range(config.events):
        yield wrap("event", event(config, index))


def emit(config: Config, stream: TextIO | None) -> dict:
    """Count and hash the exact UTF-8 JSONL bytes, optionally writing them."""
    digest = hashlib.sha256()
    count = size = 0
    for record in records(config):
        text = json.dumps(record, separators=(",", ":"), sort_keys=True, allow_nan=False) + "\n"
        raw = text.encode("utf-8")
        digest.update(raw)
        count += 1
        size += len(raw)
        if stream is not None:
            stream.write(text)
    return {"schema": SCHEMA, "record_count": count, "utf8_bytes": size, "sha256": digest.hexdigest(),
            "jobs": config.jobs, "events": config.events, "vehicles": config.vehicles,
            "additional_jobs_released_by_events": config.events // len(EVENT_KINDS),
            "status": "generation_only_no_solver_executed", "synthetic": True}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jobs", type=int, default=300)
    parser.add_argument("--events", type=int, default=120)
    parser.add_argument("--vehicles", type=int, default=40)
    parser.add_argument("--seed", type=int, default=20261019)
    parser.add_argument("--case", choices=CASES, default="mixed-fleet")
    parser.add_argument("--objective", choices=tuple(POLICIES), default="profit")
    parser.add_argument("--count-only", action="store_true", help="Hash/count every encoded record; store no JSONL")
    args = parser.parse_args()
    config = Config(args.jobs, args.events, args.vehicles, args.seed, args.case, args.objective)
    try:
        config.validate()
    except ValueError as error:
        parser.error(str(error))
    # Windows stdout otherwise translates LF to CRLF and breaks byte receipts.
    if not args.count_only and hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    receipt = emit(config, None if args.count_only else sys.stdout)
    sys.stderr.write(json.dumps(receipt, sort_keys=True) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
