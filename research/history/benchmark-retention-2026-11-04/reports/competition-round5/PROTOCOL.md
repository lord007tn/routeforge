# Round 5: fixed comparison protocol

Declared before round-five algorithm selection and confirmation results. The objective remains stronger static and dynamic route optimization at the requested scales; these are operational completion criteria, not proof of universal superiority.

## Frozen reference and resources

The reference is release 0.3.3, executable SHA256 `440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d`, tracked source commit `17640b36a20797a5cadbb672962245d170d47208`. The complete tracked engine, 26 compiled source entries, binary, dependency list and independent previous clean-rebuild receipt are retained in `baselines/baseline-release-4409`. Experimental candidates need an immutable executable, source/configuration pin and the actual Cargo dependency closure. A source capture alone is not an independent clean rebuild.

Static trials use original case bytes/models, source geometry where required, 30 seconds nominal search, 40 seconds external wall and CPU ceilings, one pinned CPU, 8 GiB address space, and one native thread. Measured whole-process time includes input parsing and output; post-run independent checks are reported separately. Dynamic trials keep their separately declared original 1-second epoch and complete-day limits, committed-prefix rules and native HGS baseline; their exact harness/configuration must be pinned before a cohort. Static and dynamic time contracts are not interchangeable.

CPU ownership: large experimental runs CPU 0, builds 1–3; root final integrated runs CPU 4, builds 5–7; benchmark controls CPU 8, independent builds 9–11; dynamic runs CPU 16, builds 17–19. Compare only records on the same actual CPU and identical time, memory, source/world/model, seed/day and coverage contracts. CPU 8 controls cannot establish a win against a CPU 4 candidate. Keep failed, unsupported, timed out, partial and adverse results in the ledger. No automatic Docker or paid resources.

## Static cohorts fixed before selection

Development cohort: original `holdout-ghent2-prefix-5000` and `holdout-ghent2-prefix-10000`, seeds **42, 43, 44**, plus `round3-antwerp1-prefix-5000` and `round3-brussels1-prefix-10000`, seed **42**. The labels preserve dataset history; these cases are now development evidence.

Post-selection confirmation cohort: the same original Ghent 5k and 10k cases, seeds **45, 46, 47**, plus the same Antwerp 5k and Brussels 10k cases, seed **45**. These seeds are predeclared here before observing their round-five outcomes. Freeze one candidate source, executable, selection policy and configuration across all cases and seeds before confirmation. Any later modification requires a newly declared fresh confirmation cohort; preserve the earlier attempt.

## Dynamic cohorts fixed before selection

Known seven native days: **458/17, 258/13, 258/31, 327/23, 327/43, 313/11, 313/53** (instance/day-seed). Prior-round validation days **458/71, 258/79, 327/83, 313/89** are already seen and belong to development evidence; do not call them fresh holdouts in round five.

Post-selection confirmation includes the seven known days and four newly predeclared days **458/61, 258/67, 327/73, 313/97**. Keep one fixed source/configuration across all eleven. Day generators, worlds, stop releases, travel times, committed prefixes, epoch budgets, independently checked coverage and HGS configurations must match. Do not feed competitor plans to the candidate. Report aggregate totals and every adverse individual day. Additional days must be declared before observing results.

## Eligibility and winning criterion

Cost ranking requires complete equal required-job coverage and zero hard-constraint violations under the unchanged independent checker. Reject unmatched executable/source identities, input/world bytes, caps or CPU groups. An invalid or partial cheap plan cannot win a cost comparison. Report objectives, distance, vehicles, violations, missing jobs, wall/CPU/RSS and all failure outcomes. Keep prototype/example evidence separate from actual integrated CLI behavior. Historical release costs may be reused only as clearly labeled cost-only evidence after exact world/input equality, never as a fresh timing comparison.

Operational completion requires repeated matched-budget wins across **both** Ghent sizes and all predeclared seeds, plus both additional layouts, and across the dynamic seven known plus four fresh days, with aggregate and individual adverse evidence exposed. Small average wins need fresh repeated confirmation and uncertainty reporting. No selecting a different executable or environment per seed, case or day. No declaration that the goal is won until the full scope supports it; a narrow improvement is reported with its limits. This protocol does not claim all routing variants or universal state of the art.

## Evidence mechanics

`benchmarks/round5.py` reuses unchanged original-model adapters, process measurement and independent checkers. It validates shared prerequisites before a timed process, snapshots their bytes, hashes actual executable/dependency-listed sources and environment, checks unchanged identities after every run, and retains non-ranking outcomes. Native comparator binaries remain isolated and retain their own upstream source/build/license identities. `research/SOURCES_ROUND5.json` is a read-only local refresh; research checkouts are not asserted to be installed package sources.
