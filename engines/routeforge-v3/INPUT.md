# JSON contract, schema version 1

The CLI accepts one canonical JSON problem. See `examples/quickstart.json` for another complete input and `src/model.rs` for the exact serialized types. Unknown fields are rejected. Omitted optional limits mean no limit; `null` is accepted for optional fields. An explicit empty allowed-ID list means no eligible IDs.

## Units and identifiers

- Distances are metres; durations, windows and timestamps are seconds from one common nonnegative origin. Use UTC epoch seconds or one explicitly chosen planning origin consistently.
- Fuel is litres; distance consumption is litres per kilometre and idle consumption litres per hour.
- `locations` contains unique strings. Vehicle start/end, place locations and condition arcs use zero-based indices into it.
- `resources` contains unique dimension names shared by capacity/load vectors. Use the exact name `seats` for passenger policies; seat quantities are integers. Other dimensions can represent weight, volume or wheelchair spaces.
- Vehicle, job and station IDs are unique within their kind; activity IDs are unique within a job. No location is geocoded or guessed.

This complete synthetic delivery input uses defaults for omitted fields:

~~~json
{
  "schema_version": 1,
  "problem_type": "GVRPMTW",
  "locations": ["depot", "customer"],
  "resources": ["weight_kg"],
  "travel": {
    "kind": "synthetic_euclidean",
    "coordinates_m": [[0, 0], [1000, 0]],
    "speed_mps": 10
  },
  "vehicles": [{
    "id": "van", "start": 0, "end": 0,
    "shift": {"start_s": 0, "end_s": 3600},
    "capacity": [100]
  }],
  "jobs": [{
    "id": "delivery", "initial_load": [20],
    "activities": [{
      "id": "drop", "kind": "delivery", "load_change": [-20],
      "places": [{
        "location": 1, "service_s": 60,
        "windows": [{"start_s": 0, "end_s": 3000}]
      }]
    }]
  }]
}
~~~

## Profile selection

`problem_type` is optional and defaults to `GVRPMTW`. Codes are case-sensitive.

| Codes | Windows per alternative place | Additional profile rule |
| --- | --- | --- |
| `GVRPMTW`, `GVRPTW` | One or more | General model; GVRPTW is the historical multiwindow alias. |
| `SDVRPTW` | Exactly one | Site-dependent restrictions use the compatibility fields below. |
| `SDVRPMTW` | One or more | Same site-dependent model with multiple windows. |
| `DARPTW` | Exactly one | Seats, paired requests and explicit ride-time bounds. |
| `DARPMTW` | One or more | Same DARP requirements with multiple windows. |
| `VRPTW` | Exactly one | Every vehicle starts and ends at one common depot. |
| `VRPMTW` | One or more | Same common-depot rule. |
| `MDVRPTW` | Exactly one | Different depots/start/end locations permitted. |
| `MDVRPMTW` | One or more | Different depots/start/end locations permitted. |

All profiles honor supplied compatibility and shared resource constraints. SD means site dependent, not split delivery. [PROFILES.md](PROFILES.md) explains the exact DARP shape, complete compatibility examples and what the profiles do not cover.

## Travel

`travel.kind="matrix"` requires square `distances_m` and `durations_s` arrays matching `locations`. Each directed arc has both values or two nulls. Values are finite and nonnegative; diagonals are zero and positive distance requires positive duration. Asymmetric matrices are allowed. A null arc is unreachable.

A matrix is supplied data, not a routing engine. Vehicle-specific road access must already be resolved upstream or expressed through compatibility; there are no separate baseline matrices per vehicle class.

`travel.kind="synthetic_euclidean"` requires planar `coordinates_m:[[x,y],...]` and positive `speed_mps`. Optional `distance_rounding_m` is a finite positive increment: each edge becomes the nearest multiple of that increment, and duration is the resulting distance divided by speed. Omitted/null means no rounding. For example, `distance_rounding_m:1` expresses nearest-metre edge distances. Geographic latitude/longitude degrees are not planar metres. Output warns when synthetic travel is used.

## Vehicles and passengers

Required: `id`, `start`, `end`, `shift:{start_s,end_s}`, `capacity`.

Optional: `allowed_passenger_groups` (male/female/unspecified by default), `no_mixed_passengers` (false), `skills` ([]), `max_stops`, `max_places`, `max_distance_m`, `max_route_duration_s`, `fuel`, `rest` (driving and rest rules for the vehicle's driver; see [DRIVERS.md](DRIVERS.md#driving-and-rest-rules)), `costs` (per-vehicle cost rates) and `reload` (multi-trip routes), both below. Plans under rest rules contain `rest` visits: a stationary break or daily rest at the previous visit's location, or at a declared rest area (`rest_area_id`).

### Per-vehicle cost rates

`costs` replaces the objective's rates on this vehicle's route; every field is optional and defaults to the objective's:

~~~json
{"costs": {"fixed": 250, "per_distance_m": 0.0012, "per_duration_s": 0.008, "per_fuel_l": 1.9}}
~~~

`fixed` replaces `objective.per_vehicle` and is paid once when the vehicle serves any work. Rates are finite and nonnegative. Each route's `objective_cost` is priced at its vehicle's rates, and the verifier checks it. Specialised classic backends decline requests with per-vehicle rates; the general search plans them.

### Multi-trip reloads

`reload` lets a vehicle return to a depot to load the goods of its next trip:

~~~json
{"reload": {"location": 0, "service_s": 900, "max_trips": 3}}
~~~

`location` defaults to the vehicle's start, `service_s` (loading time per return) to zero, and `max_trips` (the first trip included) to unlimited. A job's `initial_load` is depot goods, loaded when its trip starts: at the start of the route for the first trip, else at the `reload` visit that opens the trip. Goods `already_onboard` ride from the start. A reload loads and never unloads; pickups stay on board until delivered. The fleet kernel splits each route into trips greedily: a trip loads the goods of the following jobs, in visiting order, while they fit with everything already on board. A vehicle with `depot_loading_allowed: false` (a live vehicle on the road) carries no depot goods on its first trip and loads them at its next reload. Depot goods with a cargo class, cargo lifetime or passenger group load at the start only. Requests with reloads are planned by the fleet kernel; reloads with driver handovers are rejected.

`max_stops` counts customer activities; `max_places` counts distinct chosen customer locations. Depot/refuel visits do not add to these counts. A customer at a depot still counts. Route duration is final arrival minus actual initial departure, including route waiting/service. A later departure can be chosen within the shift; predeparture idle time is not charged.

Example fuel object, with two resource dimensions:

~~~json
{
  "tank_l": 120,
  "initial_l": 80,
  "reserve_l": 10,
  "litres_per_km": 0.18,
  "idle_litres_per_hour": 0.8,
  "load_litres_per_km_per_unit": [0.001, 0.00001]
}
~~~

Load coefficients are optional; a supplied nonempty vector matches `resources`. Fuel values/coefficients are finite and nonnegative, with positive tank capacity and `reserve_l <= initial_l <= tank_l`. Without `fuel`, that vehicle has no fuel constraints. The model is an approximation supplied by the caller.

Vehicle-field examples:

~~~json
{"allowed_passenger_groups": ["male"]}
~~~

~~~json
{"allowed_passenger_groups": ["female"]}
~~~

~~~json
{"allowed_passenger_groups": ["male", "female"], "no_mixed_passengers": true}
~~~

`no_mixed_passengers` requires a `seats` resource and checks currently onboard positive counts. A bus can empty before serving another group. A job's label applies to all its passengers; use different jobs for different groups. Unlabelled positive-seat jobs become the distinct group `unspecified`; they cannot bypass a fixed male/female-only policy. Drivers in `driver_policy` may also declare `allowed_passenger_groups`; a passenger then rides only while a permitting driver is in control (see [DRIVERS.md](DRIVERS.md)).

## Jobs, alternatives and compatibility

Required job fields: `id`, nonempty `activities`.

Optional: positive integer `priority` (1), `initial_load` ([] means all zero), `passenger_group`, `required_skills` ([]), `allowed_vehicle_ids`, `forbidden_vehicle_ids` ([]), `max_ride_time_s`, `precedence`.

Each activity requires `id`, `kind` (pickup/delivery/visit), `load_change`, and nonempty `places`. Pickup changes are nonnegative, delivery changes nonpositive, and visit changes zero. Each load vector matches `resources`, and every job satisfies:

~~~text
initial_load + sum(activity.load_change) = 0
~~~

Initial load is already aboard at the start depot; use it for depot-origin deliveries. A pickup/drop shipment normally starts empty. The job's own carried load cannot become negative. All mandatory activities are served atomically by one vehicle; jobs cannot transfer between vehicles or leave residual load at the end depot. Add an explicit unloading activity when needed.

Each place has `location`, `service_s` (0), nonempty `windows:[{start_s,end_s},...]`, and optional `allowed_vehicle_ids`. Exactly one place is chosen per activity. Windows are inclusive service-start bounds. Service must finish before the shift ends; to require completion by a customer's closing time, subtract service duration when creating its service-start upper bound.

Compatibility is combined as follows:

- Job `allowed_vehicle_ids` omitted/null is unrestricted; `[]` permits nobody.
- Job `forbidden_vehicle_ids` wins over an allowed list.
- All job `required_skills` must occur in the vehicle's `skills`.
- A vehicle needs at least one compatible place for every activity. The scheduler skips incompatible alternatives and replay checks the chosen one.
- Supplied vehicle IDs must be known. Valid but mutually exclusive restrictions can leave a job unassigned.

The following job-field fragment demonstrates combined restrictions; the referenced vehicles must exist:

~~~json
{
  "allowed_vehicle_ids": ["van-a", "van-b"],
  "forbidden_vehicle_ids": ["van-b"],
  "required_skills": ["cold_chain"]
}
~~~

Omitted/null `precedence` means every pickup precedes every delivery in that job. An explicit graph replaces that default, except that a ride-limited pair always retains pickup-before-delivery. For alternating multiple pickups/drops, a job-field fragment is:

~~~json
{"precedence": [[0, 1], [1, 2], [2, 3]]}
~~~

Indices reference that job's activities. The graph must be acyclic. Without a ride bound, `precedence:[]` permits any order that preserves nonnegative per-job load. Mandatory activities and alternative places express different requirements.

## Paired ride-time limits and DARP

Optional job `max_ride_time_s` is finite and nonnegative. When supplied, the job must have exactly one pickup and one delivery, zero initial load, and matching positive pickup/delivery quantities. The limit is:

~~~text
delivery service_start - pickup departure <= max_ride_time_s
~~~

It includes travel, onboard waiting, intervening visits/refuelling and closure waits. It excludes that pickup's service and that delivery's service. A contradictory precedence graph is invalid.

`DARPTW` and `DARPMTW` require a `seats` dimension, matching positive integer seat quantity, zero initial load, exactly one pickup/delivery per job, and this explicit bound. A general paired job may also use it. General jobs with several pickups/drops remain supported when no ride bound is supplied; separate paired jobs are needed for separate ride clocks. A complete DARP example is in [PROFILES.md](PROFILES.md).

## Fuel stations

`fuel_stations` defaults to []. Required station fields: `id`, `location`, nonempty `windows`, positive `litres_per_second`. Optional `setup_s` defaults to zero; `allowed_vehicle_ids` defaults to unrestricted and follows the same known-ID/empty-list rules.

Refuelling fills the tank and must finish within a station window. Station waiting consumes idle fuel; setup/pumping assumes the engine is off. No queue or shared pump-capacity constraint is modeled. Search explores bounded station detours rather than arbitrary paths or partial fills.

## Rest areas

`rest_areas` defaults to []. Each area has a unique `id` and a `location`. A leg that the driving and rest rules forbid in one go, even after a pause at its start, may be split at an area: see [DRIVERS.md](DRIVERS.md#rest-areas). Requests with rest areas are planned by the fleet kernel.

## Traffic, weather and provenance

`conditions` defaults to []. A band requires `kind` (traffic/weather), `start_s`, `end_s`, with start before end. Optional `arc:[from,to]` selects one directed link; omitted/null means global. `duration_multiplier` and `fuel_multiplier` default to one and must be finite and at least one. `closed` defaults false; `source` is optional. Bands are half-open `[start_s,end_s)`; overlapping factors multiply. Baseline conditions resume after a band expires unless another band applies.

Supply baseline durations before factors to avoid double-counting traffic. A closure delays a whole affected traversal at its origin, consuming idle fuel; it does not find a road detour. Conditions are supplied profiles, with no live fetch or calibrated weather prediction.

`provenance` can contain `matrix_source`, `traffic_source`, `weather_source`, `valid_until_s`, and `require_horizon_coverage` (false). Requiring horizon coverage rejects shifts beyond the supplied validity end, or a missing end. It does not authenticate data, inspect freshness/start coverage or prove spatial/interval coverage. Missing traffic/weather profiles generate warnings.

## Objective and search configuration

Objective defaults are:

~~~json
{"per_distance_m": 1, "per_duration_s": 0, "per_fuel_l": 0, "per_vehicle": 0}
~~~

Weights are finite and nonnegative. Cost per kilometre must be divided by 1,000 for `per_distance_m`. A vehicle's `costs` override these weights on its route. Missing required/committed obligations precede unassigned priority, unassigned count and operating cost, in that order. Weights never permit hard-constraint violations.

Configuration defaults are:

~~~json
{
  "time_limit_ms": 5000,
  "max_iterations": 2000,
  "seed": 42,
  "parallelism": 1,
  "candidate_vehicles": 12,
  "insertion_positions": 16,
  "insertion_beam": 24,
  "schedule_beam": 8,
  "regret_batch": 8,
  "fuel_station_candidates": 6,
  "max_refuel_hops": 2,
  "destroy_fraction": 0.12,
  "allow_partial": true
}
~~~

`reassignment_cost` (optional, finite, nonnegative) applies when a solve starts from a previous plan (`replan`, `improve`): the fleet kernel's search pays this many objective units for every job it serves on another vehicle than that plan did, so a job moves only when the saving exceeds it. Absent, a `replan` uses a tenth of the previous plan's mean cost per job and `improve` none; `0` removes the preference. It is a search preference only: reported route and solution costs never include it, and coverage always comes first. The scheduler path's own search ignores it; the choice between its workers, components and transfer rounds applies it. See [LIVE.md](LIVE.md).

`max_iterations` is per worker after construction; zero still permits construction, or rescheduling an existing warm plan, but skips heuristic descent and ruin iterations. The fleet kernel cools its annealing to whichever of `max_iterations` and `time_limit_ms` is nearer. A supported exact backend may still run on a cold solve. Initial construction above 2,000 jobs uses a batch of one when the configured batch exceeds four, while ALNS repair retains the configured regret batch. Workers use independent derived seeds and a common time budget. Time-limited parallel results need not be identical across runs.

Maximum parallelism is 64, insertion beam 512, schedule beam 128 and refuelling hops 4. Counts other than allowed zero iteration/hop limits must be positive; time must be positive; destroy fraction lies in [0, 0.8]. Increasing beams/shortlists/time may recover assignments but increases work. These bounds do not guarantee feasibility, optimality or arbitrary input-size safety.

Normal insertion uses the configured beams. If all normal candidate orders fail across the shortlisted vehicles, a job with multiple activities can fall back to a contiguous whole-job block in one topological order. It tries up to four candidate route orders per shortlisted vehicle: the two best geometric insertion positions, the head and the tail, deduplicated. Each still passes the full scheduler and hard-constraint checks within the deadline. This bounded fallback uses memory linear in route length and does not prove infeasibility when it fails.

The budget covers search approximately after input validation. Parsing, setup, candidate completion, final replay and output add overhead; it is not a hard process deadline. See [DESIGN.md](DESIGN.md).

## Output and CLI status

`status` is `complete_feasible` or `partial_feasible`. `dispatchable` is false for a partial result when `allow_partial=false`, or whenever required/committed work is omitted. This flag expresses assignment policy, not production approval or driver acknowledgement. A valid partial solve still exits successfully; requiring complete coverage is the caller's responsibility. Live input, stale-plan handling and JSONL publication rules are documented in [LIVE.md](LIVE.md).

`routes` contains used vehicles only. `stops` references input job/activity indices and excludes refuelling, rests and reloads. `visits` includes start, customer activities, refuelling (`refuel`), breaks and daily rests (`rest`), multi-trip loading (`reload`), parked driver waits (`driver_wait`), handovers (`driver_handover`) and the specified end. It records the chosen alternative, arrival, service start, departure, load, fuel/refill and previous-leg distance/driving/closure waiting. Raw totals and weighted cost are separate.

`unassigned` lists every omitted job with a code/detail. `no_eligible_vehicle` reflects exact static eligibility/resource exclusions. `no_feasible_insertion_found` can reflect beams, shortlists, scheduling or the deadline; it is not proof of infeasibility. Large rich-city instances can still be partial; measured cases are in the [benchmark results](../../docs/results/).

`termination` reports the search time or iteration limit, or a guarded exact-backend completion. Statistics include elapsed/search time, iterations, evaluations, workers and seed; they are not an end-to-end process timer. Provenance and warnings accompany the result. Every successful solve passes Rust replay; a separate Python replay is available through acceptance tooling.

CLI exits: 0 for a valid complete/partial result or successful validation, 1 for failed solution validation, 2 for usage, input, JSON, solve or I/O errors.
