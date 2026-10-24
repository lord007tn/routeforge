#!/usr/bin/env bash
set -euo pipefail
lab_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
if ! command -v cargo >/dev/null 2>&1; then
  runtime_dir="${ROUTEFORGE_TOOLCHAIN_ROOT:-$lab_dir/../work/rust-tools}"
  if [[ ! -x "$runtime_dir/cargo/bin/cargo" ]]; then
    echo 'Install Rust, put cargo on PATH, or set ROUTEFORGE_TOOLCHAIN_ROOT.' >&2
    exit 2
  fi
  export CARGO_HOME="$runtime_dir/cargo" RUSTUP_HOME="$runtime_dir/rustup"
  export PATH="$CARGO_HOME/bin:$PATH"
fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$lab_dir/.cache/target}"
