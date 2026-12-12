# Observed pickups, congestion, rain and a new booking

This is a small **synthetic** executable scenario, not a live weather feed or customer operating trace. Two buses have already picked up one passenger each. The update introduces congestion, rain and a third booking while preserving the two accepted next drops.

From a Linux/WSL shell, after building the engine:

```sh
python3 examples/live/demo.py --engine engines/routeforge-v3/target/release/routeforge
python3 examples/live/session_demo.py --engine engines/routeforge-v3/target/release/routeforge
```

Run from the repository root. The first script writes `initial.problem.json` and `update.request.template.json`, solves and independently validates the initial plan, inserts it into the update request, then runs `replan` and `validate-replan`. The second exercises actual JSONL initialization, replanning, duplicate detection, rejection of a replaced accepted stop location, and a current dispatchable snapshot. Generated evidence stays inside this folder's `generated/` subfolder. Running the first script without `--engine` only regenerates the two input fixtures.

The update is a complete authoritative problem snapshot plus observations. It uses stable job and activity IDs to remap the prior plan, rather than reusing stale array indices or timestamps. Keep original job definitions for every activity in the completion history. Do not feed the previous *residual* problem back as the original problem: lifetime budgets would otherwise be subtracted twice.

`vehicle_states` must cover every vehicle and specify actual remaining fuel, location, already consumed distance/stops, route-start time, visited places and the load owned by each onboard job. Coordinates between road nodes require an explicit travel-oracle location and corresponding travel data. The engine does not invent a road connection from an arbitrary GPS point.

For a vehicle with onboard load, `available_from_s` must equal the request's `now_s`. Future availability is rejected because it would otherwise skip onboard waiting fuel and elapsed ride time. Future availability is allowed for an empty vehicle waiting for its shift. In-progress service/refuelling must reach a safe observation boundary; this version does not infer how to interrupt it.

`completed` records are immutable observations, ordered by actual departure within each vehicle. Ride deadlines use actual pickup departure, including already elapsed onboard time. Completed visits are never routed again or replayed against current traffic. `committed_prefixes` locks the vehicle, activity order and customer place; service times may adjust inside legal windows, and necessary refuelling may occur between committed customer activities.

The replan result contains a residual problem and solution suitable for independent replay, the original profile name, state revision and churn audit. Costs describe future travel/service only. The existing global per-vehicle objective still charges a vehicle when used in the residual plan; differential activation cost for a vehicle already operating is not modeled separately.

`timings` measures residual preparation, the entire solver call, an additional independent route replay, audit generation and total in-library replanning. The solver call includes its own model checks, eligibility/seed setup and final verifier. CLI parsing and serialization require external process timing.

`solution.dispatchable` is false whenever an onboard/committed obligation is unassigned, even when ordinary partial plans are allowed. A breakdown therefore produces a diagnostic result; this version does not silently transfer onboard passengers. Cancelling an active/onboard job is rejected. Retain its required drop or model a recovery operation explicitly.

Revision numbers in a standalone request/result are metadata. An external state owner must atomically reject stale publication. Use the engine's session interface when applying a sequence of updates in one process; restarting that process requires restoring authoritative state externally.

Within one session, completed records and their load/place/service definitions cannot be rewritten. Accepted customer prefixes must remain an exact prefix of subsequent commitments until the corresponding activities complete; new commitments may extend that prefix. There is currently no explicit release API for withdrawing an accepted commitment.

Unsupported observations fail explicitly: inconsistent loads/history, missing vehicle state or fuel, prior capacity/passenger violations, historical budgets already exhausted, active-job cancellation, and expired delivery alternatives that leave no legal window. Driving-duty breaks, transfers, charging queues and arbitrary preemption during service are not inferred.
