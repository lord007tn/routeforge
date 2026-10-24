#!/usr/bin/env python3
"""Record actual upstream checkouts separately from installed solver wheels."""
import argparse
import hashlib
import json
import subprocess
from datetime import datetime, timezone
from pathlib import Path

LAB = Path(__file__).resolve().parents[1]
NAMES = {
    "PyVRP": "MIT",
    "HGS-CVRP": "MIT",
    "vroom": "BSD-2-Clause",
    "or-tools": "Apache-2.0",
    "vrp": "Apache-2.0",
    "euro-neurips-vrp-2022-quickstart": "MIT code; CC BY-NC 4.0 instance data",
    "euro-meets-neurips-2022": "MIT",
    "RegretPolicy_DVRPTW": "No top-level LICENSE found; inspect-only",
}


def git(root, *args):
    # These public clones were created by Windows Git with autocrlf=true.
    # WSL Git must normalize the same checkout convention when checking diffs.
    return subprocess.check_output([
        "git", "-c", "core.autocrlf=true", "-c", "core.filemode=false",
        "-C", str(root), *args,
    ], text=True).strip()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, default=LAB / "research" / "SOURCES.json")
    parser.add_argument("--include-filo2", action="store_true")
    args = parser.parse_args()
    names = dict(NAMES)
    if args.include_filo2:
        names["filo2"] = "GPL-3.0; isolated benchmark executable only; no engine linkage or copied implementation"
    rows = []
    for name, license_note in names.items():
        root = LAB / "third_party" / name
        files = git(root, "ls-files").splitlines()
        notices = []
        for relative in files:
            path = Path(relative)
            if len(path.parts) == 1 and path.name.lower().startswith(("license", "copying", "notice")):
                raw = (root / relative).read_bytes()
                notices.append({"path": relative, "sha256": hashlib.sha256(raw).hexdigest()})
        rows.append({
            "name": name, "path": root.relative_to(LAB).as_posix(),
            "origin": git(root, "remote", "get-url", "origin"),
            "commit": git(root, "rev-parse", "HEAD"),
            "working_tree_status": git(root, "status", "--porcelain"),
            "tracked_working_tree_status": git(root, "status", "--porcelain", "--untracked-files=no"),
            "shallow": git(root, "rev-parse", "--is-shallow-repository") == "true",
            "license_observation": license_note, "root_notices": notices,
            "tracked_instructions": [p for p in files if Path(p).name == "AGENTS.md"],
        })
    dest = args.output if args.output.is_absolute() else LAB / args.output
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text(json.dumps({
        "observed_at_utc": datetime.now(timezone.utc).isoformat(),
        "checkout_convention": "Windows Git autocrlf=true, filemode=false; normalized status",
        "note": "Research source commits are not asserted to match installed benchmark wheels. "
                "Upstream build products and simulated day inputs can appear as untracked files; "
                "tracked upstream source changes must be reviewed separately.",
        "repositories": rows,
    }, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"path": str(dest), "repositories": len(rows)}))


if __name__ == "__main__":
    main()
