# FILO2 versus the current Quiet-based cross-route candidate

Source map refreshed2026-10-18 against the local FILO2 checkout at
`17b8f844b4779832d673b59d6ba28aedee1cba52`. The
[upstream repository](https://github.com/acco93/filo2) and the preserved native
benchmark are separate from our Rust implementation. The longer
[algorithm map](algorithm-map-followup.md) includes descriptor experiments;
its descriptor-cache comparison must not be mistaken for today's stronger
Quiet15/cross-route foundation. SWAP*, annealing, reverse blocks, cycles and
compound exchanges are already present in our source.

The checkout and a fresh `git ls-remote origin HEAD` still agree on that
revision. The source/math refresh (`../../../results/competition-round5/filo2-source-math-refresh-01/summary.json`)
binds24 reviewed files unchanged and reruns the existing nine finite integer
conflict-domain tests and seven complete-schedule Python policy regressions;
all16 pass. This verifies those bounded checks, not production integration of
the integer algebra or large-fleet rich routing.

## FILO2 execution map

```mermaid
flowchart TD
    A[Limited Clarke Wright construction] --> B[Sparse endpoint move generators]
    B --> C[Route and neighbor ruin plus repair]
    C --> D[Shuffled ordinary operator tier]
    D --> E[Ejection chain tier]
    E -->|Later tier improves| D
    E -->|Tier closure| F[Adapt local activation and destruction]
    F --> G[Annealed basin acceptance]
    G --> C
```

The diagram's loop is heuristic search, not an optimality certificate.
Each ordinary operator call resets its improving heap, updates affected
entries after edits and restarts that heap scan. It does not maintain one
globally valid heap of every feasible move throughout the whole run.

Three implementation details matter when transferring this design:

- SVC is a bounded LRU of recently accessed/changed vertices, default50. It is
  not the full set of changes or a complete dependency graph. Later operators
  see its evolved contents. See Solution.hpp:731 (`../../../third_party/filo2/solution/Solution.hpp#L731`)
  and LRUCache.hpp:28 (`../../../third_party/filo2/base/LRUCache.hpp#L28`).
- Rough-best scans the heap's storage with `spy(index++)`; it leaves a
  currently infeasible improving descriptor in place and restarts at index0
  after acceptance. A capacity-changing edit can make it useful later. This
  is neither sorted enumeration of all feasible moves nor a permanently
  cached feasibility verdict. See AbstractOperator.hpp:81 (`../../../third_party/filo2/localsearch/AbstractOperator.hpp#L81`).
- Short splices update local arc costs and loads; cumulative loads are rebuilt
  lazily when queried, and action journals support undo. See
  Solution.hpp:352 (`../../../third_party/filo2/solution/Solution.hpp#L352`),
  cumulative loads:572 (`../../../third_party/filo2/solution/Solution.hpp#L572`)
  and journals:793 (`../../../third_party/filo2/solution/Solution.hpp#L793`).

These are source-confirmed work and traversal differences. None establishes
its own causal share of the observed cost gap. The shaking statistic
`cost/(customers+2*routes)` is a heuristic scale, not the literal average of
the `customers+routes` traversed arcs.

| Mechanism | FILO2 source | Our cross-route source and remaining difference |
| --- | --- | --- |
|Candidate activation|MoveGenerators.hpp:265 (`../../../third_party/filo2/movegen/MoveGenerators.hpp#L265`), main.cpp:344 (`../../../third_party/filo2/main.cpp#L344`): retained per-vertex activation fractions; stagnation doubles them, best improvement resets touched vertices; either endpoint can activate an edge.|activate (`../../../engines/routeforge-v3/src/cross_route_cvrp.rs#L234`), local (`../../../engines/routeforge-v3/src/cross_route_cvrp.rs#L2112`): bounded256 active customers and configured width, globally widened to48 under stagnation. No same per-vertex adaptive policy.|
|Ordinary neighborhood and closure|main.cpp:127 (`../../../third_party/filo2/main.cpp#L127`), LocalSearch.hpp:163 (`../../../third_party/filo2/localsearch/LocalSearch.hpp#L163`):22 ordinary variants including3-for3; later-tier improvement restarts ordinary education.|improve_vertex (`../../../engines/routeforge-v3/src/cross_route_cvrp.rs#L1849`), controller (`../../../engines/routeforge-v3/src/cross_route_cvrp.rs#L2432`): first-improving customer scan, one short-block size selected from five per iteration, sampled tails and bounded passes. Scheduled compound moves do not have that same immediate tier restart.|
|Delta scheduling and edits|AbstractOperator.hpp:70 (`../../../third_party/filo2/localsearch/AbstractOperator.hpp#L70`), update:397 (`../../../third_party/filo2/localsearch/AbstractOperator.hpp#L397`), Solution.hpp:18 (`../../../third_party/filo2/solution/Solution.hpp#L18`): primitive endpoint deltas, current feasibility at execution, operator-specific affected incidence and linked local edits.|refresh (`../../../engines/routeforge-v3/src/cross_route_cvrp.rs#L289`): repeated arc evaluation and route-vector refresh of positions, loads and cost. A different unit of repeated work; previous negative cache trials prevent assuming that changing representation alone will help.|
|Perturbation feedback|RuinAndRecreate.hpp:22 (`../../../third_party/filo2/opt/RuinAndRecreate.hpp#L22`), main.cpp:375 (`../../../third_party/filo2/main.cpp#L375`): route/neighbor walk and seed-specific destruction lengths adapt to repaired local-optimum quality.|controller (`../../../engines/routeforge-v3/src/cross_route_cvrp.rs#L2390`): fixed iteration cadences for route ruin, strings and regional Split, with global stagnation-dependent ranges. Both implementations already use annealing.|
|Regional rescue interaction|FILO2's above route/neighbor perturbation is not this regional decoder policy.|repartition publication (`../../../engines/routeforge-v3/src/cross_route_cvrp.rs#L993`), branch (`../../../engines/routeforge-v3/src/cross_route_cvrp.rs#L2396`): successful Split replaces ordinary ruin/reconstruction even without old-region cost improvement. More feasible regional orders change the proposal distribution.|
|Admitted problem|Instance.hpp:38 (`../../../third_party/filo2/instance/Instance.hpp#L38`): scalar positive capacity and rounded Euclidean static cost.|supports (`../../../engines/routeforge-v3/src/cross_route_cvrp.rs#L126`): our specialized path also requires a conservative static domain and excludes passenger jobs. Its5k/10k results do not measure gender or rich dynamic routing.|

These are source-confirmed distinctions, not independently identified causes
of the measured quality gap. Region-specific adaptation, more complete
operator closure and feedback-driven perturbation are candidate experiments,
not demonstrated improvements. The
[fresh seed77 screen](../seam-rescue-findings.md) rejects seam rescue despite
actual activation: FILO2 still has lower cost at both sizes.
The subsequent [tier-search screen](../tier-search-findings.md) measures fuller
block coverage and post-cycle education on the original frozen Quiet source.
It improves on Quiet15 only at10k and still loses to FILO2 at both sizes; these
mechanisms alone do not establish a win.

That candidate's six-family list still excludes `(3,0)` relocation, and its
same-route ordinary branch remains2-opt-only. FILO2's installed list includes
E30/RE30 and same-route cases. These are specific coverage differences, not
proof that adding them would close the gap; ruin/recreate can also change
three-customer assignments through a different proposal path. The fresh
[saved-start diagnostic protocol](start-basin-protocol.md) instead holds the
Rust implementation fixed and varies only the supplied verified final plan.
It is explicitly competitor-assisted and cannot establish an independent win.

## The math that can safely transfer

For static CVRP, minimize `sum_routes sum_arcs c(i,j)`, serve each customer
once, and keep each route's scalar demand at most Q. Relocating i from
`(a,i,b)` into another route's gap `(p,j)` has local driving delta

```text
delta = c(a,b)-c(a,i)-c(i,b) + c(p,i)+c(i,j)-c(p,j).
```

Destination load admission is separate: `load_destination+q_i<=Q`.
A load change elsewhere can change feasibility without changing those six
arc terms. Conversely, SWAP* contains route-wide best insertion gaps, so a
remote gap change can invalidate its minimum even if selected endpoints did
not change. Dependency stamps must match the mathematical cached quantity.
Directed or time-dependent reversal cannot use symmetric boundary-only
cancellation unchanged.

For an ordered signed-load segment S, retain total change D and minimum and
maximum prefix changes m and M, including the empty prefix. Exact composition
for consecutive segments A,B is

```text
D_AB = D_A+D_B
m_AB = min(m_A, D_A+m_B)
M_AB = max(M_A, D_A+M_B)
incoming load x is feasible iff x+m >= 0 and x+M <= Q.
```

Use componentwise bounds for multiple independent resources. Pickup/drop
identity and precedence still need separate checks; aggregate resources alone
can allow one job to borrow another job's load.

For onboard incompatibilities E and group-prefix vectors p(k), exact occupancy
requires, at every boundary including departure,

```text
Phi_S(x): x+p(k) >= 0
          and not (x_a+p_a(k)>0 and x_b+p_b(k)>0) for each (a,b) in E.
Phi_AB(x) = Phi_A(x) AND Phi_B(x+D_A).
```

The [integer floor-clause derivation](compatibility-algebra.md) represents
this domain in O(groups+conflicts) space under its stated integer assumptions.
It is a tested research algebra, not production floating-point admission.
A whole-route class prohibition can instead compose class-set unions and
conflict tests; it is a different policy from onboard-only incompatibility.

## Actual rich-policy support

Vehicle `allowed_passenger_groups` controls eligibility;
`no_mixed_passengers` checks actual positive onboard groups at departure and
each activity boundary. See [model.rs:124](../../../engines/routeforge-v3/src/model.rs#L124)
and [sequence_loads](../../../engines/routeforge-v3/src/schedule.rs#L68).
`male pickup -> male drop -> female pickup -> female drop` can be valid after
the vehicle empties; overlapping male/female occupancy is rejected.

Generic freight conflict graphs, route-wide cargo exclusions, compartments and
cleaning transitions are not yet implemented. Passenger labels do not establish
those capabilities. The [constraint map](constraint-map-followup.md) records
the broader supported pickup/drop, windows, fuel and observed-state paths.
Final [schedule admission](../../../engines/routeforge-v3/src/schedule.rs#L575)
and live verification remain mandatory. Traffic/weather revisions must invalidate
dependent clock/fuel transitions; a valid static geometric cache cannot certify
them. A faster static kernel and a better rich replanner need separate evidence.
