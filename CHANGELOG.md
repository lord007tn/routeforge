# Changelog

All notable changes to the RouteForge engine (`engines/routeforge-v3`). Dates are
UTC. Measured results live in [docs/results](docs/results/).

## 0.8.1 — 2026-12-12

Use this release for both the CLI and the Rust library. A fresh application
could not resolve the withdrawn Serde 1.0.229 pinned by the 0.8.0 tag. The
active crates now use compatible version ranges. Locked builds use Serde
1.0.230. CI checks that a new application can resolve the engine independently
of its lockfile.

## 0.8.0 — 2026-12-12 (source tag, superseded by 0.8.1)

The [four-solver comparison](docs/results/2026-12-12-head-to-head/README.md)
records coverage, distance, fleet use and time for the solver in this release.
The [installation guide](docs/GETTING-STARTED.md) covers binaries, source builds
and using the Rust library. When upgrading, allow for different route assignments
with the same seed. Revalidate saved plans against their original inputs.

The fleet kernel changes under Search and "Missing roads" are measured on
matched inputs, budgets and one pinned CPU: [fleet kernel search, 12
December](docs/results/2026-12-12-kernel-search/README.md). The other entries have
no matched measurement yet.

### Coverage

- Block matching, ejection repair and every saved best plan of the fleet
  kernel use the plan order: missing protected jobs, then missing priority,
  missing count and cost. A repair step could trade one required job for two
  optional ones and discard a dispatchable plan. Ejection repair still never
  trades one protected job for another on priority.
- A required job whose activities have alternative places is tried with the
  places chosen jointly (up to 64 combinations) when the cheapest place per
  activity does not fit.
- Jobs with explicit `precedence` are also inserted in up to 24 further orders
  of their activities. The scheduler path's insertion beam no longer fills
  with copies of one sequence.
- A transfer still missing after the first retry is retried once at the
  earliest time both sides can reach, not only after the observed service
  times.
- Fleet business: the selection portfolio contains each contract alone and
  pairs of contracts, and every combination when `max_candidates` allows.

### Search

- Each seed starts its own random stream; neighbouring seeds such as 2 and 3
  used to share one. Plans for a given seed differ from 0.7.0.
- Workers, recombined components and transfer rounds are compared with the
  replan price, as the searches themselves are, and workers inherit the
  transfer pairs of their caller.
- SWAP* tries the nearest neighbours first. Block matching checks the clock
  inside its loops, and the final descent ends with the caller's budget.
- Workers share one flat copy of a travel matrix instead of one each (30.6 MiB
  per copy at 1,001 locations).
- Insertion of one-stop jobs and of pickup-and-delivery pairs, and the local
  search, compare distances before they check loads and times.
- Ruin strings are limited in stops, not jobs; the time between releases is
  weighed by the speed of the fleet; the annealing runs from 3 to 0.03 times
  the mean cost per job.
- A search that `max_iterations` ends cools to the end. It followed the clock
  alone and stopped hot when iterations ran out first, as they do with the
  default of 2,000 on small requests.
- The final descent also moves chains of two or three stops.
- `ROUTEFORGE_TRIALS` keeps `order` and `pool`. The trials `pairs`, `regret`,
  `anneal` and `routes` gained nothing over this search and are removed;
  `chain` is now part of the final descent.

### Missing roads

- Jobs that fit only together, because the matrix has no road between some
  places, are inserted together. One at a time left work unserved that a small
  enumeration serves.
- A road in one direction is enough to make two places neighbours, in the
  location index, the ruin and the spatial partition. Averaging both
  directions dropped such pairs.

## 0.7.0 — 2026-11-16

Measured on matched inputs, budgets and CPUs against the build of the
13 November results: [plan stability, travel-matrix fleets, planar search and
time limits](docs/results/0.7.0/README.md).

### Plan stability

- A replan that starts from a previous plan prefers each job's vehicle in that
  plan. The fleet kernel's search pays `config.reassignment_cost` objective
  units for every job it serves on another vehicle; absent, a `replan` uses a
  tenth of the previous plan's mean cost per job (`improve` uses none), and `0`
  switches the preference off. The price is never part of a reported cost and
  never outranks coverage. It follows the request into parallel parts, and a
  priced hybrid replan now continues in the kernel from a complete plan.
- With the default price a replan moves 84% fewer jobs to another vehicle at
  100,000 stops (23,501 instead of 148,855 over six event revisions) and 77%
  fewer at 10,000 stops (three seeds), for 0.5–1.0% higher cost and unchanged
  coverage. With the price set to zero 0.7.0 moves as many jobs as before. On
  the two frozen road requests a second revision moves 79–412 jobs instead of
  367–1,219, within 0.6% of the cost. On a generated matrix fleet the price
  costs 0.9–3.3%.
- The order of stops on a vehicle is not priced and still changes; the audit's
  `changed_successors` reports it.

### Travel-matrix requests

- Index travel-matrix fleets of more than 300 vehicles and 2,000 jobs or more:
  each location ranks its nearest locations on first use; related jobs come
  from those, and the closest routes are found without scoring the whole
  fleet. Smaller fleets rank and screen exactly, as before.
- Parallel parts of a matrix request carry only their own sub-matrix.
- On several workers, a matrix request of 2,000 to 60,000 jobs that searches is
  probed: parallel parts construct plans without searching (0.1–0.2 s). When
  they serve every job the fleet has slack, and the request runs pure in those
  parts; otherwise it runs as before, without parts. A first round of parts
  that leaves work unserved is followed by one kernel over the whole fleet
  instead of a second round.
- Generated matrix fleets (three seeds, 16 workers): 38–45% lower verified cost
  at 25,000 stops, 38–41% at 50,000 and 46–47% at 100,000, all plans complete.
  On the two frozen road requests, whose fleets have almost no slack, the probe
  keeps the earlier path and cost and coverage are level within the spread of
  repeated runs: no gain is claimed there.

### Defaults and time limits

- `ROUTEFORGE_KERNEL` unset now means `auto`: the engine picks hybrid or the
  pure fleet kernel per request. `0` selects the scheduler path alone. The
  test suite runs in three modes (unset, `0`, `1`).
- The kernel keeps back 40 µs per job for publication (before: 32 µs) and
  extends that reserve when its first replay of a loaded plan shows a slower
  or busier host. Solver time exceeded the limit in none of 30 cold runs from
  1,000 to one million stops (the build before: 2 of 30, by up to 39 s at one
  million stops), and in 2 of 6 priced replans of a matrix fleet. Budgets stay
  cooperative.
- Planar search is unchanged: verified cost is level with the build before at
  every size of the 13 November ladder (−0.3% to +0.4% by seed).

### Benchmarks and repository

- `benchmarks/operations/run.py`: `--road-sites` snaps a generated fleet to
  shared sites on a fictional directed travel matrix, `--reassignment-cost`
  sets the replan price, and replan rows record the verified objective cost.
- Local validation: 397 engine tests in each of the three kernel modes, 20
  saved-ingestion, 14 business, 7 provider and 29 benchmark and tool tests
  pass, plus formatting and release Clippy with warnings denied on all three
  crates.
- Published benchmark manifests name a placeholder user and work directory
  instead of the benchmark host's.
- The repository history was rewritten before publication: local file paths
  and unpublished third-party material are gone from every commit, and result
  files cite the published commit ids
  ([note](docs/results/README.md)). Engine sources are unchanged in every
  commit.
- Removed the converter and exporter for a third-party text format. The nine
  small acceptance fixtures are canonical JSON
  (`engines/routeforge-v3/tests/fixtures/acceptance`).
- `research/history` gains the report archive of the rounds before 0.4.0
  ([index](research/history/benchmark-retention-2026-11-04/README.md)).

### Search at scale

Measured on 13 November, before the reassignment price and the matrix work
above.

- Index planar requests of 2,000 jobs or more with a bucket grid over job
  anchors and route stops. The fleet kernel takes related jobs and the 24
  closest routes with room from rings of that grid, and empty vehicles from
  per-class lists, instead of ranking every job and scoring every eligible
  vehicle for each ruin and insertion. Jobs restricted to named vehicles that
  split an interchangeable class keep the full scan.
- Keep the annealing loop's unassigned list, coverage key, cost and best plan
  up to date from the routes an iteration touched; replay each ruined route
  once; stop pair insertion once the stops between pickup and delivery alone
  exceed the ride or cargo limit.
- Split planar requests that search across workers from 2,000 jobs (about 500
  jobs per part; before: 60,000 jobs). Later rounds, the pass over merged parts
  and a caller's previous plan restart the annealing at a fifth of the initial
  temperature.
- `ROUTEFORGE_KERNEL=auto` runs the pure kernel on indexed planar requests; the
  path-cover hybrid it chose up to 15,000 jobs cost 1–16% more there.
- Keep back 32 µs per job (before: 5 µs) for publication and verification.
  Solver time still exceeded the limit in 5 of 21 runs measured then (before:
  10).
- `validate-summary` reports the verified objective cost.
- Measured on matched inputs, budgets and CPUs against the build before these
  changes, three seeds, 16 workers: verified cost is unchanged at 1,000 stops
  (±0.5%), 9–12% lower at 10,000, 14–20% at 25,000, 24–28% at 50,000, 32–34%
  at 100,000, 3% at 250,000 and 2–3% at one million stops. All 42 plans are
  complete and pass both builds' verifiers. In serial event revisions at
  100,000 stops the plans after an accident and after absent drivers miss 0
  and 10 required jobs instead of 3,889 and 6,977. Those replans moved far more
  jobs between vehicles than before (35–54% per revision at 100,000 stops),
  which the reassignment price above now bounds.
  [Measurements and limits](docs/results/2026-11-13-search/README.md).

### Million-scale construction

- Add a serial, three-seed matrix over 10, 100, 1k, 10k, 25k, 50k, 100k,
  250k, 500k and 1m for mixed fleets, equal vehicle/route counts, one long route
  and a 12-hour overload control. The three positive profiles complete every
  rung on every seed, including all three million targets. All 120 outputs pass
  fresh replay; 99 are complete and 21 are intentional nondispatchable overloads.
  [Dated measurements and limitations](docs/results/2026-10-29-million/README.md).
- Retain positive service, custody, required work and physical constraints.
  One million stops on one vehicle uses a hypothetical long horizon; 30-second
  services alone require about 347 days. No real-road, million-scale live-update,
  optimality or universal rich-instance completion claim is made.
- Record generation, serialization, solve wall, replay, native and supervisor
  RSS, exact source/binary/input/output/replay hashes and failures separately.
  Timeouts kill the Linux child process group. Partial plans fail completion.

### Engine and verification

- Index driver rosters, compact synthetic partition registries while restoring
  global visit IDs, and run bounded-size partitions in worker waves. Share equal
  actual eligibility lists without merging capacity or custody rules.
- Add replayed whole-job construction for large single routes and dedicated
  one-job routes. Widen insertion positions beyond 65,535 and try empty eligible
  vehicles when occupied-route screens miss required work.
- Remove redundant warm partition processing for one vehicle and complete
  construction-only results. The preceding 250k single-route timeout is retained
  alongside the corrected rerun rather than erased from the evidence.
- Admit incoming station reachability before applying the fuel detour candidate
  limit. Six unreachable low-detour stations could hide a reachable refuel;
  the preceding partial million-stop route and its small reproduction are retained.
- Index active cargo occupancy and independent exposure events, stream large
  CLI JSON, and add `validate-summary` after full physical replay.
- Local validation: 387 engine tests in each kernel mode, 20 saved-ingestion,
  14 business, 7 provider and 3 benchmark tests pass, plus formatting and release
  Clippy with warnings denied. A functional cargo-repair fixture now has a
  1-second allowance instead of 100 ms; its coverage/cargo/cost assertions stay.
  PR CI does not build Docker images automatically.

## 0.6.0 — 2026-10-25

### Operational constraints

- Fix fleet-kernel alternative-place selection under timed road conditions.
  A closed delivery location could outrank a reachable alternative using
  free-flow timing and leave onboard required cargo unassigned. Alternatives now
  use the actual FIFO arrival when the incoming directed leg is time-dependent;
  every surviving move still receives full physical replay.
- Add regressions for capacity reduction after a partial delivery, preserved
  remaining custody, closure/reopening and changed stops, and unavailable drivers.
  Invalid overload rejects; missing required work remains nondispatchable.
- Add an [operational requirements ledger](docs/OPERATIONAL-CONSTRAINTS.md)
  mapping passenger groups, cargo, drivers, multi-truck orders, fuel, live updates
  and scale to their supported semantics, evidence and remaining limits.

### Business and providers

- Add `weighted` fleet-business priorities for projected contribution, operating
  cost, time and service. Explicit nonnegative weights use exact integer utility;
  hard obligations remain binding. Add a runnable order split across two trucks
  with one fleet-level reward, independently replayed and valued once.
- Add one-shot Google Routes request generation/acquisition and Open-Meteo
  weather capture. Preserve raw bytes, hashes and partial batch evidence; reject
  redirects, oversized captures and responses crossing the departure instant;
  run the strict saved Google decoder before exposing a normalized snapshot.
  Google network execution requires separate billing opt-in and remains live
  unverified. Actual non-commercial weather acquisition/decoding was exercised;
  weather-to-routing coefficients remain explicit host policy.

### Benchmarks and verification

- Add a reproducible operational benchmark with three seeds, seven serial
  incident revisions and explicit available/occupied truck counts. All **51/51**
  measured plans cover all required jobs and pass fresh independent replay.
- The occupied-fleet case serves **10,000 jobs / 20,000 mandatory stops on 5,000
  occupied vehicles (3,000 cargo trucks and 2,000 minibuses)** on each seed: 29.997–30.091 s external wall time on one pinned
  CPU, up to 140.7 MiB RSS. These are synthetic coordinates and observations.
  Twenty of 51 process times exceed their nominal search budgets; no hard
  deadline, real-road production capacity or global optimality is claimed.
  [Complete measurements and identities](docs/results/0.6.0/README.md).
- Validation: 381 engine tests in each kernel mode, 14 business tests, 20 saved
  ingestion tests and 7 provider tests; formatting and release clippy pass.
- Standardize integration documentation on RouteForge. PR CI retains manual-only Docker image builds (none are introduced).

Dense live-provider ingestion still stops at 1,000 locations. Future capacity
schedules, arbitrary convoys/transfer networks and automatic physical recovery
after accidents remain explicit boundaries. Durable authenticated event storage
and current-revision dispatch publication remain application-host responsibilities.

## 0.5.0 — 2026-10-24

### Search

- **Local search in the fleet kernel.** After every ruin and recreate, the
  re-inserted jobs try relocate, swap and 2-opt* (tail exchange) next to their
  40 nearest neighbours by the proximity of Vidal et al., plus relocation within
  their own route; each move is screened in constant time on the route caches
  and confirmed by the route replay. SWAP* runs in a final descent over the
  published plan, and the constructed plan is brought to a local optimum before
  the annealing. On the 24 Gehring and Homberger VRPTW instances with 400–1,000
  customers (budget customers/10 s, two seeds) the mean gap fell from 1.70% to
  0.84%.
- **Exact screens skip their replay, and a lean replay times plain routes.** On
  routes without time-dependent travel, fuel, rest rules, driver calendars,
  place limits or reloads, the insertion screen is exact, so the kernel takes
  the best screened position without replaying candidates; a replay that a unit
  test shows bit-identical to the general one times those routes.
- Related-job rankings are cached per ruin seed instead of scanning every job on
  every iteration (with the full ranking when unassigned or frozen work crowds
  the cached neighbours).
- Insertion opens an empty vehicle that is dear to open (fixed cost above its
  cost of 10 km and 1,000 s of driving) when no position on a used route takes
  a job: a fixed cost had ranked such vehicles behind every used route.
- Classic comparison (184 instances, one core, seed 1): mean gap to the
  best-known solutions 0.20% (0.4.0: 0.41%; PyVRP 0.18%, VROOM 2.33%,
  OR-Tools 6.51%), the best-known solution on 135 instances (PyVRP 124), and
  38 wins, 123 ties and 23 losses against PyVRP. Fleet requests (5k–100k stops,
  20 s): level with 0.4.0 (20,426 against 20,400 unassigned jobs over 12
  requests).

### Constraints

- **Per-vehicle cost rates** (`vehicle.costs`: fixed, per metre, per second, per
  litre) in the kernel, the exact scheduler, the verifier and the business
  integration's reports.
- **Multi-trip reloads** (`vehicle.reload`): a vehicle returns to its depot to
  load the next trip's goods. The kernel splits routes into trips; the verifier
  replays each trip's load; a live vehicle that cannot load where it is takes
  depot goods at its next reload.
- **Rest areas** (`rest_areas`): a leg too long for the driving rules is split at
  a declared area where the driver rests.
- **EU 561/2006 extensions** of the driving and rest rules: split breaks and
  split daily rests, reduced daily rests, extended driving days, weekly and
  fortnight caps, with the tachograph state carried into plans and replans.

### Benchmarks and fixes

- Rich comparison: a regional scenario (multi-trip vans, per-vehicle prices, EU
  driving rules, rest areas). RouteForge serves every job at 250–1,000 jobs;
  PyVRP serves as many at 250 and 500, and RouteForge's plans cost 4–10% less
  under the declared prices. In
  the city scenario RouteForge now searches for the whole budget, as the other
  solvers do (0.4.0 had stopped at the default 2,000 iterations), and serves
  9–28% more jobs than the best of them even after their broken routes drop
  their violating jobs.
- The rich scorer times multi-trip plans at their own reload points and reports
  the kernel replay's failure cause for routes the exact scheduler cannot model.
- The fuel test's default-path bound no longer depends on CI machine speed.

## 0.4.0 — 2026-10-24

### Search

- **Fleet kernel ruin and recreate now uses string removals (SISR).** Each move cuts
  strings of consecutive jobs from the routes nearest a seed (split strings
  included), reinserts them in random, demand, far or close order with insertion
  blinks, and anneals from 1.0 to 0.01 times the mean cost per job. Over 184
  classic VRPTW and PDPTW instances (one core, 10–100 s) the mean gap to the
  best-known solutions fell from 3.25% to 0.41%; on Li and Lim instances with
  400–1,000 customers it is 0.08%. Every fleet request in the 20 s benchmark
  improved its coverage, for example log25k (pure kernel) from 1,578 to 569
  missing jobs.
- **Faster kernel lookups.** The kernel keeps a flat copy of travel matrices up to
  2,048 locations, with its transpose for lookups towards an inserted job, and
  caches route-edge distances and times. Insertion screens one empty vehicle per
  class of interchangeable vehicles and sorts only the most promising candidates.
  Iterations per second rose by 1.4–3x on 1,000-customer instances.
- Fleet kernel: native refuelling (one station stop per leg), alternative places as
  search decisions, ejection repair of up to three jobs, and parallel spatial
  partitions for 250k–1M stops.

### Constraints

- **Statutory driving and rest rules** (`rest` on vehicles and drivers): maximum
  continuous driving before a break, optional daily driving limit and daily rest,
  waiting that counts as a break, and driving already done at the start of a shift
  or replan. The scheduler and the fleet kernel insert `rest` visits; the verifier
  replays both clocks. See [DRIVERS.md](engines/routeforge-v3/DRIVERS.md#driving-and-rest-rules).
- Passenger-to-driver group matching: drivers may declare the passenger groups
  they may carry, including across handovers.

### Benchmarks and documentation

- A matched comparison with PyVRP, OR-Tools and VROOM on Solomon, Gehring and
  Homberger, and Li and Lim instances ([benchmarks/compare](benchmarks/compare/README.md)).
- A capability comparison ([docs/CAPABILITIES.md](docs/CAPABILITIES.md)) and a
  survey of the state of the art ([research/STATE-OF-THE-ART.md](research/STATE-OF-THE-ART.md)).
- Contributor guide, code of conduct, security policy, citation file and CI.

## 0.3.3 — 2026-10-23

Search kernels for large routes and dynamic days, the beam scheduler with
path-cover construction and ALNS, live replanning with accepted prefixes and the
transactional session. Release notes: [research/history/RELEASE_ROUND4.md](research/history/RELEASE_ROUND4.md).
