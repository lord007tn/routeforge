# Cyclic seam rescue: feasible partitions, weaker final routes

Root execution, 2026-10-18. The candidate is rejected for promotion. All eight
fresh seed77 outcomes validate, but rescue loses to its eight-route parent and
FILO2 at both sizes. This is a capacity-only CVRP screen; passenger, pickup/drop,
weather and live-state checks do not explain this static quality gap.

| Stops | Seam candidate | Eight-route parent | Quiet15 | FILO2 | Candidate minus FILO2 |
| ---: | ---: | ---: | ---: | ---: | ---: |
|5000|134562|134259|134690|134113|+449 (+0.3348%)|
|10000|244383|244000|243497|242117|+2266 (+0.9359%)|

All arms have the same complete30s wall/CPU caps, pinned CPU4, one worker and
8GiB limit. Original business data, seed77 and the Rust one-million iteration
ceiling are fixed. Native search, conversion, original-model replay and
canonical publication are charged. This is equal resource ceilings, not equal
consumed CPU: the Rust arms finish at their iteration ceiling in about27–28s;
FILO2 uses about28–29s. The exact
eight-case report (`../../results/competition-round5/tour-search/route-seam-ghent2-77/summary.json`)
retains each wall/user/system/RSS receipt and ordered family identity.

The independent saved auditor result (`../../engines/tour-search/verification/seam-saved-audit-attempt01.json`)
admits8/8 outcomes,208 source entries,126 per-arm artifacts and589 SHA checks.
It replays original full plans and native orders, not just the reported cost.
The registered decision is `stop_no_both_size_quality_win`. Saved terminal
observations show all eight original owned groups and the wrapper group absent;
later replay does not claim a fresh OS observation. This is one development
seed on two related Ghent2 inputs, not a multi-seed ranking.

## What the new math actually changes

The [shared Split derivation](linear-split/README.md) gives exact minimum cost
for one nominated order and a limited fleet in O(k n). It does not find the
best customer order. This revision runs an exact cyclic capacity-feasibility
classifier only after the original order has no feasible contiguous partition.
If some rotation fits, a depot-break heuristic selects one seam and exactly one
more cost decoder runs. The seam classifier is exact for feasibility; its
choice among feasible seams is not an exact global routing optimum.

| Actual work |5000|10000|
| --- | ---: | ---: |
|Regional attempts|539|635|
|Original order infeasible / seam calls|413|590|
|Rescued orders|393|550|
|No feasible cyclic seam|20|40|
|Actual exact decoder calls|932|1185|
|Completed regional partitions|519|595|
|Parent completed partitions|217|49|
|Maximum selected routes|8|8|
|Maximum selected jobs|858|847|

Both candidates report zero decoder errors, domain/materialization refusals and
seam/decoder/private-polish deadlines. `rescued` means a fully materialized,
cost/coverage/capacity-replayed proposal, not an accepted global improvement.
The old refusal counter includes the original infeasible event even if rescued.
Counts across different trajectories are descriptive, not paired counterfactuals.

## A source-confirmed interaction and a bounded next hypothesis

In `cross_route_cvrp`, a successful regional repartition suppresses ordinary
ruin/reconstruction for that iteration. The existing regional publisher checks
feasibility and exact cost but does not require improvement over the old selected
region. Later local moves and annealing can retain a worse working basin.
Thus adding393/550 feasible regional proposals also replaces ordinary proposals;
it is not merely removing wasted decoder work. This control flow is confirmed
by source. It is not a causal attribution of the final +303/+383 parent loss.

A next narrow experiment could carry an explicit rescued flag, compare the
polished rescued region against the old region, and return false on no gain so
ordinary ruin resumes. On rejection, rows, owners, loads, versions, journal and
RNG should remain unchanged at fallback entry. Extra elapsed work would still
be charged and can change temperature, iteration progress and later history.
This greedy-rescue experiment is **proposed, unimplemented and unbenchmarked**;
there is no promise it will beat ordinary perturbation or FILO2.

## Source, build and checks

Build02 compiled and passed37 native tests but failed strict Clippy on the
private enum name `NoFeasibleSeam`. Its original failed receipt and source are
retained; no quality run used it. Build03 changes that name to `NoFeasible`,
passes37 optimized native tests, formatting and strict Clippy, and supplies
the executed candidate. Both copies happen to have the same binary SHA256:
`f83686176862a39d71d9ce6d968aa94006f3513993befd765fc7bec84aaf4200`.
This is not a clean reproducibility claim. The
build03 admission (`../../results/competition-round5/linear-regional-build-03/optimized-artifact-admission.json`)
binds the frozen Quiet15 base, changed cross/helper files,28 source pins,
25 actual Rust dependencies and optimized non-test artifact. Parent build01
and its target remain intact.

All154 verification tests pass, including nine new saved-auditor fixtures.
The actual tiny CLI/canonical preflight also passes, but does not activate
regional rescue or prove scale. No runtime selector, public release or rich
constraint admission has been broadened.

Git's whitespace check reports one trailing blank line in the frozen
`seam_screen.py`. Its executed bytes and literal audit hash are preserved;
the remaining task-owned source/doc whitespace check passes.
