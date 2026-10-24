"""Check the packaged CLI, error contract, strict dispatch and weather adapter."""
import datetime as dt
import hashlib
import json
import subprocess
from pathlib import Path

from acceptance import independent_check
from import_weather import convert as weather

ROOT = Path(__file__).resolve().parents[1]


def main():
    binary = ROOT / "bin/routeforge"
    output = ROOT / "verification/smoke"
    output.mkdir(parents=True, exist_ok=True)
    results = []

    def call(args, expected=0):
        result = subprocess.run([str(binary), *map(str, args)], capture_output=True, text=True, timeout=35)
        assert result.returncode == expected, (args, result.returncode, result.stderr)
        return result

    def solve(name, p):
        source = output / f"{name}.problem.json"
        dest = output / f"{name}.solution.json"
        source.write_text(json.dumps(p))
        call(["solve", source, dest])
        call(["validate", source, dest])
        solution = json.loads(dest.read_text())
        validation = independent_check(p, solution)
        return source, dest, solution, validation

    quickstart = json.loads((ROOT / "examples/quickstart.json").read_text())
    source, dest, solution, validation = solve("quickstart", quickstart)
    assert solution["status"] == "complete_feasible" and solution["dispatchable"]
    results.append({"name": "quickstart_file_output", **validation})

    stdout_result = call(["solve", source])
    assert json.loads(stdout_result.stdout)["status"] == "complete_feasible"
    results.append({"name": "quickstart_stdout_output", "valid": True})

    solution["total_distance_m"] += 1
    tampered = output / "tampered.solution.json"
    tampered.write_text(json.dumps(solution))
    assert not json.loads(call(["validate", source, tampered], 1).stderr)["valid"]
    results.append({"name": "tampered_solution_exit_1", "valid": True})

    bad = {**quickstart, "typo_capacity": 10}
    bad_path = output / "unknown-field.problem.json"
    bad_path.write_text(json.dumps(bad))
    assert json.loads(call(["solve", bad_path], 2).stderr)["error"] == "invalid_input"
    results.append({"name": "unknown_field_exit_2", "valid": True})

    malformed = output / "malformed.problem.json"
    malformed.write_text('{"jobs":')
    assert json.loads(call(["solve", malformed], 2).stderr)["error"] == "invalid_input"
    results.append({"name": "malformed_json_exit_2", "valid": True})

    p = json.loads((ROOT / "examples/rich-bus.json").read_text())
    p["config"]["allow_partial"] = False
    _, _, solution, validation = solve("strict-partial", p)
    assert not solution["dispatchable"] and solution["unassigned"][0]["job_id"] == "too-large"
    assert any(v["kind"] == "refuel" for r in solution["routes"] for v in r["visits"])
    results.append({"name": "strict_partial_and_refuelling", **validation})

    snapshot = json.loads((ROOT / "examples/weather.synthetic-snapshot.json").read_text())
    bands = weather(snapshot, 1792022400., 0.1, 15., 1.05)
    weather_path = output / "weather-bands.json"
    weather_path.write_text(json.dumps(bands))
    quickstart["conditions"].extend(bands["conditions"])
    quickstart["provenance"].update(bands["provenance"])
    _, _, solution, validation = solve("weather-overlay", quickstart)
    assert solution["status"] == "complete_feasible"
    results.append({"name": "weather_snapshot_to_feasible_routes", **validation})

    recorded = {"generated_at":dt.datetime.now(dt.timezone.utc).isoformat(),"binary_sha256":hashlib.sha256(binary.read_bytes()).hexdigest(),"checks":results,"scope":"Packaged Linux CLI, synthetic inputs only; no provider calls."}
    (ROOT / "verification/smoke.json").write_text(json.dumps(recorded, indent=2))
    print(json.dumps({"passed": len(results), "binary_sha256": recorded["binary_sha256"]}))


if __name__ == "__main__":
    main()
