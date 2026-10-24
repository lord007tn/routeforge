# Dynamic next algorithm audit: opening an idle route with a two-job block

2026-10-17. Source-only proposal, no implementation or execution. All prior
sources, gates and results remain unchanged. The accepted-cache quality decision
is a STOP, not a source to retune or promote.

## What the actual result establishes

`results/competition-round5/accepted-cache-quality/QUALITY-DECISION.md` reports
35 eligible first-attempt episodes over the seven known days. Accepted-cache
costs 2,370,989 directed-driving seconds: 98 below fresh HGS, with 5/7 day wins,
but 1,114 above its own enabled-fc/Split control. It loses to HGS in groups458
(+614) and327 (+3,634), and loses group313 to Strong05 (+267). Therefore both
aggregate/group selection conditions fail. This is inconsistent group robustness
and an own-parent regression, rather than an overall HGS loss.

The decision's complete GNU CPU/wall totals are candidate37.61/52.076447 seconds
and Split38.21/52.755095. They do not isolate search throughput or explain the
quality difference. The cache candidate changes accepted reconstruction, while
the inherited algorithm and nonbinding fixed-work trajectory were checked
against fc716. Under native wall deadlines, changed operation costs can change
which moves, education completions and offspring occur. No per-group causal
attribution follows from these totals, nor does faster fixed work imply better
one-second plans. The operator-domain limitation below is shared with the
parent; it cannot by itself explain why this cache executable lost to that
parent in this cohort.

The profile is cold homogeneous depot-delivery waves, singleton starts, one
potential depot vehicle per selected job, the same revealed requests/dispatch
policy and directed seconds reused as objective weights. It is not a moving
fleet, onboard cargo/passenger, locked prefix, consumed-budget or traffic-update
test. Those state semantics need a separate residual model and verification.

## Bound source, including mechanisms already present

Paths below are relative to the development workspace.
`M` denotes `engines/routeforge-v3/src/accepted_cache_memetic.rs`.
Its current bytes and saved source under
`results/competition-round5/accepted-cache/pins/5c52ec3d0e43a5a967786578dff5a7b2526fad4ad82a8e1c5d19a4447295c7a3/source/`
both hash to `d5c9a7c3563c006b33327839a0703c170e0999484dd2508a9913d0f964208421`,
matching that pin's manifest. The native executable identity is5c52ec3d…95c7a3.
The example source hashes to
`509f35cc1fd1371aeeba7552c4027b3351d4da65ade9380c937d82eef7408f2b`.
The observed native configuration is fixed by
`accepted-cache-quality/run_screen.py:46`: population20, education20ms,
bootstrap40ms, rich/relocate-star/route-cover/aligned/best-of/ruin/late/diverse
enabled, SWAP* and separate pools off, exact assignment/exchange allocations0.

`H` denotes
`third_party/euro-neurips-vrp-2022-quickstart/baselines/hgs_vrptw/`.
The retained source catalog `research/competitive-dynamic-sources.json` records
upstream quickstart revision77a1a24e6b30baf3aab8931c020302c3975ca77e and MIT
code; instance data retain CC BY-NC4.0. The actual quality runner binds this
tree and HGS executable7ace54f0a2dd5f7211963fa955361e0f83256bb8ebdb4e24129518f3cb3f9361
at `run_screen.py:279–309`. The separate winning-entry `pchgs` tree is not this
comparator. No third-party implementation is proposed for copying.

| Mechanism | Actual own source | Actual comparator source |
| --- | --- | --- |
| Local education | `M:652–750`: relocate1–3, reversed2, exchanges1/2, directed reversals/tails; `M:1091–1242` repeats until a completed no-move phase or deadline | `H/LocalSearch.cpp:328–425`: relocate1/2/reversed2, swaps1/2, 2-opt/2-opt*, route-sector intensification |
| Wider insertion | `M:940–1025`: gap-complete single-job relocation for nominated route pairs; optional all-gap TW SWAP* is implemented at779–840 | `H/LocalSearch.cpp:389–425`: Relocate* and distance/TW SWAP* intensification |
| Infeasibility/repair | `M:3246–3260,3346–3364`: private overload/timewarp, tenfold repair, adaptive weights; hard capture/publication remain | `H/Genetic.cpp:32–59; Population.cpp:321–369`: education, probabilistic tenfold repair, adaptive penalties |
| Diversity/parents | `M:451–459,1646–1720`: successor signatures, clone refusal, three-neighbor diversity survival; cost tournament plus uniform second parent in full mode | `H/Population.cpp:159–295,375–431`: separate pools, broken-pairs proximity, biased survival/tournaments |
| Recombination/escape | `M:1244–1545,1549–1645,1723–1970,3144–3343`: OX+penalized Split, aligned route crossover, ruin/regret, late acceptance and route-column cover | `H/Genetic.cpp:28,72–76,157–425`: active best of OX+Split/SREX, repairs and stagnation restart; overall incumbent retained |

Thus population, diversity, infeasible search, repair, route-preserving crossing
and local convergence are not missing. Education is deadline-capped, not a
fixed two-pass large-kernel loop. Existing predecessor nomination, broad exact
assignment/selected-job repair, route columns and cycle experiments cannot be
presented as new primitives. In particular,
`research/competitive-round4-dynamic.md:166–175` retains regressions for optional
full-gap TW SWAP* and separate feasible/infeasible quotas. This proposal is
neither re-enabling those switches nor changing the controller.

## One precise gap

At `M:1127–1143`, the explicit first-empty-route move transfers exactly one job.
The length-two/three relocation loop in `M:672–700` obtains its destination gap
from an `other` customer, so an empty route cannot be its destination. Likewise
`prepare_stall_pairs` at1029–1067 gets both route IDs from jobs on near edges;
an empty recipient cannot appear. Gap-complete single-job relocation therefore
does not fill this hole. There is no direct consecutive-pair-to-empty move in
this education path, despite the native workload supplying idle vehicles.

The actual HGS differs here: `H/LocalSearch.cpp:376–385` explicitly selects the
first empty route after its first pass and tries `MoveTwoClients` as well as
single/reversed-pair/2-opt* moves. `MoveTwoClients` at535–597 preserves the
consecutive U→X block, evaluates directed and capacity/TW changes, and commits
strict penalized improvements. This is a source-supported domain contrast,
not evidence that this operation caused any of the measured HGS group wins.

A small independent component adversary makes the distinction falsifiable.
Use depot0, four unit-demand deliveries x,a,b,y, capacity4, zero service/fixed
fee, all windows/shift[0,1000], and equal directed cost/travel matrices. Every
distinct arc is100 except:

```text
0→x = 0→a = a→b = x→y = b→0 = y→0 = 0
x→a = b→y = 10
```

Self arcs are0. Start with `[x,a,b,y]` and one empty physical route. Current cost
is20. Moving one job to the empty route costs110 for x/y and210 for a/b. Every
single-route permutation costs at least20: cheap customer arcs form x→y and
a→b, and joining all four without a100 arc requires both10 arcs. Thus the
current same-route operations and explicit single-to-empty moves cannot
strictly improve this state, and no nonempty cross-route pair is nominated.
Moving `[a,b]` together produces `[x,y]` and `[a,b]`, cost0 and loads2/2.

This is an education-component opportunity only. Split after a different giant
order, a constructive start, ruin/regret, other population histories or archive
columns can find the same partition. It is not a whole-solver trap, a proof of
frequent native occurrence, or a quality result.

## One prospective policy and decision criteria

If root chooses a next algorithm experiment, start from the immutable enabled
fc716 parent, with its exact whole-package binding, and change only this
education domain. Keep the stopped cache candidate separate. After a completed
cheap stall and exhausted existing gap-complete single relocation, inspect every
consecutive ordered length-two block into the same first empty physical route
already used by the original single-job policy. Source route order then block
index defines deterministic scan/tie order. Use the existing fragment labels,
active penalties, strict EPS comparison and accepted `attempt` transaction;
after one best complete phase winner, capture through the original path and
resume cheap education. Do not reverse blocks, add length-three, broaden other
route nominations or change survivor/crossover/penalty/controller policy.

For lengths L_r there are `sum_r max(L_r−1,0) <= n` descriptors. Two complete
proposed-route scores each compose a constant number of existing labels, giving
O(n) phase work and O(1) selection state, no new distance matrix/Network or
persistent cache. One empty representative is sufficient only because the
guarded fleet is homogeneous. Existing accepted cache/route reconstruction
costs still count, including their quadratic label tables. Score both resulting
routes without requiring residual-alone feasibility: nonmetric shortcuts and
private overload/timewarp remain part of the original semantics.

Check the same original education/global deadlines at every descriptor and
before calling the final original `attempt`. Detected expiry before that call
leaves physical state and indices/stamps/caches unchanged; an incomplete scan
cannot commit its partial winner. The original accepted cache rebuild/install
is an uninterruptible block and can cross a deadline. This proposal does not
claim a new post-rebuild cancellation guarantee or a hard end-to-end bound.
There is no time extension, reserve, retry or extra random draw.
An accepted new move naturally changes later search/RNG consumption; equal total
RNG or deadline-limited trajectories are not promised. Production publication
still requires the complete canonical scheduler/verifier and incumbent floor.

Before native cost, root would need actual-function finite tests: the literal
old/no-move and new20→0 witness; independent all-block/all-empty sequence-score
enumeration on tiny directed TW and1–4-resource instances; loads/fixed costs,
last/full source blocks, empty/no-empty cases, ties and asymmetry; a private
penalized gain that is infeasible and cannot publish; detected expiry before
selection and before `attempt` with exact physical/cache/index/stamp preservation;
disabled/no-eligible
nonbinding full-history equivalence. These tests are requirements, not passes.

A later complete, separately frozen same-budget native cohort must retain the
original seven-day eligibility and strict total/day/group rule against fresh
HGS, release, Split/fc716 and Strong05 controls. Actual phase reach, completed
scans, accepted pair openings, feasible captures and canonical published gain
must identify whether this specific mechanism ran and helped; path-gain totals
alone are insufficient. No useful accepted occurrence, a throughput loss that
fails the full gate, or any adverse group stops this source before tuning or
confirmation. Old seen days stay development data. Nothing here authorizes a
run, substitutes for the ongoing static quality campaign, or widens rich warm
replanning support.
