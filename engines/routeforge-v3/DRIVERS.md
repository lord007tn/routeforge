# Driver calendars and handovers

`driver_policy` is optional. When present, every vehicle has an explicit initial
driver and an ordered, optional chain of replacement drivers. Driver IDs are
globally exclusive across those chains. The engine rejects reusing a driver on
another vehicle or later in a chain because it does not yet route drivers or
prove their positioning between vehicles.

```json
{
  "driver_policy": {
    "drivers": [
      {"id":"day", "working_windows":[{"start_s":0,"end_s":28800}],
       "forbidden_windows":[{"start_s":14400,"end_s":16200}]},
      {"id":"evening", "working_windows":[{"start_s":25200,"end_s":54000}]}
    ],
    "assignments": [{
      "vehicle_id":"truck-1", "initial_driver_id":"day",
      "handovers":[{
        "id":"evening-relief", "to_driver_id":"evening", "location":17,
        "window":{"start_s":25200,"end_s":28800}, "buffer_s":900,
        "replacement_ready_at_s":25200
      }]
    }]
  }
}
```

All clocks use the problem's existing time origin. Effective work intervals are
the union of working windows after subtracting forbidden windows. Driving,
customer service, refuelling work and handover work must fit entirely within one
effective interval; a service operation cannot pause across a forbidden period.
Waiting while parked is allowed outside working intervals and continues route
duration, cargo exposure and applicable idle fuel. A road closure's oracle wait
is conservatively treated as part of the driving operation; the scheduler can
instead insert a parked wait before departing.

The scheduler branches on the next declared handover and routes the vehicle to
its declared location. Both drivers must be available for the full positive
buffer, and the replacement must already be ready at that location. The host
supplies that readiness fact; the engine does not infer driver transport from
the vehicle route. The emitted `driver_handover` visit carries `handover_id` and
the incoming `driver_id`. Other visits carry the driver in control. Explicit
`driver_wait` visits represent parked waits before a subsequent drive. Cargo
load is unchanged by either visit. Independent replay reconstructs every leg,
clock, load and fuel level and verifies both calendars and the handover buffer.

## Passenger groups

A driver may declare `allowed_passenger_groups` (`male`, `female`,
`unspecified`); omitted means every group and an empty list means no
passengers. A passenger is onboard only while a driver permitting that group is
in control: their pickup needs a permitting driver, and a handover needs an
incoming driver permitting every passenger still onboard. Vehicle eligibility
keeps a passenger job only for vehicles where some assigned driver permits its
group. The scheduler places the handover so these hold, the verifier checks
them at every activity and handover, and a live observation of an onboard
passenger the current driver may not carry is rejected.

```json
{"id":"day", "working_windows":[{"start_s":0,"end_s":28800}],
 "allowed_passenger_groups":["female"]}
```

Declared handovers are an ordered opportunity chain, not mandatory visits after
a route is already finished. Search uses the normal bounded schedule beam;
failure to find a route does not prove mathematical infeasibility.

## Live observations

Every vehicle observation under an active driver policy includes
`current_driver_id`. Replanning additionally accepts `completed_driver_handovers`
with the observed vehicle, handover ID, outgoing/incoming driver IDs, location,
service start and departure. These records must form a prefix of the declared
chain. The compiler checks their buffer and historical overlap, then starts the
residual route with the observed current driver and remaining handovers. It
never treats a previous plan as proof that a swap occurred.

The full updated world retains completed handover definitions and historical
calendar intervals. A session retains completed records and their driver,
location, buffer and readiness semantics and rejects removal or rewriting. It
also retains the original initial driver; a driver identity change requires an
explicit completed handover. Updated future unavailability may make required
onboard work non-dispatchable, which is returned as a diagnostic result rather
than silently moving the cargo to a different vehicle. The host must still
provide durable revision fencing and authenticated observations.

## Driving and rest rules

A vehicle (for its driver, declared or not) or a declared driver may carry
`rest` rules; a driver's own rules replace the vehicle's. The fields express
the core of EU Regulation (EC) No 561/2006 and similar hours-of-service rules:

```json
"rest": {
  "max_continuous_driving_s": 16200,
  "break_s": 2700,
  "max_daily_driving_s": 32400,
  "daily_rest_s": 39600,
  "waiting_counts_as_rest": true,
  "driven_since_break_s": 0,
  "driven_today_s": 0
}
```

Only driving counts: the replayed `driving_from_previous_s` of each leg. A
break is a stationary period without work of at least `break_s`; it resets the
continuous clock. A period of at least `daily_rest_s` resets both clocks. Breaks
are explicit `rest` visits, parked `driver_wait` visits, and, while
`waiting_counts_as_rest` (the default), waiting for a service window. Service,
refuelling, handovers and road-closure waits are work or travel, never breaks.
`max_daily_driving_s` and `daily_rest_s` are optional; a daily rest needs a
daily limit, and a daily limit without a daily rest is a hard cap.
`driven_since_break_s` and `driven_today_s` carry the clocks into the plan, for
example from a tachograph at a live replan; they default to zero.

When the next leg would exceed a limit, the scheduler takes a `rest` visit at the
current location first: a break, or a daily rest when the daily limit binds.
Pauses are taken as late as possible, so later window waits can absorb them; this
is a greedy rule, not an exhaustive break-scheduling search, and a single leg
longer than the continuous limit is unservable (no en-route rest areas are
modelled). The engine is off during a `rest` visit, so it burns no fuel. A
handover starts the incoming driver's clocks from its rules. The fleet kernel
times these rules natively; when a refuelling detour would exceed a limit, it
rests before leaving for the station. The independent verifier replays both
clocks across every visit.

This is a scheduling model, not a jurisdiction-specific hours-of-service
certification: reduced or split breaks, weekly limits, extended daily driving,
duty-time limits and separate driver relocation are not modelled.
