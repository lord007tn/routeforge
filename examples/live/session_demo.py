#!/usr/bin/env python3
"""Exercise the actual JSONL wire interface with synthetic observed riders."""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import subprocess
from demo import fixtures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", type=Path, required=True)
    args = parser.parse_args()
    engine = args.engine.resolve()
    problem, request = fixtures()
    update = {"command": "replan", "event_id": "observed-2",
              "base_revision": 1, "request": request}
    substituted = copy.deepcopy(update)
    substituted["event_id"] = "substituted-stop"
    substituted["base_revision"] = 2
    substituted["request"]["revision"] = 3
    substituted["request"]["previous_revision"] = 2
    substituted["request"]["problem"]["jobs"][0]["activities"][1]["places"][0]["location"] = 0
    commands = [{"command": "initialize", "event_id": "initial-1", "revision": 1,
                 "problem": problem}, update, copy.deepcopy(update), substituted,
                {"command": "snapshot"}]
    wire = "".join(json.dumps(command) + "\n" for command in commands)
    result = subprocess.run([str(engine), "stream"], input=wire, capture_output=True,
                            text=True, timeout=30, check=True)
    replies = [json.loads(line) for line in result.stdout.splitlines()]
    assert len(replies) == 5, result.stdout
    assert replies[0]["kind"] == "initialized"
    assert replies[1]["kind"] == "replanned" and replies[1]["result"]["solution"]["dispatchable"]
    assert replies[2]["kind"] == "duplicate"
    assert replies[3]["error"] == "rejected_event" and "location" in " ".join(replies[3]["details"])
    assert replies[4]["revision"] == 2 and replies[4]["dispatchable"] and replies[4]["plan_current"]
    directory = Path(__file__).resolve().parent / "generated"
    directory.mkdir(exist_ok=True)
    (directory / "session.commands.jsonl").write_text(wire, encoding="utf-8")
    (directory / "session.replies.jsonl").write_text(result.stdout, encoding="utf-8")
    print(json.dumps({"valid": True, "commands": len(commands),
        "checked": ["initialize", "observed_replan", "duplicate", "stop_substitution_rejected", "current_snapshot"],
        "engine_sha256": hashlib.sha256(engine.read_bytes()).hexdigest()}, indent=2))


if __name__ == "__main__":
    main()
