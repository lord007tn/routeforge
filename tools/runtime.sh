#!/usr/bin/env bash
# Shared by the tool scripts: repository root, a Rust toolchain and one build directory.
set -euo pipefail
lab_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
if ! command -v cargo >/dev/null 2>&1; then
  if [[ -z "${ROUTEFORGE_TOOLCHAIN_ROOT:-}" || ! -x "$ROUTEFORGE_TOOLCHAIN_ROOT/cargo/bin/cargo" ]]; then
    echo 'Install Rust and put cargo on PATH, or set ROUTEFORGE_TOOLCHAIN_ROOT.' >&2
    exit 2
  fi
  export CARGO_HOME="$ROUTEFORGE_TOOLCHAIN_ROOT/cargo" RUSTUP_HOME="$ROUTEFORGE_TOOLCHAIN_ROOT/rustup"
  export PATH="$CARGO_HOME/bin:$PATH"
fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$lab_dir/.cache/target}"
