# Executed optimization comparisons

Includes every `extended-large90*` run currently saved. Integration pilots are excluded. No seed selection.

The integer-static profile is a DERIVED benchmark with shared nearest-metre and nearest-second rounding. Original-profile cases retain rich constraints and native rounding. Abstract benchmark units mapped into canonical metres do not become measured road kilometres.

Nominal search budget and total external wall cap are separate columns. Wall includes process/model overhead; shared profile conversion/native export is outside the measured child. CPU affinity and address-space limit are recorded per run. All available final artifacts are independently replayed again for this report. Compare equal CPU and wall budgets; extended diagnostics have their own explicit cap.

| Case | Engine / artifact | Seed | Search s | Total cap s | CPUs | Served | Vehicles used | Canonical distance | Wall s | CPU s | Peak MiB | Outcome |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| ghent1-10000-customers-500-vehicles | pyvrp-direct 0.14.0 | 42 | 30 | 90 | 1 | 10000/10000 | 487 | 491568.0 | 53.98 | 52.74 | 2367.6 | validated |

## Interpretation

Rank hard-feasible coverage first, then cost for equal coverage and identical input/profile. A shorter partial route is not a win. A timeout or failed heuristic search is not proof of mathematical infeasibility. Unsupported adapters are excluded from rankings. Large Rust-only tests do not establish wins over unexecuted large competitor runs.

OR-Tools and VROOM use deterministic/default search settings; seed-labelled repeats of these solvers are timing repetitions, not independent randomized seeds. Rust/PyVRP use their recorded seeds. Nominal runtime stopping can produce small differences under shared-machine contention.

Each JSON record links the raw input, solver output, stdout/stderr, GNU-time measurements, frozen binary identity or installed package version, and final replay outcome. See `benchmarks/README.md` and dependency identity metadata.
