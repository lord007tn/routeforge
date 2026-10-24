# Combined memo/DP: completed development comparison

2026-10-17. Decision: **NoAdvance**. Session82558 is terminal/reaped with exit0.
All12 solves are complete and valid, with every job served and no reported hard
constraint violation. The combined candidate loses all four pairs against
both FILO2 and release4409. No default is promoted or confirmation launched.

| Seen Ghent case / block | Candidate | Release4409 | FILO2 |
| --- | ---: | ---: | ---: |
|5k /1|136324|134426|134038|
|10k /1|255418|244369|243256|
|10k /2|250689|243879|242258|
|5k /2|136508|134521|134148|
|Total|778939|757195|753700|

Aggregate candidate cost is3.348679846% higher than FILO2 and2.871651292%
higher than release. This is a seen, two-case, seed42 development screen with
two reversed-order blocks. Each of the three engines received CPU4/one thread,
30s nominal search,40s external CPU/wall and8GiB, original profile/source
geometry, dense cap1800 and max iterations1000000. No seed search, extra case,
warmup or loss-based early stop occurred. Filenames saying holdout do not make
these previously inspected development cases unseen.

All arms used51 vehicles at5k and101 at10k. Actual GNU user+system CPU across
the12 processes ranged29.48–29.94s; wall ranged30.119–30.438s. The shared host
was not physically isolated. Equal configured budgets do not mean identical
instruction work, startup cost or exact optimizer CPU. Raw resource records
and the separately sampled process-tree CPU remain retained.

Candidate iterations were44896/19432/42416/44920 in execution-row order;
release iterations were161331/171331/189200/158342. The operators differ, so
these counts are not equal-work speed measurements. The large variation also
precludes a deterministic fixed-seed trajectory claim for time-limited search.
This screen contains no f5-only arm and therefore does not establish a causal
memo/DP gain or regression against that historical implementation.

The separate scalar micro-measurement and correctness passes remain valid in
their narrow scopes. They did not remove the full-scheduler cost identified
by the separate preparation diagnostic. Source tracing now confirms quadratic
Visit-prefix cloning inside canonical schedule propagation; its internal wall
fraction has not been measured. A narrow owned-label change is source work,
with full route validation retained. OLD-route certificate reuse is another
separate candidate and has no actual timing or quality result yet.

Final postflight verifies12599 unchanged watched files, all source/generated
inventories, aliases, configuration, optional config absence and pre-existing
benchmark bytecode. All four row leaders and their observed private groups
reaped with no remaining direct children; first failure and postflight errors
are empty. Receipt completion is18:02:55UTC. The actual uninstrumented CLI is
6753947cc7dc544b686ebaf387bd14fd90474bbd28b271430af9603de4f4f8a5,
bound to185 package files and33 ordinary Rust sources.

| Evidence in large-colored-combined-screen01 | SHA256 |
| --- | --- |
| COMPARISON.json |943bac3360299fba66dffc3c468c1954e755d63149c105a3cda9caa7a51d2b82|
| RECEIPT.json |913a77ee40b3ba7a7e3b93f1a0f97f63d1afc725f1515d07b0d759f83303d1b8|
| PLAN.json |e0330682454b0dba5c41769a16e0f80d9d15082fe8c049f35d674003a566c3e4|

Raw rows remain in benchmark-lab/colored-combined-screen01-b01-r01,
b01-r02,b02-r01,b02-r02. No rich pickup/drop, moving/onboard/locked-prefix,
live traffic/weather or thousands-of-vehicles superiority follows. Scoped
cleanup found no additional actionable simplification in the frozen source;
all losses and the complete validation/resource evidence are preserved.
