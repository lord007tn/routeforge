#!/usr/bin/env python3
"""Hash retained laboratory artifacts without including disposable environments.

Run after benchmarks finish. Paths are relative, so an intact copied laboratory
can be checked on another host. The inventory itself and Git metadata are omitted.
This is an integrity inventory, not a signature or a source licence grant.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path

LAB = Path(__file__).resolve().parents[1]
EXCLUDED_DIRS = {".git", ".cache", ".venv", "target", "__pycache__"}


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=LAB / "ARTIFACTS.json")
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    output = args.output.resolve()
    if args.verify:
        inventory = json.loads(output.read_text(encoding="utf-8"))
        failures = []
        for row in inventory["files"]:
            path = (LAB / row["path"]).resolve()
            if not path.is_relative_to(LAB.resolve()):
                failures.append({"path": row["path"], "reason": "outside laboratory"})
            elif not path.is_file() or path.stat().st_size != row["bytes"] or digest(path) != row["sha256"]:
                failures.append({"path": row["path"], "reason": "missing or changed"})
        print(json.dumps({"checked": len(inventory["files"]), "valid": not failures, "failures": failures}, indent=2))
        return int(bool(failures))
    rows = []
    for root, directories, files in os.walk(LAB):
        directories[:] = sorted(name for name in directories if name not in EXCLUDED_DIRS)
        for name in sorted(files):
            path = Path(root) / name
            if path.resolve() == output or name.endswith(".pyc") or ".tmp-" in name:
                continue
            rows.append({"path": path.relative_to(LAB).as_posix(), "bytes": path.stat().st_size, "sha256": digest(path)})
    output.write_text(json.dumps({"created_at_utc": datetime.now(timezone.utc).isoformat(),
        "excluded_directories": sorted(EXCLUDED_DIRS), "file_count": len(rows),
        "total_bytes": sum(row["bytes"] for row in rows), "files": rows}, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"path": str(output), "file_count": len(rows), "total_bytes": sum(row["bytes"] for row in rows)}))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
