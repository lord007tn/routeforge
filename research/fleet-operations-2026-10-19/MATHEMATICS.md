# Operational constraints and search contract

This extends [the fleet research objective](../fleet-business-2026-10-19/GOAL.md).
These are explicit model definitions and engineering choices, not new optimality
theorems or a claim of mathematical novelty. The implementation is a bounded
heuristic; failure to find a feasible route is not proof of infeasibility.

## Driver operations

For driver d, effective availability is the union of declared working intervals
minus the union of forbidden intervals. Each indivisible work operation [s,e]
(driving, service, refuelling, or handover) must fit within one connected effective
interval. Parked waiting may bridge unavailable periods, while continuing elapsed
route time, cargo age and idle fuel consumption.

A handover h has a location, permitted start window, positive buffer b, incoming
driver readiness r and outgoing/incoming drivers. Both drivers must be available
through [s,s+b], with s >= r, and the vehicle must physically reach that location.
Vehicle loads do not change. Driver identities are globally exclusive across
vehicle assignment chains. Driver transport between vehicles and cumulative
statutory driving/rest rules are outside this model; the host supplies readiness.

## FIFO cargo cohorts

A positive pickup creates a quantity cohort k with loading service start a_k.
FIFO partial unloading consumes the oldest remaining quantity first. For each
positive overlap between a loaded cohort and an unloading quantity interval,
unloading completion e must satisfy e-a_k <= T, and accumulated onboard vehicle
distance L_k <= D, whenever the corresponding bound is declared. Loading and
unloading service, waits, refuel and handover detours remain inside these bounds.

At a live observation, carry stores (vehicle, observation time, actual vehicle
odometer, cohort quantity, original loading time, accrued onboard distance).
Advancing the same custody boundary from odometer o to o' adds o'-o to every
remaining cohort's distance. It never substitutes a previous planned distance.
Completed pickup/unload/transfer facts are needed to change quantity or custody.
Session guards preserve factual cohort origins even when initial loading predates
the session and therefore has no completed pickup record.

Independent route replay uses overlapping cumulative quantity intervals, rather
than invoking the scheduler's incremental FIFO tracker. Floating quantities and
times use the engine's declared numerical tolerance; they are not exact rational
arithmetic or certified measurement precision.

## Direct synchronized transfers

Each consignment is a directed chain of atomic pickup/delivery legs. At each
handoff, sender delivery and receiver pickup share one facility, distinct vehicles,
the same positive handling duration and the same service start. Every resource
quantity, cargo class, equipment and temperature contract is conserved. All legs
in a connected component must be served together or explicitly unassigned.

Whole-chain age starts at the first loading service start and ends at final
unloading completion. Onboard distance sums the distances of all custody legs;
receiver loading does not reset either limit. Direct simultaneous handling is
included once in elapsed age. Branching, merging, storage dwell and passenger
transfers require different semantics and are rejected.

The current coordinator proposes shared rendezvous times from independently
scheduled arrivals, fixes those times in derived inner problems, excludes the
sender vehicle from receiving the next leg, and performs at most four attempts
within the configured search budget. Each published candidate is independently
verified against the original coupled problem. A coupled incumbent cannot enter
an exported route-only improvement that lacks global synchronization checks.

## Dynamic obligations and optimization

Observed onboard custody and accepted activity prefixes are immutable. Future
required jobs remain movable between vehicles and can enter temporary ruin and
repair. Candidate ranking preserves required coverage before weighted service and
cost; search cannot publish a cheaper plan by silently losing an obligation.
An impossible recovery may return a physically valid but non-dispatchable partial
plan. Business profitability never overrides hard physical constraints.

Specialized CVRP kernels reject advanced driver, exposure and transfer contracts
unless a safe derived inner world has explicitly compiled the coupling away.
Eligibility lists share identical admission requirements across consignments:
individual lifetime limits affect scheduling, while actual carry owner affects
vehicle admission. This avoids retaining a separate full fleet list per unique
lifetime bound.

For these advanced constraints, initial coverage uses a streaming construction
pass before expensive insertion search. Jobs are ordered by observed/required
status, priority, owner scarcity and time-window urgency. A short balanced
vehicle list is ranked with baseline travel and current tail time. The pass
tries a complete precedence-valid job block at the tail; a simple depot pickup
and delivery may instead join the existing depot pickups with its delivery at
the tail. Accepted activity prefixes stay intact. Every candidate passes the
same complete scheduler; these ranking approximations never certify feasibility.

Unsuccessful appends go to the existing insertion repair. The streaming phase
uses at most half the remaining worker budget, broader construction/repair at
most three quarters, leaving time for improvement. These are bounded engineering
choices, not dominance guarantees. A cheaper leg implementation also consumes an
owned schedule label instead of deep-copying its entire visit prefix twice.
Matched experiments retain the previous construction baseline and all failures.

See the source-specific schema guides in `engines/routeforge-v3/{DRIVERS,
CARGO_EXPOSURE,TRANSFERS}.md`, and [the benchmark protocol](benchmark/protocol.md)
for measured scope. Neither these constraints nor an integration workload establish
dominance over FILO2, HGS, PyVRP, or a general guarantee of feasible discovery.
