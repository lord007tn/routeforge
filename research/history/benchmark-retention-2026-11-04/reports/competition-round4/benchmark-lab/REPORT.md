# Round 4: actual integrated CLI benchmark

The final fixed cohort is complete.

Candidate: **440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d**. Complete ranked comparisons: **17/17**; recorded final/control outputs: **51/51**.

The remaining measured gaps are Ghent2 5k (+0.607%), Ghent2 10k (+0.747%), Antwerp1 5k (+0.261%), Brussels1 10k (+0.457%), Loggi 600 (+0.128%). These are retained losses, not replaced with a better prototype or seed.

The fixed final executable has lower mean distance on Loggi 1,000 (-0.172%), Loggi 400 (-0.033%). Three seeds, and only one on each secondary layout, do not establish statistical or universal superiority.

## Fixed-cohort route quality

Negative percentages mean lower distance. Every ranked row has full coverage, original-model feasibility and exact input/resource matching. No best-seed or per-case prototype substitution is used.

| Case | Seeds | 0.3.2 mean | Final mean | Competitor mean | Vs 0.3.2 | Vs competitor | Final wins/ties/runs |
|---|---|---:|---:|---:|---:|---:|---:|
| Ghent2 5k | 42,43,44 | 146,032.67 | 134,726.33 | 133,914.00 | -7.742% | +0.607% | 0/0/3 |
| Ghent2 10k | 42,43,44 | 260,914.67 | 244,274.67 | 242,462.33 | -6.378% | +0.747% | 0/0/3 |
| Antwerp1 5k | 42 | 420,289.00 | 407,058.00 | 405,997.00 | -3.148% | +0.261% | 0/0/1 |
| Brussels1 10k | 42 | 367,219.00 | 351,989.00 | 350,386.00 | -4.147% | +0.457% | 0/0/1 |
| Loggi 1,000 | 42,43,44 | 2,974,303.33 | 2,901,456.67 | 2,906,470.00 | -2.449% | -0.172% | 2/0/3 |
| Loggi 400 | 42,43,44 | 3,439,020.00 | 3,390,016.67 | 3,391,126.67 | -1.425% | -0.033% | 2/0/3 |
| Loggi 600 | 42,43,44 | 1,152,446.67 | 1,138,710.00 | 1,137,253.33 | -1.192% | +0.128% | 1/0/3 |

Competitor is untouched FILO2 for the geometric cases and PyVRP 0.14.0 using the unchanged original road matrices for Loggi. The road adapter proves its integer projection and clock redundancy, and independently replays original clocks/costs; it does not replace road costs with geometry.

## Runtime and memory

All runs allocate one logical CPU, nominal search of 30 seconds, hard CPU and wall limits of 40 seconds, and 8 GiB memory. Large/secondary runs use CPU 4; road runs use CPU 8. Comparisons stay within those separate allocations. Full process wall time includes parsing/setup/extraction; the search setting is not a hard response guarantee of 30 seconds. Peak RSS below is the larger observed process/tree sample, not a measured memory lower bound.

| Case | Engine | Mean full wall s | Wall range s | Mean CPU s | Observed peak MiB range |
|---|---|---:|---:|---:|---:|
| Ghent2 5k | baseline-16d | 30.135 | 30.11–30.16 | 29.927 | 28.04–30.05 |
| Ghent2 5k | candidate | 30.153 | 30.15–30.16 | 29.897 | 24.11–25.43 |
| Ghent2 5k | filo2-native | 30.254 | 30.23–30.27 | 29.907 | 77.99–86.80 |
| Ghent2 10k | baseline-16d | 30.209 | 30.20–30.21 | 29.970 | 46.22–53.09 |
| Ghent2 10k | candidate | 30.265 | 30.25–30.29 | 29.947 | 45.45–47.27 |
| Ghent2 10k | filo2-native | 30.262 | 30.23–30.29 | 29.917 | 124.96–125.19 |
| Antwerp1 5k | baseline-16d | 30.111 | 30.11–30.11 | 29.930 | 29.59–29.59 |
| Antwerp1 5k | candidate | 30.204 | 30.20–30.20 | 29.820 | 24.82–24.82 |
| Antwerp1 5k | filo2-native | 30.274 | 30.27–30.27 | 29.920 | 89.63–89.63 |
| Brussels1 10k | baseline-16d | 30.201 | 30.20–30.20 | 29.940 | 56.04–56.04 |
| Brussels1 10k | candidate | 30.218 | 30.22–30.22 | 29.910 | 41.76–41.76 |
| Brussels1 10k | filo2-native | 30.336 | 30.34–30.34 | 29.910 | 125.17–125.17 |
| Loggi 1,000 | baseline-16d | 30.354 | 30.32–30.37 | 29.997 | 105.46–107.13 |
| Loggi 1,000 | candidate | 30.375 | 30.36–30.40 | 29.973 | 105.67–107.25 |
| Loggi 1,000 | pyvrp-matrix-original | 32.519 | 32.10–33.14 | 31.300 | 310.73–311.55 |
| Loggi 400 | baseline-16d | 30.111 | 30.11–30.11 | 29.893 | 22.39–23.81 |
| Loggi 400 | candidate | 30.149 | 30.13–30.16 | 29.863 | 23.68–23.96 |
| Loggi 400 | pyvrp-matrix-original | 31.208 | 31.11–31.31 | 30.267 | 103.82–105.61 |
| Loggi 600 | baseline-16d | 30.163 | 30.16–30.17 | 29.910 | 48.11–48.18 |
| Loggi 600 | candidate | 30.199 | 30.20–30.20 | 29.880 | 48.15–48.21 |
| Loggi 600 | pyvrp-matrix-original | 31.296 | 31.20–31.36 | 30.487 | 159.31–159.84 |

## All fixed seeds and validation

| Case | Seed | Baseline | Final | Competitor | State |
|---|---:|---:|---:|---:|---|
| Ghent2 5k | 42 | 146,192 | 134,986 | 133,924 | full valid, matched |
| Ghent2 5k | 43 | 145,879 | 134,549 | 133,877 | full valid, matched |
| Ghent2 5k | 44 | 146,027 | 134,644 | 133,941 | full valid, matched |
| Ghent2 10k | 42 | 260,849 | 244,158 | 242,647 | full valid, matched |
| Ghent2 10k | 43 | 260,860 | 244,675 | 242,272 | full valid, matched |
| Ghent2 10k | 44 | 261,035 | 243,991 | 242,468 | full valid, matched |
| Antwerp1 5k | 42 | 420,289 | 407,058 | 405,997 | full valid, matched |
| Brussels1 10k | 42 | 367,219 | 351,989 | 350,386 | full valid, matched |
| Loggi 1,000 | 42 | 2,972,330 | 2,902,930 | 2,905,740 | full valid, matched |
| Loggi 1,000 | 43 | 2,964,620 | 2,882,940 | 2,918,520 | full valid, matched |
| Loggi 1,000 | 44 | 2,985,960 | 2,918,500 | 2,895,150 | full valid, matched |
| Loggi 400 | 42 | 3,445,330 | 3,387,050 | 3,390,800 | full valid, matched |
| Loggi 400 | 43 | 3,419,970 | 3,383,430 | 3,387,070 | full valid, matched |
| Loggi 400 | 44 | 3,451,760 | 3,399,570 | 3,395,510 | full valid, matched |
| Loggi 600 | 42 | 1,152,940 | 1,140,650 | 1,136,960 | full valid, matched |
| Loggi 600 | 43 | 1,158,220 | 1,136,370 | 1,137,990 | full valid, matched |
| Loggi 600 | 44 | 1,146,180 | 1,139,110 | 1,136,810 | full valid, matched |

## Provenance and remaining work

The candidate [source pin](../candidates/440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d/manifest.json), frozen baseline manifest, FILO2 binary/source receipt and PyVRP installed-file identity are verified and retained in [SCORECARD.json](SCORECARD.json). A source snapshot is not by itself an independent rebuild proof. Raw plan, checker, executable, configured input and source hashes are retained per output.

Large controls are fresh fixed runs from the same host/allocation. Road controls are the explicitly fixed round4 road-search controls, reused only after exact input, seed, resource and archived-checker matching. They were recorded earlier in this shared-host session; this is not a claim that every engine ran at the same instant or under an exclusive-host experiment.

The residual large-case gap suggests route grouping and higher-order exchanges: exhaustive read-only checks found that one best ordinary intra-route 2-opt move per route saved just 4 units on the selected prototype at each Ghent size. Further work should improve capacity-preserving exchanges across several routes and endgame search, then evaluate them on predeclared cases and all seeds. Road mean differences near 0.1% require broader repeated cohorts before production quality claims.

Dynamic routes have different objective/arrival/epoch semantics. Their [world-audited comparison](../dynamic-search/AUDIT-MAIN-FINAL-KNOWN/REPORT.md) and unseen-world audit stay separate; this static scorecard does not mix those costs or imply dispatch acceptance.

## Preserved exploratory evidence

Earlier integrated CLI runs and every central adverse output remain separate below. They are not used to fill missing final rows. The geometric [32-output exploration index](../large-search/INDEX.json), road [variant ledger](../road-search/scorecard.json), and dynamic audits retain weak variants, failed adapter invocations and constructor/coverage failures.

| Earlier central suite | Observations | Complete validated | Other | Executable identities |
|---|---:|---:|---:|---|
| road-main01-seed42 | 3 | 3 | 0 | 2b00390f219fb4f3 |
| road-main01-seed43 | 3 | 3 | 0 | 2b00390f219fb4f3 |
| road-main01-seed44 | 3 | 3 | 0 | 2b00390f219fb4f3 |

Collector command:

```sh
python3 benchmarks/round4_report.py --candidate-sha 440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d --strict
```
