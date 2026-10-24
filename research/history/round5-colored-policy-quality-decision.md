# Bounded colored policy: completed matched development screen

2026-10-17. Stop this candidate before expansion. All12 planned cold solves
completed and validated, with every job served and zero reported hard
violations. The candidate lost all four paired observations to both controls.

| Seen Ghent input, seed42 | Candidate | Release4409 | FILO2 |
| --- | ---: | ---: | ---: |
|5k, block1|136519|134292|133915|
|10k, block1|251215|243411|242642|
|10k, block2|250826|243397|242238|
|5k, block2|136365|135031|134212|
|Total|774925|756131|753007|

The aggregate candidate gap is **+2.91073% against FILO2** and **+2.48555%
against release4409**. These are sums of development repetitions, not one
operational fleet, an optimality gap or independent confirmation. Although the
retained filenames contain `holdout`, these inputs were already seen; this
screen did not use an unseen holdout.

Each arm used one CPU4, one worker,30s nominal search,40s external CPU/wall
limits and8GiB. Native GNU-time user+system totals span29.80–29.91s. All5k
solutions use51 vehicles and all10k solutions use101. The second block reverses
case and arm order. Original homogeneous CVRP inputs, source geometry, seed42,
CLI and validators were retained. No cost-based early stop, discarded seed or
extra optimizer budget was used. Physical-host isolation was not established.

The ordinary candidate ELF is
`f5b4099ea1eee49cde10cb7c36ed49eaa567d53e3c637350d8a3b29e30ed390d`.
It is the integrated bounded colored policy, not the earlier global-education
v4 candidate. The native colored component and policy had separately passed100
selected Rust and five Python tests before this screen. Those tests establish
correctness for their cases; this screen establishes that their integration
does not improve the selected timed route-quality outcomes.

## Throughput observation and next work

| Row | Candidate iterations | Release iterations | Candidate / release | Candidate reported evaluations | Release reported evaluations |
| --- | ---: | ---: | ---: | ---: | ---: |
|5k, block1|43712|154365|0.28317|279589516|1215929081|
|10k, block1|41320|183678|0.22496|235396708|1244497024|
|10k, block2|40272|193080|0.20858|225189303|1227155674|
|5k, block2|45072|156586|0.28784|272697835|1243639385|

These are ordinary solver counters from the retained result files. They show
lower search throughput at the same nominal budget. They are not phase timers,
do not account for all new kernel work, and do not identify a causal bottleneck.
The ordinary executable has no phase-specific occurrence observer; a completed
solve alone does not establish how often this operator ran or installed moves.

A separate source audit found that each validated scalar arc computes both
canonical and native Euclidean distance, while repeated cycle paths can revisit
the same subset/end state. Two isolated source proposals address those costs:
a per-preparation memo of successful scalar atoms and a subset-DP replacement
for path enumeration. Both preserve the current neighborhood and domain.
Their correctness, fixed-work cost and fresh route quality still require
execution. No gain is inferred from source or aggregate counters.

## Final evidence and limits

The final `../../results/competition-round5/large-colored-policy-screen01/COMPARISON.json`
has SHA256 `b871793808f2edf2fdcf0a976b618e5e9e939af58739e2d75f4a3bbd3e91bc59`.
The final `../../results/competition-round5/large-colored-policy-screen01/RECEIPT.json`
has SHA256 `35eced680d07d8595268ddba60674c49b3ced8066f98b5b78b9c4a7eed14db35`.
It records `complete_screen_no_advance`, all12 eligible outcomes,24162 unchanged
watched files, unchanged source/runtime inventories and no remaining direct
children. All four row processes report successful cleanup. External Codex
session31332 was observed terminal and reaped with exit0 at15:00:32UTC.

Full runtime hashes were checked initially and at final postflight; critical
project, identity and generated-output hashes were checked between rows. The
source-frozen v2 protocol states that frequency explicitly. Earlier unexecuted
v1 source remains preserved; no full runtime check per row is claimed.

No default is promoted. This homogeneous geometric CVRP screen supplies no
new quality result for dynamic HGS, road matrices/PyVRP, moving or onboard
passengers, locked prefixes, live traffic/weather or thousands of vehicles.
