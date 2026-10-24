# Global search reset — mathematical contract, 2026-10-18

The cold regional screen (`../../engines/regional-search/verification/RESULTS.md`)
accepted zero replacements in six calls. All six cold HGS processes exhausted
their allocations before any genetic-loop iteration. The 10k candidate win came
entirely from its shorter FILO2 seed. Together with the stopped fragment and
string-reassembly screens, this rejects another shortened-native-solve plus
small polishing stage as the next static experiment.

The independent persistent global edge-search kernel is now implemented in
Rust (`../../engines/tour-search/README.md`). Its first matched development screen
improves its own construction but loses to FILO2 at both sizes. The
retained results (`../../engines/tour-search/verification/RESULTS.md`) distinguish
implemented search, actual work counters and competitor quality. This note
defines the mathematical contract; it is not a claim of superiority.

## One mathematical representation

Initially support only the existing proven static symmetric integer CVRP
profile: common depot `0`, customer set `J`, positive atomic demands `q[j]`,
homogeneous capacity `Q` and supplied fleet upper bound `K`. Retain actual
original rounded arc costs `d`; rich clocks, pickup precedence, live state,
fuel and weather require separate representations and remain outside this
static implementation. Dynamic, road-matrix and rich-constraint goals remain open.

For nonempty instances use `k=min(K,|J|)`: no positive-demand solution needs more
nonempty routes than customers. Create `k` distinct depot copies and one Hamiltonian cycle `T` on
`J ∪ {d1,…,dk}`. Customer-to-customer costs remain original `d(i,j)`,
customer-to-depot-copy costs are `d(i,0)`, and depot-copy-to-depot-copy costs are 0.
Cut `T` at depot copies to obtain routes `R1,…,Rk`; adjacent copies represent empty
routes. Then

`C(T) = sum_(e in T) d'(e) = sum_r cost(Rr)`

`V(T) = sum_r max(0, sum_(j in Rr) q[j] - Q)`.

A single cycle containing every vertex once with `V(T)=0` decodes to complete
feasible service with at most `K` vehicles. Conversely, every feasible plan in
this declared family has such a representation, including unused vehicles.
Degree-two labels alone are insufficient: disconnected subtours must fail.

This transformation/constraint-penalty idea has established precedent in
[Helsgaun's LKH-3 report](https://forskning.ruc.dk/da/publications/an-extension-of-the-lin-kernighan-helsgaun-tsp-solver-for-constra/).
The Rust implementation is original work from this mathematical contract. It
does not copy LKH source or claim to implement the complete LKH algorithm.

## Search mechanism and admission

Search a sequence of alternating removed edges `A` and added edges `B`, extending
according to candidate gain rather than preselecting route unions or strings.
Closing a proposal must produce one full Hamiltonian cycle. Its exact change is

`deltaC = sum_(e in B) d'(e) - sum_(e in A) d'(e)`

`deltaF = deltaC + lambda * (V(T') - V(T))`, for a nonnegative integer `lambda`.

The working trajectory may contain overloaded complete cycles; a separate
feasible best is protected by original `C`. A penalty change must reevaluate the
current score rather than reuse historical weighted values. Global kicks may
cross assignment barriers. Only complete zero-excess cycles, independently
decoded and replayed, can improve the publishable best.

Use sparse geometric candidate edges plus current neighbors and depot access,
an ordered list of oriented contiguous segments of the current tour. Extending
the open path reverses a prefix and removes one edge; every intermediate state
remains one connected full Hamiltonian path. Exact load summaries compose over
those segments. Explicit depth/node limits
and cooperative deadline checks bound exploration. No global dense distance
matrix or customer-by-vehicle matrix is permitted. Depot-copy symmetry and
large idle fleets must not introduce an `N×K` edge allocation. Candidate filtering
is heuristic; no global or neighborhood optimality claim follows from it.

Shuffled complete passes attempt roots across all customers. There is
no 650-customer region, frozen residual route or prebuilt fragment alphabet. Route
boundaries and internal order change together through edge reconnections.
Temporary overload alone is not the new mechanism: that was already tried in
the old localized kernel. The difference is the global tour topology and
variable-depth exchange search.

## Correctness before timing

Correctness adversaries include exhaustive tiny CVRP-versus-depot-cycle cost and
feasibility oracles; disconnected cycles with valid degrees; repeated/missing
customers or depot copies; empty routes and coincident coordinates; atomic
mixed demands and saturated capacity; integer overflow; invalid closing moves;
and deadline interruption during an open exchange, kick or final publication.
Original cost, loads, owner maps and rollback must agree with independent
recomputation. The existing 400→220 noncontiguous-ejection witness is a useful
capacity-barrier case, not evidence of competitor superiority. A necessary
fleet lower bound must never substitute for a complete feasible construction.
The implemented suites cover tiny permutation/interval/closure oracles,
capacity barriers, invalid inputs, preservation, sparse10k-fleet construction
and numeric bounds. These are correctness checks, not route-quality wins.

## A falsifiable whole-budget experiment

The first experiment charges imports/initialization, a verified
independent constructor, candidate construction, search, replay and publication
to one 30s aggregate and hard wall/CPU budget, one CPU/thread, 8GiB. It must not
borrow a 23s FILO2 solve and relabel the remaining tail as a global engine.
Policies are frozen before fresh matched5k/10k controls; every failure and loss
is retained. Seed52 finished with four complete feasible outcomes and passed
postflight identities, but lost both comparisons and stopped before expansion.
The separate seed53 development revision adds direct singleton relocation and
cross-route swaps because the original chain's disjoint-vertex restriction
excludes those atomic moves. Its status lives in the retained result report.

Record constructor and final original costs; phase wall and whole-process
CPU/wall and peak memory;
all attempted roots and distinct customer roots/N; distinct customers in closed
proposals and in accepted reassignments; completed global passes; explored
states/depth histogram; touched-physical-route histogram; infeasible working
acceptances; feasible-best updates with their original-cost gains; and deadline
aborts. An “all customers eligible” flag is not an all-customer work counter.
Record any unfinished first pass rather than extrapolating throughput. The
seed52 search actually completed51/30passes and tried every customer root.

These counters must distinguish persistent fleet-wide assignment work from
many repetitions over a few short strings. Progress must appear as original
feasible-cost improvement under the common whole-process budget. More states,
deeper exchanges or a larger representable family alone do not establish that
this kernel earns its time or beats FILO2.
