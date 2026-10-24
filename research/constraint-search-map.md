# Passenger and freight compatibility: source and search boundaries

Source review, 2026-10-18. Vehicle eligibility, simultaneous onboard mixing
and arbitrary freight conflicts are different constraints. RouteForge v3
implements the first two for its passenger model. It has no first-class
arbitrary freight-class conflict graph or compartment model. This map records
the source paths and a narrowly verified passenger-classifier correction below.
It makes no performance claim for constraints that are inactive in the static
or EURO dispatch benchmarks.

The broader [rich constraint map](rich-constraint-search-map.md) covers windows,
fuel, live state and proposed acceleration summaries. This companion focuses
on the actual compatibility predicates and their optimization paths.

## What each field means

| Requirement | Implemented meaning | Exact source evidence |
| --- | --- | --- |
| Male-only / female-only vehicle | `allowed_passenger_groups` is a per-vehicle whitelist. Every recognized passenger job assigned to that vehicle must belong to the whitelist. It is an assignment restriction, independent of route order. | [Vehicle fields, model.rs:166](../engines/routeforge-v3/src/model.rs#L166), [compatible, schedule.rs:35](../engines/routeforge-v3/src/schedule.rs#L35), [whitelist predicate:53](../engines/routeforge-v3/src/schedule.rs#L53). |
| Simultaneous passenger nonmixing | With `no_mixed_passengers=true`, at most one passenger group may have positive onboard seats at departure and after every activity. Different groups may use the same vehicle sequentially after it empties. | [Initial group loads:113](../engines/routeforge-v3/src/schedule.rs#L113), [check:130](../engines/routeforge-v3/src/schedule.rs#L130), [activity updates/check:168](../engines/routeforge-v3/src/schedule.rs#L168). |
| General vehicle/site eligibility | Allowed/forbidden vehicle IDs, required skills, depot-loading permission and a compatible alternative place for every activity are checked separately. They can express a dedicated fleet partition, not an automatic freight mixing policy. | [Job fields, model.rs:212](../engines/routeforge-v3/src/model.rs#L212), [complete compatibility predicate:35](../engines/routeforge-v3/src/schedule.rs#L35). |
| Arbitrary incompatible cargo classes | No cargo-class field, pairwise class/job conflict graph, compartment allocation, washing transition or generic cargo nonmixing flag is implemented. Passenger groups are a fixed enum tied to the `seats` resource. | [Three-value enum, model.rs:124](../engines/routeforge-v3/src/model.rs#L124), complete [Vehicle:146](../engines/routeforge-v3/src/model.rs#L146) and [Job:200](../engines/routeforge-v3/src/model.rs#L200) structs. Both use `deny_unknown_fields`; inventing such a JSON field does not enforce it. |

The enum is `male`, `female`, `unspecified`. Defaults allow all three and do
not enable nonmixing. A passenger is recognized by initial seats greater than
Rust `EPS`, or any seat load change whose absolute value exceeds `EPS`; an
omitted passenger group then becomes `unspecified`. See
[passenger_group, schedule.rs:24](../engines/routeforge-v3/src/schedule.rs#L24)
and [EPS=1e-6, model.rs:4](../engines/routeforge-v3/src/model.rs#L4).
A female-only whitelist therefore rejects both male and unspecified
passengers. A freight-only job does not acquire a cargo conflict class merely
by attaching a passenger label without seat load.

Model validation requires a `seats` resource for a declared passenger group
or nonmixing flag, rejects an empty passenger whitelist, and checks integral
seat loads within numeric tolerance. Sources:
[model.rs:508](../engines/routeforge-v3/src/model.rs#L508),
[model.rs:603](../engines/routeforge-v3/src/model.rs#L603),
[model.rs:659](../engines/routeforge-v3/src/model.rs#L659).

## Eligibility is not occupancy

Let assigned job j have passenger group g(j), initial seat load I_j and signed
seat changes delta_i. After activity prefix k, including departure k=0,

```text
q_j(k) = I_j + sum_{i<=k, activity i belongs to j} delta_i
G_g(k) = sum_{j: g(j)=g} q_j(k).
```

The whitelist requires `g(j) in allowed_passenger_groups(vehicle)` for every
recognized passenger job. Nonmixing additionally requires

```text
sum_g 1[G_g(k) > EPS] <= 1, for every activity boundary k.
```

Capacity and each job's nonnegative load are separate prefix constraints.
Every assigned job's initial load contributes at departure, even if its first
delivery occurs late in the route. All activities of one job must remain on
one vehicle, with precedence and load conservation; see
[schedule.rs:146](../engines/routeforge-v3/src/schedule.rs#L146) and
[partial-job rejection:186](../engines/routeforge-v3/src/schedule.rs#L186).

For a bus whose whitelist permits male and female passengers:

| Order or initial condition | Nonmixing enabled |
| --- | --- |
| Male pickup, male drop, female pickup, female drop | Group policy permits it; other constraints still apply. |
| Male pickup, female pickup, male drop, female drop | Rejected while both groups are onboard. |
| Male and female delivery loads both start onboard at the depot | Rejected at departure; changing delivery order cannot repair that overlap. |

A female-only whitelist rejects the male job even in the sequential first
case. A route-wide rule forbidding different classes anywhere on one route
would reject that first case too; that stronger rule is not the semantics of
`no_mixed_passengers`. Occupancy is updated at serialized activity boundaries,
not a detailed simulation of boarding during service.

An arbitrary freight conflict relation H would require a separate declared
predicate such as `not(G_c(k)>0 and G_d(k)>0)` for every incompatible pair
`{c,d}` and every prefix. That general predicate is not present. Manually
crafted eligibility/resource restrictions can represent particular cases,
but the engine does not derive or validate a generic freight-class encoding.
Do not substitute the three passenger enum values or scalar capacity for a
claim of arbitrary cargo compatibility support.

## Where optimization and verification enforce the policies

The general solver constructs cached eligible-vehicle lists using the full
`compatible` predicate, including the whitelist:
[solver.rs:113](../engines/routeforge-v3/src/solver.rs#L113), with the actual
[filter at:157](../engines/routeforge-v3/src/solver.rs#L157). Its
[multi-activity sequence builder:697](../engines/routeforge-v3/src/solver.rs#L697)
respects precedence and retains end insertions that can separate passenger
groups. A whole-request block fallback remains available when a narrow
interleaving beam finds no feasible route. Each route candidate must pass
the scheduler before admission:
[block construction:782](../engines/routeforge-v3/src/solver.rs#L782),
[on_route:984](../engines/routeforge-v3/src/solver.rs#L984).
These are active optimization checks, not only a final validator. The finite
beams and position shortlist still limit search completeness.

The independent Rust verifier deliberately does not call the scheduler or its
sequence/load checker. It independently checks whitelist membership and
onboard group loads at departure and activities:
[verify.rs:1](../engines/routeforge-v3/src/verify.rs#L1),
[group/load predicate:9](../engines/routeforge-v3/src/verify.rs#L9),
[whitelist:119](../engines/routeforge-v3/src/verify.rs#L119),
[initial check:133](../engines/routeforge-v3/src/verify.rs#L133),
[activity check:328](../engines/routeforge-v3/src/verify.rs#L328).
It shares the input travel oracle, rather than proving an external live-data
provider correct.

Source-level regression evidence includes
[overlap versus sequential service, constraints.rs:90](../engines/routeforge-v3/tests/constraints.rs#L90),
[female-only and unspecified passengers:102](../engines/routeforge-v3/tests/constraints.rs#L102)
and [whole-request narrow-beam search, search_regressions.rs:228](../engines/routeforge-v3/tests/search_regressions.rs#L228).
The last invokes `solve` and independent `verify`; it is not merely a scheduler
acceptance test. Those assertions were inspected, not rerun for this note.
The rich local-descent path is narrower: its
[guard, rich_descent.rs:18](../engines/routeforge-v3/src/rich_descent.rs#L18)
requires one delivery/place per job, no ride limit and no locked prefixes.
That move kernel is not evidence of arbitrary pickup/drop exchanges.

### Legacy Python tolerance discrepancy: corrected and regression checked

The separate Python replay also checks whitelists and prefix occupancy. This
review found that the frozen seed63 replay (`../results/competition-round5/tour-search/route-anchors-ghent2-63/source/benchmarks/rich_replay.py#L18`)
recognized initial seats `>0` and activity changes `>EPS`, with legacy
`EPS=1e-4`. Rust uses `1e-6` for both recognition terms. Those predicates
were not identical at their boundaries.

For example, an otherwise valid conserved delivery with initial/drop seats
`+1e-7/-1e-7`, no group label and a female-only vehicle satisfies Rust's
integral-seat tolerance. Rust treats that near-zero load as nonpassenger;
the old Python replay classified its positive initial load as an unspecified
passenger and rejected its whitelist membership. This was a source-derived
disagreement, not a reproduced benchmark failure or an explanation of a result
whose passenger constraints were inactive.

After the six-arm static run terminated, the live
classifier, rich_replay.py:19 (`../benchmarks/rich_replay.py#L19`) was narrowly
changed to use a dedicated `PASSENGER_EPS=1e-6` for both recognition terms.
The broad legacy `EPS=1e-4` and its timing/load comparisons remain unchanged.
Complete Python replay regressions (`../benchmarks/test_rich_loading.py`)
and a [Rust admission/solve/verify regression](../engines/routeforge-v3/tests/constraints.rs#L119)
cover zero, tiny, threshold, unspecified real riders and permitted female
riders. Root execution passes the six Python tests (`../engines/tour-search/verification/python-test-passenger-epsilon.log`)
and all 25 Rust constraint tests (`../engines/tour-search/verification/rust-test-passenger-epsilon.log`),
including those boundary regressions. The Rust change adds a regression test;
its passenger classifier remains unchanged. The frozen source and raw outcomes
remain unchanged. Both Python files are in the
static benchmark capture closure (`../engines/tour-search/benchmark.py#L184`),
so prior benchmark identities refer to their preserved snapshots.

## What the comparator adapters and measurements exclude

The shared comparator adapter rejects passenger policies, the seats resource,
job/site eligibility, multi-activity jobs and live commitments before forming
its simple static subproblem. It raises `Unsupported` instead of silently
dropping them: static_reasons, common.py:39 (`../benchmarks/common.py#L39`),
vehicle policy:50 (`../benchmarks/common.py#L50`),
job/activity policy:55 (`../benchmarks/common.py#L55`),
require_static:67 (`../benchmarks/common.py#L67`).
This describes the local adapter's scope, not the maximum capability of every
upstream solver.

RouteForge's specialized static backend separately requires no seats,
nonmixing, onboard jobs or other excluded rich features in its
[profile guard, static_search.rs:944](../engines/routeforge-v3/src/static_search.rs#L944).
The geometric tour kernel stores only coordinates, scalar demands, capacity
and fleet slots. Its 5k/10k results cannot demonstrate passenger eligibility,
nonmixing or freight conflict optimization.

The paired EURO development win is likewise an unlimited fresh-depot
directed-capacity/time-window dispatch comparison. Its passenger and cargo
conflict constraints are inactive. General rich scheduler/verifier support,
the inspected small regressions and measured large-scale policy performance
are distinct evidence. Neither the static losses nor the dynamic wins should
be attributed to these inactive compatibility policies.
