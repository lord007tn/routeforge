"""Index exact saved requests without changing inputs or invoking an engine."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path


def canonical_world(request: dict) -> bytes:
    value = {key: val for key, val in request.items() if key != "previous_solution"}
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def arm_name(directory: Path) -> str | None:
    return {"warm": "warm", "cold": "cold", "positive-warm": "warm",
            "positive-cold": "cold"}.get(directory.name)


def inspect(directory: Path) -> tuple[dict, bytes]:
    path = directory / "request.json"
    raw = path.read_bytes()
    request = json.loads(raw)
    p = request["problem"]
    if p["config"]["time_limit_ms"] != 20_000 or p["config"]["parallelism"] != 1:
        raise ValueError(f"{path}: exact 20000ms/one-worker request required")
    world = canonical_world(request)
    return {"request_directory": str(directory.resolve()),
            "input_original_byte_sha256": hashlib.sha256(raw).hexdigest(),
            "python_canonical_world_sha256": hashlib.sha256(world).hexdigest(),
            "hint_present": request.get("previous_solution") is not None,
            "revision": request["revision"], "observed_at_s": request["now_s"],
            "jobs": len(p["jobs"]), "vehicles": len(p["vehicles"]),
            "activity_stops": sum(len(j["activities"]) for j in p["jobs"]),
            "completed_activities": len(request.get("completed", []))}, world


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("request_directories", nargs="+", type=Path)
    args = parser.parse_args()
    if args.output.exists():
        raise SystemExit("index exists; preserve the previous snapshot")
    if len({p.resolve() for p in args.request_directories}) != len(args.request_directories):
        raise SystemExit("duplicate request directory")
    entries = []
    paired_worlds = {}
    for directory in args.request_directories:
        entry, world = inspect(directory)
        entries.append(entry)
        arm = arm_name(directory)
        if arm is not None:
            siblings = paired_worlds.setdefault(str(directory.parent.resolve()), {})
            if arm in siblings:
                raise ValueError(f"{directory.parent}: duplicate normalized {arm} arm")
            siblings[arm] = world
    pairs = 0
    for parent, arms in paired_worlds.items():
        if set(arms) == {"warm", "cold"}:
            if arms["warm"] != arms["cold"]:
                raise ValueError(f"{parent}: warm/cold observations differ")
            pairs += 1
    manifest = {"schema_version": 1, "kind": "frozen_existing_request_bytes",
                "source_script_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                "backend_budget_ms": 20_000, "full_budget_ms": 30_000,
                "workers": 1, "linux_cpu_affinity": "4",
                "common_world_encoding": "Python sorted compact JSON; compare only with this same encoding",
                "matched_warm_cold_pairs": pairs, "requests": entries}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(manifest, indent=2, allow_nan=False))
    print(json.dumps({"index": str(args.output), "requests": len(entries), "matched_warm_cold_pairs": pairs}))


if __name__ == "__main__":
    main()
