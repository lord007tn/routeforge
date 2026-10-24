# Cargo lifetime limits

`Job.cargo_exposure` names one load resource (for example `kg`) and at least
one hard limit: `max_duration_s` or `max_distance_m`. Each positive pickup
starts a FIFO quantity cohort. Delivery removes the oldest quantity first;
partial delivery leaves the remaining cohort's original clock intact.

The clock begins at **pickup service start** and ends at **delivery service
completion**, including loading, unloading, waiting, traffic, refuelling and
driver handovers. This differs deliberately from passenger ride time, whose
existing convention is pickup departure to delivery service start. Distance
is cumulative traveled vehicle distance while the quantity remains onboard;
it includes detours and excludes distance traveled before loading or after
unloading. All quantities use the named resource's units, time uses seconds,
and distance uses metres. Alternative place/service choices remain explicit.

Normal initial depot cargo loads at the route's actual departure. Already
onboard cargo requires `carry`, with `observed_at_s`, `vehicle_id`, the actual
`vehicle_distance_m` odometer boundary, and ordered `cohorts`. Each cohort
contains `quantity`, original `loaded_at_s`, and already accrued `distance_m`.
The cohort quantity sum must match that job's initial load in the resource;
the vehicle must start at the declared observation boundary. This evidence
does not claim GPS can authenticate a cargo loading event.

For live replanning, bounded-cargo `CompletedActivity` records require observed
`distance_consumed_m`. It must be nondecreasing per vehicle and no greater
than the current observed odometer. The compiler reconstructs pickups and
FIFO partial deliveries from the original definitions and completed history,
then advances carried distance to the current factual boundary. Planned
distances in the previous solution are never substituted for observations.
Session history freezes completion odometers and completed cargo semantics.
The completion record supplies departure time; historical loading service start
is reconstructed by subtracting the declared service duration at the selected
place. That duration must reflect the actual completed operation before its
fact is accepted. GPS alone does not measure loading duration or cargo custody.
It also retains initial onboard cohort origins when no loading activity is in
the completed history. A later source snapshot may advance the carry boundary
only while preserving loading clocks, quantities and the origin represented by
`distance_m - vehicle_distance_m`. New accepted onboard boundaries advance
distance from the actual odometer delta; changed quantities require explicit
pickup, unloading or declared transfer facts. A replacement snapshot cannot
make existing cargo younger, reduce carried distance or remove its obligation.
Stateless calls alone cannot prove that a caller has preserved earlier facts;
use the session or an equivalent durable owner for that guarantee.

The scheduler carries incremental FIFO state. Independent emitted-plan replay
matches loading/unloading quantity intervals and checks every overlapping
cohort at unloading completion, without calling the scheduler tracker.
Cross-vehicle transfer chains additionally require the transfer module's
whole-chain origin and accumulated-distance replay; a local receiver pickup
must not reset the original cargo lifetime. Refrigeration capability admission
remains separate from exposure limits; temperature excursions need measured
telemetry and their own explicit policy.

These are hard feasibility bounds, not a shelf-life prediction or a proof that
all accepted input can be served. Expired onboard obligations remain required
and can produce a nondispatchable partial result; invalid/missing factual
history is rejected with a diagnostic.
