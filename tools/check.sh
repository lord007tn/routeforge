#!/usr/bin/env bash
# The full local check: everything CI runs, on this machine.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/runtime.sh"
python="${PYTHON:-python3}"

for crate in engines/routeforge-v3 integrations/live-ingest integrations/fleet-business; do
  cd "$lab_dir/$crate"
  cargo fmt --check
  cargo clippy --locked --release --all-targets -- -D warnings
  env -u ROUTEFORGE_KERNEL cargo test --locked --release
done

# The engine suite must also pass on the scheduler path alone and on the pure fleet kernel.
cd "$lab_dir/engines/routeforge-v3"
ROUTEFORGE_KERNEL=0 cargo test --locked --release
ROUTEFORGE_KERNEL=1 cargo test --locked --release

cd "$lab_dir"
"$python" -m compileall -q benchmarks tools integrations/providers engines/routeforge-v3/tools
for suite in engines/routeforge-v3/tests integrations/providers benchmarks/operations tools \
    research/fleet-quality-2026-10-19/scenarios research/fleet-quality-2026-10-19/benchmark \
    research/fleet-business-2026-10-19/scenarios research/fleet-coverage-2026-10-21/benchmark \
    research/fleet-operations-2026-10-19/benchmark; do
  "$python" -m unittest discover -s "$suite" -p 'test_*.py'
done
echo 'All checks passed.'
