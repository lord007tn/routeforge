# Round5 capacitated centroid assignment

This original experiment changes the initial assignment basin and retains
the release's localized feasible search kernel. It is separate from the
published binary and from the concurrent adaptive-overload experiment.

For demand q_j, location x_j, route center c_r and capacity Q, the assignment
surrogate is sum_j q_j * ||x_j-c_owner(j)||^2. The heuristic alternates atomic
capacity packing and demand-weighted centroid updates, starting from the
current feasible constructor's nonempty route centroids. Demand tiers are
ordered decreasingly; within each tier, the difference between the best and
second-best center cost orders high-regret customers first. Each customer
then takes its nearest center with enough remaining capacity. An unsuccessful
packing is rejected entirely. Jobs are never split. This is a heuristic for
route grouping, not an exact solution or a guarantee of surrogate decrease.

Each complete assignment is sequenced by nearest neighbor using the actual
original rounded distances, then canonically scheduled. Of up to12 centroid
rounds within a shared1.5s constructor slice, the lowest actual complete route
cost seeds the unchanged localized search. The final incumbent must beat or
equal the original complete constructor floor and pass independent replay.
The experiment keeps the existing symmetric Euclidean homogeneous CVRP
guard, restricts to one positive resource, and refuses rich constraints. No
search hint replaces original costs, capacities, clocks or required coverage.

Forty deterministic varied geometries check complete coverage, strict capacity,
physical vehicle identity and exact canonical replay. Additional tests cover
atomic1/2-unit packing, impossible packing, expiration, invalid locations,
unsupported passenger/time constraints and incomplete or duplicate floors.

The screen fixes one executable/configuration on both original Ghent5k/10k
seed42, CPU4,30s nominal/40s external wall and CPU/8GiB. Fresh release and FILO2
controls run on the same CPU and caps. Plans and complete outcomes are retained
under clustered-search and the common benchmark ledger, including all losses.
No confirmation seed is consumed during this development screen.

## Complete negative screen

The immutable executable is
`e51ecdc5a710db657c8506c89cd24f63e6ecf535492a5076ed617d8aa1224d0d`,
with27 Cargo dependency-listed source entries. Four targeted tests, including
expiration during a20k-client assignment and canonical replay on40 geometries,
and focused Clippy with warnings denied pass. Review caught missing scheduler
deadline propagation before freezing; both floor and candidate replay now
receive the shared deadline and check it between physical routes.

| CPU4,seed42,30s allocation | Ghent5k | Ghent10k |
|---|---:|---:|
| Fresh release0.3.3 |135046|245200|
| Fresh FILO2 |134437|243441|
| Fixed clustered12 candidate |135239|244692|

All six outcomes are independently validated and complete, with zero hard
violations. The candidate uses51/101 vehicles. It loses to FILO2 at both sizes;
it improves release only at10k, so no promotion or confirmation is justified.

Its raw centroid seeds cost178560/309029 versus the original constructor's
162089/286927. The local kernel subsequently makes substantial improvements,
but these short observations do not establish a better basin. Twelve centroid
rounds complete at5k; eight are attempted and seven canonically finish at10k
before the shared1.5s slice expires. Retained final search iterations are
109154/118424. The canonical floor remains intact throughout, and all adverse
evidence stays under benchmark-lab/clustered01-rounds12-seed42[-controls].
