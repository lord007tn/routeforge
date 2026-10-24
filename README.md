# RouteForge

**Vehicle routing for fleets with real-world rules.** RouteForge is a Rust engine
for rich vehicle routing and live replanning: pickups and deliveries with several
time windows, passengers and cargo with their own rules, drivers with working
hours and EU driving and rest rules, fuel and refuelling, multi-trip reloads,
per-vehicle prices, time-dependent traffic, and synchronized transfers between
vehicles, all in one model. Every plan it
publishes is replayed by an independent verifier that does not trust the search.

## Why RouteForge

* **One model for the rules dispatchers face.** Male/female passenger groups that
  never mix, ride-time limits, incompatible cargo, refrigeration, cargo age,
  refuelling, EU driving and rest rules with rest areas, multi-trip reloads,
  per-vehicle prices, driver handovers, alternative stop locations and live
  state. See the [capability comparison](docs/CAPABILITIES.md).
* **Plans you can dispatch.** The verifier recomputes every leg, wait, load,
  fuel level, driver clock and custody fact. A plan that breaks a rule is never
  returned; work that cannot be served is reported as unassigned.
* **Live replanning.** Accepted prefixes, onboard custody, completed history,
  vehicles between stops, and new or changed jobs mid-day.
* **Competitive on the academic benchmarks**, and ahead where the rules get real.

## Results

**Classic VRPTW and PDPTW**: 184 Solomon, Gehring–Homberger and Li–Lim
instances, one core, equal budgets (10 s at 100 customers up to 100 s at 1,000),
every route set rescored by an independent checker
([details](docs/results/2026-10-24/classic/summary.md)).

| Mean gap to best-known | RouteForge | PyVRP | VROOM | OR-Tools |
|---|---|---|---|---|
| VRPTW, 100–200 customers (68) | 0.29% | **0.18%** | 1.78% | 3.90% |
| VRPTW, 400–1,000 customers (24) | 2.06% | **0.66%** | 7.13% | 7.49% |
| PDPTW, 100–200 customers (68) | 0.05% | **0.01%** | 1.10% | 5.08% |
| PDPTW, 400–1,000 customers (24) | **0.08%** | 0.19% | 2.57% | 16.98% |
| All 184 | 0.41% | **0.18%** | 2.33% | 6.51% |

Head to head, RouteForge beats OR-Tools on 144 instances (1 loss) and VROOM on
106 (6 losses). PyVRP, a state-of-the-art specialist, leads on time-window
instances; RouteForge leads on large pickup-and-delivery instances.

**Rich fleets**: generated city fleets with every constraint family. The other
solvers plan with the subset they can express; every plan is then checked under
the full rules ([details](docs/results/2026-10-24/rich/summary.md)).

| Jobs | RouteForge | OR-Tools | VROOM | PyVRP |
|---|---|---|---|---|
| 250 | **217** of 217 executable | 110 of 247 | 118 of 249 | 74 of 243 |
| 500 | **433** of 433 | 239 of 494 | 204 of 500 | 163 of 479 |
| 1,000 | **924** of 924 | 504 of 1,000 | 461 of 996 | 305 of 965 |
| 2,000 | **1,869** of 1,869 | no solution | 889 of 1,972 | 670 of 1,906 |

"x of y": jobs on routes that can run with every rule, of the jobs planned. Even
after dropping each broken route's violating jobs, RouteForge serves 13–25% more
jobs than the best of the others.

**Scale** (live requests with road matrices and the full constraint mix, 20 s on
one core): every job at 5,000 stops, all but one or two at 10,000, 99.3% at 25,000
([results](docs/results/2026-10-24/)). With 16 workers, spatial partitions
reached 77% of a 250,000-stop and 47.5% of a 1M-stop synthetic request in 60 s
(measured before the string-removal kernel). These are partial plans, reported
as such.

## Quick start

Rust 1.99.0 on Linux or WSL (other platforms are not yet validated).

```sh
cd engines/routeforge-v3
cargo build --release
./target/release/routeforge solve examples/quickstart.json /tmp/plan.json
./target/release/routeforge validate examples/quickstart.json /tmp/plan.json

# Driving and rest rules on a long-haul loop
./target/release/routeforge solve examples/rest-rules.json /tmp/rest.json

# The fleet kernel (recommended for fleets): ROUTEFORGE_KERNEL=auto
ROUTEFORGE_KERNEL=auto ./target/release/routeforge solve problem.json plan.json

# Live replanning from observed state
ROUTEFORGE_KERNEL=auto ./target/release/routeforge replan request.json result.json
./target/release/routeforge validate-replan request.json result.json
```

A successful exit can carry a valid **partial** plan: check `unassigned` and
`dispatchable` before dispatching. The JSON contract is in
[INPUT.md](engines/routeforge-v3/INPUT.md); live replanning in
[LIVE.md](engines/routeforge-v3/LIVE.md).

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

Every constraint is active only when the request declares it. The
[constraint contract](research/fleet-coverage-2026-10-21/CONSTRAINT-CONTRACT.md)
gives the exact semantics, the evidence and the open gaps.

## How it works

Two search paths share one model and one verifier
([architecture](docs/ARCHITECTURE.md)):

* the **fleet kernel**: allocation-free route replay with native fuel, places,
  rest rules, rest areas and reloads; string-removal ruin and recreate with
  simulated annealing (SISR) and a granular local search (relocate, swap,
  2-opt*, relocation within routes) after every recreate; ejection repair; and
  parallel spatial partitions for very large fleets;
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
