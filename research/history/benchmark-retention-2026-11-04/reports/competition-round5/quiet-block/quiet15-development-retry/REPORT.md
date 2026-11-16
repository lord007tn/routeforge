# Complete quiet large-CVRP development block

Eight fresh matched rows: candidate **1,893,767**, FILO2 **1,886,875** (**+0.3653%**), release0.3.3 **1,896,812** (**-0.1605%**). Candidate wins/losses: **0/8 versus FILO2**, **5/3 versus release**.

All24 native outcomes are complete and independently valid, with zero detected hard violations. No candidate promotion or fresh-seed confirmation is justified.

| Case | Seed | Candidate | Fresh release | Fresh FILO2 | vs FILO2 | Candidate vehicles |
|---|---:|---:|---:|---:|---:|---:|
| holdout-ghent2-prefix-5000 |42|135,006|134,727|134,558|+0.3329%|51|
| holdout-ghent2-prefix-10000 |42|243,739|245,426|243,181|+0.2295%|101|
| holdout-ghent2-prefix-5000 |43|135,035|134,907|134,248|+0.5862%|51|
| holdout-ghent2-prefix-10000 |43|243,659|243,744|242,071|+0.6560%|101|
| holdout-ghent2-prefix-5000 |44|134,353|135,009|134,029|+0.2417%|51|
| holdout-ghent2-prefix-10000 |44|243,183|244,081|242,469|+0.2945%|101|
| round3-antwerp1-prefix-5000 |42|407,151|407,331|405,913|+0.3050%|287|
| round3-brussels1-prefix-10000 |42|351,641|351,587|350,406|+0.3524%|342|

| Case aggregate | vs FILO2 | vs release |
|---|---:|---:|
| holdout-ghent2-prefix-5000 |+0.3870%|-0.0615%|
| holdout-ghent2-prefix-10000 |+0.3930%|-0.3641%|
| round3-antwerp1-prefix-5000 |+0.3050%|-0.0442%|
| round3-brussels1-prefix-10000 |+0.3524%|+0.0154%|

| Backend | Whole-process wall range s | Mean measured tree CPU s | Max measured tree RSS MiB |
|---|---:|---:|---:|
|candidate|29.182–30.418|28.995|48.8|
|baseline-4409|30.132–30.333|29.530|47.5|
|filo2-native|30.297–30.440|29.479|125.2|

Every native process uses actualCPU4, one thread,30s nominal allocation,40s external wall/CPU ceilings and8GiB, original geometric CVRP models/rounding and unchanged independent checkers. The outer driver usesCPU21; shared harness/monitor and native children useCPU4. Whole-process measurements include parsing/output and are distinct from post-run checking.

All other agent builds/timers were held, with acknowledgments retained. This reduces our own concurrent load and does not claim physical host isolation. Backend order rotates as predeclared. One executable and the identical25-value environment apply throughout. No per-seed/layout configuration is selected.

Candidate policy: original feasible ILS operators before the final4% phase; restore feasible elite, then complete route-pair exchange/local polish. Inactive overload mode is compiled away. Clock-dependent trajectories can differ despite the same pre-phase operator policy. Some runs stop early after the configured iteration cap; their actual consumption is shown rather than claiming a fixed full30s of work.

The earlier CPU0 single-seed10k win did not reproduce against these freshCPU4 controls. Cross-CPU observations are kept separate. Three Ghent10k rows improve release, while all eight rows lose to FILO2. The full block is development evidence, and fresh45/46/47/layout45 confirmation remains untouched.

The first launch failed the actual-CPU preflight before any native solver. The retry completed all24 native solves; postprocessing initially lacked its output directory. Creating that directory and rerunning only the strict reporter recovered both complete scorecards. Failed plans/logs and actual driver/protocol bytes are retained. No native result was rerun or replaced during recovery.

Candidate SHA256: `415cbacb46595f1074987f509b0b62433303cf777515673c1eb440a30e8c874e`. Actual27-entry Cargo source closure is preserved under large-search/candidates. Control source/binary identities, shared checker/catalog hashes, individual timings, inputs and all outcomes live in the eight benchmark-lab suites listed in PLAN.json.

Generated 2026-10-16T13:29:00.357067+00:00 by summarize.py; reporter identity/source checks passed.
