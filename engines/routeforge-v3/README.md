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

The constraint scheduler, travel semantics, canonical model and replay verifier
originate in RouteForge v2 and have been extended since; the earlier engines are not published.
