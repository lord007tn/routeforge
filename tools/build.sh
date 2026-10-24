#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/runtime.sh"
cargo build --locked --release --manifest-path "$lab_dir/engines/routeforge-v3/Cargo.toml"
mkdir -p "$lab_dir/engines/routeforge-v3/bin"
cp "$CARGO_TARGET_DIR/release/routeforge" "$lab_dir/engines/routeforge-v3/bin/routeforge.next"
chmod +x "$lab_dir/engines/routeforge-v3/bin/routeforge.next"
mv "$lab_dir/engines/routeforge-v3/bin/routeforge.next" "$lab_dir/engines/routeforge-v3/bin/routeforge"
sha256sum "$lab_dir/engines/routeforge-v3/bin/routeforge"
