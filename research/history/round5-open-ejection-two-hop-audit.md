# Two-hop open ejection: current representation and a bounded census

2026-10-17. Source-only mathematics/code audit. Only this note is authored.
No project import/helper/parser, test, compiler, native code, timer, profiler or
Git ran. No operator, settings, frozen source or promotion gate changes here.

There is a narrow representation gap in actual f5: delete x from R, replace y
by x in S at its best shortened-route gap, and insert y in T, for three distinct
physical routes. Counts change by (-1,0,+1). Its balanced colored cycles cannot
encode those endpoints. This is not a new algorithm: our older cross_route_cvrp
already contains open chains, and the retained combined trials were adverse.
The useful next discriminator is a no-move opportunity census in the existing
bounded selection, before another integration or policy-promotion decision.
The earlier open-chain gap audit (`research/round5-open-chain-gap-audit.md:63`)
already identified the move class. This note pins actual f5 and makes the
36-triple, empty-endpoint and canonical-refusal coverage limits explicit.

## Actual source boundary

The sole current target is
f5 package (`results/competition-round5/large-colored-policy-package01/src/localized_cvrp.rs:1146`).
Its actual ordinary record
NATIVE-BUILD-BINDING.json (`results/competition-round5/large-colored-policy-ordinary01/NATIVE-BUILD-BINDING.json:192`)
has SHA256 c91cfd53a3a4c8a1a7f79b85fa0b70f3baef5dc8579322d28106ab991b9b699c.
It binds the f5 localized source in the 30-source production union. The older
cross_route_cvrp and best_first_cvrp experiments are not modules of this package
or members of that recorded union. This is a source/artifact relationship read,
not a new rebuild or whole-tree Git cleanliness assertion.

Current file hashes read during this audit:

| Source, relative to routing-engine-lab | SHA256 |
| --- | --- |
| results/competition-round5/large-colored-policy-package01/src/localized_cvrp.rs | bea93929990519ab32d6ca698d20810de4412d43a2c6a15596500b7443fe9dc2 |
| same src/large_colored_policy.rs | 258fb629221669d83de673c1985e9a9a8fcea17c2b83ffc567d4f333ecb0114f |
| same src/large_colored_transaction.rs | 71c9ff1a791b24d9dc057531d0aa1194885da39c34f75de4dfd3f7762d158674 |
| same src/large_colored_certificate.rs | cca20f4fa95d1c623084e9ad7aa342b6fa8f5c4af16e1894b89e396760f5c976 |
| same src/large_colored_native/weights.rs | 58400d3c4f3c3e8fe39e9d6b723f451cad77df1317197f6f07da3ad1c1ffd90f |
| same src/large_colored_native/swap_star.rs | 1ce921a73d56695f037e8889092d73e84b32d558991db2b1499378a228b8998b |
| same src/large_colored_native/cycle.rs | 1f13595c522deac4a6f9cc392dce91ba620153d4349132423c9486ad6754f392 |
| engines/routeforge-v3/src/cross_route_cvrp.rs | 1fbdface1ba9107905452e7a143965b5324df907d6ae09bcd88f2abd2dc0c560 |
| third_party/filo2/localsearch/EjectionChain.hpp | fada355289c77a83240e95c71515726db2c7ce0f0202c74dfe8ce6ad685cc415 |
| third_party/filo2/localsearch/LocalSearch.hpp | 4e1a2354ca132258d39de301a8c65af510a35f958d705cf9cd1bd6204a5b6a35 |
| third_party/filo2/localsearch/AbstractOperator.hpp | 421bad6295e0db0b8cbae94cd09dcaab7755e4fa3a05a3e5762658a33ba45d40 |
| third_party/filo2/main.cpp | 837239d60e9b4d07bc2866f021c70e951565d08eb144724e8f45674cda5d9584 |

## Exact directed move and capacity proof

Let E(A) be the directed depot-to-depot arc sum for an ordered route A, with
E(empty)=0. Let C(A)=E(A)+F when A is nonempty and C(empty)=0, where c already
includes the common distance multiplier and F is the per-vehicle fixed cost.
Take distinct, initially feasible R,S,T; x belongs to R and y belongs to S.
Write A without z for deleting its one occurrence, and insert(A,z,g) for gap g.
Choose g in shortened S and h in original T. Then:

    R' = R without x
    S' = insert(S without y, x, g)
    T' = insert(T, y, h)
    delta = C(R') + C(S') + C(T') - C(R) - C(S) - C(T).

For a nonsingleton deletion of z between a,b, the edge delta is
c(a,b)-c(a,z)-c(z,b). For insertion into gap u,v it is
c(u,z)+c(z,v)-c(u,v). Thus, using the correctly shortened S,

    delta = deletion_R(x) + replacement_S(x,y,g) + insertion_T(y,h)
            - F * [|R|=1] + F * [|T|=0].

The middle replacement equals deletion_S(y) plus insertion into S without y;
both complete versions of S remain nonempty, so its fixed cost cancels.
If R is a singleton, deleting it removes both depot arcs and F. If T is empty,
inserting y creates its two depot arcs and F. Empty raw cost is zero: do not
query or subtract an arbitrary depot-to-depot callback value. If S is a
singleton, replacement is exactly the two depot arcs of x minus those of y.
These formulas use directed arcs and do not reverse fragments or assume metric
triangle inequalities.

Let qx,qy and old loads be exact nonnegative integer vectors in 1..4 resources.
The complete move is capacity-feasible precisely when each component of

    L_R - qx,   L_S - qy + qx,   L_T + qy

lies between zero and capacity Q, with unchanged routes already feasible.
Evaluate subtraction-before-addition with checked/widened integers. The first
physical-looking hop L_S+qx may exceed Q; its residual slack can be negative
in a private signed label. That does not authorize negative demand/load,
unsigned wraparound, or publication of an overloaded Search. Only the complete
triple is a candidate. No sign restriction on a partial cost is necessary:
final delta<0 is the objective test, not improvement of every hop.

The old capacity example is R,S,T loads 10,10,7 with Q10, qx2 and qy3. The first
hop would load S to 12, while the final loads are 8,9,10. This proves the capacity
barrier, not an improving native geometric occurrence.

A separate literal directed cost example makes the objective barrier explicit.
Take R=[a,x,b], S=[c,y,e], T=[t,u], F0, demands [4,2,4], [4,3,3], [3,4] and Q10.
All diagonal costs are 0; all other directed costs are 100 except:

- Cost10: a->x, x->b.
- Cost0: depot->a, b->depot, depot->c, c->y, y->e, e->depot,
  depot->t, t->u, u->depot, a->b, c->e, c->x, x->e, t->y, y->u.

The old cost is 20. R'=[a,b], S'=[c,x,e], T'=[t,y,u] costs 0 and has loads 8,9,10.
The forward first hop is capacity-infeasible. The feasible preparatory y->T
has delta 0, so that preparatory move alone fails the current strict-improvement
test. This is an independently checked directed/nonmetric arithmetic witness;
it is not admitted by f5's Euclidean certificate, not a whole-neighborhood local
optimum, and not an observed solver state.

## Existing mechanisms and the limited gap

| Actual f5 move | Coverage of this one compound assignment |
| --- | --- |
| Neighbor relocation, localized_cvrp.rs:801–820 | Moves one job between two routes; fits(S,x) rejects the overloaded first hop. It cannot atomically eject y onward. |
| Singleton swap and sampled free-insertion SWAP*, :821–860 | Exchange one outgoing/incoming on each of two routes, retaining both route counts. The free-gap branch is sampled with pick(32)==0. |
| 2–0/2–1/2–2/3–1/3–2 blocks, :862–875 | Unequal cardinality is already supported, but one application touches only two routes. This is not a claim that f5 lacks all unequal exchanges. |
| Symmetric 2-opt* tails, :876–933 | Can change two route counts and move long tails; it still changes only two physical routes per application. Its reversal shortcut is not a directed-cost proof. |
| Legacy three-route cycle, :674–758 | Touches R,S,T but replaces one job at each old position, preserving all three counts. |
| Colored cycle, transaction:229–279 | Freely inserts one incoming after removing one outgoing on every participating route. Independent gaps broaden positions, not the net (-1,0,+1) endpoint counts. |

These are single-move distinctions. Ruin/reinsert, repartition, other improving
moves or outer acceptance may reach the same final assignment through another
trajectory. The local routine is itself only two passes over its active list,
with nearest-customer filtering and deadline checks, not a proof of exhaustive
local optimality:
local (`results/competition-round5/large-colored-policy-package01/src/localized_cvrp.rs:938`).

The older original own prototype already covers the structural move. Its
open branch (`engines/routeforge-v3/src/cross_route_cvrp.rs:1286`)
accounts for source deletion, singleton fixed-cost savings, final insertion and
empty-route fixed cost. Its intermediate replacement load check is at 1347–1354;
recursion at 1371–1385 uses distinct routes, four neighboring route targets,
two ranked outgoing alternatives per target and a four-arc beam. Its transaction
at 1168–1186 materializes the complete path then refreshes owner/position maps.
The retained open/closed depth4 plus CROSS16 trial lost both original screens;
see ledger (`research/competitive-round5-large.md:125`).
Neither a new primitive nor a reason to repeat that combined policy follows.

## FILO2 is relevant, but not an exhaustive oracle

Retained metadata records repository acco93/filo2, commit
17b8f844b4779832d673b59d6ba28aedee1cba52, GPL-3.0, and the actual comparator
ELF 61da3c450e9dcf48432a64597932da38f775079ba636d4c8b176a1a5db7130b2:
build record (`benchmarks/dependencies/round3-filo2-build.json:1`).
This is a retained pin/source-hash correspondence, not refreshed Git HEAD or
whole-checkout cleanliness. No GPL implementation is copied or ported here.

LocalSearch.hpp:113–118 (`third_party/filo2/localsearch/LocalSearch.hpp:113`)
instantiates EjectionChain<25>;
main:127–138 (`third_party/filo2/main.cpp:127`)
places it after ordinary RVND. In
EjectionChain.hpp:93–139 (`third_party/filo2/localsearch/EjectionChain.hpp:93`),
a private load label can overload the recipient; a later ejection must restore
that route before forwarding the displaced job. It accepts a feasible terminal
recipient at 227–230 and executes the linked relocations backward at 264–291,
then asserts whole-solution feasibility. An intermediate overload is not an
accepted infeasible physical solution.

The 25 limit counts generated tree nodes including the root, not 25 hops or
complete depth25 enumeration. Root descriptors must improve, and extensions
must retain cumulative delta<=-tolerance; default tolerance is 0.01. Active move
generators and forbidden affected neighborhoods further restrict the search.
The first feasible generated chain wins; equal heap keys have no explicit job-ID
tie order. See root filters (`third_party/filo2/localsearch/AbstractOperator.hpp:264`),
extension/pruning (`third_party/filo2/localsearch/EjectionChain.hpp:151`)
and node budget (`third_party/filo2/localsearch/EjectionChain.hpp:233`).
A non-improving first hop can therefore exclude a final-improving open move.
No per-chain clock poll appears in that header; outer time checks are in main.

FILO's is_symmetric=false identifies an oriented relocation operator. Actual
instance costs are symmetric rounded Euclidean, with shared opposite-arc move
costs; see Instance.hpp:67–76 (`third_party/filo2/instance/Instance.hpp:67`)
and MoveGenerators.hpp:177–184 (`third_party/filo2/movegen/MoveGenerators.hpp:177`).
It is not evidence that the implementation accepts arbitrary asymmetric travel.

## Smallest useful census before a new policy

Keep the actual f5 selection/cadence: local runs first; every eighth iteration,
under the original deadline, legacy cycle is tried first. The colored selector
fixes root job x, takes up to four distinct nonempty routes from its first 48
neighbors, and uses unchanged top three deletion-saving outgoing jobs per other
route:
caller (`results/competition-round5/large-colored-policy-package01/src/localized_cvrp.rs:1146`),
selector (`results/competition-round5/large-colored-policy-package01/src/large_colored_policy.rs:10`).

Only a completed, certified legacy-false/colored-plan-None checkpoint is useful.
Wrapper NoMove also covers absent/refused profiles or too few selected routes;
those must not be recorded as a completed zero-opportunity neighborhood. The
precise completed graph boundary is the post-producer poll and minimum check at
transaction:227–229 (`results/competition-round5/large-colored-policy-package01/src/large_colored_transaction.rs:227`).
This is the post-local working state before the outer protected-best update and
acceptance/rollback. Record that stage and its baseline cost; an improving
unapplied triple is neither an installed move nor a protected-incumbent gain.

Require at least three selected routes. For m selected routes including R,
enumerate every S!=R, its selected y, and every T distinct from R,S. This is
(m-2)*sum(k_S), at most 3*12=36 triples for
the existing five-route/three-outgoing selection. The terminal needs no outgoing
job. Minimize independently over all shortened-S gaps and all T gaps, retaining
earliest gap ties; separability avoids a Cartesian gap-pair scan. Then
choose a deterministic witness by (delta,S,y,T,g,h) using physical IDs/indices.
Do not import FILO's negative-prefix pruning: report both total final improvement
and whether the hypothetical first hop violates any capacity component. Also
record the standalone y:S->T delta with its own fixed-cost changes; this
distinguishes an unavailable or non-improving preparatory relocation from a
trivial sequence of already improving relocations.

The existing directed top3-plus-new-bridge proof supplies the middle replacement:
prepare/toplists (`results/competition-round5/large-colored-policy-package01/src/large_colored_native/swap_star.rs:166`)
and removal query (`results/competition-round5/large-colored-policy-package01/src/large_colored_native/swap_star.rs:213`).
Only its two incident original gaps disappear; use the new bridge, not two
independent old-S relocation deltas. Root deletion and terminal insertion are
the open endpoints. Reuse those original primitives if later coding is approved;
do not duplicate an insertion kernel or force dummy jobs through the closed
cycle graph. Work/storage depend on at most five selected route buffers and 36
triples, not a problem-wide job-pair matrix. This is not a callback-count or
measured cost claim.

Start with nonempty endpoints, |R|>=2 and |T|<=127, so all final routes remain
nonempty and within the existing 128 bound. Current
colored_route_value:102 (`results/competition-round5/large-colored-policy-package01/src/large_colored_transaction.rs:102`)
rejects empty orders; a 128-job T would become 129. Singleton source deletion and
empty terminal activation need separately specified empty-route canonical and
fixed-cost handling. They cannot be silently counted as covered by this first
census or implemented with an invalid dummy customer. Empty terminals are also
absent from the current customer-neighbor selector. Record these exclusions.

Native eligibility remains the actual
certificate:35–107 (`results/competition-round5/large-colored-policy-package01/src/large_colored_certificate.rs:35`):
1..4 integer resources, exact deliveries/capacities/weight/fixed cost and 2^53-1
bounds, original static homogeneous Euclidean/time-domain guards. Directed
mathematics does not admit directed native models. Use checked signed delta
sums and full affected-route costs; require exact agreement with the raw/native
fold and actual canonical schedules for each physical vehicle. Preserve the
existing owner/position, geometry/demand, load/cost, affected-multiset and total
checks. For this admitted integer domain delta<0 is strict improvement; no EPS
or cost threshold is tuned. If the algebraically best gap witness fails a
canonical check, record refusal/unknown for that triple. Another gap or tied
minimum might still be canonically feasible: that failure is not evidence of
zero opportunity. No new universal proof or validation bypass is imported here.

The current colored_prepare is cycle-specific: it removes one outgoing and
inserts one incoming on every changed route. It cannot directly prepare this
open triple unchanged. A census applies nothing and must not call install.
Any later implementation needs a reviewed complete private three-route prepare,
then the same stale-header/order/owner/position checks, original saved journal
preservation, preallocation and final expiry poll before publication. Existing
install:310–362 (`results/competition-round5/large-colored-policy-package01/src/large_colored_transaction.rs:310`)
and final public canonical replay at localized_cvrp:1176–1192 are the boundary,
not a license to weaken validation or add a second physical working solution.

A future frozen census must retain exact before/after job orders, physical route
IDs, loads, raw/objective costs, gaps, delta, graph-no-move authority, excluded
cases, requested/completed triples and explicit expiry/refusal/work witnesses.
Poll the same original deadline during selection, arc requests and replay;
partial or expired coverage is unknown, not zero. Do not mutate routes,
owners/positions, active state, journals, Stats or RNG. Canonical calls retain
the original private-departure RAII boundary. Instrumentation itself spends the
solve budget, so its quality/iteration totals are not an uninstrumented comparison.

A complete zero-exclusive-opportunity census would reject this selected-domain
explanation. Positive exact/canonically feasible triples would establish local
representation opportunity only, not whole-loop stagnation, causal explanation,
profitable throughput, quality gain or promotion. No census was run here, and
the earlier negative open-chain integrations remain evidence against simply
adding more chain work. Manual source-only cleanup found no extra framework or
implementation in this note; all executable gates remain root-owned.
