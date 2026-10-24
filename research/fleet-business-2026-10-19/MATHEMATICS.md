# Mathematical specification v0.1

Date: 2026-10-19. This is a research specification, not a claim that every equation
below is already implemented. See `requirements.md` and measured validation.

## Routing and occupancy

Let jobs be J, vehicles V, and each job's activities A_j with a precedence DAG.
An activity chooses one allowed place and service-start window. A route is an
ordered sequence of activities and optional refuelling, starting from an observed
vehicle state. Travel is directed and departure-time dependent: tau(u,v,t,w),
distance d(u,v,w), fuel f(u,v,t,load,w), for frozen world revision w.

For consecutive services a,b, with service duration s_a:

    t_b >= t_a + s_a + tau(a,b,t_a+s_a,w)
    t_a belongs to the union of a's service-start windows
    departure(last) <= vehicle shift end

Waiting and closures consume elapsed route time, and may consume idle fuel.
Service time must not disappear when optimizing distance or driving duration.
The current engine supports one continuous shift, not a disjoint driver calendar.

For resource r and route prefix k, track each job separately:

    q[j,r,k] = q[j,r,0] + sum(load_change[j,r,a] for a in prefix k)
    q[j,r,k] >= 0
    sum_j q[j,r,k] <= capacity[v,r,w]

Cargo presence I[j,k] is 1 when any remaining modeled quantity exceeds the
declared numerical tolerance. Conflict graph edge (class_i,class_j) forbids
I[i,k] I[j,k] = 1. A no-mixed vehicle instead permits at most one active class.
This is an occupancy condition, not a ban on sequential use of a vehicle.
Male/female passenger eligibility and simultaneous nonmixing follow the existing
separate passenger policy; freight is not encoded as passenger gender.

Declared cold-chain feasibility requires suitable equipment and a vehicle's
declared maintained temperature interval contained in each active job's allowed
temperature interval. This is conservative equipment admission. It does not prove
physical temperature control, compartment independence, insulation or sensor truth.
Future thermal exposure needs a separate measured state and explicit excursions.

Future cargo clocks must attach to load cohorts, not just a job's final delivery:
onboard time and distance accumulate until that cohort is unloaded. A partially
executed route must carry previous pickup time and distance. Resetting either at a
replan would make the bound false. Current max_ride_time_s covers only its declared
paired pickup/departure to delivery/service-start convention.

## Drivers and multi-vehicle consignments (research target)

Driver k has allowed work intervals W_k, vehicle/equipment qualifications and
rest obligations. Assignment intervals must lie in W_k; a handover has an explicit
place, two available actors, service buffer and continuity of vehicle cargo.
Do not model a driver change by silently giving a vehicle a fresh shift.

Consignment g has child jobs J_g. Current physical jobs remain atomic to one
vehicle; splitting a consignment means explicitly defined child quantities with
sum(child quantities) = promised quantity. A transfer requires sender unloading,
receiver loading, shared place and synchronized time; it is not implied by common
contract IDs. Future shared deadlines/distance-between-vehicles couple routes.

For all-or-nothing projected completion, z_g = product(served_j for j in J_g).
Projected reward is R_g z_g, counted once. For explicitly declared proportional
contracts, reward = floor(R_g * served_pieces / total_pieces), where piece counts
are declared contractual units, not inferred from arbitrary capacity dimensions.
Partial physical execution is not earned cash; actual settlement needs an
idempotent delivery/contract ledger outside this solver.

## Economic policies

Use one explicit currency per request, integer minor-unit rewards and checked
integer rate arithmetic. Keep physical route metres, seconds and litres visible.
Quantize measured totals upward to declared millimetres/milliseconds/millilitres,
then apply integer per-kilometre/hour/litre rates with explicit upward rounding.
Cost includes declared fixed vehicle dispatch charges. Revenue minus declared
cost is projected contribution, not full accounting profit.

Hard obligations must be served before selecting any economic candidate. Among
verified candidates support explicit lexicographic policies:

    service_first: maximize served priority, served count; then contribution
    profit_first:  maximize projected contribution; then service
    time_first:    minimize sum vehicle elapsed route seconds; then contribution
    cost_first:    minimize declared monetary cost; then contribution

Time/cost/profit modes may rationally choose no optional work. Required/onboard/
committed service cannot be dropped. Time means fleet total elapsed route time,
not makespan or customer lateness; alternate policies require explicit definitions.

The first economic implementation uses a bounded portfolio of selected-job sets,
routes each set using the existing Rust engine, remaps to the original problem,
independently replays, and evaluates bundles over the whole resulting fleet.
For a fixed selected set revenue is constant, so route search can minimize cost.
This avoids incorrectly decomposing a bundle reward across independent vehicles.
It is a heuristic over candidate selections, not an exact prize-collecting solver.
Candidate limits and elapsed/deadline status must be emitted.

## Live revisions and uncertainty

At revision w+1 freeze completed activities, actual owner/load/location, carried
clocks, accepted prefix and immutable historical definitions. Reoptimize only the
remaining legal decisions. A changed onboard load, expired road snapshot or
incompatible observed capacity may make dispatch invalid. Report it explicitly;
do not invent a transfer, a completed delivery or a road connection.

Provider missing/error data is UNKNOWN. Only an explicit successful route-not-found
answer can become known unreachable. Traffic-inclusive durations cannot receive
the same congestion multiplier again. Weather effects are declared forecasts or
scenario assumptions, not measured physical guarantees.

Unpredictability has no universal deterministic solution. A later research step
can use a frozen scenario set Omega, expected contribution and a declared tail-risk
penalty, with hard commitments enforced in every scenario. Robustness depends on
scenario coverage and calibration; an expected plan alone is not a safety proof.

## Research claims and experiments

Established foundation: resource-constrained pickup/delivery scheduling, ALNS,
rolling-horizon replanning and graph compatibility. Our candidate portfolio,
observation compiler and proposed composition are engineering choices. No new
theorem, optimality guarantee or state-of-the-art result has been established.

Separate metrics: validity/coverage; declared business contribution; route distance,
elapsed service/travel/wait; response and recovery latency; revision staleness;
CPU, wall time and peak memory. Preserve unsuccessful runs. For million-scale
records measure streaming throughput and bounded memory separately from solving.
