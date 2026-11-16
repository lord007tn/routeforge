# Operational requirements and acceptance

This is the current contract for the owner's fleet requirements. Support means
declared inputs are enforced by independent replay; it does not mean every
feasible instance is discovered by bounded search. Missing required work makes
a plan nondispatchable. No requirement may be silently removed to improve coverage.

| Requirement | Supported representation | Regression / measurement | Practical boundary |
|---|---|---|---|
| Male/female | Explicit passenger groups, vehicle and driver permissions, simultaneous nonmixing, ride limits | `tests/cargo.rs`, `tests/driver_passengers.rs`; operational generator | Labels are supplied, never inferred from names or identities. Sequential reuse after unloading is allowed. |
| Realtime traffic | Google Routes capture + strict saved response decoder; refreshed full matrix and revised request; timed traffic bands for supplied profiles | `integrations/providers/test_capture.py`, `integrations/live-ingest/tests/google.rs`, dynamic regressions | Google billing/network execution requires opt-in and has not been live validated. One frozen forecast is not a departure-time oracle. Dense ingestion admits at most 1,000 locations. |
| Dynamic weather | One-shot Open-Meteo capture, explicit corridor/policy conversion, time-dependent duration/fuel conditions | Provider tests and existing weather importer tests; one live weather acquisition, whose raw bytes are not published | Forecast-to-speed/closure coefficients are host policy. A point forecast does not cover a route automatically. |
| Road closure/reopening | Directed interval closure events in a revised problem; closures postpone traversal at the origin | `tests/operational_updates.rs`; operational event trace | No road-authority incident feed or street-segment map matching. The solver chooses from supplied locations/edges. |
| New/redirected stops and changed windows | Full revised jobs with stable IDs and observed state | `tests/dynamic.rs`, `tests/session.rs`; operational trace | Completed history and accepted prefixes cannot be rewritten by a new plan. |
| Mixed capacity, pickup/delivery | Per-resource capacity and signed activity loads; atomic jobs with precedence; remaining custody from actual completions | `tests/constraints.rs`, `tests/operational_updates.rs`; operational generator | A job remains on one vehicle unless explicitly represented by child jobs/transfer legs. |
| Pickup/delivery windows | Multiple windows per activity/place, service duration and precedence | `tests/constraints.rs`, `tests/kernel_places.rs`; city/operational cohorts | Windows constrain service start. Shift/route bounds also constrain completion and return. |
| Working time and multiple drivers | Driver working/forbidden windows, driving/break clocks, exclusive assignments and positive-buffer facility handovers | `tests/drivers.rs`, `tests/rest_rules.rs`, `tests/driver_passengers.rs` | Driver transport/readiness is a supplied fact; full legal duty-time compliance, multi-manning and weekly boundary resets are not modeled. Reloads combined with handovers reject explicitly. |
| Several trucks share an order | Explicit atomic child jobs with one fleet contract, once-only all-or-nothing/proportional reward; direct synchronized cargo transfer legs | `integrations/fleet-business/tests/business.rs`, `tests/transfers.rs`, `tests/exposure.rs` | No automatic physical splitting of a single job; arbitrary convoys, branching transfer networks or passenger transfers. |
| Fuel cost / profitability / priorities | Distance/load/idling fuel, reserves/refuelling; per-vehicle routing prices; fleet economics; service/profit/time/cost-first and weighted policy | `tests/kernel_fuel.rs`, `tests/vehicle_costs.rs`, business tests | Projected contribution is not earned/accounted profit. Business selection is a bounded portfolio, not a proof of global optimality. |
| Mixed cargo / changing load | Incompatibility graph, equipment/refrigeration interval, FIFO exposure; load changes after every pickup/drop | `tests/cargo.rs`, `tests/exposure.rs`; operational generator | Separate compartments, cleaning and thermal sensor truth are not modeled. |
| Capacity changes mid-route | Revised vehicle capacity with actual remaining load after partial unloading | `tests/operational_updates.rs` | Shrink below actual onboard load rejects. Future scheduled capacity/equipment changes need a new observed revision; no automatic unloading or equipment swap is invented. |
| Realtime input updates | Versioned replan/session commands, exact observed state, accepted history and commitment checks | `tests/dynamic.rs`, `tests/session.rs`, saved-ingest tests; operational trace | Durable authenticated event storage, CAS publication and refresh orchestration belong to the application host. A replan prices each job it moves to another vehicle (`config.reassignment_cost`, default a tenth of the previous plan's mean cost per job): 0.1–17% of the jobs move per predeparture revision at 100,000 stops instead of 46–55% ([0.7.0](results/0.7.0/README.md)). The price is a preference, not a bound, and the stop order on a vehicle is not priced. |
| Accident / unavailable truck / absent driver | Observed `available:false`, changed driver calendars; future work can move subject to eligibility | Dynamic breakdown regression and `tests/operational_updates.rs`; operational trace | Onboard custody stays with its actual owner; impossible delivery stays diagnostic until a physical recovery is supplied. |
| Millions of synthetic stops and vehicles | Ascending 10-to-1m matrix with explicit jobs, activities, available vehicles and occupied routes; every output freshly replayed | [29 October matrix](results/2026-10-29-million/README.md): three seeds per rung/profile; mixed fleet, 1m occupied routes, one long route and overload controls | Hypothetical long horizon for one vehicle. The 29 October matrix is construction/coverage only; the [13 November ladder](results/2026-11-13-search/README.md) adds search through one million stops and event revisions at 10,000 and 100,000; [0.7.0](results/0.7.0/README.md) adds generated travel-matrix fleets through 100,000 stops. Million-scale live provider acquisition and event replanning are unmeasured. Dense ingestion still admits at most 1,000 locations; synthetic throughput is not real-road production capacity. |

Test paths are relative to `engines/routeforge-v3` unless another prefix is shown.
Checked-in tests are executable evidence sources; current execution receipts and
measured outcomes belong to the dated release results, not to this table.

The expanded [operational benchmark](../benchmarks/operations/README.md) includes
large explicit truck counts and serial incident revisions. The earlier
[rich regional benchmark](../benchmarks/rich/README.md) separately covers
reloads, rest areas and different vehicle prices. Neither generator claims to
exercise every feature simultaneously. The detailed
[constraint contract](../research/fleet-coverage-2026-10-21/CONSTRAINT-CONTRACT.md)
retains custody, history, omissions and remaining research boundaries.
