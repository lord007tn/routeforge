# Complete static development cohort

| Case | Seed | Candidate | Fresh release | Fresh FILO2 | vs FILO2 |
|---|---:|---:|---:|---:|---:|
|holdout-ghent2-prefix-5000|42|135,954|134,818|134,000|+1.4582%|
|holdout-ghent2-prefix-10000|42|248,927|243,178|242,857|+2.4994%|
|holdout-ghent2-prefix-5000|43|135,347|134,539|134,005|+1.0015%|
|holdout-ghent2-prefix-10000|43|247,645|243,770|242,545|+2.1027%|
|holdout-ghent2-prefix-5000|44|135,904|134,799|134,158|+1.3015%|
|holdout-ghent2-prefix-10000|44|247,211|243,798|242,749|+1.8381%|
|round3-antwerp1-prefix-5000|42|409,164|406,788|405,795|+0.8302%|
|round3-brussels1-prefix-10000|42|354,863|351,794|350,512|+1.2413%|

| Comparator | Candidate total | Comparator total | Aggregate gap | Candidate wins / losses |
|---|---:|---:|---:|---:|
|filo2-native|1,915,015|1,886,621|+1.5050%|0 / 8|
|baseline-4409|1,915,015|1,893,484|+1.1371%|0 / 8|

All24 completed native outcomes have full required coverage and zero detected hard violations under the unchanged independent checkers. One fixed source/binary/environment covers all eight rows; controls are fresh. ActualCPU4,30s nominal search,40s external wall/CPU ceilings,8GiB,one thread; outer driverCPU21. Backend order rotates as declared before any result. All other agent builds/tests/timers were held; this does not establish physical host isolation.

This is the original complete development cohort. Confirmation45/46/47/layout45 remains untouched. No per-case candidate/parameter selection, promotion or confirmation claim follows from a small aggregate gain. Whole-process resources and every individual adverse result remain in COMPARISON.json and original native receipts.

Binary SHA256: `cd42b96004c467fbf59dcf94a66da4a8c3c9bc5a7a35b6c051021923e2b6b768`. PLAN.json, captured driver bytes, source pin and per-run harness snapshots preserve provenance.
