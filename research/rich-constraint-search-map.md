# Rich constraint semantics and search map

Source review, 2026-10-18. This note inventories the current RouteForge v3,
route-master and replay code. It adds no engine capability and reports no new
test execution or large-scale rich benchmark. Mathematical summaries below are
proposals unless explicitly identified as implemented.

## What is implemented

| Requirement | Current semantics and optimization path | Admission/replay evidence |
| --- | --- | --- |
| Male-only/female-only vehicle | `allowed_passenger_groups` is a vehicle whitelist. A passenger job is recognized by positive initial seats or any nonzero seat activity change. Missing group becomes `unspecified`; a female-only whitelist also rejects unspecified riders. General search filters vehicles using this policy. | [Model/enum:124–169](../engines/routeforge-v3/src/model.rs#L124-L169), [eligibility:24–65](../engines/routeforge-v3/src/schedule.rs#L24-L65), [test:103](../engines/routeforge-v3/tests/constraints.rs#L103). |
| No mixed passengers | `no_mixed_passengers` checks positive onboard seat counts for male/female/unspecified at route start and after every activity. At most one group can be present. A bus may serve different groups sequentially after emptying. | [Load/group replay:110–184](../engines/routeforge-v3/src/schedule.rs#L110-L184), [independent Rust verifier:19–31](../engines/routeforge-v3/src/verify.rs#L19-L31), [overlap versus sequential test:90](../engines/routeforge-v3/tests/constraints.rs#L90). |
| Multiple pickups/drops | A job contains multiple activities with signed resource changes. All its activities remain on one vehicle and appear exactly once. Default precedence puts every pickup before every delivery; explicit acyclic edges can express interleaving. Per-job load cannot become negative. | [Job/activities:202–251](../engines/routeforge-v3/src/model.rs#L202-L251), [edges:367](../engines/routeforge-v3/src/model.rs#L367), [sequence checks:146–209](../engines/routeforge-v3/src/schedule.rs#L146-L209), [multi-pick/drop test:120](../engines/routeforge-v3/tests/constraints.rs#L120). |
| Multi-resource capacity | Initial loads of assigned jobs are summed, then every activity changes its own job load and the vehicle total. Every resource is bounded at every prefix, not only at the end. Seats must be integral within numeric tolerance. | [Capacity:130](../engines/routeforge-v3/src/schedule.rs#L130), [model conservation/integral seats:655–669](../engines/routeforge-v3/src/model.rs#L655-L669), [test:151](../engines/routeforge-v3/tests/constraints.rs#L151). |
| Onboard work and live owner | The dynamic compiler reconstructs observed loads, removes completed activities, fixes the actual owner, makes remaining obligations required and preserves pickup clocks. A moving vehicle cannot acquire ordinary depot-loaded work implicitly. | [Residual compilation:424–479](../engines/routeforge-v3/src/dynamic.rs#L424-L479), [onboard validation:777](../engines/routeforge-v3/src/model.rs#L777), [dynamic tests:33,62,219](../engines/routeforge-v3/tests/dynamic.rs#L33). |
| Vehicle/site eligibility | Job allowed/forbidden IDs, required skills, per-place allowed IDs and depot-loading eligibility are checked before full scheduling. Every activity needs at least one compatible place. | [Compatibility:29–65](../engines/routeforge-v3/src/schedule.rs#L29-L65), [profile tests:126–207](../engines/routeforge-v3/tests/profiles.rs#L126-L207). |
| Windows, alternatives, ride limits | Scheduler branches over place/window/fuel labels. Ride limit is pickup departure to delivery service start, including onboard waits. A `max_ride_time_s` job is restricted to one paired pickup/drop; arbitrary multi-activity jobs remain supported without that paired clock. | [Scheduling:575](../engines/routeforge-v3/src/schedule.rs#L575), [ride replay:289–307](../engines/routeforge-v3/src/verify.rs#L289-L307), [paired/multi-activity boundary test:363](../engines/routeforge-v3/tests/profiles.rs#L363). |
| Fuel, traffic/weather, limits | Supplied traffic/weather multipliers and closures, load/idle fuel, stations, shifts, distance/duration, activity count and distinct places are modeled. These are supplied data; the engine is not itself a live weather/traffic provider. | [Fuel/conditions schema:189–288](../engines/routeforge-v3/src/model.rs#L189-L288), [scheduler fuel:250](../engines/routeforge-v3/src/schedule.rs#L250), [fuel/traffic/closure tests:189–255](../engines/routeforge-v3/tests/constraints.rs#L189-L255). |
| Arbitrary incompatible cargo/deliveries | **Not implemented.** There is no cargo class, pairwise job/class conflict graph, compartment allocation or general no-mixed-cargo policy. Passenger groups are a fixed three-value enum tied to `seats`; they are not a general freight type system. | The complete [Job schema:202–224](../engines/routeforge-v3/src/model.rs#L202-L224) and [Vehicle schema:148–177](../engines/routeforge-v3/src/model.rs#L148-L177) use `deny_unknown_fields`. An invented cargo policy field is rejected rather than enforced. |

### The distinction that matters

Vehicle eligibility and simultaneous occupancy are separate rules. For a bus
whose whitelist allows both groups and whose no-mix flag is true:

```
male pickup, male drop, female pickup, female drop       permitted by group policy
male pickup, female pickup, male drop, female drop       forbidden overlap
```

Other capacity/time/fuel constraints can still reject the first order. If both
delivery jobs are initially loaded at the depot, the conflicting occupancy is
already present at departure; changing delivery order cannot repair it. Group
updates occur at activity boundaries in the serialized service model, not as a
simulation of individual boarding during service. Passengers occupy seats, but
weight-only cargo with a passenger label is not made into a generic cargo class.

“Do not mix deliveries” needs an explicit scope before implementation:

1. Incompatible classes may not coexist onboard, but can use the same vehicle
   after unloading; this generalizes the passenger rule.
2. Different classes may not occur anywhere on one route, even sequentially;
   this is a stronger route-membership restriction.
3. Different requests may not overlap even within one class, or need separate
   compartments, washing, temperature ranges or ownership isolation; these need
   additional policy/state. `max_stops` is an activity-count limit, not a
   concurrent-shipment or compartment model.

Dedicated vehicle allowlists can express a fixed partition of cargo assignments.
They do not supply a general incompatibility graph for flexible vehicles.

## Admission versus optimization

RouteForge does optimize with these existing rules: general eligibility is used
in candidate-vehicle selection, and bounded multi-activity insertion enumerates
precedence-respecting sequences. The whole-request fallback keeps contiguous
pickup/drop blocks available when a narrow beam loses a nonmixed solution.
Every candidate must pass the scheduler before replacing a route. See
[eligibility:113](../engines/routeforge-v3/src/solver.rs#L113),
[sequences/block insertion:697–870](../engines/routeforge-v3/src/solver.rs#L697-L870)
and [on-route admission:984–1038](../engines/routeforge-v3/src/solver.rs#L984-L1038).
The narrow-beam nonmixed regression actually invokes `solve`, rather than only
the validator: [test:228](../engines/routeforge-v3/tests/search_regressions.rs#L228).

Support differs by neighborhood. `rich_descent` reschedules rich single-delivery
moves, but its guard requires one delivery/one place, no ride limit and no locked
prefix. It is not a general pickup/drop exchange kernel. Bounded suffix
relocation can reorder multi-activity work after commitments while retaining
the same owner; it skips routes longer than 512 activities. The general solver
also has insertion, relocation, ruin/recreate and ejection repair paths using
whole jobs. These mechanisms are heuristic and do not establish a rich optimum.
See [rich guard:19–34](../engines/routeforge-v3/src/rich_descent.rs#L19-L34),
[suffix guard/commit:24–124](../engines/routeforge-v3/src/suffix_descent.rs#L24-L124)
and [solver ejection repair:1266](../engines/routeforge-v3/src/solver.rs#L1266).

Specialized static backends deliberately refuse passenger, onboard and other
rich features instead of dropping them: [static guard:945–963](../engines/routeforge-v3/src/static_search.rs#L945-L963).
The newer `tour-search` benchmark is separately certified pure geometric CVRP;
its adapters reject seats/passenger policies, multi-activity work, fuel and
dynamic conditions. Its 5k/10k results are not rich-constraint scaling evidence:
adapter exclusions:40–65 (`../benchmarks/common.py#L40-L65`).

Route-master searches **among whole already scheduled route columns**, with
job conflicts and physical-vehicle conflicts. It does not generate arbitrary
pickup/drop interleavings. It maps stable business/activity IDs, reschedules
under the current rich model, rejects partial jobs or wrong owners, then
verifies the selected published plan. An invalid publication retains the
verified incumbent with explicit errors. See recombine:226–409 (`../engines/route-master/src/lib.rs#L226-L409`)
and column representation:151 (`../engines/route-master/src/lib.rs#L151`).
The route-master tests cover split pickup/drop columns:248 (`../engines/route-master/tests/recombination.rs#L248`),
live owner/prefix/current traffic:267 (`../engines/route-master/tests/recombination.rs#L267`)
and mixing versus capacity rejection:348 (`../engines/route-master/tests/recombination.rs#L348`).

The scheduler uses finite insertion and schedule beams and bounded station/hop
choices; a rejected proposal can therefore mean no retained feasible schedule,
not a proof of mathematical infeasibility. Independent Rust verification
replays a proposed complete schedule without trusting search labels. The Python
replay independently checks group occupancy, capacities, precedence and emitted
times; `rich_check` adds required work, commitments, fixed starts and historical
places. This review identified a missing depot-loading eligibility check in the
Python wrapper. It is now repaired with the Rust predicate and `1e-6` threshold:
ordinary initial load above that threshold needs depot loading or `already_onboard` status.
The five complete-schedule regression cases (`../benchmarks/test_rich_loading.py`)
pass in the retained run (`../engines/tour-search/verification/python-rich-loading-v4.log`).
The legacy replay remains unchanged. This predicate
alone does not authenticate an onboard observation; continue using the dynamic
compiler, `verify_replan` and Rust verification for live ownership/load claims.
Sources: [beam:291–319,595–605](../engines/routeforge-v3/src/schedule.rs#L291-L319),
[Rust live loading eligibility:103–122](../engines/routeforge-v3/src/verify.rs#L103-L122),
Python occupancy replay:81–145 (`../benchmarks/rich_replay.py#L81-L145`),
Python operational additions:5–31 (`../benchmarks/rich_check.py#L5-L31`),
[replan verifier:824](../engines/routeforge-v3/src/dynamic.rs#L824).

## Exact route feasibility

Let a vehicle route contain ordered activities `a1…am` and assigned jobs `Jv`.
Job `j` has initial resource vector `Ij` and activity change vector `δi`.
Immediately after activity prefix `k` (also including `k=0`):

```
qj(k) = Ij + Σ{i≤k, job(ai)=j} δi
L(k)  = Σ{j∈Jv} qj(k)
```

For every resource and every prefix require `qj(k) ≥ 0` and
`0 ≤ L(k) ≤ capacity(v)`. Each activity appears once, every assigned job's
activities use one vehicle, its precedence edges hold, and conservation gives
`qj(m)=0`. All assigned initial loads contribute at departure, including work
whose first stop occurs late in the route. In the implementation comparisons
use `EPS=1e-6`; seats must be integral within that tolerance.

For a passenger job with group `g(j)` and seat dimension `s`, define
`Gg(k)=Σ{j:g(j)=g} qj,s(k)`. Vehicle eligibility requires
`g(j) ∈ allowed_groups(v)`. The no-mix rule is

```
Σg 1[Gg(k)>0] ≤ 1       for every k=0…m
```

For a proposed generic cargo extension with class quantities `Gc(k)` and a
symmetric incompatibility edge set `H`, require
`Gc(k)·Gd(k)=0` for every `{c,d}∈H` and every prefix. That is a proposed new
predicate, not an existing JSON field or optimization feature.

Load/compatibility is only part of feasibility. Every chosen activity place
must allow the vehicle. With arrival `Ai`, service start `Si` and service
duration `σi`, require `Si≥Ai`, `Si` in one original window and departure
`Di=Si+σi`. The next arrival uses the actual directed, departure-time-dependent
network transition. All shifts, route/place/activity limits, fuel reserves and
station rules must hold. A paired ride satisfies
`Sdrop−Dpickup≤max_ride_time`, including onboard waiting. Committed prefixes and
observed onboard owners are hard constraints. A complete dispatch also covers
all required work; an optional partial result is not permission to omit an
onboard drop. The compiler preserves an observed ride deadline by cutting the
remaining delivery windows, not by restarting the pickup clock.

## Proposed composable summaries

These are acceleration candidates for new rich search, not permission to bypass
current full admission.

**Resource prefixes.** A segment can store total change `Δ`, minimum prefix
change `m` and maximum prefix change `M`, including the empty prefix. For
concatenation `A·B`, componentwise:

```
ΔAB = ΔA + ΔB
mAB = min(mA, ΔA+mB)
MAB = max(MA, ΔA+MB)
```

Given the route's correct initial load `L0`, capacity is exactly
`L0+m≥0` and `L0+M≤Q`. Moving a job changes its initial-load membership once;
do not count its initial load separately in every segment containing an
activity. Total vehicle capacity summaries cannot detect one job delivering
another job's load: retain sparse per-job boundary/prefix summaries or replay
all affected jobs, as well as precedence and same-owner closure.

**Eligibility and fixed route types.** Intersect allowed-vehicle bitsets and
check required skills for the complete set of assigned jobs. For fixed selected
places include their site whitelist. If a future policy forbids different
classes anywhere on a route, class masks and conflict masks compose by union
and cross-conflict checks. Such a mask is conservative but incorrect as an
exact test for the existing sequentially shareable passenger policy.

**Simultaneous occupancy.** Per-class minimum/maximum prefixes alone are
insufficient. `M+,M−,F+,F−` and `M+,F+,M−,F−` have identical class totals and
individual extrema, but only the first order is nonmixed. An exact segment
summary can instead represent its admissible incoming group-load domain
`ΦS(x)` and total change `ΔS`:

```
ΦAB(x) = ΦA(x) ∧ ΦB(x+ΔA)
ΔAB    = ΔA+ΔB
```

Store prefix group vectors initially for a straightforward exact implementation.
For a forbidden pair, each prefix forbids the incoming upper-right quadrant
`xg>−Pg(k), xh>−Ph(k)`. Keeping the nondominated threshold frontier preserves
this union exactly; concatenation shifts B's thresholds by `−ΔA` and merges
frontiers. Profile size can grow with segment length. Do not advertise a
constant-size exact no-mix summary or truncate a frontier without retaining a
safe full-replay fallback. Sparse class-conflict edges avoid an unconditional
quadratic class matrix.

**Time, fuel and commitments.** Store directed endpoints and forward/reverse
travel costs separately. Static timing transfer functions can compose, but
disjoint windows, alternative places, fuel choices and open ride clocks require
additional state/labels. A scalar earliest-arrival value is not a complete
rich summary when later boarding or refuelling choices matter. Keep open
pickup identities/timestamps, initial load, observed fuel and fixed prefix
state explicit; retain the full scheduler/replay until a profile is proved
exact for a guarded subdomain. Cached summaries must be invalidated by changed
route membership, selected places, vehicle state, conditions and model revision.

## Required checks before a generic incompatibility claim

Keep the current [onboard no-mix](../engines/routeforge-v3/tests/constraints.rs#L90),
[female-only/unknown-group](../engines/routeforge-v3/tests/constraints.rs#L103),
[multi-pick/drop](../engines/routeforge-v3/tests/constraints.rs#L120),
[observed ride clock](../engines/routeforge-v3/tests/dynamic.rs#L33),
[no disappearing onboard cargo](../engines/routeforge-v3/tests/dynamic.rs#L62)
and [no phantom depot cargo](../engines/routeforge-v3/tests/dynamic.rs#L219)
contracts. For any new cargo graph, add independently known overlapping versus
sequential routes, incompatible initial depot loads, same-class permitted
overlap, permitted A/B but forbidden A/C, fractional freight quantities,
multiple resources and owner-preserving live replanning. Verify composition
against a direct prefix scan over exhaustive tiny sequences, including
nonzero incoming group loads and repeated pickups/drops. Unknown policies must
remain explicit errors. Rejected multi-route transactions must retain coverage
and incumbent bytes, as in [rich transaction rollback:119](../engines/routeforge-v3/tests/rich_transactions.rs#L119).

Search admission, an independent verifier, fixture tests and large-scale
matched quality/runtime results are separate evidence. This source review
establishes the first two code paths and identifies existing test assertions;
it does not rerun them or establish thousands-stop rich performance.
