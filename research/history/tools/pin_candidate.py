#!/usr/bin/env python3
"""Freeze a locally built candidate before another build replaces the default."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import shutil

LAB = Path(__file__).resolve().parents[1]
ENGINE = LAB / "engines/routeforge-v3"


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=ENGINE / "bin/routeforge")
    parser.add_argument("--label", required=True)
    parser.add_argument("--root", type=Path, default=Path("results/competition-round2/candidates"))
    args = parser.parse_args()
    identity = sha(args.binary)
    root = LAB / args.root / identity
    target = root / "bin/routeforge"
    target.parent.mkdir(parents=True, exist_ok=True)
    if not target.exists():
        shutil.copy2(args.binary, target)
        target.chmod(0o755)
    if sha(target) != identity:
        raise RuntimeError("Candidate changed during copy or immutable target was replaced")
    manifest = root / "manifest.json"
    if not manifest.exists():
        paths = [ENGINE / "Cargo.toml", ENGINE / "Cargo.lock", ENGINE / "rust-toolchain.toml"]
        paths += sorted((ENGINE / "src").rglob("*.rs"))
        rows = []
        for path in paths:
            if path.is_file():
                saved = root / "source" / path.relative_to(ENGINE)
                saved.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(path, saved)
                rows.append({"path": path.relative_to(ENGINE).as_posix(), "sha256": sha(saved)})
        manifest.write_text(json.dumps({"captured_utc": datetime.now(timezone.utc).isoformat(),
            "label": args.label, "binary_sha256": identity,
            "source_note": "Source observed when pinning; this alone does not prove reproducible historical binary builds.",
            "source": rows}, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"binary_sha256": identity, "path": target.relative_to(LAB).as_posix(),
        "manifest": manifest.relative_to(LAB).as_posix()}))


if __name__ == "__main__":
    main()
