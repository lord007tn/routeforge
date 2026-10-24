# Open-chain gap in the provisional large-instance neighborhood

2026-10-17. Source-only audit; no helper, import, parser, test, compiler,
optimizer, timer or Git execution. Only this document is authored. No algorithm,
integration, settings, frozen campaign, quality gate or source evidence changes.

## Actual comparator reference

The retained FILO2 build metadata is
`benchmarks/dependencies/round3-filo2-build.json`: repository
`https://github.com/acco93/filo2.git`, recorded commit
`17b8f844b4779832d673b59d6ba28aedee1cba52`, GPL-3.0, and executable SHA256
`61da3c450e9dcf48432a64597932da38f775079ba636d4c8b176a1a5db7130b2`.
That executable identity is the current cohort's explicit
FILO_SHA (`results/competition-round5/large-global-order/root_convergent_quality.py:33`).
The retained build enables TIMELIMIT and VERBOSE; the adapter supplies only the
original exported CVRP, seconds, seed and output path, preserving the remaining
official defaults. Adapter command (`benchmarks/filo2_adapter.py:27`).

Current read/hash inspection matched these primary checkout files to the
retained build record:

| Local source | SHA256 |
| --- | --- |
| third_party/filo2/main.cpp | `837239d60e9b4d07bc2866f021c70e951565d08eb144724e8f45674cda5d9584` |
| third_party/filo2/localsearch/LocalSearch.hpp | `4e1a2354ca132258d39de301a8c65af510a35f958d705cf9cd1bd6204a5b6a35` |
| third_party/filo2/localsearch/EjectionChain.hpp | `fada355289c77a83240e95c71515726db2c7ce0f0202c74dfe8ce6ad685cc415` |

The executable's current hash also matched the cohort pin. This is retained
source/build-record correspondence, not a fresh independent rebuild, Git HEAD
or whole-working-tree cleanliness assertion. GPL code was inspected as an
external reference; no implementation is copied, translated or linked here.

## One concrete remaining representation gap

FILO2 explicitly instantiates `EjectionChain<25>` and enables it after the
ordinary operator tier. An improvement by that later tier restarts the earlier
tier. The cap counts total generated tree nodes, including the root; branching
consumes it, so it is not exhaustive depth25 search.
Factory (`third_party/filo2/localsearch/LocalSearch.hpp:113`),
enabled caller (`third_party/filo2/main.cpp:134`),
composer restart (`third_party/filo2/localsearch/LocalSearch.hpp:194`),
node limit (`third_party/filo2/localsearch/EjectionChain.hpp:233`).

For a relocation of customer i, between p and s, before customer j whose
predecessor is q, the unchanged-route delta is:

    delta = c(p,s)-c(p,i)-c(i,s)+c(q,i)+c(i,j)-c(q,j).

If its recipient overloads, FILO2 searches for a customer whose removal repairs
that recipient and relocates it onward. Modified loads remain virtual; each
extension must retain cumulative delta at most minus tolerance. Forbidden
vertices/segments restrict interference, and the path can terminate at a
recipient with spare capacity without returning to its source. It then executes
the linked relocations backward. This is neither an unrestricted path oracle
nor a population of published infeasible solutions.
Delta (`third_party/filo2/localsearch/EjectionChain.hpp:41`),
capacity repair (`third_party/filo2/localsearch/EjectionChain.hpp:130`),
pruning (`third_party/filo2/localsearch/EjectionChain.hpp:201`),
feasible endpoint (`third_party/filo2/localsearch/EjectionChain.hpp:227`),
backward execution (`third_party/filo2/localsearch/EjectionChain.hpp:266`).

Baseline4409 already has relocation, block/tail exchanges, probabilistic pair
free insertion and a closed same-position three-route cycle. The proposed
colored policy keeps that legacy cycle first and adds a closed 2–5-route move
with exactly one outgoing and one incoming customer per participating route.
Its independent insertion gaps broaden positions, but preserve each route's
customer count. That closed component cannot represent an open chain's unequal
endpoint counts. FILO2's pruned chains and the colored cycles are not strict
supersets of each other.
Existing pair free insertion (`baselines/baseline-release-4409/source/src/localized_cvrp.rs:848`),
existing block families (`baselines/baseline-release-4409/source/src/localized_cvrp.rs:865`),
original-first policy (`results/competition-round5/large-colored-policy-v1/policy.rs.in:103`),
closed materialization (`results/competition-round5/large-colored-native-v1/transaction.rs.in:237`).

## Small capacity example and exact objective requirement

Take three nonempty routes R,S,T with capacity10 and loads10,10,7. Let x in R
have demand2 and y in S have demand3. Moving x directly into S creates load12
and is infeasible. The combined open move removes x from R, replaces y by x
in S, and inserts y in T, yielding loads8,9,10. Its endpoint customer counts
change by minus one and plus one. Other customers keep R nonempty, so this
example requires neither a new vehicle nor a route-count change.

For 1–4 dimensions the exact condition is componentwise:

    L_S + q_x is infeasible,
    L_S + q_x - q_y <= Q,
    L_T + q_y <= Q,
    L_R - q_x <= Q.

The actual cost condition must separately be proved from complete routes:

    C(R without x) + C((S without y) with x inserted)
    + C(T with y inserted) - C(R) - C(S) - C(T) < 0.

C includes all route edges and applicable fixed costs. The removal/insertion
positions and any touched adjacency must be evaluated consistently. The numeric
example proves only a capacity barrier and representation difference; it is
not a supplied Euclidean improving witness, an observed cohort opportunity or
a measured gain. A preparatory y-to-T relocation could be uphill even when the
complete chain improves, so strict local relocation need not find the compound
move. Ordinary ruin/repair or outer acceptance can still reach it: no whole-
search trap is established.

## Contrary evidence and next discriminating experiment

An earlier own prototype already combined open/closed depth4 chains every128
iterations with CROSS16 and lost both original Ghent screens. Later combined
variants were also mixed. Preserve those negatives; this audit does not justify
repeating that integration or claim open chains were absent from all prior own
experiments. Retained negative (`research/competitive-round5-large.md:130`).

After the complete current Q decision, root could separately freeze a read-only
marginal-opportunity census on fresh own seed42 original5k/10k runs. At fixed
post-local checkpoints, compare the existing bounded selected closed-cycle
neighborhood with exact two-step open chains over the same selected routes;
apply nothing. Use complete affected route-cost/load and canonical checks,
retaining exact endpoints, gaps, deltas, work, refusals and complete/expired
coverage. No competitor or saved optimized plan becomes a start, and no current
settings, quality gate, seed or budget is altered by this proposal.

Zero exclusive improving open chains in a complete census would reject this
explanation within that observed scope. Positive opportunities would establish
a missing useful local representation only; they would not show that its
implementation overhead pays for itself or explain the quality gap causally.
Current terminal costs alone cannot rank neighborhood, initialization,
adaptation and throughput causes. No chain code, integration, tuning or new
execution is authorized here.
