# Architecture

RouteForge turns one JSON problem (or a live replanning request) into routes that
satisfy every declared constraint, or reports the work it could not serve. The
engine is the `routeforge` crate in [`engines/routeforge-v3`](../engines/routeforge-v3/).

```
request ─▶ validate ─▶ eligibility ─▶ decompose / partition ─▶ construct ─▶ search ─▶ publish ─▶ verify ─▶ result
              │                                                                │            │
           model.rs                                                fleet_kernel.rs    verify.rs
                                                                   solver.rs (ALNS)   (independent replay)
```

## Layers

| Layer | Modules | Role |
|---|---|---|
| Model and validation | `model`, `drivers`, `cargo`, `cargo_exposure`, `transfers` | Typed request with `deny_unknown_fields`; every rule validated before search |
| Travel | `travel` | Directed matrices or planar coordinates; time-dependent multipliers integrated along each leg (FIFO), road closures, fuel per leg |
| Exact route timing | `schedule` | Beam scheduler for one route: windows, waits, driver calendars and handovers, refuelling station choices, rest rules, ride and cargo-age limits |
| Fleet kernel | `fleet_kernel` | Allocation-free route replay (about 1 µs per route; a lean replay for plain routes) with native fuel, places, rest rules, rest areas and multi-trip reloads; construction, string-removal ruin and recreate with simulated annealing, a granular local search after every recreate (relocate, swap, 2-opt*, relocation within routes; SWAP* and chains of two or three stops on the final plan), insertion of several linked jobs at once where the travel matrix has no road between some places, ejection repair |
| Scheduler-path search | `solver`, `coverage_backbone`, `component_rebuild`, `pickup_matching`, `rich_descent`, ... | Path-cover construction, insertion repair and ALNS on top of the exact scheduler |
| Specialised backends | `static_search`, `split_population`, `penalized_population`, `dynamic_memetic`, `road_memetic`, `localized_cvrp`, `route_pool`, `savings`, `exact` | Faster methods for restricted static profiles; each declines any problem with advanced constraints |
| Scale | `decomposition`, `spatial` | Independent components in parallel; spatial partitions with moved borders (requests that search: from 2,000 jobs on planar travel and on a travel matrix whose fleet has slack; otherwise from 60,000); an index over job anchors and route stops (a bucket grid on planar travel; ranked neighbour locations on a travel matrix with more than 300 vehicles) so the kernel finds related jobs and nearby routes without reading the whole fleet |
| Live operations | `dynamic`, `session` | Observed state (positions, custody, accepted prefixes, completed history) compiled into a residual problem; transactional JSONL session |
| Verification | `verify` | Replays every route from the request alone and rejects any violation |

## Two search paths

`ROUTEFORGE_KERNEL` selects the path:

* unset or `auto`: the **fleet kernel**, with path-cover construction up to
  15,000 jobs (`hybrid`) and kernel construction above, when many activities
  have alternative places, or on planar requests of 2,000 jobs or more (`1`,
  pure). On several workers a matrix request of 2,000 to 60,000 jobs is
  probed first: when parallel parts construct a plan for every job (a
  fraction of a second), the fleet has slack and the request runs pure, in
  those parts; otherwise it keeps the choice above. Requests the kernel does not support fall through to the
  scheduler path;
* `0`: the **scheduler path** alone, where every candidate route is timed by the
  beam scheduler. It is the reference for exotic combinations.

The kernel replays routes in its own allocation-free simulator. Routes it cannot
time natively (pending driver handovers; fuel together with rest rules) fall back
to the exact scheduler. Publication re-times every route, and any disagreement is
republished through the exact scheduler.

## The verifier is independent

`verify` and `verify_replan` share no search state. They recompute every leg with
the travel model, every wait and service, loads per dimension and per job, fuel,
driver availability and identity, handovers, passenger groups, cargo conflicts,
equipment and temperatures, cargo age and distance, ride times, transfers,
driving and rest clocks, and accepted prefixes. A plan is published only if the
verifier accepts it.

## Determinism and budgets

Searches are seeded but time-bounded: annealing schedules follow wall-clock
progress, or the share of `max_iterations` used when that is further along, so the same seed can give different results on a loaded machine.
`time_limit_ms` bounds the search; parsing, final timing and verification add a
margin that grows with plan size (see [INPUT.md](../engines/routeforge-v3/INPUT.md)).
The fleet kernel keeps back 40 µs per job for publication, and more when its
first replay of a loaded plan shows a slower or busier host.

## Plan stability

A replan that starts from a previous plan prices every job it would serve on
another vehicle (`config.reassignment_cost`, by default a tenth of that plan's
mean cost per job). The price exists only inside the kernel's search: it is
added to a route's cost for each foreign job on it, follows the request into
parallel parts, and never reaches a published cost or outranks coverage
([LIVE.md](../engines/routeforge-v3/LIVE.md)).
