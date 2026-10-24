"""Record build/runtime metadata without recording credentials or environment variables."""
import argparse
import datetime as dt
import hashlib
import json
import platform
import re
import subprocess
from pathlib import Path


def command(args):
    result = subprocess.run(args, capture_output=True, text=True, check=True)
    return (result.stdout + result.stderr).strip()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    binary = args.binary.resolve()
    cpu = Path("/proc/cpuinfo").read_text()
    model = next((x.split(":", 1)[1].strip() for x in cpu.splitlines() if x.startswith("model name")), None)
    versions = command(["readelf", "--version-info", str(binary)])
    report = {
        "generated_at": dt.datetime.now(dt.timezone.utc).isoformat(),
        "platform": platform.uname()._asdict(),
        "cpu_model": model,
        "libc": platform.libc_ver(),
        "rustc": command(["rustc", "--version", "--verbose"]),
        "cargo": command(["cargo", "--version"]),
        "python": platform.python_version(),
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "binary_bytes": binary.stat().st_size,
        "required_glibc_symbol_versions": sorted(set(re.findall(r"GLIBC_[0-9.]+", versions))),
        "dynamic_libraries": command(["ldd", str(binary)]),
        "scope": "Linux x86-64 WSL2 only. Native Windows and older glibc environments were not tested.",
    }
    args.output.write_text(json.dumps(report, indent=2))
