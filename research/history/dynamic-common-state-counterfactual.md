# Dynamic common-state counterfactual: target and completed diagnostic

The full goal still includes HGS on dynamic requests. The static savings/chain
kernel supplies no evidence of that capability. Source-only inspection of the
the earlier complete HGS-priced dispatch screen identified a precise dynamic
diagnostic, without inventing a causal explanation from different workloads.

## Original target from the retained HGS-priced screen

The retained day458, seed17 episode first diverges at epoch1. Both joint and
due-neighbor policies dispatched zero at epoch0, then observe199 open requests
and19 mandatory requests. Joint dispatches all199; due-neighbor dispatches182
and defers17. Their immediate execution costs are147986 and130403, respectively.
The complete-day costs are436425 and429569, a6856 loss for joint.

The17 extra immediate joint IDs are:

`17,25,26,28,40,42,62,70,74,81,82,116,123,157,179,184,194`.

The joint restricted master proves its sampled-model optimum at scaled939052,
equal to its all-current floor. Its mandatory-current floor is1122078. Modeled
immediate routing cost149515 is subsequently improved by execution HGS to147986.
The retained decision is a model/policy choice from a common observation.
Restricted optimality does not certify the correct action under true future
arrivals.

The immediate cost difference serves different request sets; it cannot measure
same-work route quality or the causal effect of deferring those17 requests.
At that point there was no retained counterfactual forcing joint to dispatch
the same182 IDs. The completed intervention below now supplies that diagnostic.

The registered diagnostic forks the epoch1 common state, overrides this joint
dispatch subset to the recorded due-neighbor182, and continues the unchanged
joint policy on the identical exogenous arrival stream. It includes a fresh
joint baseline and a fresh due-neighbor control, retaining all three full
episodes. The actual existing budget is one CPU16/thread and3s observed epochs;
HGS-priced planning has a1.40s cap and execution HGS receives the remaining
observed budget after existing reserves. The previous “1s routing budget”
description was inaccurate: the frozen epoch1 execution receipt records an
approximately1.26s native allocation and CLI limit2. The new
protocol (`../../engines/dispatch-search/verification/counterfactual-protocol.md`)
preserves that actual allocation rather than imposing a new fixed1s limit.
The dynamic protocol did not impose
the static8GiB/per-world CPU cap; it must not be described as though it did.
This is an action diagnostic, not a new general policy or
an established HGS win. Subsequent policies must select from the live current
observation without future-arrival leakage or recorded competitor actions.

Evidence is under
`results/competition-round5/dispatch-search/hgs-integer-development-458/`:

- `summary.json` lines66–70 and195–199: dispatched counts and replayed epoch costs.
- `seed-17/joint/lookahead/tmp/epoch-01/receipt.json` lines6004–6006,6068,6078,6093,6332–6333:
  restricted objective, floors, execution and counts.
- Both `actions.json` files and joint epoch1 `observation.json`: exact subsets and replay state.

## Completed three-arm diagnostic

The fresh receipt (`../../results/competition-round5/dispatch-search/common-state-458-epoch1-01/summary.json`)
and revealed-world replay (`../../results/competition-round5/dispatch-search/common-state-458-epoch1-01/world-validation.json`)
record all three complete valid episodes, identical exogenous arrival streams,
494/494 requests served per arm, zero hard violations and passed source/input/
binary postflight. Every observed submission passes the unchanged3s deadline.

| Arm | Epoch1 dispatched | Epoch1 driving seconds | Complete-day driving seconds |
| --- | ---: | ---: | ---: |
| Fresh joint baseline | 199 | 146954 | 433424 |
| Forced recorded subset, then joint | 182 | 130893 | 442804 |
| Fresh due-neighbor | 182 | 131067 | 430233 |

Both joint arms reach the same registered full observation SHA-256,
`a9abff9f1954833abce773f65a9498a68205c1ac4669ffa6e33a24c7f9effed7`.
The override executes exactly once, and its submitted182 IDs equal the recorded
target. The fresh due-neighbor epoch1 action also selects that exact subset.
All later joint decisions use the unchanged joint policy on their observed
states. The forced arm remains explicitly labeled diagnostic rather than
pretending its changed action is the original master's optimal decision.

The execution seed consists of14 filtered joint-selected routes, all feasible.
No infeasible-deletion singleton repairs or missing-target singletons are used.
The seed cost becomes137527 and native HGS improves it to130893. The baseline
seed remains149515 and improves to146954. Unrestricted sampled-master objectives
are939052 in the baseline and938768 in the intervention run; fresh time-bounded
estimation did not produce identical sampled search histories. These figures
are retained in each epoch1 receipt and the intervention event log.

The forced arm saves16061 immediate seconds while serving17 fewer requests,
then costs25441 more over its later epochs, for a9380 full-day deterioration
against fresh joint. This is not a same-work immediate routing comparison or
a pure isolated causal effect of17 deferrals: execution seeds, time-limited
search histories and later observed-state decisions differ. At epoch2 the
forced joint policy dispatches all107 open requests for98901; fresh due-neighbor
dispatches100 of107 for83007, while baseline joint dispatches12 of90 for29987.
Changing only the first dispatch subset does not reproduce the continuing
due-neighbor policy.

The observed result rejects this particular intervention as a quality
improvement. It does not prove that deferral is harmful in general, identify
the cause of the full HGS gap, or establish a deployable policy. Resource and
strict timing details are in the
dispatch result report (`../../engines/dispatch-search/verification/RESULTS.md#common-state-epoch1-intervention-day458-seed17`).
Five focused unit tests pass; source cleanup/review found no remaining blocker.
Older observations, failed cohorts and raw frozen evidence remain unchanged.
