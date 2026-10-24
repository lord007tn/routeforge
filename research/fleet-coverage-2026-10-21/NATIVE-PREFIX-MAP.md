# Rich prefix reuse: source map and strict implementation boundary

21 October 2026, source-only explorer investigation. No source edit, native
execution or performance result. This is a possible later experiment, not an
implemented API or a claim that an incremental rich scheduler is already safe.

The existing `schedule.rs` contains reusable rich semantics but no prefix API.
Exposing its private `Label` alone would omit hard resource/order checks:

| Responsibility | Existing symbols |
| --- | --- |
| Vehicle/place/cargo compatibility | `compatible`, `place_compatible` |
| Capacity, passenger groups, cargo occupancy, precedence, duplicate/completed activities, exact activity prefix | `sequence_loads` |
| Time, location, driver phase, fuel, distance, ride departures, FIFO exposure and visit state | private `Label` |
| Objective and physical travel accounting | `score`, `consume`, `idle`, `apply_leg` |
| Retained-label heuristic | `prune` |
| Traffic/weather travel, refueling and buffered handovers | `FuelSearch::travel`, `FuelSearch::expand` |
| Loading-time alternatives | `pickup_service_floors` |
| Initial departure choices | `static_latest_departure`, `start_times` |
| Initialization, customer advance and final return | currently embedded in `schedule` |

Those transitions call `Network::leg`, `DriverContext` availability/work/handover
methods, `cargo_exposure::Tracker` and `cargo::Occupancy::update`. They should
be shared rather than reimplemented by an event-order search. `Occupancy` would
need cloneable prefix semantics; ordinary timing labels alone are insufficient.

A safe first change would extract the existing sequence resource state and
customer transition into private helpers, with unchanged `schedule` as their
first caller. Fixed-order route/visit results and rejections would need native
equivalence checks across existing constraints before adding any new ordering
policy. An opaque frontier could then explore alternate next activities under
one unchanged caller deadline, with final ordinary scheduling and original-world
replay retained as admission. No such extraction has been performed.

Critical boundaries:

1. Fix complete recipient job membership before making a frontier. Adding a
   depot-loaded job changes initial load, prior fuel and exposure. Prefixes from
   different memberships cannot share a feasibility cache.
2. Initial labels depend on the first chosen stop. The static latest-departure
   helper also depends on the complete fixed order and cannot be reused as an
   order-independent suffix bound.
3. Preserve both activity and place locks. Their existing checks occur in
   different parts of the scheduler.
4. `prune` is bounded heuristic ranking, not true dominance. Earlier/cheaper
   arrival need not dominate later pickup with different exposure/ride clocks,
   fuel, driver state, places or departure time. Different visited-event masks
   must not silently share the ordinary beam.
5. Existing coarse initialization/window loops are cooperative. Any new search
   needs its own loop and final-publication clock gates, with unchanged external
   CPU/time qualification.
6. Prefix failure still means no retained schedule, not a mathematical
   infeasibility certificate.

Even a correct prefix API would not certify cross-vehicle whole-job accounting,
required coverage/dispatchability, synchronized transfer endpoints and aggregate
exposure, original observations/odometers/custody, or the separate business
profit/contracts layer. Those remain with `verify::replay_metrics`, transfer
verification, `dynamic::prepare`/`verify_replan`, input driver-identity validation
and business admission. Driver identity exclusivity is currently an input rule;
this proposed API would not add driver positioning or routing.

The current bounded-column experiments continue using the unchanged full native
scheduler. A prefix refactor must not be slipped into those measured source
snapshots or attributed a coverage/speed gain without separate evidence.
