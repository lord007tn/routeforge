# Constraint and acceptance contract — 21 October 2026

The current task is complete mixed cold coverage **while retaining every earlier
fleet requirement**. A search improvement cannot silently omit a constraint,
operational fact, business policy or unsupported requirement. This ledger records
the whole contract; it does not assert that every requested capability is already
implemented or measured at scale.
All hard constraints representable in an accepted canonical core request remain
binding throughout search and independent replay. Unsupported requirements stay
explicit gaps; accepting a core request does not prove the wider fleet goal complete.

The governing sources are the [owner's fleet objective](../fleet-business-2026-10-19/GOAL.md),
[capability ledger](../fleet-business-2026-10-19/requirements.md),
[business mathematics](../fleet-business-2026-10-19/MATHEMATICS.md),
[operational mathematics](../fleet-operations-2026-10-19/MATHEMATICS.md) and current
[canonical model](../../engines/routeforge-v3/src/model.rs). Later operational
implementation supersedes the older business notes' statements that driver
calendars, cargo exposure and direct transfers are entirely unimplemented.
Established routing methods and these engineering choices carry no novelty claim.

### 25 October operational extension

The [current operational ledger](../../docs/OPERATIONAL-CONSTRAINTS.md) maps the
owner's full request to supported representations and remaining gaps. Version
0.6.0 adds a weighted business policy, one-shot provider acquisition alongside
the saved-data boundary, onboard partial-delivery/capacity and closure/reopening
regressions, and an operational benchmark with explicit large truck counts and
serial incident revisions. Google acquisition is implemented but no billable
provider execution is claimed; Open-Meteo capture is separate from accuracy or
route-wide coverage. The application still owns durable authenticated input
ordering, freshness, physical recovery and current-revision publication. Future
scheduled capacity changes, arbitrary convoys and transfer networks remain gaps.

### 29 October scale extension

The [ascending matrix](../../docs/results/2026-10-29-million/README.md) records
three seeds at each rung from 10 through one million for a balanced mixed fleet,
equal fleet/occupied-route counts, one hypothetical long route and a 12-hour
overload control. All three positive profiles achieve complete replayed coverage;
overload plans remain explicitly partial and nondispatchable. These are synthetic
cold construction/coverage results. They do not establish million-scale live
updates, real-road ingestion, full statutory duty compliance, global optimality
or completion of the earlier tight transfer/exposure cohort. Earlier incomplete
attempts and the corrected 250k timeout remain retained evidence.

## Invariants for every candidate

1. Hard physical constraints precede coverage, profit and cost. Every emitted
   route and coupled transfer component must pass independent verification.
   A successful process exit is insufficient: inspect required coverage,
   dispatchability, errors and budget status.
2. A canonical job is atomic on one vehicle, with all remaining activities and
   valid precedence. Explicit child jobs and declared transfer chains are the
   supported ways to distribute a consignment across vehicles. Never delete an
   activity, quantity, required job or failed component to manufacture coverage.
3. Preserve actual custody, per-job loads, pickup clocks, odometers, completed
   activities/handovers, current driver, accepted prefixes and historical
   definitions. A previous plan is a hint, not proof that an event occurred.
4. Future work remains free to change owner subject to genuine eligibility and
   coupled constraints. Observed onboard work and accepted prefixes retain their
   actual restrictions. Temporary ruin/defer operations must restore every
   outstanding obligation to assigned or explicit unassigned accounting.
5. Invalid observations reject with diagnostics. Physically valid partial results
   remain explicit and nondispatchable when required work is missing. Failed
   bounded scheduling/search is not an infeasibility certificate.
6. Preserve original request bytes, world, hint, constraints and registered
   budgets across versions. Source/binary identities, input hashes, process
   resources and fresh replay receipts must bind every measured arm.

## Input admission and the omission boundary

The canonical `Problem`, travel variants and nested routing structs use Serde
`deny_unknown_fields`; so do the business `Request`, `Terms`, `Costs`, `Contract`
and `Piece`, live-ingest input wrappers and session commands. The business CLI
deserializes its typed request and `optimize` calls both problem and terms
validation. Unsupported extra fields or enum variants therefore reject at these
typed boundaries rather than being accepted as constraints and silently ignored.
Advanced cargo/driver/exposure/transfer flags also gate reduced kernels; for
example, exact solving and short-route DP decline unsupported advanced problems.
This is a source inspection, not a new execution test or an exhaustive audit of
every adapter.

A concrete remaining gap is that schema admission cannot detect a wider
requirement omitted **before** serialization. Optional fuel, driver, cargo or
business terms absent from a pure core request are not implicitly active. There
is no accepted-input certificate that all natural-language requirements were
translated. A host capability/requirement admission check is needed for that
guarantee. The large mixed fixtures have no fuel field; retaining their unchanged
bytes does not relax an existing fuel constraint, but also does not test fuel
at that scale. Profit-policy tests use the separate business layer, not the pure
core coverage benchmark. Unsupported truck-group/thermal/rest features must be
reported as gaps, never discarded by a translating application.

## Physical and operational requirements

“Implemented” below describes model/scheduler/verifier support. Named regression
files are checked-in evidence sources, not a claim that they were rerun today.
Historical execution scope is stated separately below.

| Requirement | Implemented semantics and invariant | Evidence source; remaining boundary |
|---|---|---|
| Multiple time windows and alternative places | Each activity chooses one permitted place and a service start in its window union. All mandatory activities remain. Windows and places are not interchangeable with optional jobs. | [Constraints regressions](../../engines/routeforge-v3/tests/constraints.rs) and [kernel places](../../engines/routeforge-v3/tests/kernel_places.rs); bounded place/window labels can miss feasible choices. Since 24 Oct the fleet kernel treats the place as a search decision, chosen greedily per insertion ([kernel note](../fleet-kernel-2026-10-24/README.md); measured on generated alternative-place variants of the 10k/25k requests). |
| Multi-trip reloads | Since 0.5.0 a vehicle may return to its reload depot to load the next trip's depot goods (`initial_load`); goods already onboard ride from the start, and a reload never unloads. Trips respect capacity, the trip limit, loading time, fuel, driver and rest rules; a live vehicle that cannot load at its start loads at its next reload. | [Input contract](../../engines/routeforge-v3/INPUT.md#multi-trip-reloads) and [reload regressions](../../engines/routeforge-v3/tests/reloads.rs). The fleet kernel splits trips greedily in visiting order; returns of picked-up goods to the depot, depot opening hours and goods with a cargo class, lifetime or passenger group on later trips are not modelled. Requests with reloads are kernel-only. |
| Multiple pickups/drops and precedence | Pickup/delivery/visit activities have per-resource load changes; per-job loads never go negative and balance at completion. Default precedence puts pickups before drops; an explicit acyclic graph can express alternating collections and partial deliveries. | [Input contract](../../engines/routeforge-v3/INPUT.md), model and constraints regressions. A physical job is not automatically split among trucks. |
| Loading, unloading and visit service | Positive service consumes elapsed time, relevant fuel and driver availability. Windows constrain service start; completion and return must respect shift/route bounds. | Constraints, [driver](../../engines/routeforge-v3/tests/drivers.rs) and [exposure](../../engines/routeforge-v3/tests/exposure.rs) regressions. Do not erase service to shorten a route. |
| Heterogeneous capacity and eligibility | Prefix loads obey every dimension; `seats` is integral. Skills, cargo/equipment capability, job allow/forbid lists and place allowlists constrain owners. Empty explicit allowlists mean no eligible owner. | Model and constraints regressions. Free assignment does not mean ignoring capability restrictions. |
| Starts, ends and route limits | Explicit start/end and finite vehicle shift; customer-stop, distinct-customer-place, route-distance and elapsed-duration limits include applicable historical consumption and the return leg. | Constraints and [dynamic regressions](../../engines/routeforge-v3/tests/dynamic.rs). Vehicle shifts are not cumulative statutory driver-hours rules. |
| Fuel and refuelling | Tank/initial/reserve limits; distance-, load- and idle-based consumption; eligible stations with setup, rate and windows. Refuel travel, service and waiting remain part of route feasibility. | Constraints, drivers and [kernel fuel](../../engines/routeforge-v3/tests/kernel_fuel.rs) regressions. This is a declared consumption model. The 5k/10k mixed cases omit fuel; the 25k–100k ladder requests put fuel on one vehicle in six with a single depot station, measured with the fleet kernel's native refuelling on 24 Oct ([kernel note](../fleet-kernel-2026-10-24/README.md)). Multi-station networks are tested only at small scale; the kernel makes one station stop per leg and leaves longer station paths to the exact scheduler. |
| Traffic, weather and closures | Directed distances/durations, interval/arc condition multipliers and explicit closures affect scheduling and fuel. Unknown travel must not become zero or assumed unreachable. Matrix diagonals must be reachable zero. | Constraints and [saved-ingest tests](../../integrations/live-ingest/tests/ingestion.rs). One supplied matrix does not model separate vehicle-class road networks. Synthetic conditions do not establish real traffic/weather accuracy or uncertainty robustness. |
| Passenger sex/group eligibility | Explicit male, female and unspecified groups; per-vehicle allowed groups. Positive unlabelled seat loads become unspecified. Nonmixed vehicles forbid simultaneous distinct onboard groups; sequential reuse after unloading is allowed. Since 24 Oct a driver may declare `allowed_passenger_groups`: a passenger is onboard only while a permitting driver is in control, including across handovers and in observed live state. | Constraints, [cargo](../../engines/routeforge-v3/tests/cargo.rs) and [driver passenger](../../engines/routeforge-v3/tests/driver_passengers.rs) regressions. Group labels are supplied business data, not inferred identities. |
| Mixed and incompatible cargo | Active positive cargo occupancy obeys a symmetric class-conflict graph and vehicle `no_mixed_classes`; compatible mixtures remain legal. Cargo policy is separate from passenger nonmixing. | Cargo regressions and independent prefix replay. Cleaning-state transitions after unloading are not modeled. |
| Refrigeration and equipment | Required equipment plus one declared maintained compartment temperature interval contained in each job's acceptable interval. | Cargo regressions. Selectable setpoints, independent compartments, sensor truth, refrigeration failure and temperature excursions remain open. |
| Cargo time and distance | FIFO quantity cohorts survive partial unloading. Age runs from loading service start through unloading completion; onboard distance includes detours. Loading/unloading, waiting, refuel and handovers consume lifetime. | [Exposure contract](../../engines/routeforge-v3/CARGO_EXPOSURE.md) and exposure regressions. Carry requires original cohort clocks/quantities and actual odometer evidence; no reset on replan or receiver pickup. |
| Passenger ride time | Paired pickup departure to delivery service start, including onboard waits. This deliberately differs from cargo loading-start/unloading-finish age. | Input contract and exposure/constraints regressions. Do not apply this paired field as a general multi-pickup cargo lifetime. |
| Driver availability and forbidden hours | Explicit exclusive identities and ordered vehicle assignments. Driving, service, refuelling and handover work fit a connected allowed interval after subtracting forbidden intervals. Parked waits may bridge gaps while age/duration/idle fuel continue. | [Driver contract](../../engines/routeforge-v3/DRIVERS.md) and drivers regressions. Driver qualifications/licensing, separate driver routing and shared-driver reassignment across chains remain open; statutory driving and rest rules are the next row. |
| Statutory driving and rest rules | Since 24 Oct (0.4.0) per-driver or per-vehicle `rest` rules count driving time only: continuous driving resets after a break, daily driving after a daily rest. Since 0.5.0 also split breaks and split daily rests (first part then second), reduced daily rests and extended driving days while allowances are left, and weekly and fortnight caps, all with carried tachograph state. Window waits may count as breaks. A leg too long for any pause at its start may be split at a declared rest area (fleet kernel). Every clock is replayed by the verifier. | [Driver contract](../../engines/routeforge-v3/DRIVERS.md#driving-and-rest-rules) and [rest-rule regressions](../../engines/routeforge-v3/tests/rest_rules.rs). Pauses are placed greedily (as late as possible), not by exhaustive break scheduling; weekly caps are hard within a plan (no weekly rest, no week boundary); duty-time limits and multi-manning are not modelled. |
| Buffered driver handover | Vehicle reaches the declared facility; both drivers are available throughout the positive buffer and the replacement is ready. Load and route clock remain continuous. Completed swaps require observed prefix records. | Driver regressions. Readiness is supplied by the host; the engine does not transport or locate the replacement driver. Unused future handover opportunities need not occur after a route finishes. |
| Multi-truck consignments and synchronization | Explicit child jobs can share a fleet-level contract. Direct indivisible cargo chains require conserved quantities/class/equipment/temperature, distinct vehicles, one facility and equal endpoint service start/handling duration. Connected components are served together or explicit unassigned. | [Transfer contract](../../engines/routeforge-v3/TRANSFERS.md) and [transfer regressions](../../engines/routeforge-v3/tests/transfers.rs). Arbitrary truck-group/convoy synchronization, branching, merging, storage, alternative hubs and passenger transfers are unsupported; a common contract ID does not imply synchronization. |
| Whole-chain exposure and custody | Transfer handling does not reset original cargo age or accumulated onboard distance. Both endpoint completion facts are required for a live custody change; one-sided inferred transfers reject. | Transfer and exposure regressions. The bounded rendezvous coordinator is not exhaustive feasible discovery. |
| Real-time stops, availability and capacity changes | A full revised problem plus explicit observed state can add/redirect future work, mark availability and change current capacity/equipment/travel. Preserve consumed limits and accepted facts. Unsafe overload or incompatible onboard equipment rejects or leaves required work nondispatchable. | [Live-state contract](../../engines/routeforge-v3/LIVE.md), dynamic and [session tests](../../engines/routeforge-v3/tests/session.rs). Future scheduled capacity/equipment changes and automatic emergency recovery transfers remain open. |
| Live GPS and factual evidence | A position must already be a supplied oracle node. Replan carries actual location, availability time, fuel, odometer, driver, load and completed history; GPS alone proves none of the latter facts. | [Saved ingestion](../../integrations/live-ingest/README.md). Automatic map matching, completion/load inference and authenticated device acquisition remain host/integration work. |
| Provider freshness and provenance | Saved ingestion binds registry, revision, clock, source bytes and capacity/state hashes; rejects stale/incomplete/unknown matrices and double traffic overlays. Only explicit successful route-not-found means unreachable. | Ingestion and [Google decoder tests](../../integrations/live-ingest/tests/google.rs). Decoder accepts saved responses only; no HTTP, credentials, refresh scheduler or provider acceptance is established. Dense ingestion is capped at 1,000 locations, below this road fixture's 1,001-node canonical matrix. |

## Objectives and business invariants

The core ranks fewer missing protected/required jobs first, then lower unassigned
priority, fewer unassigned jobs, and lower route cost. Route cost exposes declared
distance, duration, fuel and vehicle weights, per vehicle when it declares
`costs` (since 0.5.0); raw metres/seconds/litres remain separate. An economic policy never authorizes a hard violation or loss of required
work.

The separate [business layer](../../integrations/fleet-business/README.md) offers
bounded candidate selection with these explicit policies:

| Policy | Preference after hard obligations | Limit |
|---|---|---|
| Service first | Served priority, then count, then projected contribution and shorter fleet duration. | Required/committed/onboard work is protected in every selection. |
| Profit first | Projected contribution, then service and duration. | May omit optional work; cannot relax original `allow_partial: false`. |
| Time first | Sum of elapsed vehicle route seconds, then contribution and service. | Includes service/waiting; this is not makespan or lateness minimization. |
| Cost first | Declared monetary operating cost, then contribution and service. | Optional empty dispatch can be rational; no global economic optimum is proved. |

Contract rewards are evaluated once over the whole fleet, including multiple
trucks: all-or-nothing complete bundles or explicitly proportional integer piece
units. Economic units never override physical quantities. Use one explicit
currency, checked integer minor units, stated upward cost quantization/rounding,
and independently replayed physical metrics for pricing. Projected contribution
is reward minus declared future cost, not earned/accounted profit. No repeated
reward, invoice, payment or settlement may be inferred from replanning. Physical
child-quantity consistency and cross-revision remaining rewards require explicit
contract/history management. [Business regressions](../../integrations/fleet-business/tests/business.rs)
cover two-truck reward-once, incomplete bundles, policies, overflow and replayed
pricing. The mixed cold benchmark does not exercise this economic portfolio.

## Matched-resource and evidence acceptance

- Keep the same exact frozen mixed requests, original warm hints and cold
  `previous_solution: null`. Preserve real onboard/prefix restrictions and free
  future eligible assignments. Do not import a witness or warm route into cold
  search. Independently obtained witnesses may establish input feasibility only.
- Use configured **20,000ms**, **one worker**, **Linux CPU4**, serial arms and no
  concurrent native optimizer/build/test or heavy workload. The configured search
  allocation is not a hard backend completion deadline. The full qualification
  limit is **30,000ms measured inclusive pipeline wall time**, with external
  wall/CPU/peak-RSS and cleanup receipts under the
  [existing protocol](../fleet-quality-2026-10-19/benchmark/protocol.md).
- Full mixed cold acceptance means all residual required jobs and activities:
  2,428 jobs/5,000 activities and 4,853 jobs/10,000 activities on the frozen large
  cases, with no unassigned required work, dispatchability and fresh native
  `verify_replan` replay. Retain the 200-case and original-road regression cohort.
  Verify the original coupled world, not merely a relaxed inner transfer problem.
- Freeze full source maps and executable SHA256s, match the non-optimizing
  compile-source `identity` and its receipt, bind exact input bytes/world/config,
  alternate version order and preserve every failed/partial/timeout/missing-metric
  arm. Missing physical metrics are unknown, not zero. Distance gains require
  both matched arms complete and within budget; partial shorter routes cannot win.
- No 21 October test or optimizer result is asserted by this document. The
  [historical 10b report](../fleet-quality-2026-10-19/RESULTS-2026-10-20.md) records
  scoped 516 Rust executions/56 current targets with 18 historical adapters
  excluded; the unrestricted historical-adapter compilation failure remains
  explicit. New source needs its own validation and identity.

## What the existing benchmark actually exercises

| Evidence | Established scope | What must remain unclaimed |
|---|---|---|
| Mixed 200 cold/warm saved outputs | 94 required jobs, 18 vehicles; fuel/refuelling plus rich cargo/passenger, windows, service, driver observations, live changes and a direct transfer. | Large-fleet fuel search or live provider/device truth. |
| Large mixed 10b warm outputs | 150/300 vehicles; full 2,428/4,853-job coverage. Actual 10k warm inventory includes 148 four-activity jobs, 2,338 exposure-limited cargo jobs, 2,515 passenger jobs and both transfer endpoints. | Fuel is omitted; business profit selection, arbitrary group synchronization and all possible temporal choices are not measured. |
| Large mixed 10b cold outputs | Partial 1,755/2,428 and 3,568/4,853. Actual saved inventories describe only emitted work; the 10k cold transfer chain is missing. | Full coverage, full feature exercise or a qualifying distance win. |
| Independent exact residual proofs | Both large actual residual inputs have successful native scheduled/replayed witnesses. Original full-world witnesses provide a separate original feature inventory. | Cold solver success, proof-order infeasibility after an earlier failure, or permission to feed the proof to cold search. |
| Business/saved-ingest regressions and earlier scale cases | Small policy/provider-boundary tests and separately scoped historical fixed-owner/corpus measurements. | A million rich optimized jobs, production ingestion throughput or free-assignment profit quality at large scale. |

Evidence: actual output inventory (`../../results/fleet-quality-2026-10-19/published/actual-features10b.json`),
[scenario scope](../fleet-quality-2026-10-19/SCENARIO-COVERAGE.md) and
[retained failure ledger](../fleet-quality-2026-10-19/EXPERIMENT-LEDGER.md).
Distances use the real published symmetrized Loggi matrix over 1,001 nodes;
orders, durations, weather, traffic and observations are synthetic. Larger cases
repeat activities at those nodes. No SOTA, cross-solver, 10k-unique-node,
production-readiness or legal driver-compliance claim follows.

## Remaining work stays visible

The immediate blocker is bounded cold search failing to discover full coverage
on inputs already proven feasible; it cannot be resolved by weakening this
contract. Broader unmet requirements still need explicit implementation and
validation: sparse/cached live travel beyond the dense ceiling; live provider and
GPS acquisition/map matching; thermal telemetry, compartments and cleaning state;
driver qualification/relocation and duty-time policies; richer synchronized truck groups and
transfer networks; future equipment/capacity schedules and physical recovery;
durable authenticated event/revision publication and contract settlement.

The SaaS host must supply durable event deduplication, compare-and-swap revision
publication, source authentication, trusted clocks, cancellation/coalescing,
tenant isolation, quotas and retained verification receipts. Session memory and
content hashes alone are not durable storage, authentication or settlement.
Each future change must state which ledger rows it affects, which were tested
and which remain unsupported; no requirement disappears because a fixture omits it.
