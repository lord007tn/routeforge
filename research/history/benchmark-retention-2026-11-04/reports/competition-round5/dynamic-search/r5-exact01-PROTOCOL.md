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
