# RouteForge

**Vehicle routing for fleets with real-world rules.** RouteForge is a Rust engine
for rich vehicle routing and live replanning: pickups and deliveries with several
time windows, passengers and cargo with their own rules, drivers with working
hours and EU driving and rest rules, fuel and refuelling, multi-trip reloads,
per-vehicle prices, time-dependent traffic, and synchronized transfers between
vehicles, all in one model. Every plan it
publishes is replayed by an independent verifier that does not trust the search.

[Download v0.8.1](https://github.com/lord007tn/routeforge/releases/tag/v0.8.1)
· [Installation and Rust API](docs/GETTING-STARTED.md)
· [JSON format](engines/routeforge-v3/INPUT.md)
· [Live demo](examples/live/README.md)
· [Questions](https://github.com/lord007tn/routeforge/discussions)

## Quick start

Download the [Linux x86-64 archive](https://github.com/lord007tn/routeforge/releases/download/v0.8.1/routeforge-0.8.1-linux-x86_64.tar.gz)
or [Windows x64 ZIP](https://github.com/lord007tn/routeforge/releases/download/v0.8.1/routeforge-0.8.1-windows-x86_64.zip).
[Verify the checksum](docs/GETTING-STARTED.md#check-a-download), extract it
and open a terminal in the extracted folder. The sample runs offline.

```sh
./routeforge solve quickstart.json plan.json
./routeforge validate-summary quickstart.json plan.json
```

In PowerShell use `./routeforge.exe`. Expect one job, two activities, 4,900 m
and no unassigned jobs. Inspect `plan.json` for arrival times, loads and fuel.
**A valid plan can be partial.** Check `dispatchable` and `unassigned` before
using it. The verifier checks the supplied rules. Search is heuristic and
does not prove optimality or infeasibility.

With rustup and Rust 1.99.0 installed, run
`cargo +1.99.0 install --locked --git https://github.com/lord007tn/routeforge --tag v0.8.1 routeforge`.
The [sample request](engines/routeforge-v3/examples/quickstart.json) and
[getting started guide](docs/GETTING-STARTED.md) show how to run it from source.

## Why RouteForge

* **One model for the rules dispatchers face.** Male/female passenger groups that
  never mix, ride-time limits, incompatible cargo, refrigeration, cargo age,
  refuelling, EU driving and rest rules with rest areas, multi-trip reloads,
  per-vehicle prices, driver handovers, alternative stop locations and live
  state. See the [capability comparison](docs/CAPABILITIES.md).
* **Plans you can dispatch.** The verifier recomputes every leg, wait, load,
  fuel level, driver clock and custody fact. The result lists jobs left
  unassigned so you can decide how to handle them.
* **Live replanning.** Accepted prefixes, onboard custody, completed history,
  vehicles between stops, and new or changed jobs mid-day. A configurable price
  discourages unnecessary changes to vehicle assignments.
* **Measured on classic benchmarks and rich fleets**, with coverage and replay
  reported separately from route cost.

## Results

On [24 classic routing problems](docs/results/2026-12-12-head-to-head/README.md)
with two runs per solver, all four solvers served every stop. RouteForge
had the smallest mean distance gap to the published references. PyVRP was
close and won all four R2 cases. VROOM used the least total time.

| Solver | Mean distance gap | Complete runs | Total adapter time |
|---|---:|---:|---:|
| RouteForge (commit `72a60f1`) | 0.271% | 48/48 | 461.0 s |
| PyVRP | 0.392% | 48/48 | 469.7 s |
| VROOM | 7.253% | 48/48 | 332.7 s |
| OR-Tools | 9.434% | 48/48 | 468.4 s |

One CPU, 5–30 seconds per run by size. The paired interval for the difference
with PyVRP includes zero. These cases measure distance under time windows.
Fleet cost, live revisions and throughput need separate tests.
[Replay all scores offline](docs/results/2026-12-12-head-to-head/README.md#replay-the-results)
or see [search changes and regressions](docs/results/2026-12-12-kernel-search/README.md).

<details>
<summary>Earlier releases and scale tests, including synthetic million-stop fleets</summary>

**Stable replans (0.7.0, 16 November 2026)**: a replan now prices every job it
would move to another vehicle (by default a tenth of the previous plan's mean
cost per job; the price never enters a reported cost). Six event revisions on
a fleet of 100,000 stops, 30 s each, same requests and 16 workers for both
builds:

| Event | Jobs moved to another vehicle, before | 0.7.0 | Cost change |
|---|---:|---:|---:|
| Storm and traffic | 27,374 | 2,290 | +0.5% |
| Road closure | 22,845 | 204 | +0.8% |
| Reopening, redirected stop, new order | 22,841 | 52 | +1.0% |
| Capacity change on a tenth of the trucks | 24,408 | 4,007 | +1.0% |
| Accident: a tenth of the vehicles lost | 24,414 | 8,480 | +0.5% |
| A tenth of the drivers absent | 26,973 | 8,468 | +0.5% |

Every plan serves all 50,000 jobs. On two frozen requests with a real road
matrix a second revision moves 79–412 jobs instead of 367–1,219, within 0.6% of
the cost. The order of stops on a vehicle is not priced and still changes.

**Travel-matrix fleets (0.7.0)**: generated fleets on a directed travel matrix
with shared sites, three seeds, 16 workers, all plans complete:

| Stops / sites | Budget s | Median cost before | Median cost now | Change by seed |
|---|---:|---:|---:|---|
| 25,000 / 3,000 | 20 | 230,604 | 133,280 | −44.6% to −38.4% |
| 50,000 / 4,000 | 30 | 433,391 | 260,132 | −41.5% to −38.5% |
| 100,000 / 5,000 | 40 | 972,417 | 521,543 | −46.6% to −46.3% |

These fleets have slack, which the engine detects before it splits them across
workers. The two real road requests are tight: they keep the earlier search
and their cost and coverage are level with the build before, so no gain is
claimed there.
[Every run, the dropped approaches and limits](docs/results/0.7.0/README.md).

**Search at scale (13 November 2026)**: on the same requests, budgets and 16
workers, the indexed fleet kernel lowers verified plan cost against the build
before it at every size from 10,000 stops up: three seeds each, all 42 plans
complete and accepted by both builds' verifiers.

| Stops | Budget s | Median cost before | Median cost now | Change by seed |
|---:|---:|---:|---:|---|
| 10,000 | 10 | 53,571 | 47,710 | −11.6% to −8.5% |
| 50,000 | 20 | 313,202 | 227,968 | −27.9% to −24.3% |
| 100,000 | 30 | 667,055 | 449,903 | −34.0% to −31.9% |
| 1,000,000 | 180 | 4,536,000 | 4,412,059 | −3.3% to −1.5% |

After a simulated accident and absent drivers at 100,000 stops the replanned
routes miss 0 and 10 required jobs where the earlier build missed 3,889 and
6,977. Fictional planar fleets on a shared host.
[Every run, the event revisions and limits](docs/results/2026-11-13-search/README.md).

**Synthetic construction scale (29 October 2026)**: the three completion profiles
cover every required stop on all three seeds at each ascending rung from 10
through one million, with fresh replay.
The million-scale results use a 16-worker allowance:

| Target | Input jobs / stops / vehicles | Occupied routes | Solve process wall s |
|---|---|---|---|
| One fleet run | 500,000 / 1,000,000 / 62,500 | 31,612–31,646 | 16.279–17.671 |
| Equal fleet/routes | 1,000,000 / 1,000,000 / 1,000,000 | 1,000,000 | 67.521–87.608 |
| One long route | 500,000 / 1,000,000 / 1 | 1 | 17.869–23.890 |

These are cold construction/coverage measurements on fictional planar travel.
The one-route case uses a hypothetical long horizon: service alone takes about
347 days. The separate 12-hour control correctly remains partial. Production
capacity and cost optimality are unmeasured.
[All 120 observations, identities, retained failures and limits](docs/results/2026-10-29-million/README.md).

**Operational scale (0.6.0)**: 51 of 51 three-seed solve/replan outputs cover every
required job and pass fresh replay. A four-stop limit forces **5,000 occupied
vehicles (3,000 cargo trucks and 2,000 minibuses)** for **10,000 pickup/delivery jobs (20,000 stops)**; all three seeds
finish in 29.997–30.091 s on one pinned CPU, using at most 140.7 MiB RSS.
Twenty of 51 external process times exceed their nominal search budgets. These
are synthetic locations and observations, not real-road production capacity.
[Inputs, method, counts and limits](docs/results/0.6.0/README.md).

**Classic VRPTW and PDPTW**: 184 Solomon, Gehring–Homberger and Li–Lim
instances, one core, equal budgets (10 s at 100 customers up to 100 s at 1,000),
every route set rescored by an independent checker
([details](docs/results/0.5.0/classic/summary.md)).

| Mean gap to best-known | RouteForge 0.5.0 | PyVRP | VROOM | OR-Tools |
|---|---|---|---|---|
| VRPTW, 100–200 customers (68) | **0.15%** | 0.18% | 1.78% | 3.90% |
| VRPTW, 400–1,000 customers (24) | 0.81% | **0.66%** | 7.13% | 7.49% |
| PDPTW, 100–200 customers (68) | 0.09% | **0.01%** | 1.10% | 5.08% |
| PDPTW, 400–1,000 customers (24) | **0.05%** | 0.19% | 2.57% | 16.98% |
| All 184 | 0.20% | **0.18%** | 2.33% | 6.51% |
| Instances at the best-known solution | **135** | 124 | 73 | 39 |

Head to head, RouteForge wins 38 instances against PyVRP, a state-of-the-art
specialist, and loses 23 (123 ties); it beats VROOM on 109 (2 losses) and
OR-Tools on 145 (no loss). RouteForge 0.4.0 averaged 0.41%. Single runs; one
bimodal instance (lr202, 4.4% here, 0% on other seeds) accounts for most of the
PDPTW 100–200 gap.

**Rich fleets**: generated fleets with every constraint family. The other solvers
plan with the subset they can express; every plan is then timed under the full
rules ([city](docs/results/0.5.0/rich-city/summary.md),
[regional](docs/results/0.5.0/rich-regional/summary.md)).

| Jobs on executable routes | RouteForge | OR-Tools | VROOM | PyVRP |
|---|---|---|---|---|
| City, 250 jobs | **216** of 216 planned | 110 of 247 | 118 of 249 | 74 of 243 |
| City, 500 | **441** of 441 | 239 of 494 | 204 of 500 | 163 of 479 |
| City, 1,000 | **935** of 935 | 504 of 1,000 | 461 of 996 | 305 of 965 |
| City, 2,000 | **1,907** of 1,907 | no solution | 889 of 1,972 | 670 of 1,906 |
| Regional, 250 | **250** of 250 | 185 of 202 | 204 of 204 | **250** of 250 |
| Regional, 500 | **500** of 500 | 339 of 394 | 409 of 409 | **500** of 500 |
| Regional, 1,000 | **1,000** of 1,000 | 750 of 750 | 783 of 783 | 975 of 985 |

"x of y": jobs on routes that can run with every rule, of the jobs planned. The
city fleets mix cargo, passenger, fuel, driving and traffic rules: even after
dropping each broken route's violating jobs, RouteForge serves 9–28% more jobs
than the best of the others. The regional fleets add multi-trip vans,
per-vehicle prices, EU driving rules and rest areas: RouteForge serves every
job; without reloads OR-Tools and VROOM fill each van once. PyVRP, which plans
reloads and prices, serves as many jobs at 250 and 500; under the declared prices
RouteForge's plans cost 4–10% less, and at 1,000 jobs it serves 25 more.

**Earlier scale (0.5.0)** (live requests with road matrices and the full constraint mix, 20 s on
one core): every job at 5,000 stops, all but two at 10,000, 99.4% at 25,000
([fleet runs](docs/results/0.5.0/fleet-serial.csv), level with 0.4.0). With 16
workers, spatial partitions serve 82% of a 250,000-stop, 68% of a 500,000-stop
and 51% of a 1M-stop synthetic request in 60 s
([scale runs](docs/results/0.5.0/scale-partitions.csv)). These are partial
plans, reported as such.

</details>

## What the engine models

| Area | Constraints |
|---|---|
| Jobs | Pickup, delivery and visit activities; multi-stop jobs with precedence graphs; priorities; required jobs |
| Time | Several windows per stop, service times, shifts, route duration and distance limits, alternative stop locations |
| Capacity | Any number of load dimensions (kg, seats, pallets, ...), per-job load accounting, multi-trip reloads at a depot |
| Passengers | Male, female and unspecified groups; per-vehicle and per-driver eligibility; no simultaneous mixing; ride-time limits |
| Cargo | Incompatible classes, no-mixing vehicles, required equipment, refrigeration ranges, cargo age and onboard-distance limits |
| Drivers | Working calendars, forbidden periods, buffered handovers; EU 561/2006 driving and rest rules (continuous, daily, weekly and fortnight limits, split and reduced breaks and rests, extended days, tachograph state) with rests at declared rest areas |
| Fuel | Tank, reserve, distance/load/idle consumption, refuelling stations with windows and pumping rates |
| Travel | Directed matrices or planar coordinates, time-dependent traffic and weather multipliers, road closures |
| Live state | Completed history, onboard custody, accepted prefixes, odometers, vehicles between stops, new or redirected stops |
| Multi-vehicle | Synchronized cargo transfers between vehicles |
| Cost | Distance, duration, fuel and fixed weights, per vehicle when declared |
| Business | Service-, profit-, time- or cost-first job selection (`integrations/fleet-business`) |

The [operational requirements ledger](docs/OPERATIONAL-CONSTRAINTS.md) maps the
full fleet requirements to executable regression evidence and current limits.
The business integration also supports explicit weighted profit/cost/time/service
tradeoffs. [Provider capture tools](integrations/providers/README.md) acquire
Google Routes traffic snapshots and Open-Meteo weather; Google execution needs
separate billing opt-in. [Operational benchmarks](benchmarks/operations/README.md)
exercise serial input revisions and fleets with thousands of trucks.

Every constraint is active only when the request declares it. The
[constraint contract](research/fleet-coverage-2026-10-21/CONSTRAINT-CONTRACT.md)
gives the exact semantics, the evidence and the open gaps.

## How it works

Two search paths share one model and one verifier
([architecture](docs/ARCHITECTURE.md)):

* the **fleet kernel**: allocation-free route replay with native fuel, places,
  rest rules, rest areas and reloads; string-removal ruin and recreate with
  simulated annealing (SISR) and a granular local search (relocate, swap,
  2-opt*, relocation within routes) after every recreate; ejection repair;
  neighbourhood indexes over planar and matrix travel; and parallel spatial
  partitions from 2,000 jobs;
* the **scheduler path**: an exact beam scheduler per route under path-cover
  construction, insertion repair and ALNS.

The method, measurements and dead ends are written up in
[research](research/README.md), including a
[survey of the state of the art](research/STATE-OF-THE-ART.md).

## Repository

| Path | Contents |
|---|---|
| [`engines/routeforge-v3`](engines/routeforge-v3/README.md) | The engine: library, `routeforge` CLI, tests, examples, input and design contracts |
| [`benchmarks/compare`](benchmarks/compare/README.md) | Classic comparison with PyVRP, OR-Tools and VROOM |
| [`benchmarks/rich`](benchmarks/rich/README.md) | Rich-constraint comparison |
| [`integrations`](integrations/) | Live ingestion of saved provider snapshots (including Google Routes), business policies |
| [`research`](research/README.md) | Mathematics, constraint contract, experiments, survey, history |
| [`docs`](docs/) | Architecture, capabilities, results, licensing |
| [`tools`](tools/) | Scale ladder and fleet benchmark helpers |

## Contributing, licence and citation

Contributions are welcome; read [CONTRIBUTING.md](CONTRIBUTING.md) first. Please
report security issues privately ([SECURITY.md](SECURITY.md)). RouteForge is
released under the [MIT licence](LICENSE); third-party notices are in
[docs/LICENSING.md](docs/LICENSING.md). To cite it, see [CITATION.cff](CITATION.cff).
