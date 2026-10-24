# RouteForge 0.3.3 — closing the large-route and dynamic search gaps

Three original Rust search kernels improve the previous release across every
declared static comparison and all eleven simulated dynamic days. The engine
now narrowly wins the three-seed mean against PyVRP on the measured 400/1,000
road cases, but FILO2 still leads every large geometric case and HGS leads the
combined eleven-day dynamic total. This release does not establish a generally
superior or state-of-the-art solver.

The packaged x86-64 Linux executable is `engines/routeforge-v3/bin/routeforge`,
version 0.3.3, SHA256
`440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d`.
Its immutable compilation-closure pin (`results/competition-round4/candidates/440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d/manifest.json`)
contains 26 local source/manifests. An independently empty Cargo target rebuilt
the **identical executable**, offline and locked; the
rebuild receipt (`results/competition-round4/repro-build/provenance.json`)
records source equality, actual tools, environment, command and result.
The preceding 0.3.2 executable/source remain preserved in
`baselines/baseline-release-16d`. Native Windows/macOS builds are not validated.

## Actual final-executable comparisons

Static comparisons allocate one logical CPU, a 30-second solver setting,
40-second full-process wall/CPU limits and 8 GiB per-process address space.
Native setup, parsing and extraction are measured. All 51 final/control outputs
have complete coverage and zero independently replayed hard violations.
The 17 matched comparisons use identical configured inputs and resource caps.
Each primary mean includes all three declared seeds 42/43/44. The two secondary
layouts use seed 42 only. No better prototype replaces a final-executable loss.

| Workload | Previous0.3.2 | Final0.3.3 | Competitor | Final vs competitor |
|---|---:|---:|---:|---:|
| Ghent2 5k, mean |146,032.67|134,726.33|FILO2 133,914.00|+0.607%|
| Ghent2 10k, mean |260,914.67|244,274.67|FILO2 242,462.33|+0.747%|
| Antwerp1 5k |420,289|407,058|FILO2 405,997|+0.261%|
| Brussels1 10k |367,219|351,989|FILO2 350,386|+0.457%|
| Loggi road1k, mean |2,974,303.33|2,901,456.67|PyVRP2,906,470.00|−0.172%|
| Loggi road400, mean |3,439,020.00|3,390,016.67|PyVRP3,391,126.67|−0.033%|
| Loggi road600, mean |1,152,446.67|1,138,710.00|PyVRP1,137,253.33|+0.128%|

The 5k/10k primary costs improve 0.3.2 by **7.742% / 6.378%**. Final process wall
is approximately 30.15s/30.27s, compared with FILO2's 30.25s/30.26s under the
same caps. Final sampled peak RSS is 24–25 MiB/45–47 MiB versus FILO2's 78–87 MiB/
125 MiB. These are shared-host observations, not machine-exclusive results,
an end-to-end latency SLO or a general memory guarantee.

The final road engine wins 5 of 9 individual seeds against PyVRP, with narrow
mean gains on two cases and a retained 600-stop loss. Tiny margins need more
independent repetitions and additional datasets before a dependable ranking.
Road controls are fixed earlier round4 observations from the same host/CPU;
the collector permits reuse only after exact model/resource/checker equality.
See the complete static scorecard (`results/competition-round4/benchmark-lab/REPORT.md`)
for every seed, CPU time, RSS, full wall, source identities and adverse runs.

## Dynamic routing and active fleets

The final main executable uses fresh HGS controls on CPU16, the unchanged
due-neighbor 0.35 dispatch rule, one-second static routing allocations and
three-second controller epochs. Both backends serve identical revealed request
streams and dispatch sets. All eleven final days have full coverage and zero
hard violations in the official environment and independent replay.

| Declared days | HGS | Final0.3.3 | Final vs HGS |
|---|---:|---:|---:|
| Seven original days |2,368,869|2,382,396|+0.5710%|
| Four predeclared new days |1,406,562|1,405,945|−0.0439%|
| All eleven |3,775,431|3,788,341|+0.3419%|

The combined cost improves 0.3.2 by **4.501%**. The larger 0.717% new-day win from
the standalone prototype shrank to 0.044% in the actual full executable;
it is not a robust general win over HGS. Three standalone seven-day repeats
also retain an aggregate 0.520% HGS deficit. Full controller wall totals are
76.30s for the final CLI versus 71.85s for HGS; CPU totals 59.38s/59.54s.
These measure complete multi-epoch processes. Fifty-six nonempty final router
calls plus separate external validation take median 1.108s, range 1.040–1.278s;
a one-second search setting is not a one-second response guarantee.

The final dynamic report (`results/competition-round4/dynamic-search/MAIN-FINAL-COMPARISON/REPORT.md`)
retains all known/new days, exact inputs/hints, policy/environment identities,
revealed-world audits, reused 16d cost controls and fresh HGS timings. Native
EURO costs are driving-second proxies, not metres; its dispatch waves start
new depot routes with an effectively unlimited homogeneous fleet.

A separate four-CPU operational regression exercises 1,000 and 10,000 already
active occupied vehicles, 10k/100k initial onboard deliveries, pinned physical
owners, committed next stops, fuel, synthetic traffic/rain and a second event
with completed work and new pickup/drop bookings. All four final plans serve
every required request, are dispatchable and pass separate `validate-replan`
processes. The 10k-vehicle processes take 4.20s and 8.13s across the two events
with a configured 5s solve budget; peak solver RSS is about 770/979 MiB.
Both releases see identical observed models, while regenerated previous-plan
hint bytes contain different runtime statistics. This is a state-processing
regression on a partitioned synthetic workload, not winning cross-fleet
assignment evidence at 100k stops. See the
operational audit (`results/competition-round4/operational/REPORT.md`).

## Algorithm changes and what the experiments rejected

- **Localized large CVRP.** Exact spatial candidate indexing, transactional
  affected-route rollback, a small active customer frontier, annealed localized
  ruin/repair, adjacent-string removal with blink reinsertion, four-route
  giant-tour/optimal capacity Split and capacity-feasible three-route cycles.
  The final common configuration is fixed across all layouts. Exhaustive
  ordinary 2-opt diagnostics save only 4 units on each selected prototype,
  identifying cross-route grouping as the remaining main opportunity.
- **Road memetic search.** Directed route labels and exact fragment deltas,
  cached insertion gaps, relocate/exchange/block/tail neighborhoods, exact
  distance-only SWAP*, route-update timestamps, route-inheritance crossover
  and high-penalty repair across full-capacity barriers. Late acceptance is
  retained as a losing experiment and stays disabled in this profile.
- **Short dynamic search.** Associative capacity/time-warp labels avoid
  cloning/rescheduling rejected moves. Whole-route and cluster ruin with
  regret repair, diverse starts, feasible late acceptance, a route-column pool
  and bounded exact cover with a valid dual lower bound improve short epochs.
  Exhaustive time-window SWAP*, split survivor pools and a reserved exact-cover
  endgame were tried, measured and rejected as defaults.

Two additional original algorithms remain isolated experiments: exact small
assigned-route Pareto DP finds almost no residual ordering gains, while
matrix-derived landmark geometry changes search basins but loses 596 cost
units overall against the frozen dynamic kernel on a fresh matched seven-day
diagnostic. Neither is enabled merely because its mathematics is attractive.

The specialized kernels conservatively refuse rich passenger, fuel,
traffic/weather, alternative-place, multi-activity, operational and binding
clock profiles they cannot represent exactly. Road/geometric temporal algebra
requires an all-orderings clock certificate; directed travel is preserved.
Complete canonical incumbent floors and final verification prevent relaxed or
partially repaired internal states from being published as feasible routes.
The existing rich scheduler/live path retains those constraints.

The mathematics and primary-source map (`research/competitive-round4-mathematics.md`),
large-search ledger (`research/competitive-round4-large.md`),
road ledger (`research/competitive-round4-road.md`),
dynamic ledger (`research/competitive-round4-dynamic.md`),
geometry negative trial (`research/competitive-round4-geometry.md`) and
integration review (`research/competitive-round4-integration-review.md`)
connect every method to its assumptions and measured outcome. Nine official
research repositories are pinned in `research/SOURCES_ROUND4.json`.
FILO2 remains an isolated GPL benchmark; its implementation is not copied
into or linked with this MIT engine. The installed PyVRP0.14 wheel and the
current research checkout have separate identities and architectures.

## Reproduction and evidence

```sh
bash tools/build.sh
bash tools/check.sh
python3 benchmarks/round4_report.py --candidate-sha 440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d --strict
python3 results/competition-round4/dynamic-search/MAIN-FINAL-COMPARISON/generate_final_report.py
python3 tools/artifact_inventory.py --verify
```

Exact benchmark commands are retained in immutable dispatch/plan receipts;
choose new run names when reproducing them. All weak variants, constructor
coverage failures and adapter/environment errors remain identifiable. The
first active-state affinity attempt used unavailable CPUs24–27; those explicit
taskset errors are preserved, with the successful pair on actual CPUs12–15.
The initial policy check required a lockfile version refresh after the engine
version bump; its failed log is retained beside the passing rerun.

The new code has oracle checks for directed/fractional time labels, cached
move deltas, SWAP* gap choices, restricted exact cover, fixed-order Split,
near-half rounding and guard/deadline/incumbent behavior. Final checks and
release capture are under `results/competition-round4/`; the independent
clean build receipt establishes the published binary identity.

All **167 engine tests, three isolated policy tests and 23 Python checks pass**;
Clippy passes for both crates and all targets with warnings denied. The
verification receipt (`results/competition-round4/release-receipt.json`)
checks the packaged executable, pinned compilation closure, clean rebuild and
complete declared cohorts. The fresh New York multiple-window regression
matches the reference solver and 0.3.2 at 348,940 with full 25-job coverage and zero violations
on all three outputs under the same 30s/one-CPU allocation. Its
raw comparison (`results/competition-round4/project-regression/summary.json`)
uses the historical harness label `release8d` with an explicit binary override
to the SHA-verified 16d control; the actual artifact is 0.3.2.

All work stays in this folder. `ARTIFACTS.json` inventories retained raw data,
plans, binaries and source while excluding disposable caches/environments.
The project has no configured remote; nothing is published or deployed.
