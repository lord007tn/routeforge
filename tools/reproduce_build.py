#!/usr/bin/env python3
"""Rebuild a pinned engine in a previously nonexistent Cargo target, offline."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import resource
import subprocess
import time

LAB = Path(__file__).resolve().parents[1]


def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def write(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--pin', type=Path, required=True)
    parser.add_argument('--target', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--cores', default='21-23')
    args = parser.parse_args()
    pin, target, output = (p.resolve() for p in (args.pin, args.target, args.output))
    if not all(p.is_relative_to(LAB) for p in (pin, target, output)):
        raise ValueError('Build paths must stay in the laboratory')
    if target.exists() or output.exists():
        raise ValueError('Use a nonexistent target and output directory')
    frozen = json.loads((pin / 'manifest.json').read_text())
    before = {item['path']: sha(LAB / item['path']) for item in frozen['source']}
    if any(before[item['path']] != item['sha256'] for item in frozen['source']):
        raise ValueError('Current compilation closure differs from the pin')
    expected = frozen['binary_sha256']
    if sha(pin / 'bin/routeforge') != expected:
        raise ValueError('Pinned binary differs from its manifest')
    output.mkdir(parents=True)
    environment = dict(os.environ, CARGO_TARGET_DIR=str(target))
    recorded = {key: environment.get(key) for key in (
        'CARGO_HOME', 'RUSTUP_HOME', 'CARGO_TARGET_DIR', 'RUSTFLAGS',
        'CARGO_ENCODED_RUSTFLAGS', 'CARGO_INCREMENTAL', 'SOURCE_DATE_EPOCH')}
    write(output / 'build-environment.json', recorded)
    for name, command in [('rustc-version', ['rustc', '-Vv']),
                          ('cargo-version', ['cargo', '--version', '--verbose']),
                          ('toolchain', ['rustup', 'show', 'active-toolchain'])]:
        with (output / (name + '.txt')).open('w') as stream:
            subprocess.run(command, env=environment, stdout=stream, stderr=subprocess.STDOUT, check=True)
    command = ['taskset', '-c', args.cores, 'cargo', 'build', '--offline', '--locked',
               '--release', '--manifest-path', str(LAB / 'engines/routeforge-v3/Cargo.toml'),
               '--bin', 'routeforge']
    start = time.monotonic()
    with (output / 'build.log').open('w') as stream:
        process = subprocess.run(command, cwd=LAB, env=environment,
                                 stdout=stream, stderr=subprocess.STDOUT)
    elapsed = time.monotonic() - start
    after = {path: sha(LAB / path) for path in before}
    binary = target / 'release/routeforge'
    actual = sha(binary) if binary.is_file() else None
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    record = {'captured_utc': datetime.now(timezone.utc).isoformat(),
              'command': command, 'cwd': str(LAB), 'target_empty_before': True,
              'source_before': before, 'source_after': after,
              'source_unchanged': before == after, 'source_matches_frozen_pin': True,
              'pin_manifest_sha256': sha(pin / 'manifest.json'),
              'harness_sha256': sha(Path(__file__)), 'exit_code': process.returncode,
              'wall_s': elapsed, 'cpu_affinity': args.cores,
              'child_user_s': usage.ru_utime, 'child_system_s': usage.ru_stime,
              'max_child_rss_kib': usage.ru_maxrss,
              'expected_sha256': expected, 'rebuilt_sha256': actual,
              'bit_identical': actual == expected,
              'artifacts': {p.name: sha(p) for p in output.iterdir() if p.is_file()}}
    write(output / 'provenance.json', record)
    print(json.dumps({key: record[key] for key in
        ['exit_code', 'source_unchanged', 'bit_identical', 'rebuilt_sha256', 'wall_s']}))
    if process.returncode or before != after or actual != expected:
        raise SystemExit(1)


if __name__ == '__main__':
    main()
