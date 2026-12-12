# RouteForge engine

The `routeforge` crate: library, CLI, tests, examples and the input and design
contracts. The [repository README](../../README.md) is the place to start.

| Document | Contents |
|---|---|
| [INPUT.md](INPUT.md) | JSON problem contract: units, vehicles (costs, reloads), jobs, windows, places, fuel, rest areas, travel, objective, output |
| [PROFILES.md](PROFILES.md) | Problem profiles (VRPTW, MDVRPTW, DARP, ...) and their extra rules |
| [DRIVERS.md](DRIVERS.md) | Driver calendars, handovers, passenger groups, driving and rest rules |
| [CARGO.md](CARGO.md) | Cargo classes, incompatible goods, equipment and temperature ranges |
| [CARGO_EXPOSURE.md](CARGO_EXPOSURE.md) | Cargo age and onboard-distance limits |
| [TRANSFERS.md](TRANSFERS.md) | Synchronized transfers between vehicles |
| [LIVE.md](LIVE.md) | Live state, accepted prefixes and the replanning session |
| [DESIGN.md](DESIGN.md) | Scheduler, search and verification design |
| [INTEGRATION.md](INTEGRATION.md) | Embedding the engine and its CLI |

Build and test (Rust 1.99.0):

```sh
cargo build --release
cargo test --release                      # default: the fleet kernel chosen per request
ROUTEFORGE_KERNEL=0 cargo test --release  # scheduler path alone
ROUTEFORGE_KERNEL=1 cargo test --release  # pure fleet kernel
```

CLI: `routeforge solve`, `improve`, `validate`, `validate-summary`, `replan`,
`validate-replan`, `stream`, `--version`. A feasible partial plan exits successfully: inspect
`unassigned` and `dispatchable` before publishing it.

Environment:

| Variable | Effect |
|---|---|
| `ROUTEFORGE_KERNEL` | Search path. Unset or `auto`: chosen per request. `1`: pure fleet kernel. `hybrid`: path-cover construction, then kernel search. `0`: scheduler path alone. |
| `ROUTEFORGE_DIAGNOSTICS` | When set, search events are written to stderr as JSON lines. |
| `ROUTEFORGE_TRIALS` | Comma-separated kernel steps that have no matched benchmark yet, all off by default (below). |

| Trial | Step |
|---|---|
| `chain` | Local search also moves chains of up to three stops between routes, and one to three stops up to 64 positions within a route. Single deliveries and visits only. |
| `pairs` | Jobs the local search leaves out, such as pickup-and-delivery pairs, relocate or change places as a whole: before and after the annealing and at each new best plan. |
| `regret` | Recreate by regret, chosen against the usual orders by gain per second. |
| `anneal` | Starting temperature from sampled uphill steps; up to three reheats from the best plan after a stall. |
| `routes` | Every 200 iterations, try to close a sparse route or to split a long one onto an unused vehicle. |
| `order` | A replan with a reassignment price also pays a quarter of it per changed successor. |
| `pool` | On several hybrid workers, the last twentieth of the budget combines their routes and repairs missing jobs with other workers' routes. |

Every trial step is kept only after the full replay of the routes it changes,
and the published plan passes the same verification.

Other `ROUTEFORGE_*` variables read by the kernel (`PARTITION_MIN_JOBS`,
`NEAR_INDEX`, `GRANULAR`, `SWAPSTAR`, `WITHIN`, `LS`, `KERNEL_SEARCH`,
`KERNEL_NO_MATCHING`, `KERNEL_AUDIT`) are experiment switches used to produce
the measurements in `docs/results` and `research`; they are not a stable
interface.

The constraint scheduler, travel semantics, canonical model and replay verifier
originate in RouteForge v2 and have been extended since; the earlier engines are not published.
