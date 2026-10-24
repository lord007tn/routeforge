#!/usr/bin/env python3
"""Verify published bytes, check logs and fixed round-four cohort identities."""
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import subprocess

LAB = Path(__file__).resolve().parents[1]
ROOT = LAB / 'results/competition-round4'
FINAL = '440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d'


def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def read(path):
    return json.loads(path.read_text())


def main():
    pin = ROOT / 'candidates' / FINAL
    manifest = read(pin / 'manifest.json')
    binary = LAB / 'engines/routeforge-v3/bin/routeforge'
    assert sha(binary) == sha(pin / 'bin/routeforge') == manifest['binary_sha256'] == FINAL
    for row in manifest['source']:
        assert sha(LAB / row['path']) == row['sha256'], row['path']
    version = subprocess.check_output([str(binary), '--version'], text=True).strip()
    assert version == 'routeforge 0.3.3'
    rebuilt = read(ROOT / 'repro-build/provenance.json')
    assert rebuilt['bit_identical'] and rebuilt['source_unchanged']
    assert rebuilt['expected_sha256'] == rebuilt['rebuilt_sha256'] == FINAL
    logs = []
    counts = {}
    for label, name in [('engine', 'checks-engine-final.txt'), ('policy', 'checks-policy.txt')]:
        path = ROOT / name
        text = path.read_text()
        passed = sum(map(int, re.findall(r'test result: ok\. (\d+) passed', text)))
        assert passed and 'test result: FAILED' not in text and 'error:' not in text
        assert 'Doc-tests' in text, 'The final Cargo command did not finish'
        counts[label] = passed
        logs.append({'path': path.relative_to(LAB).as_posix(), 'sha256': sha(path), 'passed': passed})
    python_log = ROOT / 'checks-python.txt'
    text = python_log.read_text()
    counts['python'] = int(re.search(r'Ran (\d+) tests', text)[1])
    assert counts['python'] >= 23 and text.rstrip().endswith('OK')
    logs.append({'path': python_log.relative_to(LAB).as_posix(), 'sha256': sha(python_log), 'passed': counts['python']})
    for name in ['checks-clippy-engine.txt', 'checks-clippy-policy.txt']:
        path = ROOT / name
        text = path.read_text()
        assert 'Finished `dev`' in text and 'error:' not in text
        logs.append({'path': path.relative_to(LAB).as_posix(), 'sha256': sha(path), 'warnings_denied': True})
    static = read(ROOT / 'benchmark-lab/SCORECARD.json')
    assert static['candidate_sha256'] == FINAL and static['complete']
    assert static['counts']['ranked_groups'] == 17 and static['counts']['complete_valid_outputs'] == 51
    dynamic_rows = []
    for name, count in [('AUDIT-MAIN-FINAL-KNOWN', 7), ('AUDIT-MAIN-FINAL-UNSEEN', 4)]:
        path = ROOT / 'dynamic-search' / name / 'audit.json'
        if not path.exists():
            path = ROOT / 'dynamic-search' / name / 'comparison.json'
        audit = read(path)
        rows = audit['rows']
        assert len(rows) == count
        assert all(row['candidate_binary_sha256'] == FINAL and row['hard_violations'] == 0 for row in rows)
        dynamic_rows.extend(rows)
    operational = read(ROOT / 'operational/comparison.json')
    assert operational['final_sha256'] == FINAL
    assert operational['all_complete_dispatchable_and_separately_validated']
    assert operational['all_observed_models_identical']
    receipt = {'created_utc': datetime.now(timezone.utc).isoformat(), 'version': version,
               'binary_sha256': FINAL, 'compilation_closure_current_and_matches_pin': True,
               'offline_independent_clean_build_identical': True,
               'checks': counts, 'clippy': 'both crates, all targets, warnings denied',
               'logs': logs, 'complete_static_comparisons': 17,
               'complete_static_final_and_control_outputs': 51,
               'complete_dynamic_final_days': len(dynamic_rows),
               'complete_dispatchable_active_state_outputs': 4,
               'script_sha256': sha(Path(__file__)),
               'note': 'Local source, build, check and benchmark evidence only. No deployment or universal superiority claim.'}
    (ROOT / 'release-receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    print(json.dumps({key: receipt[key] for key in ['version', 'binary_sha256', 'checks', 'complete_static_comparisons', 'complete_dynamic_final_days']}))


if __name__ == '__main__':
    main()
