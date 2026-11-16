# Round5 exact cross-route assignment experiment

The frozen 0.3.3 release is SHA256
`440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d`.
Native HGS is SHA256
`7ace54f0a2dd5f7211963fa955361e0f83256bb8ebdb4e24129518f3cb3f9361`.

Every candidate configuration must run the complete seven known simulated days
before selection. The four previously declared validation days are also retained
for the frozen candidate; they are now known datasets rather than blind holdouts.

| Original instance context | Known day seeds | Validation day seed |
|---|---|---|
| ORTEC 458 / 0bdff870 |17|71|
| ORTEC 258 / 00c5356f |13,31|79|
| ORTEC 327 / 02182cf8 |23,43|83|
| ORTEC 313 / 0797afaf |11,53|89|

All use CPU16, the unchanged original controller/environment, 3 second controller
epochs and 1 second static allocation, due-neighbor threshold0.35, original
directed integer matrices, capacities, services, windows and singleton hints.
The example CLI parses, builds a feasible seed and searches inside that same
clock, then canonical and original external validators verify the published
solution. No HGS plans, future observations or offline assignment diagnoses are
supplied to the optimizer. Timing includes the original controller process.

Variant01 is fixed before its first campaign: population20, education20ms,
bootstrap40ms, existing route crossover/rich moves/ruin-regret/diverse
construction/late acceptance/route cover enabled; SWAP* and separate pools off.
Its new exact assignment slice is8ms every4 offspring, at most14 jobs drawn from
two or three related routes, plus one idle physical vehicle when the two-route
case permits. The exact joint partition can use fewer of these vehicles and
retains the actual objective's fixed vehicle cost.

The all-subset elementary-route DP keeps a nondominated frontier of distance and
earliest departure for each (customer subset,last node). Routes are never pruned
because a hypothetical prefix depot return fails. A deadline/arena guard aborts
without changing the incumbent. Once all subset routes complete, a symmetric
least-uncovered-bit, fleet-bounded partition DP enumerates the assignments.
Every completed group optimum is cached by its exact membership and available
vehicle count; overlapping groups can propagate assignments repeatedly.

All adverse campaigns and intermediate candidates remain in this folder. The
raw research instances remain under their original CC BY-NC4.0 terms.

Variant02 keeps the same caps and exact operator but uses a separate seeded
assignment RNG and adds the best32 negative-reduced-cost subset routes to the
global route archive. Customer prices are a feasible restricted-master dual,
constructed by monotonically raising a customer price by minimum incident-column
slack. New columns are independently exact/feasible routes; the existing global
cover search can therefore combine changes across several overlapping groups.
This addresses the limited immediate gains from solving one small route group.

Fresh confirmation days are predeclared here before any of their observations
are inspected: 458/day61,258/day67,327/day73,313/day97. These will be run only
after selecting a frozen common configuration on the preceding eleven days.

Variant03 turns the whole-route group operator off after its weak01/02
campaigns. It adds a4ms selected-customer exact neighborhood every8 offspring:
up to6 related nonempty background routes, up to8 flexible customers chosen
from bad deletion boundaries, and one idle recipient if available. Every
recipient preserves its background order while admitting every feasible
selected subset and insertion interleaving. A heterogeneous `O(m3^k)` partition
selects the joint reassignment, including actual activated/emptied/fixed costs.
All existing search settings remain as above, with a separate seeded RNG.

Variant04 isolates a selective aligned route crossover, keeping both exact
assignment operators off by default. A related parent-A cluster defines job
setU. Since parent-B routes are disjoint, choosingq routes by descending
`2*intersection(U,B_r)-size(B_r)` exactly minimizes customer symmetric difference
for that fixedq. Intact B routes replace the selected A slots; duplicates are
removed from the remaining A routes and displaced jobs use regret3 reinsertion
inside the original A physical route slots. Private infeasible offspring use the
existing education/repair; only canonically verified feasible incumbents publish.
No original HGS coordinates or competitor solutions enter this mechanism.

Variant05 performs best-of-two recombination before one education pass:
construct an OX-plus-penalized-Split child and an aligned route child under the
same current weights, then educate the lower penalized-cost child. Expensive
exact01–03 neighborhoods stay disabled. It also corrects a concrete incumbent
loss: a feasible incoming education state is captured before local moves, so a
better child already at a local optimum cannot disappear without acceptance.
A targeted zero-improving-move regression covers that correction.

The next untouched confirmation days are458/101,258/103,327/107,313/109, declared
in CONFIRMATION_NEXT.md before any05 selection. Development uses the original
seven known plus previously seen71/79/83/89; no new confirmation data is read.
