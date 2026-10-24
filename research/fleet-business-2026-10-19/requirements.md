# Capability and evidence ledger

Statuses below describe the starting point and the work in this directory. A
scenario record is a proposed requirement, not proof that the engine supports it.
Final measured results belong in `validation.md` after execution.

| Requirement | Existing implementation | Current extension / remaining work |
|---|---|---|
| Multiple windows and alternative pickup/drop places | Canonical activities, precedence, place windows | Preserve independent replay |
| Loading/unloading service time | Place service duration, paid in scheduling and replay | Windows constrain service start; completion must remain within shift |
| Passenger eligibility and nonmixing | Per-vehicle group whitelist; simultaneous onboard groups | Sequential groups permitted after unloading |
| Capacity, fuel, stop/place, distance and route-duration limits | Prefix load checks, refuelling, route limits | Updated observed overload rejects; emergency recovery is separate |
| Cargo class conflicts | New explicit class graph and vehicle nonmixing | Prefix occupancy in scheduler and independent replay; legacy unsupported export rejects |
| Refrigeration | New declared maintained temperature/equipment compatibility | One fixed compartment; measured thermal exposure remains open |
| Cargo time/distance exposure | FIFO quantity cohorts, partial unloading, observed odometers and immutable carried origins | Independent quantity-interval replay; temperature telemetry/excursion models remain open |
| Driver calendars/handovers | Explicit identities, work/forbidden windows, routed buffered swaps and observed history | Drivers exclusive across vehicle chains; driver positioning and cumulative statutory rest remain open |
| Split shipments | Independent child jobs and whole-consignment projected reward | Direct indivisible synchronized custody chains implemented; branching, merging, storage and broader fleet rendezvous promises remain open |
| Profit/time/cost choices | New business wrapper over coverage-first kernel | Bounded candidate selection, replay-derived pricing and fleet-level contract evaluation |
| Live stops, capacity, travel and weather | Canonical revision and observations recompiled and replayed | Recovery transfers and future equipment/capacity schedules remain open |
| Traffic/weather provenance | Source strings and end horizon in core | New saved-snapshot compiler adds capture/validity/coverage/hash checks |
| GPS | Explicit observed oracle node | No automatic map matching, completion inference or load measurement |
| External traffic provider | Caller-supplied travel | Saved Google Routes decoder; live HTTP, credentials, quotas and refresh worker remain open |
| Hundreds to millions | Existing bounded solver and research benchmarks | Streaming event corpus; separately measure generation and rich routing |

## Integration boundaries

`engines/routeforge-v3` owns canonical routing and independent feasibility replay.
`integrations/live-ingest` compiles complete saved observations to its existing
session commands. `integrations/fleet-business` evaluates economic choices through
that engine. Scenario JSONL is a research contract with explicitly labeled planned
features; it is not directly accepted as a canonical routing request.

A SaaS host must persist input revisions and event deduplication durably, apply
compare-and-swap publication, coalesce obsolete updates, and retain the independent
verification receipt. The solver is not a payments ledger or a driver-hours legal
compliance service.
