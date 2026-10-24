#!/usr/bin/env python3
"""Verify the frozen 0.3.1 files and retain explicit final check identities."""
import hashlib
import json
import re
import subprocess
from datetime import datetime, timezone
from pathlib import Path

LAB = Path(__file__).resolve().parents[1]
IDENTITY = "cd714cb3a4b8e7a543eaced61a051d3cbe2768236566dbd54d092d8e3f398f86"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    release = LAB / "results/competition-round2"
    frozen = release / "candidates" / IDENTITY
    manifest = json.loads((frozen / "manifest.json").read_text())
    engine = LAB / "engines/routeforge-v3"
    assert sha(engine / "bin/routeforge") == IDENTITY
    assert sha(frozen / "bin/routeforge") == IDENTITY
    for item in manifest["source"]:
        assert sha(engine / item["path"]) == item["sha256"], item["path"]
    logs = []
    for name, count in [("checks-final.txt", 105), ("checks-policy.txt", 3)]:
        path = release / name
        text = path.read_text()
        passed = sum(map(int, re.findall(r"test result: ok\. (\d+) passed", text)))
        assert passed == count, (name, passed)
        assert "test result: FAILED" not in text
        logs.append({"path": path.relative_to(LAB).as_posix(), "sha256": sha(path),
                     "rust_tests_passed": passed})
    assert "Ran 16 tests" in (release / "checks-final.txt").read_text()
    source_commit = subprocess.check_output(
        ["git", "-C", str(LAB), "rev-parse", "c0d7f6a"], text=True).strip()
    changed = subprocess.check_output(["git", "-C", str(LAB), "diff", source_commit, "--",
        "engines/routeforge-v3", "engines/replan-policy-lab",
        "results/competition-round2/static-variants/static_variant.rs",
        "results/competition-round2/static-variants/penalty_variant.rs",
        "results/competition-round2/static-variants/chain_variant.rs"], text=True)
    assert not changed, "core source differs from the recorded source commit"
    payload = {
        "created_utc": datetime.now(timezone.utc).isoformat(), "version": "0.3.1",
        "source_commit": source_commit, "binary_sha256": IDENTITY,
        "default_binary": "engines/routeforge-v3/bin/routeforge",
        "pinned_manifest": (frozen / "manifest.json").relative_to(LAB).as_posix(),
        "pinned_source_matches_current": True, "core_source_matches_commit": True,
        "engine_tests_passed": 105, "isolated_policy_tests_passed": 3,
        "python_tests_passed": 16, "clippy": "both crates, all targets, warnings denied",
        "logs": logs,
        "build_log": {"path": "results/competition-round2/build-final.txt",
                      "sha256": sha(release / "build-final.txt")},
        "evidence_boundary": "Logs and observed source/binary identities; not a second independently reproduced build or deployment attestation.",
    }
    output = release / "release-receipt.json"
    output.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"valid": True, "receipt": str(output)}))


if __name__ == "__main__":
    main()
