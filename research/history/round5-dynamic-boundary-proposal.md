# Directed constrained boundary nomination, source-only proposal

This separate proposal follows the static boundary candidate. No implementation,
test, native run or improvement claim is established here. Do not compose or
execute it without its own fixed protocol and correctness gates.

The local HGS reference's cheap swaps use correlated customer pairs:
`third_party/euro-neurips-vrp-2022-quickstart/baselines/hgs_vrptw/LocalSearch.cpp:344`.
Its route-pair intensification at389 selects overlapping route pairs and SWAP*
at993 enumerates all outgoing customer pairs. The original Rust fc source
`engines/routeforge-v3/src/stall_nomination_memetic.rs:284` truncates neighbors
to32; cheap exchanges at1083 and optional SWAP* at745 still use those nominated
outgoing customers. Complete insertion-gap scoring does not make outgoing
customer nomination complete. HGS is not credited with the FILO predecessor rule.

An original extension could use nearby retained k to nominate h=pred(k) in a
different route, excluding already covered outgoing partners, after cheap-scan
failure. Bound nomination before cost, preserve its order and add no RNG. Build
replacement sequences and use existing directed `attempt()` at535, temporal
composition at181, route scoring at329 and active penalties at353. Do NOT use
the static eight-edge filter or hard-capacity rejection: private search retains
its penalized warp/overload semantics. Feasible capture at1020 and hard canonical
publication at3303 remain mandatory. Current single-window atomic-delivery scope
does not become onboard/locked-prefix/multiple-window/fuel support.

Source-derived66-job oracle, NOT executed: depot0, capacity167; j=(100,0),
h=(0,1), demand135 each;32unit A_m=(100+m,0), B_m=(m,1). Routes
R=[j,B32,...,B1], S=[h,A1,...,A32]. Directed distance/time is rounded Euclidean
plus phi(y)-phi(x), where phi=1 for j/A and0 otherwise. Windows j=[101,101],
h=[1,1], others[0,200], shift[0,300], service0, distanceweight1, vehiclefee0.
Each cluster has33jobs; all32-neighbor lists remain within its cluster, so both
reciprocal heavy-job nominations are absent. Near A1 instead has predecessor h.
At test capacity weight1000 and finite nonnegative warp weight, original
cross-route moves incur overload costing more than current objective465.
Boundary j/h exchange preserves167/167 loads and zero warp, with predicted
directed route total465to329. Phi telescopes on each closed route, so the
directed cost change retains the geometry calculation while arrival times differ.

Before any cost: execute that oracle against actual old operators, independent
directed sequence/penalty replay and canonical scheduling. Also test a distance-
improving nomination that violates latest time: private penalized acceptance
must not become feasible capture/publication. Include reverse-arc asymmetry,
empty/depot refusal, fresh stamps, expiry/rollback and disabled full-history
equality against an independent frozen enabled-fc reference. Source reasoning
does not establish that every old outer ruin, population or HGS path is trapped.
