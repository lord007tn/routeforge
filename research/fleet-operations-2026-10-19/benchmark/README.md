# Dynamic FULL rich operations on Loggi road distances

This experiment exercises a single rich model on real, published, symmetrized
road distances. It is not a competitor ranking and it does not claim that the
generated operational scenario occurred in the real world.

`generate.py` reuses `benchmarks/public_formats.py:loggi` and records the SHA256
of that parser, generator, original `.vrp`, published `.sol` reference and output
files. Original distance units are 10 m; the preserved parser converts to metres.
The full 1,001 × 1,001 road matrix is retained. Synthetic orders repeat at those
locations: **10,000 activity stops are 5,000 paired jobs, not 10,000 unique road
nodes**. Travel durations are explicitly synthetic distance / 12 m/s. Rain and
traffic multipliers are synthetic time-band shocks, not provider observations.

Every FULL case includes:

- All future jobs and places have free vehicle assignments. No generated job
  has an allowed/forbidden vehicle list, including the two transfer legs.
- One named `kg` resource, finite cargo lifetime and onboard distance limits,
  declared 2–8 °C cargo requirements and declared 3–6 °C refrigerated vehicles.
- A driver calendar for every vehicle, an initial 60 s depot handover and a
  second 90 s handover introduced at a simulated observed parked node.
- Two atomic cargo legs carrying the same one-kg consignment, a synchronized
  direct handoff between distinct vehicles at one road node, complete 30 s
  handling, and the original cumulative cargo lifetime across both legs.
- Actual stop service times, two live revisions with new required requests,
  an uncommitted future location change, capacity reduction, rain and traffic.

All jobs are declared required. A partial result can be physically valid but
non-dispatchable; it is reported as such. Broad finite lifetime bounds test
carry consistency and cross-leg accounting, not tight-window robustness.

The original `.sol` route order is used to construct a feasible warm witness.
It is a construction heuristic and contributes useful prior routing work. It
must never be called a cold search result, a common-start comparison with other
solvers, or evidence of optimization superiority. Witness-only vehicle buckets
are not input eligibility constraints. The initial 30 s improvement is measured
separately. The runner executes the resulting emitted visits in simulation;
there is no assertion of real GPS, driver, completion or custody evidence.

The original 1,000 customer locations, 150/300 vehicles and synthetic slack
describe a road-data integration workload. They do not establish million-stop
scalability, urban peak-traffic accuracy, fuel accuracy, or driver-law compliance.

See [protocol.md](protocol.md) for the frozen measurement and observation rules.

Root execution commands (agents must not run these concurrently):

```text
python research/fleet-operations-2026-10-19/benchmark/generate.py --stops 200 --vehicles 8 --output CASE-200
python research/fleet-operations-2026-10-19/benchmark/generate.py --stops 5000 --vehicles 150 --output CASE-5000
python research/fleet-operations-2026-10-19/benchmark/generate.py --stops 10000 --vehicles 300 --output CASE-10000
cargo test --manifest-path research/fleet-operations-2026-10-19/benchmark/runner/Cargo.toml
cargo build --release --manifest-path research/fleet-operations-2026-10-19/benchmark/runner/Cargo.toml
BENCH_CLK_TCK=$(getconf CLK_TCK) taskset -c 4 RUNNER run CASE-200 RESULT-200 3000 2000
BENCH_CLK_TCK=$(getconf CLK_TCK) taskset -c 4 RUNNER run CASE-5000 RESULT-5000 30000 20000
BENCH_CLK_TCK=$(getconf CLK_TCK) taskset -c 4 RUNNER replay RESULT-5000 CASE-5000
```

Use the same OMP/OPENBLAS/MKL/RAYON one-worker environment throughout. Wrap each
run in `/usr/bin/time -v` for independent whole-process wall/user/sys/peak RSS.
Complete the 200-stop FULL smoke and fresh-process replay before large runs.
Never overwrite a fixture/result directory to hide a failed attempt. Run the
10k case with the identical registered budgets; do not enlarge time to force a
pass. Save a source/binary hash inventory and exact invocation with each run.

The runner has no network, external telemetry, paid service, or persistent SaaS
database dependency. Its process-local observation simulation does not replace
the host's durable event ordering, deduplication or dispatch compare-and-swap.
