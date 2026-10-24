"""Print the solver, instance and host versions a comparison ran with, as JSON.

usage: versions.py [INSTANCE_REPO]
"""
import importlib.metadata as metadata
import json
import os
import platform
import subprocess
import sys


def git_head(path: str) -> str | None:
    try:
        return subprocess.run(["git", "-C", path, "rev-parse", "HEAD"], capture_output=True, text=True,
                              check=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return None


binary = os.environ.get("ROUTEFORGE_BIN", "routeforge")
try:
    routeforge = subprocess.run([binary, "--version"], capture_output=True, text=True).stdout.strip()
except OSError:
    routeforge = None
print(json.dumps({
    "routeforge": routeforge,
    "ortools": metadata.version("ortools"),
    "pyvrp": metadata.version("pyvrp"),
    "pyvroom": metadata.version("pyvroom"),
    "python": platform.python_version(),
    "platform": platform.platform(),
    "processor": platform.processor() or platform.machine(),
    "instances_commit": git_head(sys.argv[1]) if len(sys.argv) > 1 else None,
}, indent=2))
