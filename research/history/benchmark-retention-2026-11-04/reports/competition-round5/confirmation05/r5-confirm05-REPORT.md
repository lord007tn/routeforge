# Frozen05 dynamic confirmation

Frozen05 confirmation: seven known days plus fresh101/103/107/109, fresh HGS and release controls. Static matrix delivery waves only; no onboard or locked-prefix claim. Canonical final replay has no hard whole-CLI deadline.

|Phase|Context|Day|Fresh HGS|Fresh release|Frozen05|vs HGS|vs release|
|---|---|---:|---:|---:|---:|---:|---:|
|known|458|17|430,252|430,886|431,730|+0.3435%|+0.1959%|
|known|258|13|284,687|284,160|282,896|-0.6291%|-0.4448%|
|known|258|31|283,418|284,397|282,604|-0.2872%|-0.6305%|
|known|327|23|394,209|398,482|399,043|+1.2263%|+0.1408%|
|known|327|43|376,809|379,230|377,074|+0.0703%|-0.5685%|
|known|313|11|322,436|322,959|321,654|-0.2425%|-0.4041%|
|known|313|53|276,925|277,818|277,982|+0.3817%|+0.0590%|
|fresh|458|101|419,332|418,371|418,873|-0.1095%|+0.1200%|
|fresh|258|103|280,026|281,745|278,707|-0.4710%|-1.0783%|
|fresh|327|107|353,957|356,754|350,959|-0.8470%|-1.6244%|
|fresh|313|109|336,793|337,993|337,371|+0.1716%|-0.1840%|

Totals: `{'hgs': 3758844, 'release_033': 3772795, 'candidate': 3758893}`; candidate gaps(percent): `{'hgs': 0.0013035922746373885, 'release_033': -0.3684801321036546}`.
All33 independently replayed worlds have complete coverage and zero detected hard violations. Every adverse day is retained.

known: 7 days; totals `{'hgs': 2368736, 'release_033': 2377932, 'candidate': 2372983}`; gaps `{'hgs': 0.17929393566864515, 'release_033': -0.20812201526367868}`; 36 nonempty epochs per Rust backend.

fresh: 4 days; totals `{'hgs': 1390108, 'release_033': 1394863, 'candidate': 1385910}`; gaps `{'hgs': -0.3019909244461605, 'release_033': -0.6418551499322911}`; 22 nonempty epochs per Rust backend.

Predeclared confirmation criteria: FAIL.
This result does not authorize production promotion.

|Criterion|Met|
|---|---|
|all_11_aggregate_below_hgs|no|
|all_11_aggregate_below_release|yes|
|fresh_4_aggregate_below_hgs|yes|
|fresh_4_aggregate_below_release|yes|
|at_least_6_of_11_strict_hgs_wins|yes|
|at_least_3_of_4_strict_hgs_wins|yes|
|complete_valid_matched_33_world_evidence|yes|

|Backend|Controller wall range(s)|Controller CPU range(s)|Peak RSS range(KiB)|
|---|---:|---:|---:|
|HGS|6.2392–7.5941|5.22–6.31|42672–50444|
|release033|6.7351–8.4948|5.21–6.32|43368–50216|
|candidate05|6.5340–8.2696|5.07–6.23|43356–50108|

Frozen05: 58 CLI calls; total CLI wall 998–1516ms; external improve plus validation 1.0381–1.6107s.

GNU-time CPU/RSS includes the full controller and children. Per-CLI CPU is not separately captured. Nominal static allocation is1s; actual CLI/controller wall, CPU and memory are reported separately.

All use CPU16,1s nominal static allocation and3s controller epochs. Original problem/hint byte equality, dispatch sets, revealed worlds, binary identities and raw resources remain in the retained audit. The27-file archived source closure is verified; this is not independent clean-rebuild proof. Research data retain CC BY-NC4.0 terms.
