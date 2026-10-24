#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/runtime.sh"
cargo test --locked --manifest-path "$lab_dir/engines/routeforge-v3/Cargo.toml" -- --test-threads=4
cargo clippy --locked --all-targets --manifest-path "$lab_dir/engines/routeforge-v3/Cargo.toml" -- -D warnings
"$lab_dir/benchmarks/.venv/bin/python" -m unittest discover -s "$lab_dir/benchmarks" -p 'test_*.py'
