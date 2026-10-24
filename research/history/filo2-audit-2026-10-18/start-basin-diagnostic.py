#!/usr/bin/env python3
"""Competitor-assisted Quiet15 continuations; never a cold solver ranking."""
import time
PROCESS_STARTED = time.monotonic()
import os
import sys
import json

if __name__ == "__main__" and "--arm" in sys.argv:
    with open(os.path.join(sys.argv[sys.argv.index("--directory") + 1], "owned-group.json"), "x") as stream:
        json.dump({"pid": os.getpid(), "pgid": os.getpgrp()}, stream)

import argparse
import copy
import hashlib
import importlib.util
import math
from pathlib import Path
import re
import shutil
import unittest

HERE = Path(__file__).resolve().parent
LAB = HERE.parents[1]
VERIFY = LAB / "engines/tour-search/verification"
PARENT = LAB / "results/competition-round5/tour-search/route-tier-ghent2-78"
PARENT_SHA = "dfde58f23758bb13373a51999fee11b58111938a13a9b6cd3f960876733ed603"
REENTRY_SHA = "04e9a8e197e77ca187bde77215a802336993796422ff562a2fc5a893c1ee4d27"
MASTER_SHA = "293ad7411876f444ac3690ffee87c254ecb23bfc697d102376928b24632ad9b4"
NAME, PROFILE, SEED = "filo2-start-basin-01", "filo2-start-basin-v1", 79
ROOT = LAB / "results/competition-round5" / NAME
READY = LAB / "results/competition-round5/filo2-start-basin-readiness-01"
ORDER = ((5000, ("own", "filo")), (10000, ("filo", "own")))
IMPORTS = ("engines/tour-search/verification/reentry_screen.py", "engines/tour-search/benchmark.py",
           *("benchmarks/" + name + ".py" for name in ("common", "run", "cvrp_contract", "rich_check",
                                                      "rich_replay")))
TINY = LAB / "work/reentry-preflight-02/quiet15/input.json"
TINY_SHA = "7acaf2b91771decb3513947b685d761783051df9800adef6d70ef673b01a4428"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def read(path):
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, "duplicate JSON key: " + key)
            result[key] = value
        return result
    def constant(value):
        raise ValueError("nonfinite JSON constant: " + value)
    return json.loads(Path(path).read_bytes(), object_pairs_hook=pairs, parse_constant=constant)


def save(path, value):
    temporary = path.with_suffix(path.suffix + ".tmp")
    temporary.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")
    os.replace(temporary, path)


def unchanged(pins):
    for name, digest in pins.items():
        path = Path(name)
        require(not path.is_symlink() and sha(path) == digest, "registered source/input/binary drift: " + str(path))


def helpers():
    require(sha(PARENT / "summary.json") == PARENT_SHA, "saved seed78 summary changed")
    parent = read(PARENT / "summary.json")
    require(parent["profile"] == "tier-search-v1" and parent["seed"] == 78
            and parent["postflight_identity_check"] == {"passed": True, "drift": []}
            and len(parent["rows"]) == 6 and all(row["validated"] is True for row in parent["rows"]),
            "seed78 no longer denotes six admitted cold outcomes")
    for name in IMPORTS:
        require(sha(LAB / name) == parent["source_sha256"][name]
                == sha(PARENT / "source" / name), "trusted current helper differs from saved source: " + name)
    require(sha(VERIFY / "reentry_screen.py") == REENTRY_SHA, "reentry wrapper literal changed")
    spec = importlib.util.spec_from_file_location("start_basin_reentry", VERIFY / "reentry_screen.py")
    base = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(base)
    base.SEED = SEED
    return base, parent


def initial_proposal(base, problem, solution, origin):
    """Preserve saved vehicle assignment and within-route activity order exactly."""
    if origin == "own":
        proposal, _, replay = base.release_proposal(problem, solution)
        cost = solution["objective_cost"]
    else:
        require(origin == "filo", "unregistered start family")
        replay = base.check_orders(problem, solution["routes"])
        cost = solution["reported_distance_m"]
        lookup = {job["id"]: job for job in problem["jobs"]}
        proposal = {"routes": [{"vehicle_id": route["vehicle_id"], "activities": [
            {"job_id": job, "activity_id": lookup[job]["activities"][0]["id"]} for job in route["job_ids"]]}
            for route in solution["routes"]]}
    require(type(cost) in (int, float) and math.isfinite(cost) and cost >= 0 and cost == round(cost)
            and replay["valid"] is True and replay["complete"] is True and replay["distance_m"] == cost,
            "saved start does not independently replay at its published exact objective")
    proposal["source"] = "competitor-assisted-start-basin-diagnostic"
    return proposal, cost


def same_orders(first, second):
    def orders(value):
        routes = value["routes"]
        require(len({route["vehicle_id"] for route in routes}) == len(routes), "duplicate route vehicle")
        return {route["vehicle_id"]: route["activities"] for route in routes}
    require(orders(first) == orders(second), "canonical preparation changed a saved start's vehicle or stop order")


def publish(base, problem, proposal, master, directory, prefix, deadline, expected_cost):
    proposal_path, result_path = directory / (prefix + "-proposal.json"), directory / (prefix + "-admitted.json")
    save(proposal_path, proposal)
    millis = math.floor((deadline - time.monotonic()) * 1000)
    require(millis > 0, "canonical publication has no remaining budget")
    command = [str(master), "admit", str(directory / "input.json"), str(proposal_path), str(result_path), str(millis)]
    base.child_call(command, deadline, directory, prefix)
    result = read(result_path)
    solution = result["solution"]
    require(not result["rejected_routes"] and not result["publication_errors"]
            and not solution["unassigned"] and solution["objective_cost"] == expected_cost,
            "canonical publication rejected or changed the plan")
    actual, _, _ = base.release_proposal(problem, solution)
    same_orders(proposal, actual)
    return solution, command


def arm(args):
    base, _ = helpers()
    directory = args.directory.resolve()
    plan = read(args.plan)
    require(sha(args.plan) == args.plan_sha256, "arm launch plan changed")
    unchanged(plan["watched_sha256"])
    deadline = PROCESS_STARTED + 30
    receipt = {"profile": PROFILE, "start_family": args.arm, "seed": SEED,
               "competitor_assisted": True, "process_group": os.getpgrp(), "passed": False}
    try:
        problem = read(directory / "input.json")
        start = read(directory / "start-solution.json")
        local_pins = {str(directory / name): sha(directory / name) for name in ("input.json", "start-solution.json")}
        certificate = base.certify_cvrp(problem)
        settings = read(args.quiet_env)
        require(sha(args.binary) == base.QUIET_SHA and sha(args.master) == MASTER_SHA
                and sha(args.quiet_env) == base.QUIET_ENV_SHA, "frozen executable/settings changed")
        environment = base.quiet_environment(dict(os.environ), settings)
        proposal, start_cost = initial_proposal(base, problem, start, args.arm)
        initial, initial_command = publish(base, problem, proposal, args.master, directory, "initial",
            min(deadline - base.PUBLICATION_RESERVE, time.monotonic() + 2.), start_cost)
        hint = directory / "initial-canonical.json"
        save(hint, initial)
        local_pins[str(hint)] = sha(hint)
        private = copy.deepcopy(problem)
        grant = base.release_grant(PROCESS_STARTED, time.monotonic())
        if args.tiny:
            grant = min(grant, 50)
        private["config"]["time_limit_ms"] = grant
        native_input, native_output = directory / "native-input.json", directory / "native-solution.json"
        save(native_input, private)
        local_pins[str(native_input)] = sha(native_input)
        command = [str(args.binary), "improve", str(native_input), str(native_output), str(hint)]
        receipt.update(command=command, initial_admission_command=initial_command, initial_cost=start_cost,
            initial_canonical_sha256=sha(hint), solver_grant_ms=grant, certificate=certificate,
            native_input_sha256=sha(native_input), algorithm_environment=settings,
            algorithm_environment_sha256=base.QUIET_ENV_SHA, timer_contract="complete measured process30s; native grant after charged initial canonicalization")
        base.child_call(command, deadline - base.PUBLICATION_RESERVE, directory, "native", env=environment)
        native = read(native_output)
        proposal, replay, orders = base.release_proposal(problem, native)
        cost = native["objective_cost"]
        starts = re.findall(r"^localized initial=([^ ]+) final=([^ ]+) settings=Settings \{",
                            (directory / "native-stderr.txt").read_text(), flags=re.MULTILINE)
        require(len(starts) == 1 and float(starts[0][0]) == start_cost and float(starts[0][1]) == cost,
                "actual native search did not start at the checked hint or publish its reported final objective")
        statistics = native["statistics"]
        require(cost <= start_cost and type(statistics["seed"]) is int and statistics["seed"] == SEED
                and type(statistics["workers"]) is int and statistics["workers"] == 1,
                "continuation lost its supplied floor or used another seed/worker count")
        final, final_command = publish(base, problem, proposal, args.master, directory, "final", deadline, cost)
        save(directory / "solution.json", final)
        unchanged(local_pins)
        unchanged(plan["watched_sha256"])
        receipt.update(cost=cost, own_search_gain=start_cost - cost, native_statistics=statistics,
            native_original_replay=replay, native_order_replay=orders, admission_command=final_command,
            elapsed_s=time.monotonic() - PROCESS_STARTED, passed=True)
        require(receipt["elapsed_s"] <= 30, "continuation publication exceeded complete30s")
        save(directory / "arm.json", receipt)
        require(time.monotonic() <= deadline, "continuation receipt publication exceeded complete30s")
        return 0
    except Exception as error:
        receipt.update(passed=False, error=f"{type(error).__name__}: {error}", elapsed_s=time.monotonic() - PROCESS_STARTED)
        save(directory / "arm.json", receipt)
        return 1


def complete(rows, postflight, expected):
    return ([(row.get("size"), row.get("arm")) for row in rows] == expected and postflight is True
            and all(row.get("validated") is True and row.get("owned_group_after_measure") == [] for row in rows))


def prepare(base, parent, root):
    binary = base.QUIET / "bin/routeforge"
    master = LAB / "engines/route-master/target/release/route-master"
    quiet, sources = base.quiet_provenance(binary)
    master_proof, master_sources = base.master_provenance(master)
    require(master_proof["binary_sha256"] == MASTER_SHA, "canonical publisher literal changed")
    sources += master_sources + [LAB / name for name in IMPORTS]
    sources += [Path(__file__).resolve(), HERE / "start-basin-protocol.md", VERIFY / "detached-screen.py"]
    inputs = [PARENT / "summary.json"]
    for size, arms in ORDER:
        for origin in arms:
            label = "quiet15" if origin == "own" else "filo"
            row = next(row for row in parent["rows"] if row["size"] == size and row["arm"] == label)
            directory = PARENT / f"n{size}-seed78-{label}"
            for name, expected in (("input.json", row["input_sha256"]), ("solution.json", row["solution_sha256"])):
                require(sha(directory / name) == expected, "saved start/input changed")
                inputs.append(directory / name)
            inputs.append(LAB / row["original_input_path"])
            require(sha(inputs[-1]) == row["original_input_sha256"], "original shared business model changed")
    sources, inputs = sorted(set(sources)), sorted(set(inputs))
    watched = {str(path): sha(path) for path in sources + inputs + [binary, master]}
    for path in sources + inputs:
        copied = root / "source" / path.relative_to(LAB)
        copied.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, copied)
        watched[str(copied)] = watched[str(path)]
    frozen = {}
    for name, path in (("quiet15", binary), ("canonical_admission", master)):
        copied = root / "binaries" / (name + "-" + watched[str(path)][:16])
        copied.parent.mkdir(exist_ok=True)
        shutil.copy2(path, copied)
        copied.chmod(0o755)
        watched[str(copied)] = watched[str(path)]
        frozen[name] = str(copied)
    unchanged(watched)
    return {"profile": PROFILE, "seed": SEED, "competitor_assisted": True,
            "parent_summary_sha256": PARENT_SHA, "quiet15_provenance": quiet,
            "canonical_admission_provenance": master_proof, "watched_sha256": watched, "binaries": frozen,
            "seconds": 30, "cpu_affinity": [4], "workers": 1, "memory_gib": 8,
            "declared_outcomes": 4, "schedule": [[size, list(arms)] for size, arms in ORDER]}


def measure_arm(base, root, plan, size, origin, problem, start, *, tiny=False):
    directory = root / f"n{size}-seed{SEED}-{origin}"
    directory.mkdir()
    save(directory / "input.json", problem)
    save(directory / "start-solution.json", start)
    row = {"size": size, "arm": origin, "seed": SEED, "validated": False,
           "input_sha256": sha(directory / "input.json"), "start_solution_sha256": sha(directory / "start-solution.json")}
    command = [sys.executable, "-B", str(Path(__file__).resolve()), "--arm", origin, "--directory", str(directory),
               "--plan", str(root / "plan.json"), "--plan-sha256", sha(root / "plan.json"),
               "--binary", plan["binaries"]["quiet15"], "--master", plan["binaries"]["canonical_admission"],
               "--quiet-env", str(root / "source" / base.QUIET_ENV.relative_to(LAB))]
    if tiny:
        command.append("--tiny")
    try:
        unchanged(plan["watched_sha256"])
        row.update(base.current.measure(command, directory, 30, 1, 8,
            cpu_offset=sorted(os.sched_getaffinity(0)).index(4)))
        require(base.resource_valid(row), "strict measured/GNU wall, CPU, memory or exit contract failed")
        receipt = read(directory / "arm.json")
        require(receipt["passed"] is True and receipt["profile"] == PROFILE and receipt["start_family"] == origin
                and receipt["seed"] == SEED and 0 <= receipt["elapsed_s"] <= 30, "continuation receipt failed")
        require(sha(directory / "input.json") == row["input_sha256"]
                and sha(directory / "start-solution.json") == row["start_solution_sha256"], "continuation changed its input/start")
        solution = read(directory / "solution.json")
        _, replay, orders = base.release_proposal(problem, solution)
        _, start_cost = initial_proposal(base, problem, start, origin)
        cost = solution["objective_cost"]
        require(cost == receipt["cost"] <= start_cost and start_cost == receipt["initial_cost"], "saved continuation objective differs")
        row.update(validated=True, start_cost=start_cost, cost=cost, own_search_gain=start_cost - cost,
                   original_model_replay=replay, original_order_replay=orders, receipt=receipt,
                   solution_sha256=sha(directory / "solution.json"))
    except Exception as error:
        row["failure"] = f"{type(error).__name__}: {error}"
    try:
        owned = read(directory / "owned-group.json")
        require(type(owned["pid"]) is int and owned["pid"] > 1
                and type(owned["pgid"]) is int and owned["pgid"] > 1, "arm original group identity differs")
        row["owned_process_group"] = owned
        row["owned_group_after_measure"] = base.group_members(owned["pgid"])
        require(row["owned_group_after_measure"] == [], "original arm group still has live members")
    except Exception as error:
        row.update(validated=False, cleanup_error=f"{type(error).__name__}: {error}")
    row["artifact_sha256"] = {path.relative_to(directory).as_posix(): sha(path)
        for path in sorted(directory.rglob("*")) if path.is_file()}
    return row


def cohort(readiness=False):
    root = READY if readiness else ROOT
    root.mkdir(parents=True, exist_ok=False)
    report = {"profile": PROFILE, "competitor_assisted": True, "readiness": readiness,
              "declared_outcomes": 1 if readiness else 4, "rows": [], "screen_decision": "running"}
    watched = {}
    try:
        require(Path("/proc/self/stat").is_file() and 4 in os.sched_getaffinity(0), "Linux CPU4/process-group observation required")
        base, parent = helpers()
        plan = prepare(base, parent, root)
        watched = plan["watched_sha256"]
        if readiness:
            require(sha(TINY) == TINY_SHA, "readiness original triangle changed")
            watched[str(TINY)] = TINY_SHA
            shutil.copy2(TINY, root / "tiny-original.json")
            watched[str(root / "tiny-original.json")] = TINY_SHA
            plan.update(declared_outcomes=1, schedule=[[2, ["filo"]]], readiness=True)
        else:
            ready = read(READY / "summary.json")
            require(ready.get("screen_decision") == "completed_readiness_no_quality_claim"
                    and ready.get("postflight_identity_check", {}).get("passed") is True
                    and ready.get("producer_sha256") == sha(Path(__file__).resolve())
                    and ready.get("protocol_sha256") == sha(HERE / "start-basin-protocol.md")
                    and len(ready.get("rows", [])) == 1 and ready["rows"][0].get("validated") is True,
                    "source-bound actual warm CLI readiness must pass before the four continuations")
            watched[str(READY / "summary.json")] = sha(READY / "summary.json")
        plan["watched_sha256"] = watched
        save(root / "plan.json", plan)
        watched[str(root / "plan.json")] = sha(root / "plan.json")
        report.update(plan_sha256=watched[str(root / "plan.json")], producer_sha256=sha(Path(__file__).resolve()),
                      protocol_sha256=sha(HERE / "start-basin-protocol.md"), seed=SEED)
        save(root / "summary.json", report)
        if readiness:
            problem = read(TINY)
            problem["config"].update(seed=SEED, parallelism=1, time_limit_ms=30000, max_iterations=1)
            start = {"routes": [{"vehicle_id": problem["vehicles"][0]["id"],
                                  "job_ids": [job["id"] for job in problem["jobs"]], "start_s": 0}], "reported_distance_m": 12}
            schedule = [(2, "filo", problem, start)]
        else:
            schedule = []
            for size, arms in ORDER:
                original = read(LAB / base.current.CASES[size])
                problem = base.shared_problem(original)
                for origin in arms:
                    label = "quiet15" if origin == "own" else "filo"
                    schedule.append((size, origin, problem, read(PARENT / f"n{size}-seed78-{label}/solution.json")))
        for size, origin, problem, start in schedule:
            row = measure_arm(base, root, plan, size, origin, problem, start, tiny=readiness)
            report["rows"].append(row)
            save(root / "summary.json", report)
            print(json.dumps({key: row.get(key) for key in ("size", "arm", "start_cost", "cost", "validated", "failure", "cleanup_error")}), flush=True)
            require("cleanup_error" not in row, "later continuations stopped because owned termination is uncertain")
    except Exception as error:
        report["failure"] = f"{type(error).__name__}: {error}"
    finally:
        drift = []
        for name, digest in watched.items():
            try:
                unchanged({name: digest})
            except (OSError, ValueError):
                drift.append(name)
        report["postflight_identity_check"] = {"passed": not drift, "drift": drift}
        expected = [(2, "filo")] if readiness else [(size, origin) for size, origins in ORDER for origin in origins]
        valid = "failure" not in report and complete(report["rows"], not drift, expected)
        report["screen_decision"] = ("completed_readiness_no_quality_claim" if readiness else "completed_diagnostic_no_quality_claim") if valid else "failed_diagnostic_no_quality_claim"
        report["artifact_sha256"] = {path.relative_to(root).as_posix(): sha(path) for path in sorted(root.rglob("*"))
                                      if path.is_file() and path != root / "summary.json"}
        save(root / "summary.json", report)
    return 0 if valid else 1


class ContractTests(unittest.TestCase):
    def test_fixed_four_competitor_assisted_continuations(self):
        self.assertEqual(ORDER, ((5000, ("own", "filo")), (10000, ("filo", "own"))))
        rows = [{"size": size, "arm": origin, "validated": True, "owned_group_after_measure": []}
                for size, origins in ORDER for origin in origins]
        expected = [(row["size"], row["arm"]) for row in rows]
        self.assertTrue(complete(rows, True, expected))
        for wrong in (rows[:-1], list(reversed(rows)), [rows[0] | {"validated": False}, *rows[1:]],
                      [rows[0] | {"owned_group_after_measure": [123]}, *rows[1:]]):
            self.assertFalse(complete(wrong, True, expected))
        self.assertFalse(complete(rows, False, expected))

    def test_canonical_preparation_cannot_change_vehicle_or_stop_order(self):
        proposal = {"routes": [{"vehicle_id": "v", "activities": [{"job_id": "a", "activity_id": "drop"},
                                                                     {"job_id": "b", "activity_id": "drop"}]}]}
        same_orders(proposal, copy.deepcopy(proposal))
        for mutation in (lambda value: value["routes"][0].update(vehicle_id="other"),
                         lambda value: value["routes"][0]["activities"].reverse(),
                         lambda value: value["routes"].append(copy.deepcopy(value["routes"][0]))):
            wrong = copy.deepcopy(proposal)
            mutation(wrong)
            with self.assertRaises(ValueError):
                same_orders(proposal, wrong)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--readiness", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--arm", choices=("own", "filo"))
    parser.add_argument("--directory", type=Path)
    parser.add_argument("--plan", type=Path)
    parser.add_argument("--plan-sha256")
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--master", type=Path)
    parser.add_argument("--quiet-env", type=Path)
    parser.add_argument("--tiny", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return 0 if unittest.TextTestRunner(verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(ContractTests)).wasSuccessful() else 1
    return arm(args) if args.arm else cohort(args.readiness)


if __name__ == "__main__":
    sys.exit(main())
