# Fast coverage-first fleet kernel — 24 October 2026

This note records a change of approach after the 21–23 October continuation
stalled on benchmark infrastructure. It covers a diagnosis of why the cold search
could not close or scale, a new search kernel, measured results and the remaining
gaps. Every result below passed the independent `verify_replan` replay. No
constraint, budget or input was relaxed.

## Diagnosis

1. **The search barely ran.** On the frozen 10k cold request (20 s, one worker) the
   resume16 engine completed 3 search iterations. With 60 s it completed 13, with
   120 s 30, and with 8 workers 16. All of these left the same 3 jobs unassigned.
   More time or cores was not the fix.
2. **Insertion probes were dominated by memory traffic.** A `perf` profile of that
   run attributes about 60% of CPU to cloning and freeing the scheduler labels'
   visit histories (`Vec<Visit>::clone`, `malloc`/`free`, `Visit` drops). Each probe
   re-schedules the whole route with an 8-label beam: about 160 µs.
3. **The large fixtures are planted puzzles.** The generator (`scenarios/generate.py`)
   builds a witness first. It then sets each vehicle's distance limit to
   `ceil(1.15 × witness distance + 500)` and each activity's two windows at
   `[t, t+600]` and `[t+1800, t+2400]` around the witness service time `t`. In the
   10k case exactly 200 male passengers leave the depot in the first window, and
   exactly 100 male-capable 4-seat vehicles exist: every vehicle must take exactly
   two of them first. Three of the last four missing jobs are such depot riders.
   This is a legitimate stress test of tight capacity, but it explains why local
   repair stalls on the final 0.1%.
4. **The cold constructor does not scale.** Previously retained ladder receipts:
   cold coverage 31–72% at 25k, 10–13% at 50k and below 1% at 100k.

## Kernel design (`engines/routeforge-v3/src/fleet_kernel.rs`)

The kernel is opt-in (`ROUTEFORGE_KERNEL=1` or `hybrid`) inside the unchanged
canonical model, replan compiler, transfer coordinator and verifier.

- **Allocation-free replay.** One label per evaluation. It applies the same
  travel oracle and driver calendar rules as the scheduler, plus alternative
  windows, per-job and vehicle loads, passenger nonmixing, cargo-class conflicts,
  distance/shift/duration/stop/place limits, ride time and FIFO cargo exposure.
  A full 36-stop route costs about 1 µs, roughly 160× the old probe.
- **Exact minimal-delay timing.** The earliest schedule is optimal for every rule
  except ride time and cargo time exposure, where a later pickup can help. A
  violation with excess `e` delays that pickup's service start by exactly `e` and
  replays. Delays only move service later, so the loop terminates on success or a
  genuine window/shift/driver violation. Cargo distance exposure is not
  repairable by waiting and rejects.
- **Kernel-timed publication.** The kernel emits its own visits: start, driver
  waits, activities with their legs, end. Before returning, the whole candidate
  plan runs through `verify::verify`. Any disagreement republishes the affected
  routes through the exact scheduler, which may only drop work, never add it.
  Pending-handover vehicles are always timed by the exact scheduler (fuel vehicles
  were too until the second round, below).
- **Screened insertion.** Each route caches arrival/start/departure times, loads,
  passenger-group and cargo-class masks, and latest feasible arrivals. Those are
  computed backwards with a valid lower-bound travel factor: the minimum product
  of global duration multipliers. Most positions are rejected in O(1) before any
  replay. An exhaustive audit found the screen missed none of 60 sampled
  unassigned jobs.
- **Search.** Release-order cheapest insertion, then ruin-and-recreate: Shaw
  relatedness on release time, pickup and delivery proximity and vehicle class;
  greedy reinsertion in varied orders; coverage-first simulated annealing.
  Large fleets use a space-time candidate filter (the closest sixth of eligible
  routes plus a spread of empty vehicles).
- **Hybrid mode** keeps the existing path-cover (backbone) construction, then
  hands residual coverage and cost improvement to the kernel.
- **Transfers.** The coordinator passes its synchronized pairs to the kernel. The
  kernel keeps the two endpoints on distinct vehicles and publishes a pair whole
  or not at all. In kernel mode only, `normalize` keeps unchanged verified routes
  and can re-time a route the bounded scheduler rejects.
- **First-block matching (experimental).** For tightly saturated depot
  departures, the kernel re-solves vehicles' first blocks as a pair-aware
  assignment, applied only if coverage improves. On the 10k case it reached 201 of
  202 depot riders, but the displaced rider could not be re-placed, so it was not
  applied.
- **Tail exchange with insertion (2-opt\* at empty points).** For an unassigned
  job, exchange two routes' tails at points where both vehicles are empty, then
  insert the job. Tails move whole and every moved job's eligibility is checked.
  On 10k it inserted a previously unplaceable job, but the run still ended 3 short.
- **Objective alignment.** Search acceptance uses the solver's order: missing
  protected jobs, then unassigned priority, then count, then cost. Construction
  places frozen, required and higher-priority work first. Zero-iteration repair
  never trades one protected job for another on priority, which preserves
  incumbent obligations. `max_iterations` is honoured.

## Regression checks

The 19 focused integration targets plus the library tests used by earlier builds:

- **Kernel unset (default path):** 248/248 pass. Default behaviour, including
  the transfer coordinator, is unchanged.
- **`ROUTEFORGE_KERNEL=1` forced on every case:** 246/248 pass. The two remaining
  tests (`rich_coverage_portfolio`) get complete, verified plans, but not the
  exact 500 m distance or four-route structure those zero-iteration fixtures pin
  for the existing portfolio construction. That is a construction-quality gap,
  not a correctness failure.
- These checks exposed and fixed four kernel defects:
  - jobs with explicit alternating precedence had no insertion pattern;
  - vehicle stop limits were not screened, which starved empty vehicles;
  - zero-service stops were never ejection candidates;
  - failed ejection repair could leave a costlier state.

## Results

Final serial benchmark: one native run at a time, Linux CPU4, configured 20,000 ms
and one worker. Inputs are the frozen live cold requests: the 5k/10k fleet-quality
mixed cases and the 25k/50k/100k ladder01 cold cases. Every output passed a
separate `validate-replan` run. Raw CSV:
[`docs/results/2026-10-24/serial-benchmark.csv`](../../docs/results/2026-10-24/serial-benchmark.csv). Required jobs served:

| Case | Old engine (resume16) | New hybrid | New pure kernel | Wall s (old / hybrid / pure) |
|---|---|---|---|---|
| 5k Loggi road | 2,428/2,428 · 13,122 km | 2,428/2,428 · 12,847 km (−2.1%) | 2,267/2,428 (93.4%) | 20.3 / 19.8 / 19.8 |
| 10k Loggi road | 4,850/4,853 · 27,310 km | 4,850/4,853 · 26,386 km (−3.4%) | 4,540/4,853 (93.6%) | 20.4 / 19.6 / 19.6 |
| 25k synthetic | 3,770/12,128 (31.1%) | 11,782/12,128 (97.1%) | 11,610/12,128 (95.7%) | 20.7 / 19.1 / 19.1 |
| 25k Loggi road | 8,673/12,128 (71.5%) | 11,488/12,128 (94.7%) | 10,039/12,128 (82.8%) | 20.8 / 19.6 / 19.5 |
| 50k synthetic | 1,750/24,253 (7.2%) | 20,233/24,253 (83.4%) | 20,558/24,253 (84.8%) | 22.0 / 18.8 / 18.8 |
| 50k Loggi road | 3,345/24,253 (13.8%) | 20,665/24,253 (85.2%) | 20,996/24,253 (86.6%) | 22.7 / 19.7 / 19.3 |
| 100k synthetic | 386/48,503 (0.8%) | 12,157/48,503 (25.1%) | 30,276/48,503 (62.4%) | 29.0 / 30.1 / 20.6 |
| 100k Loggi road | 347/48,503 (0.7%) | 19,822/48,503 (40.9%) | 29,952/48,503 (61.8%) | 29.5 / 29.5 / 21.0 |

Reading the table:

- **Distance** compares only where coverage is equal, at 5k and 10k. At 25k and
  above the new plans are longer because they serve two to fifty times more work.
- **Mode choice.** Hybrid leads up to 25k (12,128 jobs); the pure kernel leads from
  50k (24,253 jobs). `auto` therefore uses hybrid up to 15,000 jobs. That threshold
  was set from these results, so it is not an independent test.
- **Time budget.** Hybrid at synthetic 100k exceeded the 30 s inclusive limit
  (30.08 s), so hybrid is not suitable there.
- **Variance.** Single seed per arm. Earlier development runs varied by a few
  percentage points.

## Native constraints in the kernel (second round, 24 October)

The first round left fuel vehicles on the exact scheduler and switched the whole
kernel off for any job with alternative places. This round moves both into the
kernel and fixes the kernel-forced regression failures.

### Fuel and refuelling

- **Replay.** The kernel tracks the tank exactly as the verifier replays it: leg
  fuel (distance, load and traffic/weather multipliers from the travel oracle),
  idle burn during parked driver waits, closure waits and from arrival through
  service, and the declared reserve after every burn. Route totals carry
  `fuel_used_l`, `fuel_added_l` and the fuel term of the objective.
- **When to refuel.** Before each leg the vehicle refuels if the direct leg would
  breach the reserve, or if after the next stop it could neither finish the
  route (a lower bound on the remaining litres, ×1.1) nor reach a station (×1.05).
  A failed replay is retried once keeping a station in reach after every stop.
- **Where.** One station stop per leg, chosen among the
  `fuel_station_candidates` nearest stations by detour, with the earliest
  arrival at the next stop. Refuelling is a full refill after any parked wait,
  inside one station window and the driver's availability, matching the
  verifier's rule.
- **Fallback.** Plans needing two station stops on one leg are rejected during
  search (`fuel_misses` in the diagnostics) and handed to the exact station
  search when an incumbent or published route needs them.

### Alternative places

- The chosen place is part of each kernel stop. Insertion picks, per activity,
  the permitted, window-feasible place with the cheapest objective-weighted
  detour (metres and seconds); ruin-and-recreate re-chooses it on reinsertion.
- Place vehicle restrictions are checked in the replay, locked prefixes keep
  their accepted place, incumbent routes keep their published places and the
  transfer coordinator's re-timing keeps the route's places.

### Other fixes

- **Larger ejections.** Repair may eject three jobs (small candidate sets) or the
  whole overlapping block of a route, ranked after smaller sets. A job only one
  vehicle can reach in time (`rich_coverage_portfolio`) is now placed.
- **Idle search.** The search returns immediately when nothing is movable or
  missing (empty or fully locked work); it used to divide by zero or spin.
- **Independent components** are solved in parallel in kernel mode too, each
  component by the kernel.
- **Transfer coordinator.** Its plan comparison counted missing required jobs
  by scanning the unassigned list for every required job: 48k × 30k string
  comparisons, computed four times per comparison. A set lookup removes up to
  20 s of post-search time at 100k. This also applies to the default path.

### Tests

- Kernel unset: 345/345. `ROUTEFORGE_KERNEL=1`: 345/345 (the full suite was 334/341
  with the kernel forced after the first round).
- On the default path `kernel_fuel` records a gap rather than hiding it: the bounded
  station search (two stops per leg, eight labels) serves 36–37 of the 60 deliveries.
- Two tests that pinned the old construction's exact output now assert bounds:
  the kernel finds 300 m where the old construction finds 500 m, and 1,400 m where
  it finds 3,600 m. Coverage, cargo separation and timing assertions are unchanged.
- New: `kernel_places` (48 jobs with closed doors and vehicle-restricted lockers,
  and a locked alternative place) and `kernel_fuel` (60 deliveries on a 60 km line,
  stations at 15/30/45 km, a 36 km tank range, and a nearly empty start).

### Results

Same serial protocol (CPU4, each request's 20 s / one-worker budget, one run per arm,
fresh `validate-replan` on every output). Raw CSV:
[`docs/results/2026-10-24/native-constraints.csv`](../../docs/results/2026-10-24/native-constraints.csv).
"Before" is the first-round kernel on the cleanup branch. Required jobs served:

| Case | Mode | Before | After | Wall s before / after |
|---|---|---|---|---|
| 25k synthetic, fuel | pure | 11,630 (95.9%) | 11,781 (97.1%) | 19.4 / 19.1 |
| 25k road, fuel | pure | 10,033 (82.7%) | 10,333 (85.2%) | 19.6 / 19.4 |
| 50k synthetic, fuel | pure | 20,555 (84.8%) | 21,700 (89.5%) | 19.1 / 18.6 |
| 50k road, fuel | pure | 20,962 (86.4%) | 21,124 (87.1%) | 19.7 / 18.9 |
| 100k synthetic, fuel | pure | 30,350 (62.6%) | 33,051 (68.1%) | 23.0 / 17.5 |
| 100k road, fuel | pure | 35,116 (72.4%) | 38,148 (78.7%) | 24.6 / 19.0 |
| 25k synthetic, fuel | auto | 11,555 (95.3%) | 12,009 (99.0%) | 19.2 / 19.1 |
| 25k road, fuel | auto | 11,481 (94.7%) | 11,669 (96.2%) | 19.9 / 19.4 |
| 5k road | auto | 2,428/2,428 · 12,847 km | 2,428/2,428 · 12,844 km | 19.8 / 19.8 |
| 10k road | auto | 4,850/4,853 · 26,502 km | 4,850/4,853 · 26,534 km | 19.7 / 19.7 |
| 10k road, alternative places | auto / pure | 2,783 (57.3%) | 4,373 (90.1%) | 20.5 / 19.7 |
| 25k road, alternative places | auto / pure | 5,124 (42.2%) | 10,232 (84.4%) | 20.9 / 19.7 |

- **Fuel.** Before, fuel vehicles were limited to two slow exact tries per insertion;
  now they take part in every move. At 100k all 500 fuel vehicles are used (before:
  305 and 485). The 25k–50k pure rows reproduced in two sessions. An earlier 100k run
  of the new arm overlapped a fixture-inspection process and predates the coordinator
  fix (40.7 s, 61.6% served); it is excluded, and the 100k rows come from one clean session.
- **Wall time at 100k** fell below 20 s mostly through the coordinator fix above.
- **Alternative places.** The variants give 20% of eligible jobs a second delivery
  place among the three nearest locations (`tools/fleet/make-alt-places.py`, seed
  20261024). Before, any multi-place activity switched the kernel off. With the kernel,
  hybrid served 4,336 (10k) and 9,641 (25k): the path-cover construction left 2,161 of
  4,853 jobs for the kernel on 10k. Pure served 4,373 and 10,232, so `auto` now uses the
  pure kernel when at least 5% of activities have alternatives. The "after" rows are pure.
- **Noise.** The same first-round `auto` arm measured 346 (earlier session) and 573
  missing synthetic 25k jobs. Single-run differences of a few hundred jobs at 25k are
  within session noise; the alternative-place and fuel differences are larger.

### Real-time replanning at 10k

`tools/fleet/make-rolling-revision.py` turns a verified cold plan into the next live
revision at T = 1 h, observing each vehicle where its plan puts it:

- **Observed state.** Completed visits (with odometers), onboard loads, fuel, current
  driver and consumed limits carry forward. Vehicles between stops are placed on a
  virtual travel node part-way along the leg, as `LIVE.md` requires. A service under way
  at T is observed as finished at T, because partial service is not representable.
- **Commitments.** Each moving vehicle's next activity is committed.
- **Events.** 16 new bookings (required), 16 cancellations (removed from the required
  set), two road closures and two breakdowns.

On the 10k cold result this gives 2,608 completed activities, 395 onboard jobs, 213
virtual nodes and 287 accepted next stops. Raw CSV:
[`docs/results/2026-10-24/live-replan.csv`](../../docs/results/2026-10-24/live-replan.csv).

| Path | Unassigned (of 3,807) | Distance | Reassigned jobs | Changed successors | Wall s |
|---|---|---|---|---|---|
| Default scheduler | 3 | 19,089 km | 51 | 611 | 20.8 |
| Kernel (`auto`) | 3 | 18,615 km | 389 | 3,804 | 20.0 |

- **Both paths.** Every accepted stop and new booking is kept, and every plan passes
  `validate-replan`. The 3 missing jobs are the ones the cold plan already missed; one
  of them can no longer be served because both its pickup windows have closed.
- **Churn.** The kernel's plan is 2.5% shorter but reassigns about 8× more jobs.
  Churn is not in the objective (`LIVE.md`), so a stability term is an open item for
  live use.
- **Congestion.** With a ×1.3 congestion event starting 15 minutes after T, 16 of the
  287 accepted next stops could no longer meet their tight cargo-lifetime limits; with
  the event 30 minutes after T, at least two. The engine then rejects the whole
  revision, as the live contract requires, and lists each conflicting commitment. One
  infeasible accepted stop therefore blocks the whole fleet's revision. A per-vehicle
  stale-commitment result would be safer operationally, but it changes the contract.

### Scale ladder to 1M stops (single core)

The ladder's own generator (`tools/fleet_scale_ladder.py generate`) produced
synthetic-rich initial-cold requests at 250k, 500k and 1M activity stops (121k–485k
jobs, 7,500–30,000 vehicles, 64 locations, fuel on one vehicle in six). The ladder plan
qualifies every size at 20 s / one worker / 30 s inclusive. Two changes for large fleets:

- **Neighbourhood cap.** Candidate routes per job are capped at 192, plus 8 empty
  vehicles. Previously the cap was a sixth of eligible routes, 1,250 at 7,500
  vehicles, and screening dominated the profile.
- **Publication margin.** The margin is now `jobs/200` ms instead of `jobs/20`.
  Publication took about 0.3 s at 121k jobs while the margin reserved 6 s.

Same session, pure kernel, CPU4. Raw CSV:
[`docs/results/2026-10-24/scale-ladder.csv`](../../docs/results/2026-10-24/scale-ladder.csv).

| Case | Before: served · wall | After: served · wall | Peak RSS |
|---|---|---|---|
| 100k synthetic | 32,725 (67.5%) · 17.3 s | 36,268 (74.8%) · 21.3 s | 0.7 GB |
| 100k road | 43,509 (89.7%) · 18.3 s | 43,662 (90.0%) · 21.7 s | 1.0 GB |
| 250k synthetic | 7,062 (5.8%) · 14.5 s | 16,681 (13.8%) · 23.0 s | 1.3 GB |
| 500k synthetic | — | 11,395 (4.7%) · 28.8 s | 2.5 GB |
| 1M synthetic | — | 8,561 (1.8%) · 41.9 s | 5.0 GB |

- One core for 20 s cannot cover 250k–1M. At 1M, parsing and compiling take 4.8 s,
  repeated validation several more, rebuilding kernel state for the coordinator's
  second attempt about 3 s, and replay 1.5 s. Construction gets about 10 s and the
  run exceeds the 30 s inclusive limit.
- The 100k road arm served 43.5k here against 35.1k for a build with the same kernel in
  an earlier session. Throughput-bound runs vary that much between sessions, so only
  same-session rows are compared.

### Parallel partitions for 250k–1M

With `parallelism` ≥ 2, more than 60,000 jobs and the kernel enabled, `solve_uncoupled`
now runs balanced spatial parts in parallel (`decomposition::partition`):

- **Building parts.**
  - *Anchors.* Jobs are anchored by their first activity's location and a 30-minute
    release bucket. Anchor groups larger than a third of a part are split into chunks;
    without this, the 15k depot pickups formed one part.
  - *Centres.* Farthest-point centres are chosen over locations, and anchor groups go
    to the nearest centre with room (110% of a fair share).
  - *Fixed work.* Incumbent routes, single-vehicle work and locked prefixes stay with
    their vehicle, and synchronized transfer pairs stay together.
  - *Vehicles.* Each part receives vehicles of every eligibility role (the large job
    classes it can serve) in proportion to its demand, nearest starts first.
- **Solving parts.** Each part is a derived problem with its own vehicles and their
  driver chains, solved by the pure kernel on its own thread and verified independently.
- **Phases.**
  - Round 1 runs to 45% of the budget.
  - Round 2 runs to 75%, from the merged plan with moved borders.
  - The kernel then repairs and improves across parts. This step is skipped when the
    time left cannot pay for re-timing every route (about 15 µs per job); the merged,
    verified parts are then published.
- **Coordinator overhead.**
  - The transfer coordinator now skips a retry that the time left cannot pay for: three
    times the first attempt's overhead plus 50 µs per job.
  - It no longer replays a solution twice: the final repeat of a verification that
    passed moments earlier is removed.

Same 20 s configuration with 16 workers on CPUs 8–23, or 60 s, against one core. Every
output passed `validate-replan`. Raw CSV:
[`docs/results/2026-10-24/scale-partitions.csv`](../../docs/results/2026-10-24/scale-partitions.csv).

| Case | 1 core, 20 s | 16 workers, 20 s | 16 workers, 60 s |
|---|---|---|---|
| 250k synthetic (121k jobs) | 13.8% · 23.0 s | 72.9% · 16.4 s | 77.1% · 65.1 s |
| 500k synthetic (243k jobs) | 4.7% · 28.8 s | 54.8% · 21.4 s | 61.5% · 54.0 s |
| 1M synthetic (485k jobs) | 1.8% · 41.9 s | 32.9% · 32.0 s | 47.5% · 57.5 s |

- **Where parts lose.** At 100k with a 20k-job threshold, parts helped the synthetic
  grid (83.8% vs 74.8% on one core) but not the road network (86.8% vs 90.0%):
  partitioning by pickup region breaks the cross-region chaining one kernel can use.
  The default threshold therefore sits above the 100k cases. On synthetic 25k, four
  parts reached 99.1% against 97.1%, which shows parts are not inherently worse.
- **1M wall time.** The 20 s run is 2 s over the 30 s inclusive limit. About 27 s are
  in the library (4.3 s preparation, 2.6 s replay) and about 4.7 s are JSON I/O,
  including a 1.4 GB pretty-printed result.
- **Plateau.** Search inside the parts is still improving at the end, but slowly
  (about 150 iterations/s per part). Faster repair for thousands of unassigned jobs
  is the next lever.

## String removals, throughput and driving rules (third round, 24 October)

**Classic quality was the weak spot.** A first four-solver run on 184 Solomon,
Gehring–Homberger and Li–Lim instances (one core, `max(10, n/10)` s) put the
second-round kernel at a 3.25% mean gap to the best-known solutions, against
0.18% for PyVRP. Two causes:

1. *Ruin shape.* Shaw removal picked 5–30 related jobs at random among the
   seed's 3q most related, scattered over many routes. SISR (Christiaens and
   Vanden Berghe, 2020) cuts strings of consecutive jobs (half of them split
   strings) from the routes nearest the seed, so recreate can restructure route
   segments. On 24 Solomon instances (2 seeds, 10 s) the mean gap went from 1.82%
   (half SISR, cold annealing) to 0.62% (all SISR, start temperature 1.0 and final
   0.01 times the mean cost per job, the SISR ratio). Temperatures of 3.0 and 2.0
   were within noise; ten times colder was worse (3.6%).
2. *Throughput.* A `perf` profile of a 1,000-customer run put 74% of the time in
   `Network::base`: two nested `Vec<Vec<Option<f64>>>` rows per lookup and about
   five lookups per screened position, column-strided towards the inserted job.
   A flat interleaved matrix (up to 2,048 locations), its transpose for lookups
   towards the job, cached route edges, one screened empty vehicle per class of
   interchangeable vehicles and a partial candidate sort raised iterations 2–3x
   (R2_10_1: 110k to 415k in 100 s).

Result ([classic summary](../../docs/results/2026-10-24/classic/summary.md)): mean
gap 0.41% over the 184 instances, 0.08% on Li–Lim with 400–1,000 customers (PyVRP
0.19%), 2.06% on Gehring–Homberger VRPTW of that size (PyVRP 0.66%). The fleet
requests improved too, all ten cases of the 20 s benchmark
([string-removal.csv](../../docs/results/2026-10-24/string-removal.csv)); the
ablation of the two search changes on the same binary
([string-removal-ablation.csv](../../docs/results/2026-10-24/string-removal-ablation.csv))
favoured all-strings with hot annealing on 9 of 10 fleet cases.

| Case (20 s, one core) | Second round | Third round |
|---|---|---|
| 5k road (`auto`) | 0 missing · 12,845 km | 0 missing · 12,718 km |
| 10k road (`auto`) | 3 missing | 1–2 missing |
| 25k road (`auto`) | 386 missing | 83–84 missing |
| 25k synthetic / road (pure) | 355 / 1,578 missing | 245 / 569 missing |
| 50k synthetic / road (pure) | 2,377 / 2,996 missing | 1,580 / 1,970 missing |
| 100k synthetic / road (pure) | 12,570 / 4,937 missing | 9,276 / 4,347 missing |
| 10k / 25k road, alternative places | 399 / 1,680 missing | 126–134 / 495–526 missing |

**Driving and rest rules** are now constraints (`rest` on vehicles and drivers;
[DRIVERS.md](../../engines/routeforge-v3/DRIVERS.md#driving-and-rest-rules)). The
kernel's travel step decides the leg or station detour first, then rests at the
origin when the step would exceed a limit and re-plans the step from the later
time; parked waits of at least a break count as rest, station work does not.
This keeps fuel and rest vehicles in the kernel instead of the exact scheduler.

**Rich-constraint comparison.** On generated fleets with every constraint family
([summary](../../docs/results/2026-10-24/rich/summary.md)), plans from OR-Tools,
VROOM and PyVRP, solved on the subset each models, put 30–50% of their jobs on
routes that can run under the full rules; RouteForge's plans run on every route
and serve 13–25% more jobs than the best competitor even after its broken routes
drop the violating jobs. Scoring needed two fixes found on RouteForge's own
verified plans: the exact scheduler now has a pickup-delay repair for ride limits
(`schedule_with_ride_repair`), and the scorer also times sequences with the
kernel replay (`solver::RouteTimer`).

## Local search, per-vehicle costs, reloads and rest areas (fourth round, 0.5.0)

### Where the time went

A 30 s profile of the 0.4.0 kernel on Gehring and Homberger R2_10_1 (1,000
customers, about 50 stops per route) split the time between screening every
position of every route (46%) and exact replays (40%: `sim`, `go`, `travel`,
`leg`, `way`), at about 4,000 iterations per second. Tripling the budget to 300 s
cut the gap on R2_10_1 from 6.65% to 2.70% and on R1_10_1 from 4.22% to 2.33%,
so on large time-window instances speed buys quality directly.

### Changes

- **Exact screens skip their replay.** On plain routes (static travel, no fuel,
  rest rules, driver calendars, place limits or reloads) the screen in
  `candidates` is exact for feasibility and, without a duration price, for cost:
  best insertion takes the cheapest screened candidate (after blinks) and the
  route refresh replays it once. A job whose unreplayed screen ever disagrees
  with the replay falls back to replayed insertion; the counter stayed at zero
  on every classic run.
- **Lean replay** (`sim_plain`) for those routes: the same checks in the same
  order without the general step machinery, recording leg distances for the
  cache. A unit test compares it with `sim` on 20,000 random sequences (half of
  them infeasible): outcomes, costs and every cache array are bit-identical.
- **Related-job rankings are cached per ruin seed** (128 nearest by
  relatedness) instead of scoring every job on every iteration. When fewer than
  64 of them can move (much unassigned or frozen work near the seed) the kernel
  ranks every movable job as before; without that fallback the 20 s pure-kernel
  runs on syn25k–syn100k left up to 49% more work unassigned.
- **Empty vehicles are tried when used routes refuse a job.** Insertion
  replays a bounded number of screened positions, cheapest first. A fixed
  vehicle cost ranks every empty vehicle's positions behind those on used
  routes, so when the replay rejected the cheap ones (driving rules, reload
  detours) the budget ran out before any empty vehicle was tried. On the
  regional 1,000-job request (50 s) RouteForge served 678 jobs with 46 of 83
  vehicles. Removing one family at a time isolated it: without per-vehicle
  prices every job was served, without reloads 822, without driving rules 690.
  Insertion now tries the cheapest position of up to four empty vehicles before
  giving up, when no tried position opened a vehicle and the vehicle is dear
  to open (its fixed cost exceeds its cost of 10 km and 1,000 s of driving);
  the regional request is fully served (construction leaves 37 jobs instead
  of 469). Without that last condition the fallback also fired on the fleet
  requests, where a vehicle costs 100 against 1 per metre, and opening distant
  vehicles for hard jobs left far more work unassigned (syn25k 604–653 instead
  of 183, syn100k up to 26,380 instead of 10,018, 20 s); with it, both match
  0.4.0. The trap needs a dozen used routes whose cheap positions all fail in
  replay, so the regional benchmark rather than a unit test covers it.
- **Kept on purpose: a biased duration estimate.** The insertion screen's
  duration push counts the next stop's own wait twice. Correcting it ranks
  positions before waiting stops, where routes have slack, later, so fewer of
  the replayed candidates are feasible: on duration-priced fleet requests the
  exact estimate left 263 instead of 200 jobs unassigned on syn25k and 13,696
  instead of 10,831 on syn100k (20 s, one core). The replay prices every
  candidate exactly either way.
- **Local search after every recreate** on the re-inserted jobs: for each job
  and its 40 nearest neighbours by the proximity of Vidal et al. (2013), the best
  of relocate (before or after the neighbour), swap and 2-opt* (tail exchange
  that makes the neighbour follow the job), screened in O(1) on the route caches
  (departures, latest starts, prefix peaks and cumulative distance) and confirmed
  by the route replay; moved jobs are queued again. Optional: relocation within
  a route (exact re-timing of the stretch, capped at 8 nodes) and SWAP* (Vidal
  2022: each job at its best position in the other route, with three best
  positions per route) when nothing cheaper improves.
- **Granular screening** (insertion only next to the 40 nearest jobs, or only in
  their routes) is kept behind `ROUTEFORGE_GRANULAR=1|2` but off: it ran 2–3x
  more iterations yet lost quality.

### Decision runs

The 24 Gehring and Homberger instances with 400–1,000 customers (first of each
class), the benchmark budget of customers/10 seconds, one pinned CPU per lane,
two seeds per arm (48 runs per arm). Mean gap to the best-known solutions:

| Arm | Mean gap | Notes |
|---|---|---|
| 0.4.0 (published single run) | 2.06% | |
| Exact screens, related cache, lean replay | 1.70% | |
| + local search, granular route screen | 1.13% | |
| **+ local search** | **0.86%** | |
| + relocation within routes, uncapped | 1.00% | 30% fewer iterations on average |
| PyVRP 0.14.1 (published single run) | 0.66% | |

A second round on the same protocol compared the optional moves against a
control that repeats the 0.86% arm (it measured 0.90%: the run-to-run noise of the
mean is about 0.05 percentage points):

| Arm | Mean gap |
|---|---|
| Control: local search without the optional moves | 0.90% |
| + SWAP* over the 3 nearest neighbours | 0.88% |
| **+ relocation within routes, capped at 8 nodes** | **0.84%** |

The default keeps the capped relocation within routes. SWAP* runs only in a final
descent over the published plan, where it costs milliseconds; in the loop
(`ROUTEFORGE_SWAPSTAR=N`) it did not pay for its time. The construction is also
brought to a local optimum before the annealing starts.

Local search beats PyVRP's single published runs on R1 at 1,000 customers
(1.40% against 1.88%) and is level at 600–800; RC1 (tight windows) and R2 (wide
windows, long routes) remain behind.

### New constraint families

- **Per-vehicle cost rates** (`vehicle.costs`): fixed, distance, duration and fuel
  rates replace the objective's on that vehicle's route, in the kernel's replay
  and screens, the exact scheduler's labels, the verifier and the business
  integration's report. Specialised classic backends decline such requests.
- **Multi-trip reloads** (`vehicle.reload`): depot goods load when their trip
  starts. Loads depend on the sequence only, so the kernel splits a route into
  trips before timing it (fuel burn depends on load): each trip loads the
  following jobs' goods in visiting order while they fit with everything on
  board, and a `reload` visit opens the next trip. The verifier derives every
  trip's load from the visit sequence. A live vehicle that cannot load at its
  start (`depot_loading_allowed: false`) takes depot goods at its next reload.
- **Rest areas** (`rest_areas`): a leg that no pause at its start makes legal is
  split at the area with the least detour among the nearest four: drive there
  (pausing first if needed), rest as the remaining drive requires, drive on; up to
  two areas per leg. The rest visit carries `rest_area_id`.
- **EU 561/2006 extensions**: split breaks (15 + 30 min) and split daily rests
  (3 + 9 h), reduced daily rests (9 h) and extended driving days (10 h) while
  allowances are left, weekly (56 h) and fortnight (90 h) caps, with carried
  tachograph state. All of it lives in `RestRules`, which the kernel, the exact
  scheduler and the verifier share.

Tests: `tests/vehicle_costs.rs`, `tests/reloads.rs`, and new cases in
`tests/rest_rules.rs` with hand-traced rest sequences; the kernel unit test
`plain_replay_matches_the_general_replay`.

## Reproducing

```bash
cd engines/routeforge-v3 && cargo build --release
# Kernel modes: 1 (pure), hybrid, auto (hybrid up to 15,000 jobs)
ROUTEFORGE_KERNEL=auto ./target/release/routeforge replan request.json result.json
./target/release/routeforge validate-replan request.json result.json   # independent replay
# Serial matched benchmark (CPU4, 20 s, one worker): old vs hybrid vs pure
OLD_BIN=... NEW_BIN=... REQUESTS=... bash tools/fleet/bench-serial.sh
```

The benchmarked build is resume16 plus the kernel before the `auto` selector and a
dead-code cleanup; `auto` only chooses between the two benchmarked paths. The frozen
requests are large generated files kept outside the repository; the generators and their
manifests are in `research/fleet-quality-2026-10-19` and `tools/fleet_scale_ladder.py`.

## Remaining gaps

- 10k mixed cold still misses 3 of 4,853 jobs. Closing it needs a global move such
  as tail exchanges at empty points, or set partitioning over first blocks.
- The pure kernel's own construction is weaker than the path cover at 5k–10k (it
  leaves 3–7% unassigned). Hybrid mode is the better choice there.
- Native refuelling makes one station stop per leg; two-stop legs fall back to the
  exact scheduler. The large fixtures have a single depot station, so multi-station
  networks are only tested at small scale (`tests/kernel_fuel.rs`).
- Alternative places are chosen greedily per activity at insertion and re-chosen
  only when a job is reinserted.
- Vehicles with pending driver handovers still use the exact scheduler.
- Live replanning has no churn term, and one accepted stop made infeasible by new
  traffic rejects the whole revision.
- 250k–1m: parallel spatial parts now serve 33–77% with 16 workers (above). Full
  coverage at that scale needs faster repair and budgets that grow with size, and 1M
  is still 2 s over the 30 s inclusive limit at 20 s.
- The local search moves single-stop jobs on plain routes only (static travel,
  no fuel, rest rules, driver calendars, place limits or reloads): VRPTW-like
  work. Pickup-and-delivery pairs and rich routes get the exact-screen shortcut
  where it applies, but no local search; that needs pair moves and
  concatenation-based timing for the rich attributes.
- Gehring and Homberger R2 (wide windows, long routes) and RC1 (tight windows) at
  400–1,000 customers still trail PyVRP's published runs.
- Reloads split trips greedily in visiting order; returns of picked-up goods to
  the depot and depot opening hours are not modelled.
- Unchanged open requirements from the constraint contract: live provider
  acquisition, duty-time limits, thermal telemetry and richer transfer networks.
