# Reserved stall nomination confirmation

Reserved confirmation: known7 plus fresh1009/1013/1019/1021, four fresh controls, one unchanged candidate/configuration. Canonical final replay has no hard whole-CLI deadline.

|Phase|Context|Day|HGS|Release|Frozen05|Candidate|vs HGS|vs05|
|---|---|---:|---:|---:|---:|---:|---:|---:|
|known|458|17|430,233|430,765|431,730|430,482|+0.0579%|-0.2891%|
|known|258|13|283,502|283,565|282,896|283,182|-0.1129%|+0.1011%|
|known|258|31|281,929|284,485|282,400|282,939|+0.3582%|+0.1909%|
|known|327|23|394,209|398,841|398,909|399,045|+1.2268%|+0.0341%|
|known|327|43|376,809|377,139|372,592|380,028|+0.8543%|+1.9957%|
|known|313|11|322,436|324,602|322,149|320,531|-0.5908%|-0.5023%|
|known|313|53|276,810|277,042|274,829|276,693|-0.0423%|+0.6782%|
|fresh|458|1009|422,053|421,518|420,131|421,286|-0.1817%|+0.2749%|
|fresh|258|1013|280,172|282,496|280,897|282,967|+0.9976%|+0.7369%|
|fresh|327|1019|372,227|375,522|370,833|371,984|-0.0653%|+0.3104%|
|fresh|313|1021|278,410|280,364|276,835|278,205|-0.0736%|+0.4949%|

Combined totals: `{'hgs': 3718790, 'release_033': 3736339, 'reference05': 3714201, 'candidate': 3727342}`; candidate gap(percent): `{'hgs': 0.22996727430157904, 'release_033': -0.2407972081762355, 'reference05': 0.3538042233040217}`; strict HGS day wins: `6/11`.

Primary checks: `{'combined_total_below_hgs': False, 'combined_total_below_frozen05': False, 'at_least6_of11_strict_hgs_day_wins': True, 'all44_worlds_valid_complete_equal_coverage': True, 'zero_detected_hard_violations': True}`. Confirmation criterion passed: `False`. No production promotion or default change is authorized.

|Phase|HGS|Release|Frozen05|Candidate|
|---|---:|---:|---:|---:|
|known|2,365,928|2,376,439|2,365,505|2,372,900|
|fresh|1,352,862|1,359,900|1,348,696|1,354,442|

All44 worlds replay with complete equal coverage and zero detected hard violations. All individual losses are retained.

|Backend|Controller wall range(s)|Controller CPU range(s)|Peak RSS range(KiB)|
|---|---:|---:|---:|
|HGS|6.0360–7.1394|5.21–6.19|42640–50468|
|release033|6.4346–7.8405|5.22–6.21|43368–50220|
|reference05|6.3340–7.3395|5.06–6.16|43420–50184|
|candidate|6.3342–7.4407|5.08–6.13|42624–50392|

Receipt-derived Rust calls: `{'routeforge': 56, 'split': 56, 'alternate': 56}`; known/fresh counts: `{'known': {'routeforge': 36, 'split': 36, 'alternate': 36}, 'fresh': {'routeforge': 20, 'split': 20, 'alternate': 20}}`. Every day's three Rust backend counts agree; fresh epoch counts were not assumed.

reference05: 56 CLI calls; total CLI wall 998–1024ms; external improve plus validation 1.0367–1.2019s.

candidate: 56 CLI calls; total CLI wall 998–1016ms; external improve plus validation 1.0373–1.2046s.

CPU16,1s nominal static allocation and3s controller epochs; outer driverCPU21. GNUtime CPU/RSS includes controller and children. Per-CLI CPU is not separately captured. Full controller resources and per-epoch ranges remain in SCORECARD and raw receipts. Final verification/output has no hard whole-CLI deadline.

Stage/path gains do not attribute elite improvement. These finite depot-start dispatch worlds do not establish universal superiority, onboard locked-prefix correctness or rich live-route acceptance.
Original research data retain CC BY-NC4.0 terms. No model/default/production change follows automatically from this report.
