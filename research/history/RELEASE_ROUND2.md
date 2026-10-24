# RouteForge 0.3.1 — competitive search round

The new default Rust engine improves the preserved v3 release on measured rich,
static and live-repair workloads. Mature solvers still win several workloads.
This is a tested research engine and an evidence package, not a universal
state-of-the-art claim or production service-level guarantee.

The x86-64 Linux executable SHA256 is
`cd714cb3a4b8e7a543eaced61a051d3cbe2768236566dbd54d092d8e3f398f86`.
Source is committed as `c0d7f6a`; the executable, observed source hashes and build
log are retained under competition-round2 (`results/competition-round2/`).
The immutable candidate manifest (`results/competition-round2/candidates/cd714cb3a4b8e7a543eaced61a051d3cbe2768236566dbd54d092d8e3f398f86/manifest.json`)
identifies the exact bytes. A source snapshot is not an independently reproducible
build attestation. The preceding [release](RELEASE.md) and original results remain
historical; frozen 8d source and binary are in `baselines/baseline-release-8d/`.

## Implemented algorithms

- Static route-segment algebra combines distance, resource loads and max-affine
  time-window labels. Forward/reverse segment trees support directed block moves,
  exchanges, tail exchange and bounded SWAP* without full route rescans for each
  rejected proposal. Feasible iterated search uses bounded ruin/regret repair,
  restarts and an actual replayed incumbent floor. Medium-sized supported problems
  use 48 neighbors; other sizes retain 32.
- Rich delivery descent shortlists moves by distance and reschedules every
  candidate with the original disjoint windows, capacities, passenger eligibility,
  fuel and supplied traffic/weather conditions. Two-route updates are transactional.
- Live same-vehicle activity relocation preserves observed owners and accepted
  prefixes, with bounded route/evaluation budgets and full pickup/ride/fuel replay.
  It handles a reproduced directed-metric weakness in suffix reversal alone.

Unsupported profiles use the existing rich solver rather than dropping model
features. The fast static kernel is restricted to its documented single-window,
atomic-job profile. No time-window union, fuel condition, locked prefix or pickup
is silently projected away to enter it.

Original Rust implementations are informed by the inspected primary source and
papers. The math and code map are in competitive-static (`research/competitive-static.md`),
competitive-dynamic (`research/competitive-dynamic.md`) and
the round2 research log (`research/COMPETITIVE_ROUND2.md`).
`research/SOURCES.json` pins all eight upstream clones and licenses.
The installed benchmark wheels and official HGS build have separate identities.

## Measured outcomes and limits

The comparison report (`results/competition-round2/REPORT.md`) contains the actual
per-case input/binary identities, coverage, hard-constraint checks, cost, fleet
usage, CPU allocation, process wall time and setup overhead. Cost comparisons
require equal coverage, the same model and the same allocated resources.

In the final clean rich 10,000-stop/10,000-available-vehicle run, all jobs were
served with 1,040 vehicles at cost **6,525,202.796** in 30.210 seconds. On the same
four CPUs and nominal 30-second allocation, frozen v3 cost **9,266,977.777** and v2
cost **7,355,478.633**. This is about **29.6%** and **11.3%** lower respectively,
with equal coverage and fleet use. It is a synthetic rich planning snapshot with
fuel and time-dependent conditions, not a plain CVRP or calibrated operational
traffic dataset.

Final-binary cold results below all retain complete service and zero independently
detected hard violations. Each row compares the same model, CPU affinity and
nominal 30-second allocation (40-second process guard). Rich10k uses four CPUs;
the other rows use one. Cost units are the recorded instance distance units.

| Workload | Frozen v3 | Final 0.3.1 | Mature/baseline comparator |
|---|---:|---:|---|
| Rich10k / 10k available vehicles | 9,266,977.777 | 6,525,202.796 | v2: 7,355,478.633 |
| Loggi1000, native-common static | 3,115,750 | 2,978,920 | PyVRP: 2,905,250 |
| Fresh real-road Loggi500 | 1,866,470 | 1,799,570 | HGS: 1,778,090 |
| Fresh Ghent2 prefix5000 | 152,884 | 146,842 | PyVRP: 142,195 |
| Fresh Ghent2 prefix10000 | 280,246 | 266,432 | HGS: 263,594 |
| Project New York multi-window | 357,330 | 356,936 | the reference solver: 348,940 |

This improves the previous engine while retaining mature-solver quality gaps.
The Ghent2 runs use 110 available vehicles: final usage falls from 52 to 51 at5k
and from104 to102 at10k. PyVRP and VROOM both hit the measured 40-second guard at
10k; HGS returned a valid better-distance plan in36.85 seconds. Such a timeout
does not count as a distance-quality win. Dense adapter setup remains in measured
total process wall rather than being given an unlimited preparation allowance.

Homberger C1000 exposes seed sensitivity: final costs on the same CPU4 at seeds
42/43/44 are **42,795,433 / 42,483,374 / 42,482,569**, using101/100/100 vehicles.
All serve1,000 jobs; median cost is42,483,374. The larger first result remains in
the comparison rather than being replaced by the favorable minimum. Standalone
variant and warm-refinement results have separate identities and budget contracts.
Paired source-geometry PyVRP results at the same three seeds/CPU are
42,482,673 / 42,482,673 / 42,480,286. It wins all three pairs; the final Rust
mean is about0.248% higher and its median about0.0017% higher. Neither the
standalone tie nor a favorable single Rust sample replaces that paired result.

Final shared-budget live tests retained warm improvements **228→166** and
**199→180** across two observed events with locked/onboard obligations. All eight
warm/cold plans passed independent validation inside the same 500 ms total budget.
This small adversarial case demonstrates a neighborhood improvement rather than
representative fleet performance; see the exact trace (`results/competitive-dynamic/locked-directed-final-cd714/REPORT.md`).

The final all-occupied stress served all **100,000** owned deliveries across
**10,000** executing vehicles in **3.848 s**, then all **90,100** remaining requests
after completions and new bookings in **8.020 s**. Its observed owners partition
the work: it does not prove difficult free assignment at that scale. The second
solver call took 5.247 s under a nominal 5 s setting, and external verification
added 3.807 s. Raw timing and constraint evidence (`results/live-stress/all-active/final-cd714/REPORT.md`)
retain those overruns rather than turning the configured limit into a service SLO.

Mature-solver gaps remain visible. Official dynamic tests using the same
due-neighbor dispatch policy show Rust costs about **5.2%** higher across three
days on the first road-network context and
**6.5%** higher across two days on the second. All 22 backend/policy/day episodes
were valid, full-coverage and independently replayed against identical revealed
arrival streams. The independently written due-neighbor policy beats greedy
dispatch in the tested first context, but that does not erase the backend gap.
The learned winning competition entry was studied, not trained or benchmarked.

## Experiments deliberately kept separate

Late acceptance, capacity-penalty exploration, larger ruin sets and three-route
ejection chains remain isolated examples. They did not give consistent cold
improvements across the tested profiles. A generic chain improves an already
computed plan in additional time; that is not an equal-budget cold win.
Rich block descent improved a local-optimum regression but made the cold New York
case worse, so only `improve_with_blocks` exposes it experimentally; the default
CLI leaves it off. All 194 static observations and rejection notes (`results/competition-round2/static-variants/README.md`)
and excluded resource comparisons (`results/competition-round2/EXCLUDED-RUNS.md`)
remain inspectable. Schema/setup failures are not scored as routing losses.

## Verification and reproduction

The final source passed **105 engine tests**, **three isolated policy tests**,
**16 Python adapter tests**, and Clippy for both crates with warnings denied.
The time-label oracle includes 1,536 independently enumerated directed/windowed
variants. Rejected two-route transactions are tested against binding capacity,
eligibility and time windows with distinct depots.

Build and CLI instructions remain in [README.md](README.md). Use
`bash tools/check.sh` for the engine and adapters and `cargo test --locked
--manifest-path engines/replan-policy-lab/Cargo.toml` for the isolated selector.
The benchmark protocol (`benchmarks/ROUND2_PROTOCOL.md`) and per-run commands record
exact CPU and memory bounds. The data folder contains new original-source
holdouts, schema-corrected canonical imports, feasibility witnesses excluded from
solver inputs, and provenance. EURO competition instance data is CC BY-NC4.0;
its research use does not grant commercial production-data rights.

Travel/conditions are caller-supplied snapshots. Live road routing, incident
prediction, driver-duty rules, shared fuel queues and EV charging remain outside
the engine. Hosting, durable event storage and cancellation/publication control
remain application responsibilities. No remote repository or service deployment
was created by this work.
