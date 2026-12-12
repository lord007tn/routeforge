# Live optimization contract

The engine optimizes the remaining work from an explicit observed boundary. It
does not derive physical load, completed work or a current road position from an
old planned ETA. Run `python3 examples/live/demo.py --engine
engines/routeforge-v3/bin/routeforge` from the laboratory root for a complete
initial-plan, actual-pickup, congestion/rain and new-booking example.

## Stateless request

`routeforge replan request.json result.json` consumes these top-level fields:

| Field | Meaning |
|---|---|
| `schema_version` | Optional, defaults to 1. |
| `revision`, `previous_revision` | New revision and optional earlier revision; the latter must be smaller. A standalone request does not retain a previous invocation. |
| `now_s` | Observation time, on the same seconds origin as all windows. |
| `problem` | Full updated canonical model, including original definitions of completed activities. |
| `previous_solution` | Optional stable-ID scheduling hint. Old timings and costs are recomputed. |
| `vehicle_states` | Exactly one observation for every declared vehicle. |
| `completed` | Actual vehicle/job/activity/place/departure facts. |
| `cancelled_job_ids` | Explicit future cancellations. Onboard work cannot disappear through cancellation. |
| `committed_prefixes` | Accepted next activities, including their chosen place. |

A vehicle state contains `vehicle_id`, `location`, `available_from_s`, optional
`fuel_l`, `distance_consumed_m`, `stops_consumed`, optional `route_started_at_s`,
`visited_locations`, `onboard`, and optional `available` (default true). Each
onboard entry names a job and its remaining load vector; its optional
`pickup_departure_s` must agree with completed history. A completed record names
`vehicle_id`, `job_id`, `activity_id`, `place_index`, and actual `departure_s`.
Each commitment names a vehicle and an ordered list of
`{job_id, activity_id, place_index}` objects.

Availability cannot precede `now_s`; loaded vehicles must be available exactly
at `now_s` within the model tolerance. Supply a virtual travel node for a
mid-road position. Partial service/refuelling progress is not inferred. Marking
a loaded vehicle unavailable cannot silently transfer its passengers or cargo.

The compiler removes completed activities, carries actual onboard load and
pickup deadlines forward, pins partially completed work to its owner, subtracts
consumed route budgets and retains visited places. Departed vehicles cannot
receive fresh depot-loaded cargo unless they declare a `reload`: such cargo then
loads at their next reload. Commitments fix activity order and chosen places;
supplied new travel conditions may still change their future ETA. Driving and
rest state is the host's to supply, like a tachograph reading: the `driven_*`,
`*_left` and `*_taken` fields of the rest rules in `problem`; the compiler does
not infer driving time from completed history.

The result includes `revision`, `observed_at_s`, `source_problem_type`, the
compiled `residual_problem`, `solution`, `audit`, `timings`, and `warnings`.
Residual planning uses the general profile even when the original was DARP:
the original pickup may now be completed. `validate-replan request.json
result.json` independently reconstructs this transformation, compares the
residual model strictly and replays the plan. Round-trip accurate floating-point
parsing preserves fractional observed clocks through JSON serialization.

## Stateful JSONL session

Run `routeforge stream`. Each input line is one JSON command; each output line
is its reply. Embed full JSON objects in these command envelopes:

```json
{"command":"initialize","event_id":"start-1","revision":1,"problem":{}}
{"command":"replan","event_id":"event-2","base_revision":1,"request":{}}
{"command":"snapshot"}
```

The empty objects above indicate where the full problem/request belongs and
are not executable fixtures. The runnable demonstration produces valid input.

A session rejects a stale base revision, backward observation time, conflicting
reuse of an event ID, removal/rewriting of completed history, and silent removal,
reordering or place changes in remaining commitments. A commitment may be
extended or consumed by actual completion; no explicit release operation exists
yet. The selected location ID is retained across full-model updates, including
the completion event; replacing the location behind the same array index is
rejected. Future windows and travel forecasts may still change. The last 1,024 accepted event fingerprints support duplicate detection;
this is a bounded in-memory cache, not durable exactly-once delivery.

If a consistent newer observation cannot be replanned, the old plan remains
available for inspection and is marked stale. Snapshot `dispatchable` is false,
`plan_current` is false and `unapplied_revision` names the failed revision.
An older revision or observation cannot clear this state. Retry the failed
revision with a corrected complete snapshot, or submit a newer one. Rejected
malformed/stale commands do not change accepted history.

Canonical physical preparation and custody-continuity checks precede planning.
Once those checks accept actual completed activities, driver handovers, cargo
origins and odometers, those facts remain append-only even if subsequent search
fails. The planning revision, solution and newly requested future commitments
publish only with a verified result. Invalid observations freeze no new facts.

Successful optimization can still return a feasible partial plan. Inspect
unassigned work and dispatchability. Missing mandatory onboard/accepted work
always prevents dispatch. The audit reports retained/reassigned/new assignments,
lost previous assignments and changed successor edges.

## Plan stability

A replan that starts from `previous_solution` prefers to keep each job on the
vehicle that plan gave it. The fleet kernel's search pays
`problem.config.reassignment_cost` objective units for every job served on
another vehicle, so a job changes vehicle only when that saves more than the
price, or when coverage requires it. When the field is absent the price is a
tenth of the previous plan's mean cost per remaining job; `0` switches the
preference off and optimizes cost alone.

The price is never part of `objective_cost` or any reported total, and it never
outranks coverage: required work first, then unassigned priority and count.
Jobs whose previous vehicle is gone, unavailable or no longer eligible move
freely. The order of stops on a vehicle is not priced; `changed_successors`
still reports it. Interchangeable vehicles count as different vehicles. The
search of the scheduler path (`ROUTEFORGE_KERNEL=0`) does not apply the price;
the choice between its workers, components and transfer rounds does.
[Measured effect](../../docs/results/0.7.0/README.md).

Commands execute sequentially under a single owner. A host supplies durable
events, process supervision/coalescing and atomic compare-and-publish of the
observed revision. In-library timing excludes JSON I/O; a five-second search
budget is not a five-second end-to-end deadline. Supplied traffic/weather
snapshots are modeled inputs, not a live-provider integration.
