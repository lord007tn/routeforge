# Fresh CPU8 release / FILO2 controls

All **16 measured solves** were independently valid and complete: eight matched observations per engine, with no missing jobs or hard violations. The frozen release costs **1,902,086** in total versus FILO2 **1,892,694**, a **+0.4962%** aggregate gap. The release wins one observation and loses seven. These are development controls on CPU8; they cannot rank a CPU0 or CPU4 candidate and do not establish a new-engine win.

| Original case | Seed | Release4409 | FILO2 | Release gap |
|---|---:|---:|---:|---:|
| Ghent 5k | 42 | 135,277 | 134,015 | +0.9417% |
| Ghent 5k | 43 | 134,395 | 134,332 | +0.0469% |
| Ghent 5k | 44 | 135,134 | 135,144 | −0.0074% |
| Ghent 10k | 42 | 244,489 | 242,988 | +0.6177% |
| Ghent 10k | 43 | 245,447 | 243,178 | +0.9331% |
| Ghent 10k | 44 | 246,367 | 244,416 | +0.7982% |
| Antwerp 5k | 42 | 407,625 | 406,964 | +0.1624% |
| Brussels 10k | 42 | 353,352 | 351,657 | +0.4820% |

Across three seeds, the summed Ghent5k gap is **+0.3259%**, with individual gaps from −0.0074% to +0.9417%; Ghent10k is **+0.7831%**, with individual gaps from +0.6177% to +0.9331%. The ten-unit Ghent5k seed44 win is too small and inconsistent to support a general claim. No confirmation seed45/46/47 was used here.

Every solve used the same original input/model, actual CPU8, one thread, 30-second nominal search, 40-second wall and CPU limits, and 8GiB address-space limit. Whole-process wall time was 30.132–30.658s for the release and 30.211–31.052s for FILO2. Sampled whole-tree CPU was 29.79–29.93s and 29.67–29.90s respectively. Maximum sampled whole-tree RSS was 48,528KiB and 128,284KiB. FILO2's measured process includes its adapter. Per-observation values and all outcome/checker identities are in [comparison.json](comparison.json); underlying commands, inputs, outputs, resource receipts, source snapshots and independent validations remain in the four named suites.

Release executable SHA256: `440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d`. FILO2 executable SHA256: `61da3c450e9dcf48432a64597932da38f775079ba636d4c8b176a1a5db7130b2`, official source commit `17b8f844b4779832d673b59d6ba28aedee1cba52`. Research catalog SHA256: `28603275a82172dec9030ddb21c6659c7a1b94b419122e679ca6a30a52f56fbb`. The catalog refresh records current local HEAD/origin/license identities; it explicitly does not assert a new whole-tree cleanliness check or that separately installed packages came from these checkouts.

Reproduce the report from the lab root:

```sh
benchmarks/.venv/bin/python benchmarks/round5_report.py \
  --suites controls-ghent-cpu8-seed42 controls-ghent-cpu8-seed43 \
    controls-ghent-cpu8-seed44 controls-layouts-cpu8-seed42 \
  --cohort development --cpu 8 --left-engine baseline-4409 \
  --right-engine filo2-native \
  --expected-left-sha 440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d \
  --output results/competition-round5/benchmark-lab/cpu8-controls-attempt2/comparison.json
```

The launcher and its hash are recorded in [manifest.json](manifest.json). Setup failures before this corrected attempt remain documented in [SETUP_FAILURES.md](../SETUP_FAILURES.md); none were erased or used in the cost comparison.
