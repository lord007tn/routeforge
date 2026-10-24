#!/usr/bin/env bash
set -eu
version=$1
# Uses the caller's Rust 1.99.0 toolchain (cargo, rustc and rustfmt on PATH).
export CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=1 CARGO_TARGET_DIR=$PWD/.cache/fleet-business-target
checks=results/fleet-quality-2026-10-19/checks
rustfmt --edition 2024 --config skip_children=true engines/routeforge-v3/src/solver.rs engines/routeforge-v3/src/schedule.rs engines/routeforge-v3/src/cargo_exposure.rs engines/routeforge-v3/src/transfers.rs engines/routeforge-v3/src/coverage_pair.rs engines/routeforge-v3/tests/rich_construction_quality.rs engines/routeforge-v3/tests/rich_coverage_repair.rs engines/routeforge-v3/tests/rich_coverage_portfolio.rs engines/routeforge-v3/tests/transfers_fixed_budget.rs engines/routeforge-v3/tests/pickup_waiting.rs engines/routeforge-v3/tests/coverage_fast_path.rs engines/routeforge-v3/tests/mixed_construction.rs engines/routeforge-v3/tests/paired_ejection.rs research/fleet-quality-2026-10-19/benchmark/runner/src/main.rs
if [ "${2:-}" = full ]; then
    cargo test --offline --locked --manifest-path engines/routeforge-v3/Cargo.toml > "$checks/core-$version.log" 2>&1
elif [ "${2:-}" = current ]; then
    python3 - "$version" <<'PY'
import hashlib,json,re,subprocess,sys
from pathlib import Path
version=sys.argv[1]
included,excluded=[],[]
for path in sorted(Path('engines/routeforge-v3/tests').glob('*.rs')):
    entry={'target':path.stem,'sha256':hashlib.sha256(path.read_bytes()).hexdigest()}
    historical=re.search(r'#\[path\s*=\s*"[^\"]*(?:baselines|results)/',path.read_text())
    (excluded if historical else included).append(entry)
command=['cargo','test','--offline','--locked','--manifest-path','engines/routeforge-v3/Cargo.toml','--lib']
for entry in included: command.extend(['--test',entry['target']])
scope={'command':command,'included':included,'excluded_historical_source_adapters':excluded,
       'unrestricted_failure':'core-10.log','baseline_reproduction':'baseline-historical-compile10.log'}
record=Path(f'results/fleet-quality-2026-10-19/checks/test-scope-{version}.json')
record.write_text(json.dumps(scope,indent=2))
with Path(f'results/fleet-quality-2026-10-19/checks/core-{version}.log').open('wb') as log:
    code=subprocess.run(command,stdout=log,stderr=subprocess.STDOUT).returncode
scope['exit_code']=code
record.write_text(json.dumps(scope,indent=2))
sys.exit(code)
PY
else
    cargo test --offline --locked --manifest-path engines/routeforge-v3/Cargo.toml --test rich_construction_quality --test rich_coverage_repair --test rich_coverage_portfolio --test rich_construction --test drivers --test exposure --test transfers --test transfers_fixed_budget --test session --test required_reoptimization --test constraints --test dynamic --test cargo --test rich_transactions --test search_regressions --test suffix_descent --test pickup_waiting --test coverage_fast_path --test mixed_construction --test paired_ejection --lib > "$checks/core-$version.log" 2>&1
fi
cargo test --offline --locked --manifest-path research/fleet-quality-2026-10-19/benchmark/runner/Cargo.toml > "$checks/harness-$version.log" 2>&1
cargo clippy --offline --locked --manifest-path engines/routeforge-v3/Cargo.toml --lib --test rich_construction_quality --test rich_coverage_repair --test rich_coverage_portfolio --test transfers_fixed_budget --test pickup_waiting --test coverage_fast_path --test mixed_construction --test paired_ejection -- -D warnings > "$checks/clippy-core-$version.log" 2>&1
cargo clippy --offline --locked --manifest-path research/fleet-quality-2026-10-19/benchmark/runner/Cargo.toml -- -D warnings > "$checks/clippy-harness-$version.log" 2>&1
python3 -m unittest discover -s research/fleet-quality-2026-10-19/scenarios -p 'test_*.py' > "$checks/scenarios-$version.log" 2>&1
python3 -m unittest discover -s research/fleet-quality-2026-10-19/benchmark -p 'test_*.py' > "$checks/python-harness-$version.log" 2>&1
python3 - "$version" <<'PY'
import hashlib,importlib.util,json,shutil,sys
from pathlib import Path
version=sys.argv[1]
spec=importlib.util.spec_from_file_location('quality','tools/fleet/run-fleet-quality.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
base=Path('work/fleet-quality/baseline-source').resolve()
shutil.copytree('research/fleet-quality-2026-10-19/benchmark',base/'research/fleet-quality-2026-10-19/benchmark',dirs_exist_ok=True,ignore=shutil.ignore_patterns('__pycache__'))
for relative in m.TOOL_FILES:
    target=base/relative
    target.parent.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(relative,target)
candidate=Path(f'work/fleet-quality/candidate-quality{version}-source').resolve();candidate.mkdir(exist_ok=False)
m.capture(Path.cwd(),candidate)
for label,root in [('baseline',base),('candidate',candidate)]:
    pins=m.capture(root,Path(f'work/fleet-quality/build-pin-{label}{version}').resolve())
    h=hashlib.sha256(json.dumps(pins,sort_keys=True,separators=(',',':')).encode()).hexdigest()
    (root/'SOURCE-MANIFEST.json').write_text(json.dumps({'source_sha256':h,'files':pins},indent=2))
    Path(f'work/fleet-quality/{label}{version}.sha256').write_text(h)
PY
baseline_source_hash=$(cat "work/fleet-quality/baseline$version.sha256")
CARGO_TARGET_DIR=$PWD/.cache/fleet-quality-baseline-target BENCH_BUILD_REVISION=5f1deb082a4efd7c63f67e827b53747fe43c7a72 BENCH_BUILD_SOURCE_SHA256=$baseline_source_hash cargo build --offline --locked --release --manifest-path work/fleet-quality/baseline-source/research/fleet-quality-2026-10-19/benchmark/runner/Cargo.toml > "$checks/build-baseline-$version.log" 2>&1
candidate_source_hash=$(cat "work/fleet-quality/candidate$version.sha256")
BENCH_BUILD_REVISION=candidate-quality-$version BENCH_BUILD_SOURCE_SHA256=$candidate_source_hash cargo build --offline --locked --release --manifest-path "work/fleet-quality/candidate-quality$version-source/research/fleet-quality-2026-10-19/benchmark/runner/Cargo.toml" > "$checks/build-candidate-$version.log" 2>&1
rustc -Vv > "$checks/rustc-$version.log"
