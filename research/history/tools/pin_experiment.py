#!/usr/bin/env python3
"""Freeze a development executable and Cargo's actual local source closure."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import shlex
import shutil

LAB = Path(__file__).resolve().parents[1]


def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--dep-info', type=Path, required=True)
    parser.add_argument('--label', required=True)
    parser.add_argument('--root', type=Path, default=Path('results/competition-round4/candidates'))
    args = parser.parse_args()
    binary, dep = args.binary.resolve(), args.dep_info.resolve()
    identity = sha(binary)
    root = LAB / args.root / identity
    manifest = root / 'manifest.json'
    if manifest.exists():
        saved = json.loads(manifest.read_text())
        assert sha(root / 'bin/routeforge') == identity
        for entry in saved['source']:
            assert sha(root / 'source' / entry['path']) == entry['sha256']
        print(json.dumps({'binary_sha256': identity, 'path': (root/'bin/routeforge').relative_to(LAB).as_posix(), 'reused_immutable_pin': True}))
        return
    line = dep.read_text().splitlines()[0]
    paths = [Path(name).resolve() for name in shlex.split(line.split(': ', 1)[1])]
    engine = LAB / 'engines/routeforge-v3'
    paths += [engine / name for name in ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml']]
    rows = []
    for path in sorted(set(paths)):
        if not path.is_relative_to(LAB) or not path.is_file():
            raise RuntimeError('Unexpected dependency outside lab: ' + str(path))
        if path.stat().st_mtime_ns > binary.stat().st_mtime_ns:
            raise RuntimeError('Source changed after the executable build: ' + str(path))
        relative = path.relative_to(LAB)
        saved = root / 'source' / relative
        saved.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, saved)
        rows.append({'path': relative.as_posix(), 'bytes': saved.stat().st_size, 'sha256': sha(saved)})
    target = root / 'bin/routeforge'
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(binary, target)
    target.chmod(0o755)
    assert sha(target) == identity
    shutil.copy2(dep, root / 'build-dependencies.d')
    manifest.write_text(json.dumps({'captured_utc': datetime.now(timezone.utc).isoformat(),
        'label': args.label, 'binary_sha256': identity, 'build_dep_info_sha256': sha(dep),
        'source_note': 'Cargo dependency-file local source closure observed before any newer source edits. Lockfile records registry dependencies; independent clean rebuild is a separate proof.',
        'source': rows}, indent=2) + '\n')
    print(json.dumps({'binary_sha256': identity, 'path': target.relative_to(LAB).as_posix(), 'source_files': len(rows)}))


if __name__ == '__main__':
    main()
