# Direct synchronized cargo transfers

`Problem.transfers` links explicitly modeled atomic cargo legs. Each link names a
stable physical `cargo_id`, a sender's final delivery and a receiver's first
pickup, one facility location, and `handling_s`. Both vehicles perform that whole
handling interval at the same service start and departure. The two vehicle IDs
must differ. This is a direct custody handoff; warehouse storage is a different
model.

Original legs contain exactly one pickup and one delivery, with zero initial
load and unchanged resource quantities. The receiver pickup exactly equals the
sender unload in every resource. Cargo class, resource, temperature bounds and
equipment requirements must match. Chains are supported; branching, merging,
cycles, alternative transfer facilities, mixed initial-plus-pickup legs and
passenger transfers are rejected. An observed onboard sender may have only its
remaining final delivery. A declared transfer never creates vehicle capacity or
relaxes the cargo compatibility policy.

```json
{"id":"hub-handoff-17","cargo_id":"order-17",
 "from_job_id":"farm-hub","from_activity_id":"drop",
 "to_job_id":"hub-shop","to_activity_id":"pickup",
 "location":2,"handling_s":120}
```

Both endpoint activities have one place at location 2 and `service_s:120`.
Their ordinary time windows may differ; the coordinator chooses a shared time
inside their intersection. Independent replay checks both endpoint intervals,
physical cargo quantities, vehicle separation, complete component coverage and
the original rich routing constraints.

The public `solve`/`solve_seeded` paths run a bounded coordinator around the
existing rich solver. It obtains independently scheduled arrival estimates,
fixes candidate rendezvous times in derived inner problems, excludes the current
sender from receiver eligibility and reschedules both legs. It makes at most four
attempts within the search budget. A component without a valid complete handoff
is returned wholly unassigned; required jobs keep such a result undispatchable.
An unassigned component is a search result, never an infeasibility proof. Search,
full input/output validation and serialization must all be measured when setting
an external latency deadline.

If cargo has lifetime limits, all linked legs declare the same exposure resource
and limits. Independent chain replay keeps the original loading service start
and sums distance traveled onboard every successive vehicle, including refuel
and driver-handover detours. Transfer handling time remains inside the original
lifetime. A receiving pickup does not reset the clock or distance. The local
scheduler enforces each leg's necessary bounds; the coordinator publishes a
candidate only after the stronger complete-chain checks pass. This is a bounded
heuristic and does not prove that a rejected chain cannot be routed differently.

Live replanning requires both endpoint completions as physical observations at
the declared facility, on distinct vehicles and with equal departure times.
One-sided or inferred handoffs are rejected. For exposure-limited cargo, observed
odometer values are required at the pickup, sender unload and receiver pickup.
The residual compiler removes a completed link only after these checks and
carries the original loading time and accumulated distance into the actual
receiver's onboard state. It also checks completed downstream deliveries after
the cargo has left all vehicles. A pending link cannot lose only one leg through
cancellation. Session completed-definition hashes include the relevant transfer
relations, so an accepted custody history cannot silently be rewritten.

`tests/transfers.rs` covers coordinated free assignments, conservation, facility
and timing errors, cycles, same-vehicle and receive-only attempts, full-chain
exposure, explicit partial output, pending live handoffs and completed custody
carry. These fixtures use synthetic travel; actual road-network and scale
evidence is recorded separately by the benchmark harness.
