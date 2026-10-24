# Fleet optimization research objective — 2026-10-19

This is the revised project objective requested by the owner. It supersedes
competitor CVRP wins as the primary acceptance criterion. Earlier experiments,
including unsuccessful comparisons and rejected timing comparisons, remain evidence.

Build an efficient, independently checked Rust engine for static planning and live
fleet replanning with passenger eligibility and simultaneous nonmixing; incompatible
and mixed cargo; declared refrigeration and cargo exposure constraints; service
times; driver calendars, restrictions and handovers; split consignments across
vehicles; and traffic, weather, GPS, stop and capacity updates. Allow explicit
business choices between service, projected profit, time and operating cost.

Preserve mathematical definitions, assumptions, primary references, experiment
protocols and failures for possible future publications. Distinguish established
methods from our engineering choices and untested hypotheses. No novelty claim is
made by this objective.

Use deterministic fictional operational scenarios from hundreds to millions of
input records. Report generation, ingestion, verification and optimization scale
separately. A million events is not a million simultaneously optimized stops.
Develop provider-neutral interfaces, including a saved Google Routes response
adapter, suitable for a fleet SaaS without coupling the solver to network services.

## Acceptance rules

1. Hard constraints and physical observations take precedence over any economic
   objective. Neither revenue nor search speed buys an invalid dispatch.
2. Return verified complete/partial plans and explicit rejection diagnostics.
   A failed heuristic search is not a mathematical proof of infeasibility. Some
   inputs are contradictory; no solver can make every such input feasible.
3. Preserve observed owner, load, completed activities and accepted commitments
   across updates. Impossible capacity/equipment updates need an explicit recovery
   operation; they must not erase freight or silently move it to another truck.
4. Separate projected revenue from earned/accounted revenue. State currency,
   integer monetary precision, bundle completion semantics and cost units.
5. Evaluate split-consignment economics over the whole fleet, once per contract.
   Multiple child jobs do not create multiple copies of the same contract reward.
6. Freeze input revision, provider coverage and content hashes. Unknown travel is
   not evidence of an unreachable road. Reject stale or incomplete dispatch data.
7. Publish actual measurements, CPU/time/memory budgets, validation results and
   limitations. Competitor comparisons are useful diagnostics, not this objective.

The application goal widget still holds the prior unfinished benchmark goal. Its
available API can change status but cannot edit or resume that objective; creating
a replacement was rejected. We have not marked the old goal achieved. This file
records the requested scope while implementation continues.
