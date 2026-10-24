# Routing profiles

RouteForge accepts the ten profile codes below through the optional top-level `problem_type` field. Omitting it selects `GVRPMTW`. Codes are case-sensitive. All profiles use the same Rust search engine, scheduler and independent route replay; a profile adds input requirements rather than selecting a separate compiled solver.

These are five general profiles plus five classic single- and multiple-depot codes.

## General profiles

| JSON code | Purpose | Windows per alternative place | Additional requirements |
|---|---|---|---|
| `GVRPMTW` | General vehicle routing; default profile | One or more | Different vehicle start/end depots and multiple depots are permitted. |
| `SDVRPTW` | Site-dependent vehicle routing | Exactly one | Supplied job/vehicle skills, allowed IDs, forbidden IDs and place eligibility are enforced. |
| `SDVRPMTW` | Site-dependent routing with multiple windows | One or more | Same compatibility rules as SDVRPTW. |
| `DARPTW` | Dial-a-ride requests | Exactly one | A `seats` resource, one pickup and one delivery per job, matching positive seat quantity, zero initial load, and explicit finite `max_ride_time_s`. |
| `DARPMTW` | Dial-a-ride requests with multiple windows | One or more | Same request and ride-time rules as DARPTW. |

**SD means Site Dependent, not split delivery.** There is no residual-demand or split-delivery model. Every job's activities stay together on one vehicle.

Compatibility restrictions also apply in general and dial-a-ride profiles. A site-dependent profile does not require a nonempty restriction list: it honors the eligibility data actually supplied. Every profile enforces the shared capacity, load, shift, travel and other supplied constraints. A feasible partial result remains possible; inspect `unassigned`, or set `config.allow_partial=false` before dispatching an all-jobs-required plan.

## Classic depot profiles

| JSON code | Interpretation | Windows | Depot requirement |
|---|---|---|---|
| `VRPTW` | Single-depot vehicle routing | Exactly one per place | Every declared vehicle must start and end at the same common location. |
| `VRPMTW` | Single-depot routing with multiple windows | One or more per place | Same common closed-depot requirement. |
| `MDVRPTW` | Multiple-depot routing | Exactly one per place | Vehicles may have different depots and different start/end locations. |
| `MDVRPMTW` | Multiple-depot routing with multiple windows | One or more per place | Same flexible depot behavior. |
| `GVRPTW` | Alias of GVRPMTW | **One or more per place** | Same flexible depot behavior as GVRPMTW. |

GVRPTW is the naming exception: it is an alias of GVRPMTW and accepts one or more windows per place.

Single-window validation applies to each place, not to the entire activity: two alternative places can each have one window. Multiple-window profiles still require at least one window per place. Customer windows are inclusive service-start bounds; times and durations use seconds from one common origin. See [INPUT.md](INPUT.md) for the complete schema and units.

## Site, vehicle and alternative-place eligibility

The checks combine as follows:

- A job's `allowed_vehicle_ids`, when present, limits the job to those IDs. Omission or `null` means unrestricted; `[]` means no eligible vehicle.
- `forbidden_vehicle_ids` is an optional job list, defaulting to `[]`. A forbidden vehicle cannot serve the job even if it is also allowed.
- Every `required_skills` value must appear in the selected vehicle's `skills` list.
- Each place can have its own optional `allowed_vehicle_ids`. The scheduler skips incompatible alternatives, and the verifier checks the place actually selected. A vehicle must have at least one eligible place for **every** activity of a job.
- IDs in allowed/forbidden lists must reference known vehicles. Valid but mutually exclusive restrictions can leave a job explicitly unassigned.

This complete synthetic example permits only the refrigerated vehicle for the delivery. The nearby alternative admits another vehicle, so the solver must use the farther compatible gate. Each alternative has one window, satisfying SDVRPTW.

```json
{
  "problem_type": "SDVRPTW",
  "locations": ["depot", "near-gate", "cold-gate"],
  "resources": ["weight_kg"],
  "travel": {
    "kind": "synthetic_euclidean",
    "coordinates_m": [[0, 0], [100, 0], [300, 0]],
    "speed_mps": 10
  },
  "vehicles": [
    {
      "id": "refrigerated", "start": 0, "end": 0,
      "shift": {"start_s": 0, "end_s": 3600},
      "capacity": [20], "skills": ["cold_chain"]
    },
    {
      "id": "other", "start": 0, "end": 0,
      "shift": {"start_s": 0, "end_s": 3600},
      "capacity": [20]
    }
  ],
  "jobs": [
    {
      "id": "cold-delivery", "initial_load": [10],
      "required_skills": ["cold_chain"],
      "allowed_vehicle_ids": ["refrigerated", "other"],
      "forbidden_vehicle_ids": ["other"],
      "activities": [
        {
          "id": "deliver", "kind": "delivery", "load_change": [-10],
          "places": [
            {
              "location": 1, "service_s": 30,
              "allowed_vehicle_ids": ["other"],
              "windows": [{"start_s": 0, "end_s": 3000}]
            },
            {
              "location": 2, "service_s": 30,
              "allowed_vehicle_ids": ["refrigerated"],
              "windows": [{"start_s": 0, "end_s": 3000}]
            }
          ]
        }
      ]
    }
  ]
}
```

Synthetic coordinates illustrate the contract. Supply a suitable distance/time matrix for a road-network plan; this example does not contact a routing provider.

## Dial-a-ride and maximum ride time

In a DARP profile, each job is one indivisible passenger request:

1. `resources` includes the exact name `seats`.
2. The job has exactly two activities: one pickup and one delivery.
3. Pickup and delivery carry the same positive integer seat quantity with opposite load changes. Other resource dimensions must also conserve load.
4. `initial_load` is omitted/empty or zero in every dimension.
5. `max_ride_time_s` is explicitly supplied, finite and nonnegative.
6. Both activities use the same vehicle and pickup precedes delivery. An empty custom precedence graph cannot remove that ordering; a contradictory graph is invalid.

The enforced clock is:

```text
delivery service_start_s - pickup departure_s <= max_ride_time_s
```

It includes travel, waiting while onboard, intervening service, closures and refuelling delays. It excludes the pickup's own boarding service and the delivery's alighting service. Waiting before boarding is permitted. Both scheduling and independent replay enforce the limit.

This complete example requires a two-seat request to reach alighting service within 600 seconds of departing the pickup. An alternative place list could be supplied at either activity, with the same eligibility rules as the site example.

```json
{
  "problem_type": "DARPTW",
  "locations": ["depot", "boarding", "alighting"],
  "resources": ["seats"],
  "travel": {
    "kind": "synthetic_euclidean",
    "coordinates_m": [[0, 0], [1000, 0], [2000, 0]],
    "speed_mps": 10
  },
  "vehicles": [
    {
      "id": "bus", "start": 0, "end": 0,
      "shift": {"start_s": 0, "end_s": 3600},
      "capacity": [8]
    }
  ],
  "jobs": [
    {
      "id": "ride-1", "initial_load": [0],
      "max_ride_time_s": 600,
      "activities": [
        {
          "id": "board", "kind": "pickup", "load_change": [2],
          "places": [
            {"location": 1, "service_s": 30,
             "windows": [{"start_s": 0, "end_s": 1200}]}
          ]
        },
        {
          "id": "alight", "kind": "delivery", "load_change": [-2],
          "places": [
            {"location": 2, "service_s": 20,
             "windows": [{"start_s": 0, "end_s": 2400}]}
          ]
        }
      ]
    }
  ]
}
```

Use DARPMTW to supply several windows at a place. Passenger-group and no-mixing policies remain optional additional vehicle/job constraints; selecting a DARP profile does not invent a passenger's group.

## Generic multiple pickups and deliveries remain available

GVRPMTW and the non-DARP profiles retain arbitrary multi-activity jobs, alternative places, partial-order precedence graphs and multidimensional loads. Without `max_ride_time_s`, a job may contain multiple mandatory pickups and deliveries. All its activities remain on one vehicle, each is served exactly once, per-job load stays nonnegative, and total load is conserved through any depot `initial_load`.

A generic job can opt into `max_ride_time_s` even without a `seats` resource. That opt-in requires the same two-activity pickup/delivery shape, matching positive quantities and zero initial load. A single job with several pickups/drops cannot currently attach separate ride clocks to its individual pairs. Model such requests as separate paired jobs when each needs its own ride limit; their visits can still share/interleave on a vehicle subject to the supplied constraints.

## What the profiles do not cover

There is no split-delivery model, no electric state of charge or charging schedule, and no dedicated travelling-salesman solver: one vehicle with visit jobs expresses a time-window tour, but the bounded heuristic is not a certified exact solver. Capacity-only and pickup-and-delivery problems are expressed through `GVRPMTW` with broad windows and paired jobs; there is no separate code for them. Converted benchmark inputs should keep their source format and metric provenance.
