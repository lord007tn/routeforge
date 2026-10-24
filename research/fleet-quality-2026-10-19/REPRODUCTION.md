# Reproducing the retained 10b comparison

Use the [final report](RESULTS-2026-10-20.md) for results and the
[ledger](EXPERIMENT-LEDGER.md) for failures and limits. The final comparison is
**10b**. Variant 11 was tried and rejected; it is not a replacement result. Its
[manifest, patch and added test](experiments/variant11/manifest.json) remain
archived with pilot metrics (`../../results/fleet-quality-2026-10-19/published/metrics-pilot11.json`).
Later working source, newly built binaries and historical pilots must keep their
own identities.

## Restore and verify the local evidence

The raw package is local-only and ignored by Git:
`results/fleet-quality-2026-10-19/archives/round-2026-10-20.tar.gz`.
The compact evidence intended for Git is under
`results/fleet-quality-2026-10-19/evidence/round-2026-10-20/`, including the
`ARCHIVE.json` receipt. A repository checkout with compact evidence alone is
insufficient for native replay; the raw package is also required.

Accept the package only after its completed receipt is present. Verify the whole
archive's SHA256 and byte length against that receipt before extracting into a
new directory. The receipt records each root's file count, every member's SHA256
and size in `files`, and a full independently streamed
`archive_readback_inventory`. The two inventories must agree exactly. After
extraction, verify every member against that inventory; a matching file count or
a successful `tar` listing alone is insufficient.

The package preserves all candidate and baseline snapshots, attempts and failures,
not only successful final arms. Its roots include the frozen sources/binaries,
current engine tests, original Loggi inputs, the fleet-business, fleet-operations
and fleet-quality research directories, checks, published evidence, input indexes,
raw runs and datasets. Consult the receipt for exact roots and counts; do not
infer archive completeness from this list. Keep the original package and restore
to a new workspace rather than replacing retained experiments.

## Select the recorded identities

The final run is `results/fleet-quality-2026-10-19/runs/matched10b-all14/`.
Its `plan.json`, saved `baseline-runner` and `candidate-runner`, identity receipts
and source maps are authoritative. The
derived summary (`../../results/fleet-quality-2026-10-19/published/derived-summary10b.json`)
and final aggregate (`../../results/fleet-quality-2026-10-19/published/metrics-final10b.json`)
publish those identities for all 28 arms. The baseline engine revision is
`5f1deb082a4efd7c63f67e827b53747fe43c7a72`.

After rejecting variant 11, root restored the compiled 10b source and test-target
set and verified the captured source map and recorded scope. The selected
candidate source-map digest is
`6d89bf3ab2375b534f96ea63cdf054498a9f6eec9a927d465fd5b93cacff1c10`.
Variant 11's separate digest and patch do not alter that identity.

Execution needs compatible Linux, Python 3, CPU4, `taskset` and `/usr/bin/time`.
Rebuilding additionally needs the recorded Rust toolchain and Cargo dependencies;
the evidence archive is not a bundled development toolchain.

For replay, use the saved executable whose SHA256 matches the final plan. For a
rebuild, use the exact 10b frozen source maps and build-pin snapshots under
`work/fleet-quality/`, with the frozen harness, lockfiles and recorded Rust
toolchain. Do not substitute the current working tree or a later mutable baseline
staging directory. Set `BENCH_BUILD_SOURCE_SHA256` to the recorded canonical
source-map digest. Verify the binary's non-optimizing `identity` and save its
receipt before running it. A rebuilt executable may have a different binary
digest; retain its own identity and treat its run as new evidence.

The frozen helper copies are in `work/fleet-quality/reproducibility-tools/`:

- `build-fleet-quality.sh`, `run-fleet-quality.py`, `summarize-fleet-quality.py`,
  `package-fleet-quality.py`, `prove-fleet-residual.py`,
  `check-fleet-quality-final.py` and `render-fleet-quality-report.py`;
- the original `public_formats.py` parser and recorded `test-scope-10b.json`;
- `manifest.json`, which pins these copies by SHA256.

In a disposable restored workspace, restore the seven helpers to their original
`work/<name>` locations before using them: several derive the lab root from
their script location. Restore the parser to `benchmarks/public_formats.py` if
needed. The build shell script also contains the original host's toolchain paths
and snapshot-creation steps; adapt environment paths separately and build from
the selected frozen sources, rather than blindly rerunning it over old evidence.
Do not change source-map contents to make a rebuild pass.

## Relocate the exact requests

Original input indexes contain absolute `/mnt/c/...` request directories. Use
`../../results/fleet-quality-2026-10-19/published/portable-inputs10b.json`
to map each of the fourteen cases to its archived saved `request.json` and SHA256.
Copy those exact bytes into new request directories. Preserve each case's
warm/cold sibling relationship and use `warm`/`cold` or
`positive-warm`/`positive-cold` directory names so the indexer checks paired
worlds. Do not parse and reserialize requests, regenerate fixtures, remove jobs,
change hints or increase budgets.

Build a **new** index, preserving case order from the portable map:

```text
python3 research/fleet-quality-2026-10-19/benchmark/freeze_requests.py --output NEW_INDEX.json REQUESTDIR_00 REQUESTDIR_01 ... REQUESTDIR_13
```

Replace the placeholders and ellipsis with all fourteen actual directories.
The indexer's absolute paths will change, but every original request-byte digest
must remain equal to the portable map. It also checks common warm/cold worlds
after excluding only `previous_solution`. Python and Rust canonical world hashes
use distinct encodings; compare hashes only within the same encoding.

## Execute serially and retain every arm

Use Linux CPU4, one worker and the requests' configured 20,000ms optimization
allocation. The qualification limit is 30,000ms of measured inclusive pipeline
wall time. The 20-second configuration is not a hard backend completion deadline.
Do not run another optimizer, native test, compiler or other heavy workload during
timed arms. Run builds and tests beforehand; run residual witnesses separately.

With the exact selected binaries and sources, use a new output directory:

```text
python3 tools/fleet/run-fleet-quality.py NEW_INDEX.json NEW_RUN_DIRECTORY --baseline-binary BASELINE_BINARY --candidate-binary CANDIDATE_BINARY --baseline-source BASELINE_SOURCE --candidate-source CANDIDATE_SOURCE
python3 tools/fleet/summarize-fleet-quality.py --output NEW_SUMMARY.json NEW_RUN_DIRECTORY
```

The supervisor records identities, alternates version order, uses CPU4 and performs
fresh native replay. Retain requests, full results, metrics, failure artifacts,
resources and process receipts for every indexed arm. Partial, rejected, timed-out
or missing-metric arms remain explicit failures or unknowns. Only complete,
dispatchable, source-bound pairs within the pipeline budget qualify for distance
gains. Post-run feasibility witnesses never become cold optimizer inputs.

## Preserve the actual validation scope

The final 10b Rust check passed 516 test executions across the library and 56
current integration targets. Use the exact command and target hashes in
`../../results/fleet-quality-2026-10-19/checks/test-scope-10b.json`.
It excludes 18 historical source adapters. The unrestricted check failed to
compile archived `baseline-release-4409` adapters with missing `Problem` fields;
the same failure was reproduced on the baseline with the archived model source
unchanged. This is not an unrestricted full-suite pass. Three harness Rust tests,
nine scenario Python tests, fifteen proof/evidence Python tests and the recorded
Clippy checks passed separately. Keep those check logs and all earlier failures;
a new run must report its own outcomes rather than inherit the old passes.
The rejected trial's 518 executions and 57 current integration targets include
its added temporal-sweep test and must not replace the selected 10b totals.
