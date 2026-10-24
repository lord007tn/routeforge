# Empty-route pair operator: completed dynamic development screen

2026-10-17. All12 fresh worlds complete, with identical revealed streams and
dispatch sets, complete coverage and zero hard violations. The candidate has
the lowest aggregate cost, but misses the predeclared requirement to beat both
controls on every day. Decision: **NoAdvance**.

| ORTEC instance context / day seed | Revealed requests served | Candidate | Control fc716 | HGS |
| --- | ---: | ---: | ---: | ---: |
|458 /17|494|430482|431755|430233|
|258 /13|439|283511|282634|283502|
|327 /23|432|394978|396206|394209|
|313 /11|453|321299|320824|322436|
|Total|1818|1430270|1431419|1430380|

Costs are official replay driving-second proxies. The candidate gains110s
against HGS (-0.00769%) and1149s against fc716 (-0.08027%). It wins1/4 days
against HGS and2/4 against fc716. These small development totals do not establish
consistent superiority or statistical significance. No day, seed, loss or
control outcome was discarded or replaced with a previous run.

Each world used CPU16 and one native thread, epoch allowance3s and the retained
1s static solver allocation. The outer coordinator used CPU21. Both Rust arms
received identical problem/hint bytes at each nonempty epoch and the exact full
native configuration: population20, education20ms, bootstrap40ms and seed1.
Native canonical validation and fresh official world replay both passed.
HGS retained its original wall-clock mode and vehicle setting. Nominal
allocations and affinity match; optimizer-only CPU consumption is not identical.

| Day | Candidate full-process CPU s | Control CPU s | HGS CPU s |
| --- | ---: | ---: | ---: |
|458 /17|5.20|5.17|5.29|
|258 /13|5.18|5.19|5.26|
|327 /23|5.17|5.15|5.24|
|313 /11|6.17|6.14|6.29|

These GNU-time values include each controller process and its descendants.
Candidate wall times span6.53–7.94s. These are process measurements, not native
phase timers or speed-to-quality comparisons. Physical-host isolation was not
established.

The ordinary candidate ELF is
`fd17d4fef779272e8d407189e6627e7fb793f96d98e2cb555b9b532d0e1aea57`;
control is `fc716d4fddc3165349463bab69c1a1374955c4166e93cb91aafc15a766280153`;
HGS is `7ace54f0a2dd5f7211963fa955361e0f83256bb8ebdb4e24129518f3cb3f9361`.
The new operator had separately passed11 native and five Python component
tests. Its ordinary build was separately source/profile bound. No
phase-specific counter exists in that ordinary executable, so this quality
screen does not prove how often the empty-pair operator ran, installed a move
or contributed to feasible-best capture. Aggregate accepted/relocate counters
cannot answer those questions.

The final `../../results/competition-round5/dynamic-empty-pair-screen03/COMPARISON.json`
has SHA256 `04a916c8182484a06918cebf9869588d1f3120eedb47e0b9ed738157be12a46b`.
The final `../../results/competition-round5/dynamic-empty-pair-screen03/RECEIPT.json`
has SHA256 `aa31a216c9aed4a36d7afb6e536a1c3f08f29ea4998771bf1fb825b9f0ddcde6`.
It records passed execution, NoAdvance,17353 unchanged watched files and all
four private groups reaped/empty. Root observed external session59511 terminal
and reaped with exit0 at15:10:36UTC. No compiler, test or other native experiment
ran concurrently.

This uses four previously seen cold-depot wave worlds. It does not establish
moving/onboard/locked-prefix equivalence, live traffic/weather quality or
5k–10k dynamic scale. The full seven-day/five-backend gate, replication,
unseen confirmation and promotion were not executed. Earlier unexecuted v1/v2
drivers remain preserved; v3 binds the actual benchmark venv with NumPy and
states full initial/final versus critical between-day hashing explicitly.
The default and existing controls remain unchanged.
