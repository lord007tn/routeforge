# RouteForge 0.3.2 — matched static and dynamic optimization

The new engine improves the frozen 0.3.1 release, matches the reference solver on the project
multiple-window case, and closes part of the dynamic routing gap. It does **not**
outperform every mature solver. The additional untouched FILO2 baseline remains
substantially better on the tested large geometric CVRPs. Negative and mixed
experiments are retained rather than selected into a winning-only account.

The packaged x86-64 Linux executable is
`engines/routeforge-v3/bin/routeforge`, SHA256
`16d56c05c5ae20180feef980d8d06f5020d9110c028adbdcf88924e8b79bd2be`.
Its immutable binary and core source snapshot are in
the candidate directory (`results/competition-round3/candidates/16d56c05c5ae20180feef980d8d06f5020d9110c028adbdcf88924e8b79bd2be/manifest.json`).
A separate, initially empty Cargo target reproduced the **identical binary**;
the build receipt (`results/competition-round3/repro-build/provenance.json`)
records the actual toolchain, source checks and command. No native Windows or
macOS release has been validated.

## Actual published-executable results

The main static comparisons allocate one CPU, a 30-second solver setting,
identical 40-second full-process wall/CPU limits and 8 GiB. Individual process
times, native setup/search phases, binary/input hashes and independent checking
are retained. These are shared-host measurements, not machine-wide isolation or
a 30-second end-to-end service guarantee. Distance is ranked only after matching
complete hard-feasible coverage. Fleet remains a bound rather than an extra
lexicographic objective. All tabled returned routes have zero hard violations.

| Workload | Frozen 0.3.1 | Published 0.3.2 | Remaining comparison |
|---|---:|---:|---|
| Project New York, 25 jobs, three seeds | 356,936 / 358,086 / 357,330 | 348,940 in all three | the reference solver also 348,940 in all three; its binary exposes no seed flag |
| Ghent2 5k, three-seed mean | 147,296.0 | 146,032.7 | HGS 143,275.0; PyVRP 140,792.3; FILO2 134,017.3 |
| Ghent2 10k, three-seed mean | 265,352.7 | 260,911.7 | FILO2 242,197.7; HGS returns 263,594 / 261,882, then times out on seed44 |
| New Antwerp1 5k, seed42 | 422,484 | 420,289 | FILO2 405,959 |
| New Brussels1 10k, seed42 | 371,502 | 367,219 | FILO2 350,203 |
| Loggi road matrix 1k, seed42 | 2,978,450 | 2,972,040 | HGS 2,943,440; PyVRP 2,905,740 |
| Homberger windows 1k, seed42 | 42,482,673 | 42,482,569 | PyVRP 42,482,673; effectively tied in one sample |
| Seven native simulated dynamic days, total | 2,582,418 | 2,490,356 | HGS 2,367,651 |

The final dynamic executable improves all seven measured days and the aggregate
by **3.565%** versus the release, but remains **5.183% more expensive than HGS**.
The preceding integrated 1f8 candidate regressed on one day; that observation
and all earlier losses remain unchanged. The final executable was fixed before
its replay, not selected separately for each day. Timed search remains sensitive
to compiler/layout and deadline boundaries; seven days do not establish a
universal ranking. Dynamic HGS/CD controls are explicitly reused only after
exact input, hint, policy, budget, dispatch-set and revealed-world equality
checks. Their historical timings are not new simultaneous speed measurements.

The Ghent/Antwerp/Brussels inputs are published nearest-integer Euclidean
benchmarks. They do not measure road traffic or weather. Native EURO uses
directed driving seconds as a proxy objective and simulated arrivals; its
dispatch waves start new depot routes with an unlimited fleet. It is a
different operational model from already-onboard moving vehicles.

See the full static scorecard and protocol (`results/competition-round3/benchmark-lab/REPORT.md`)
and actual final dynamic comparison (`results/competition-round3/dynamic-search/MAIN-16D-COMPARISON/REPORT.md`).
The additional 1k road/time-window checks use CPU0/CPU1 respectively, with fresh
controls on the same per-case allocation and unchanged models. The geometric
PyVRP adapter correctly rejects the road matrix; a separate existing matrix
adapter accepts the exact original bytes after integer-distance and redundant
clock certificates. Its independently replayed cost is 2,905,740. The final
engine remains 2.28% above PyVRP there. All unsupported/timeouts remain in the
scorecard; the 104-unit window-case gain is not a broad superiority claim.

## What changed

- **Exact spatial indexing.** A linear-storage KD index replaces the large
  geometric x-strip candidate pool. A deletion-aware index builds the identical
  rounded nearest-unused tour without a quadratic customer scan. The separate
  tour microprobe measured about 1.24 seconds versus 7.2 ms for 10k jobs;
  this is not an end-to-end solver speedup claim.
- **Cheaper exact route labels.** Cached prefixes, suffixes and short blocks
  remove logarithmic aggregate scans from common move assemblies. Arbitrary
  directed middle ranges keep the segment tree. Independent range, composition
  and scheduler oracles check the mathematics.
- **Multiple-window route columns.** A small-fleet route DP retains Pareto
  distance/departure labels over the real union of windows. Exact routes for
  assigned sets, three-route job cycles, physical-vehicle matching and retained
  column recombination cross the observed partition barriers. Exact subproblems
  do not make the whole VRP exact.
- **Short-epoch penalized search.** A guarded population explores private
  capacity/time-warp violations, adapts penalties in normalized units and
  attempts bounded repair. Publication still requires complete feasible routes,
  canonical scheduling, independent verification and an actual incumbent floor.
  This backend targets supported homogeneous static jobs within short dynamic
  epochs; it never relaxes dispatched constraints.
- **Worker diversity and required-work fast paths.** Static and population
  backends receive their explicit worker seed without cloning the Problem.
  Fully required tiny work keeps its existing cheap legal cleanup.
- **Exact departure candidate in a narrow static case.** Backward time-window
  slack finds the latest feasible departure for a fixed single-window sequence
  with duration pricing or a binding duration limit. This fixes a concrete
  cost71-to69 example and recovers a feasible 23.5-duration case, including beam1.
  The guarded deterministic start labels are retained; generic rich scheduling
  keeps its existing policy.

Unsupported specialized profiles retain the rich scheduler/search path. Existing
pickup/drop precedence, alternative places, multiple windows, capacities, fuel,
traffic/weather snapshots, passenger rules, onboard history and accepted-prefix
checks remain mandatory. These changes add no paid provider integration.

The mathematical assumptions and source references are in the
static (`research/competitive-round3-static.md`),
multiple-window (`research/competitive-round3-multiwindow.md`) and
dynamic (`research/competitive-round3-dynamic.md`) ledgers.

## Large operational replay and speed boundaries

The final executable also passes the generated occupied-fleet replay on four
CPUs. At 10,000 active vehicles it serves all 100,000 onboard deliveries in
3.66 seconds full process time. After 10,000 first deliveries complete and 100
new pickup/drop bookings arrive, it serves all 90,100 remaining requests in
7.79 seconds, with a separate 3.25-second external validation. The solver-call
phase is 5,267 ms despite a 5,000 ms setting. This is not a hard five-second SLO.

These are factorized, owner-pinned synthetic scenarios at explicit road-node
boundaries with supplied traffic/weather changes. They demonstrate preservation
and scale, not arbitrary free reassignment of 100,000 jobs or production road
forecasting. Raw operational results (`results/live-stress/all-active/round3-16d/REPORT.md`)
and archived 5k/10k activity replay (`results/live-stress/round3-16d/REPORT.md`)
retain coverage, obligations, serialization, solving, validation and timing limits.

The four-CPU rich 10k-job/10k-available-vehicle static comparison remains fully
feasible at 1,040 used vehicles. Its cost is 6,525,263.56 versus the fresh CD
control's 6,524,901.90, a **0.0055% regression**, retained as measured rather than
presented as a new quality win. The geometric CVRP gains must not be transplanted
onto this traffic/weather/fuel profile.

The separate one-CPU five-second setting test covers all 10,000 geometric jobs
on three seeds; the old release covers only about 700. Partial old distances
are not ranked against complete new plans. Full-process times slightly exceed
five seconds, and these constructor checks are distinct from the 30-second
quality rankings. In the archived warm/cold operational replay all 16 outputs
are valid and serve every required obligation, while some optional work remains
unassigned. Repeated archive provenance now preserves the original c9 engine
for inherited initial metrics/hints, the immediate 2bf archive, and the actual
16d returned plans; the correction audit (`results/competition-round3/replay-provenance-correction.json`)
proves that all 16 request files remain unchanged.

## Verification and retained experiments

All **135 engine Rust tests, three policy Rust tests and 21 Python checks** pass;
Clippy denies warnings for both crates. Evidence is in
engine checks (`results/competition-round3/checks-032-published.txt`),
policy checks (`results/competition-round3/checks-032-policy.txt`) and
the release build (`results/competition-round3/build-032.txt`). The final
Python run (`results/competition-round3/checks-python-final.txt`) includes the
additional inherited-provenance regression.

Feasible-only population, full-gap penalized SWAP*, angular seeds, active
frontiers, sliced descent, radial reunions, local two-route populations and a
sparse Clarke–Wright constructor remain isolated where results were mixed or
worse. In particular, the savings constructor improves two fresh layouts but
loses both Ghent2 sizes. Correctness and more candidate evaluations are not
assumed to imply better final routes. Their source, immutable executables,
positive/negative receipts and decision notes remain under
`results/competition-round3/`.

Nine pinned official research repositories remain in `third_party/`, with
source provenance (`research/SOURCES_ROUND3.json`). FILO2 stays an isolated GPLv3
baseline; its implementation is not copied into or linked with the Rust engine.
The previous 0.3.1 source/binary is preserved in `baselines/baseline-release-cd714`.
Round2 inputs, scores and executable identities remain historical.

Everything is retained inside this laboratory folder. Large raw inputs,
solutions and executables stay outside routine Git history and are covered by
`ARTIFACTS.json`; copy the complete folder to preserve them. Run
`python3 tools/artifact_inventory.py --verify` after copying. The benchmark
report and ledgers contain exact rerun commands and source/model limitations.
