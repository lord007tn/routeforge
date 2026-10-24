# Early idle-vehicle anchor: dynamic comparison

2026-10-17. Root session14024 is terminal/reaped, exit0. All12 cold worlds
are eligible, complete and independently validated, with identical revealed
request streams within each day and zero hard violations. All17467 watched
files and configuration/source inventories are unchanged. Four day leaders
and all owned groups are reaped/empty; first failure is null and postflight
errors are empty. Decision: **NoAdvance**. No default is promoted.

| Seen day / seed | Served | New anchor | fd17 parent | HGS |
| --- | ---: | ---: | ---: | ---: |
|458 /17|494|437552|430482|430233|
|258 /13|439|283837|283511|284227|
|327 /23|432|393565|398650|394209|
|313 /11|453|322130|321299|322436|
|Total||1437084|1433942|1431105|

The candidate wins3/4 days against HGS and1/4 against its parent. Its aggregate
driving-cost proxy is5979 units higher than HGS (+0.417789%) and3142 higher than
the parent (+0.219116%). The first-day loss outweighs its other HGS gains. It
fails the frozen requirement to beat both controls on every day and in total.
All four scheduled days were completed despite valid earlier losses.

All arms use the unchanged due-neighbor controller policy,3-second controller
epochs with1-second static allocation, CPU16 and one native thread. Root stays
on CPU21. Equal per-process CPU120/121-second and8GiB address-space fault ceilings
were actually attested in retained stderr, following the focused wrapper QA.
The existing180/200/720-second controller/wrapper/day watchdogs remain. These
are per-process limits, not an aggregate world/tree CPU or memory budget.

Raw whole-process GNU CPU ranges are4.40–6.22 seconds for the candidate,
5.19–6.19 for the parent and5.25–6.37 for HGS. Full observed wall ranges are
6.39–7.75,6.54–7.60 and6.34–7.64 seconds respectively. Different search histories
and setup prevent converting these into a same-work algorithm speed ratio.
Physical host isolation is not established.

The separate [retained phase audit](round5-dynamic-anchor-timing-audit.md)
localizes the worst dispatch's shorter library interval to construction and
other surrounding work. It establishes no causal effect of the anchor policy.

The four seen ORTEC days use depot-based cold dispatch waves, unlimited fresh
vehicles and driving-second proxy costs. This is neither measured road distance
nor moving/onboard/locked-prefix warm replanning. Research dataset restrictions
remain; no unseen expansion, seven-day confirmation or universal superiority
is inferred. The earlier dynamic cohort's unset resource limits are unchanged
historical evidence, not retroactively upgraded by this new wrapper.

| Actual record under dynamic-empty-anchor-screen01 | SHA256 |
| --- | --- |
| COMPARISON.json |7c1da5223d37a5491ae7c8c3d878b81d7872ebcc1758585404d5c0e894b02a5a|
| RECEIPT.json |d139fec6e3a18f774dcc729fa8870fe82d37000fb6c65ac28aaa0aa3a61750a7|
| PLAN.json |030330ba982e8f33ba04b0a6937b320bd2d7a767f0549938a49dda758ddc494a|

The ordinary candidate is0cde1b609289e03a7d0ffd805475f7e8b080c4f0dc7b3ed4ebd8de6c79522b6c,
parent fd17d4fef779272e8d407189e6627e7fb793f96d98e2cb555b9b532d0e1aea57,
and HGS7ace54f0a2dd5f7211963fa955361e0f83256bb8ebdb4e24129518f3cb3f9361.
Raw plans, controller output/resource data, epoch problems/hints/solutions,
world replay checks and process receipts are retained. Scoped cleanup and
independent source review required no further change. This candidate stops.
