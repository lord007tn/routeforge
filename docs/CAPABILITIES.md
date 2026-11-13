# Capability comparison

What each solver can express natively, checked against its own documentation in
October 2026. The [classic benchmark](../benchmarks/compare/README.md) measures solution
quality where all four overlap (VRPTW and PDPTW); this table covers the rest.

Legend: **✓** native · **◐** partial, or possible with manual modelling (noted) ·
**✗** not supported.

| Capability | RouteForge | OR-Tools 9.15 | VROOM 1.15 | PyVRP 0.14 (open source) |
|---|---|---|---|---|
| **Structure** | | | | |
| Capacity in any number of dimensions | ✓ | ✓ | ✓ | ✓ |
| Several time windows per stop | ✓ | ✓ (disjoint cumul domains) | ✓ | ◐ (one per client; alternatives via client groups) |
| Pickup and delivery pairs | ✓ | ✓ | ✓ (shipments) | ✓ |
| Jobs with more than two stops and custom precedence | ✓ | ◐ (manual constraints) | ✗ | ✗ |
| Several depots, different start and end | ✓ | ✓ | ✓ | ✓ |
| Alternative locations for one stop | ✓ | ✓ (disjunctions) | ✗ | ✓ (client groups) |
| Per-vehicle capacities, shifts and route limits | ✓ | ✓ | ✓ | ✓ |
| Per-vehicle cost rates | ✓ (fixed, distance, duration, fuel) | ✓ | ✓ | ✓ |
| Skills and vehicle eligibility | ✓ | ✓ | ✓ | ✗ (enterprise edition) |
| Optional work with priorities or prizes | ✓ (lexicographic priority) | ✓ (penalties) | ✓ (priority) | ✓ (prizes) |
| Maximum route duration, distance, stops | ✓ | ✓ | ✓ | ◐ (duration, distance) |
| Reloading during a route (multi-trip) | ✓ (greedy trip split; live vehicles load at their next reload) | ◐ | ✗ | ✓ |
| **Time and travel** | | | | |
| Time-dependent travel (traffic or weather profiles) | ✓ (FIFO speed integration) | ✗ (static transit callbacks) | ✗ (static matrices, speed factor) | ✗ (static matrices, profiles) |
| Road closures in time | ✓ | ✗ | ✗ | ✗ |
| **Drivers** | | | | |
| Working windows and forbidden periods | ✓ | ✓ (vehicle windows, fixed breaks) | ✓ (vehicle window, breaks) | ◐ (shift window) |
| Breaks with flexible placement | ◐ (placed by driving limits; no break windows) | ✓ (break intervals) | ✓ (break windows) | ✗ (enterprise edition) |
| Statutory driving and rest rules (EU 561/2006) | ✓ (continuous, daily, weekly and fortnight driving; split and reduced breaks and rests; extended days; carried tachograph state) | ◐ (maximum time between breaks counts all time, not driving) | ✗ | ✗ (enterprise edition) |
| Rests at declared rest areas on long legs | ✓ | ✗ | ✗ | ✗ |
| Driver handovers between drivers of one vehicle | ✓ | ✗ | ✗ | ✗ |
| **Passengers** | | | | |
| Passenger groups (for example male/female) never mixed onboard | ✓ (per vehicle and per driver) | ◐ (extra dimensions and constraints) | ✗ | ✗ |
| Maximum ride time | ✓ | ✓ (cumul constraints) | ✗ | ✗ |
| **Cargo** | | | | |
| Incompatible goods never onboard together | ✓ | ◐ (manual constraints) | ✗ | ✗ |
| Equipment and refrigeration temperature ranges | ✓ | ◐ (as skills) | ◐ (as skills) | ✗ |
| Cargo age and distance limits (FIFO cohorts) | ✓ | ◐ (per-pair limits only) | ✗ | ✗ |
| **Energy** | | | | |
| Fuel use by distance, load and idling; refuelling stations with windows | ✓ | ◐ (optional station nodes and a fuel dimension) | ✗ | ✗ |
| **Multiple vehicles** | | | | |
| Synchronized cargo transfer between vehicles | ✓ | ✗ | ✗ | ✗ |
| **Live operations** | | | | |
| Locked accepted prefixes, onboard custody, completed history | ✓ | ◐ (route locks) | ◐ (fixed steps) | ◐ (warm start) |
| Replanning vehicles that are between stops | ✓ (virtual travel nodes) | ✗ | ✗ | ✗ |
| Independent verification of every published plan | ✓ (separate replay) | ✗ | ◐ (plan mode reports violations) | ◐ (feasibility from the same model) |
| **Scale** | | | | |
| Parallel decomposition for 4k–1M stops | ✓ (spatial partitions on planar requests from 2,000 jobs; complete synthetic coverage through 1M) | ✗ | ◐ (multi-threaded search) | ✗ |
| **Licence** | MIT | Apache-2.0 | BSD-2-Clause | MIT |

Sources: [OR-Tools routing reference](https://developers.google.com/optimization/routing),
[VROOM API](https://github.com/VROOM-Project/vroom/blob/master/docs/API.md),
[PyVRP documentation](https://pyvrp.org/) (its feature list marks breaks with EU and
US hours-of-service rules, compatibility constraints and fairness as enterprise-only).
RouteForge semantics and limits: [constraint contract](../research/fleet-coverage-2026-10-21/CONSTRAINT-CONTRACT.md).

## What "◐" costs in practice

Manual modelling in a general solver is possible for several rows, but each one is
work the user must get right, and the solver's search does not know the
constraint's structure. RouteForge's verifier checks every row above independently
of the search, so a plan it publishes satisfies all of them, or the solver reports
the work it could not serve.
