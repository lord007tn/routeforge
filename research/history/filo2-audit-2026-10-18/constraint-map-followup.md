# Rich constraints: current support and state required by fast moves

Source follow-up, 2026-10-18. This note reads the retained RouteForge v2,
current v3, static adapters, verifiers and occupancy diagnostic. It runs no
solver or test, changes no production code and establishes no new performance
result. The [original FILO2 map](README.md) remains a dated investigation;
its seed67 results and descriptions of then-unrun work are historical, not a
statement that seed67 is still the latest experiment.

The distinction is between two implemented passenger policies and a missing
general cargo policy. They require different mathematical state. The static
FILO2 comparisons exercise none of these rich passenger rules, so extra
gender checks cannot explain their measured quality gap.

## Support matrix

| Constraint | Retained RouteForge v2 | Current RouteForge v3 | FILO2 / `tour-search` comparison |
| --- | --- | --- | --- |
| Male-only/female-only vehicle | Implemented vehicle `allowed_passenger_groups` whitelist, with explicit `unspecified` group. | Same policy; recognized seat-carrying jobs must match the vehicle whitelist. Unspecified does not pass a female-only whitelist. | No corresponding native field; rich passenger input is rejected by the adapters. |
| No simultaneous mixed passengers | Implemented `no_mixed_passengers`: count positive onboard male/female/unspecified seat loads at departure and after every activity. | Same semantics. Different groups can use a flexible vehicle sequentially after it empties. | Not admitted by the static comparison. |
| No different cargo classes anywhere on one route | No generic cargo class, conflict graph or route-wide class policy. | Still absent. Passenger groups tied to `seats` do not implement arbitrary freight conflicts. | Not represented; no rich-equivalence claim follows from capacity feasibility. |
| No incompatible cargo classes simultaneously onboard | No general policy beyond the fixed passenger groups. | Still absent; no generic compartments, pairwise class conflicts or cleaning/temperature state. | Not represented. |
| Multiple pickup and drop activities | Implemented signed resource changes, whole-job/same-vehicle completeness, per-job nonnegative load and precedence. | Same, plus live owner/commitment preservation. Explicit acyclic precedence can express interleaving; default precedence places all pickups before all deliveries. | Adapters require one delivery activity per job and reject pickup/multi-activity jobs. |
| Capacity | Multidimensional resource capacity at departure and every activity boundary. Assigned initial loads count immediately. | Same; observed onboard load is preserved by dynamic compilation. | One positive integer demand per customer and one common scalar capacity. |
| Multiple windows / alternative places | Scheduler retains place/window/fuel labels, subject to finite beams. | Same general semantics with additional guarded fast paths. | FILO2 has no clock/alternative-place model. This projection requires a proof that all original clocks are redundant; it does not flatten active windows. |
| Paired ride-time limit | Supported for a restricted two-activity, one-pickup/one-drop contract. | Same; live compilation preserves an observed pickup deadline through residual windows. It does not restart an onboard passenger's clock. | Rejected. |
| Fuel, stations, supplied traffic/weather/closures | Supported by rich scheduling/travel. | Supported; vehicle load, idle burn and observed operational state affect transitions. | Rejected by these static adapters. |
| Moving/onboard replanning, fixed start, accepted prefix | No v3 observed-state compiler or corresponding v3 model fields. | Explicit observed states, initial onboard load/owner, required obligations, fixed starts and locked activity/place prefixes. | Rejected, rather than converted into a fresh-depot CVRP. |

The schema and checks supporting this matrix are
v2 vehicle/job schema (`../../../baselines/routeforge-v2/src/model.rs#L143`),
v2 group/load sequence checks (`../../../baselines/routeforge-v2/src/schedule.rs#L24`),
[v3 groups/vehicle schema](../../../engines/routeforge-v3/src/model.rs#L124),
[v3 job/activity schema](../../../engines/routeforge-v3/src/model.rs#L202),
[v3 precedence construction](../../../engines/routeforge-v3/src/model.rs#L367),
[v3 sequence admission](../../../engines/routeforge-v3/src/schedule.rs#L24), and
[observed-state compilation](../../../engines/routeforge-v3/src/dynamic.rs#L315).
Both job/vehicle schemas deny unknown fields. Supplying an invented cargo
policy field therefore does not silently create an implemented policy.

Passenger recognition itself depends on a `seats` resource and positive
initial seats or a seat activity change above the numeric tolerance. A
passenger label on weight-only freight is not a cargo-class implementation.
`max_stops` counts activities; `max_places` limits distinct physical service
locations, including v3 historical places. Neither is a compartment or
simultaneous-shipment limit.

For a vehicle allowing both male and female passengers with no mixing:

```text
male pickup, male drop, female pickup, female drop: occupancy permits the order
male pickup, female pickup, male drop, female drop: occupancy rejects the order
```

Other constraints can still reject the first order. If both classes of
delivery are already loaded at departure, reordering their drops cannot
remove the initial overlap. A route-wide prohibition would reject both
classes even after unloading; the current passenger policy deliberately has
different semantics. Fixed job/vehicle allowlists can express a dedicated
fleet partition, but not a general conflict rule for flexible vehicles.

## Admission and search are separate support boundaries

The general v3 solver filters eligible vehicles, enumerates bounded
precedence-respecting insertions and retains a whole-job block fallback.
Every candidate passes rich scheduling before replacement:
[eligibility](../../../engines/routeforge-v3/src/solver.rs#L111),
[sequences/block fallback](../../../engines/routeforge-v3/src/solver.rs#L697),
[scheduled candidate admission](../../../engines/routeforge-v3/src/solver.rs#L984).
The retained v2 has corresponding
sequence insertion (`../../../baselines/routeforge-v2/src/solver.rs#L528`) and
scheduler admission (`../../../baselines/routeforge-v2/src/solver.rs#L769`).
These finite searches can miss a feasible sequence; a rejected insertion is
not a mathematical infeasibility proof.

Fast neighborhoods have narrower guards. V3
[`rich_descent::supported`](../../../engines/routeforge-v3/src/rich_descent.rs#L18)
requires more than 16 jobs, a positive distance objective, no locked prefixes,
and single-place, single-delivery jobs without a ride limit; it does not
provide general cross-vehicle multi-activity exchanges.
[`suffix_descent`](../../../engines/routeforge-v3/src/suffix_descent.rs#L24)
can reorder remaining activities on the same owner after its accepted prefix,
with a 512-activity route bound and full rescheduling. Whole-job ejection repair
is separately implemented in the
[general solver](../../../engines/routeforge-v3/src/solver.rs#L1264).

[`verify.rs`](../../../engines/routeforge-v3/src/verify.rs#L35) replays published
visits, ownership/completeness, loads, groups, precedence, original windows,
ride limits, fuel, shifts and required work rather than trusting search
labels. Its travel calculations share the Rust `Network` implementation with
scheduling. The independent Python
`../../../benchmarks/rich_replay.py#L12` has its own travel and
schedule replay; `../../../benchmarks/rich_check.py#L5` adds v3
required work, depot-loading eligibility, commitments, fixed starts and
historical places. Live-state authenticity additionally needs the compiler
and [`verify_replan`](../../../engines/routeforge-v3/src/dynamic.rs#L824): the
Python wrapper alone does not authenticate `already_onboard` observations.

FILO2's instance (`../../../third_party/filo2/instance/Instance.hpp#L38`) exposes
capacity, demands and rounded symmetric Euclidean costs. The Rust
`tour-search` model (`../../../engines/tour-search/src/model.rs#L12`) has only
coordinates, positive integer demands, capacity and vehicle count. Its
20,000-customer/vehicle input bound is not a measured rich-scale guarantee.
`static_reasons` (`../../../benchmarks/common.py#L39`) rejects unsupported rich
features before export. `certify_cvrp` (`../../../benchmarks/cvrp_contract.py#L6`)
proves every simple route fits all clock bounds using an `N+1`-arc upper bound,
zero service/releases and equivalent depots.
FILO2 export (`../../../benchmarks/filo2_adapter.py#L15`) and
`compact_problem` (`../../../engines/tour-search/pipeline.py#L26`) require this
contract. Other installed solvers can have broader capabilities; this is the
boundary of these adapters.

## State needed for efficient rich moves

For each job `j`, retain initial resource vector `I_j` and activity changes
`delta_i`. At every boundary, including departure:

```text
q_j(k) = I_j + sum_{i<=k, job(i)=j} delta_i
L(k)   = sum_j q_j(k)
q_j(k) >= 0,              0 <= L(k) <= capacity(vehicle)
G_g(k) = sum_{j: group(j)=g} q_j,seats(k)
no_mixed_passengers => count(g: G_g(k)>EPS) <= 1
```

Every job's activities stay together on one owner and satisfy its precedence
edges; conservation gives zero final job load. Moving a job changes its
initial-load membership once, not once per segment containing an activity.
Vehicle totals alone cannot detect one job delivering another job's load.

| State | What it can certify cheaply | What still needs richer state/admission |
| --- | --- | --- |
| Job/vehicle eligibility bitsets, skills and selected-site whitelist | Fixed membership compatibility. | For alternative sites, retain feasible choices; intersecting every alternative's whitelist would reject valid options. |
| Segment total change `D`, minimum prefix `m`, maximum prefix `M` per resource | With correct incoming load `L0`, `L0+m>=0` and `L0+M<=Q`. Composition: `D_AB=D_A+D_B`, `m_AB=min(m_A,D_A+m_B)`, `M_AB=max(M_A,D_A+M_B)`. | Per-job load/conservation, open pickups, precedence, locked owners and required work. |
| Passenger feasible incoming-load relation plus total group change | Exact simultaneous occupancy for its admitted numeric/policy profile. | A route membership group mask would wrongly forbid sequential sharing. Separate per-group extrema do not encode overlapping occupancy. |
| Route class mask and conflict mask | A proposed route-wide class exclusion could compose by union and cross-conflict tests. | This policy is currently absent. An onboard conflict graph needs a joint incoming-load predicate. The separate [integer graph algebra](compatibility-algebra.md) represents that predicate without frontier enumeration under its exact integer aggregate-boundary assumptions; the three-axis result alone does not supply it. |
| Directed endpoints and forward/reverse arc costs | Static route-cost changes. | Reversal changes internal directed arcs. Time-dependent travel can change an entire suffix; a symmetric four-boundary delta cannot admit the move. |
| Time/fuel/ride transfer state or retained labels | Potential guarded acceleration of richer scheduling. | Multiple windows, place/refuel choices, open pickup timestamps, observed fuel and load, shifts and commitments. A single earliest-arrival number is insufficient in general. |

For example, `M+,M-,F+,F-` and `M+,F+,M-,F-` have the same group totals and
individual min/max prefixes. Only the first avoids overlap. An exact general
occupancy summary is an admissible incoming-state predicate `Phi_S(x)` with
total change `D_S`, composing as
`Phi_AB(x)=Phi_A(x) and Phi_B(x+D_A)`. Costs, feasibility and cached placement
indices also have different dependencies: remote edits can preserve local
edge cost while changing current load, ownership, positions or timing.
Conditions/model revision, actual vehicle state, selected place, membership
and commitments must invalidate the affected feasibility state.

## The integer three-axis summary is not integrated

A subsequent [arbitrary conflict-graph derivation](compatibility-algebra.md)
now supplies a separate exact integer occupancy summary: incoming lower
bounds, forced floor equalities and two-floor OR clauses. Its reference
composition passes nine finite test groups against independent full boundary
replay, including all simple graphs through four groups within the declared
event/load bounds. This advances the mathematical model beyond the earlier
three-axis prototype. It does not add a generic cargo JSON policy, an
EPS-consistent Rust fast path or a routing speed/quality result.

[`passenger_axis_check.py`](passenger_axis_check.py#L1) explicitly identifies
itself as research-only. Current Rust rich admission scans group loads at
every boundary; source search found no import, port or production call to
this summary in v2, v3 or `tour-search`.

For exact nonnegative integer seats, three groups and at most one positive
group, an incoming valid load is `x*e_g`. For a segment prefix vector `p(k)`:

```text
lower_g = max(0, max_k(-p_g(k)))
upper   = Q - max_k(sum_h p_h(k))
```

All other-group prefixes must be nonnegative, with at most one positive other
group. Whenever another group is positive, the incoming group must vanish:
`x=-p_g(k)`. Inconsistent forced values make the domain empty; otherwise it is
an interval or a singleton inside `[lower_g,upper]`. Store these three domains
and total change. Compose by testing A's output boundary in B's domain; a
group switch requires A's incoming domain to be a singleton. This is exact
relation composition for those assumptions and is associative.

The [saved result](passenger-axis-result.json) records 46,655 segment/capacity
cases, 2,099,475 incoming replays, 270,605 concatenations and 925,655 associativity
checks, with unit events through length 5 and capacities 0–4. This note does not
rerun or hash-verify that result. Those finite checks supply neither a solver
speed result nor a full routing proof. Per-job load/precedence, general cargo
graphs, time and fuel are explicitly excluded. Production uses f64 and
`EPS=1e-6`, accepts near-integral seats, and can retain tiny positive residues;
an exact-integer profile guard or an EPS-consistent derivation is needed
before this summary can reject production moves.

## Reproduced verification boundaries and repairs

Two loading boundaries are already repaired in current source, with retained
focused evidence:

- The static adapter formerly omitted `depot_loading_allowed=false`.
  The before-repair regression (`adapter-regression-before.log`) records
  `ValueError not raised`; `common.py:50` (`../../../benchmarks/common.py#L50`)
  now rejects that unsupported policy. The retained
  pipeline run (`pipeline-tests.log`) passes 15 tests and
  adapter/rich replay run (`adapter-tests.log`) passes 22. These are saved Python
  checks, not native routing or rich-scale results.
- The Python v3 operational wrapper formerly omitted depot-loading
  eligibility. `rich_check.py:14` (`../../../benchmarks/rich_check.py#L14`) now
  requires `already_onboard` or initial loads at most 1e-6 when depot loading
  is forbidden, matching the Rust admission threshold. The retained
  five-case run (`../../../engines/tour-search/verification/python-rich-loading-v4.log`)
  covers ordinary depot deliveries, observed onboard work, zero-initial
  multi-resource pickup/drop, default/explicit loading and the threshold.

A further mixing-threshold defect was subsequently reproduced and repaired
by root. Passenger recognition already used 1e-6, but the Python replay's
positive-onboard group test still used legacy `EPS=1e-4`. The
before-repair run (`passenger-mixing-before.log`) has two failures: both
`independent_check` and the v3 `check` wrapper accepted the fixture that should
have been rejected. Three female jobs each carry a model-admissible initial
seat residue of 5e-7 and a one-seat pickup; together they start with 1.5e-6
female seats while one male seat is onboard. Dropping the male first cannot
repair that mixed departure.

The current mixing check (`../../../benchmarks/rich_replay.py#L100`) now uses the
existing `PASSENGER_EPS=1e-6`, matching Rust
[sequence admission](../../../engines/routeforge-v3/src/schedule.rs#L138) and
[verification](../../../engines/routeforge-v3/src/verify.rs#L29) for this predicate.
The retained after-repair Python run (`passenger-mixing-after.log`) passes
23 focused loading/adapter tests, including zero-residue sequential sharing
and an explicit mixing-allowed control. A matching
[Rust regression](../../../engines/routeforge-v3/tests/constraints.rs#L148)
first validates the near-integral input, then checks departure rejection with
`passenger_mixing` and acceptance when that policy is disabled; the
targeted native run (`passenger-mixing-rust.log`) passes. This changed no Rust
production policy, added no generic cargo feature and establishes no rich
route-quality or speed result. Other legacy Python numerical comparisons
still use their documented tolerances; this repair does not equate all
Python/Rust predicates automatically.

The seed26 observation that reported planning elapsed time can exceed its
declared cap is a separate resource-verification issue, owned by the current
benchmark/auditor correction. This constraint map does not certify that screen
or reinterpret its retained raw evidence.
