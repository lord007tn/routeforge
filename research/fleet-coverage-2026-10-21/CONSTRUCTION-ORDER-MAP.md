# Construction order restrictions in frozen 12q

21 October 2026. Source inspection only. No optimizer, native test, dataset
parsing or new benchmark was executed for this map. The existing measured 12q
result is full 5k coverage and 4,849/4,853 required jobs at 10k. This document
does not prove the cause of those four misses or assert that the proposed search
will recover them within the existing budget.

## Source identity

All engine references below are to the immutable
12q engine snapshot (`../../work/fleet-coverage/candidate-12q-source/engines/routeforge-v3/`),
not the changing active engine. SHA-256 values were read directly from these
source files during this inspection.

| File | SHA-256 |
| --- | --- |
| `src/coverage_backbone.rs` | `4febf7505e3baa5348558e5bd615b56d9692205544f8e45123e19f2be7022dc4` |
| `src/pickup_matching.rs` | `9450b7b0719e72e9925fe3238ee61c606163322c338fee9001fd5c16bbaf5265` |
| `src/solver.rs` | `d67e06b83945d00d3ff5d9a70530d0a3d8e7e2c90c9a30d7fe973cb1cc0865b0` |
| `src/model.rs` | `d242afdf2007deaf60553fedc56028590446d9928b486ee1f17e131f729abfe3` |
| `src/schedule.rs` | `80cc48894c87607aa335dbe7ec9507bfddb5e823bb14de208946a8b1c3e56c6b` |
| `src/rich_descent.rs` | `c32d18e40c33c3b419e234129f90c97c1a0f32d129bb0ea531d850cb493427e2` |
| `research/fleet-quality-2026-10-19/scenarios/generate.py` | `a99cefb18be47842797f81a215bdd02f9791a1cc278177b9f9f03a80f085bfb8` |
| `research/fleet-quality-2026-10-19/scenarios/materialize.py` | `6cf1333716a4f403c18b91e8c3266628307a16da303470f54bee57842cd939eb` |

## Where choices become difficult to undo

The source does not support attributing the misses to a simple greedy
earliest-pickup owner assignment. Ownership remains revisable; the activity
structure presented to that assignment is much less flexible.

| Stage | Frozen source and exact symbol | Restriction observed |
| --- | --- | --- |
| Nominal block time | `../../work/fleet-coverage/candidate-12q-source/engines/routeforge-v3/src/coverage_backbone.rs`, `first_start:54`, `block:62` | A block's nominal start/finish use the earliest window starts. They are not a rich-scheduled operational interval. |
| Whole-job block | `../../work/fleet-coverage/candidate-12q-source/engines/routeforge-v3/src/solver.rs`, `Search::job_block:891` | Takes the first index-ordered ready activity until one topological order is complete. Other legal within-job orders are not enumerated here. |
| Pairing | `../../work/fleet-coverage/candidate-12q-source/engines/routeforge-v3/src/pickup_matching.rs`, `join:14`, `select:616` | A joined block fixes pickup-pickup-drop-drop order; each part is sorted by nominal earliest start. Nominations at lines 661-669 seek exact nominal consecutive pickup starts. |
| Continuation cover | `coverage_backbone::chains:597` | Sorts by nominal earliest start/finish. Lines 611-645 allow strict forward rank and equal endpoint continuations; ordinary linking cannot express arbitrary interjob activity interleaving. |
| Cross-endpoint bridge | `coverage_backbone::bridge_fragments:823` | Concatenates entire paths. A rich witness admits that ordered concatenation; it does not search other internal orders. |
| Owner ranking | `coverage_backbone::Assignment::run:1124` | Sorts paths by fewest proxy owners, then longer distance and more stops. This is not chronological early-pickup ordering. |
| Owner augmentation | `Assignment::augment:1071`, `admitted:1055`, `sequence:1015` | Recursively reassigns earlier complete paths after rich admission, but always presents their fixed concatenated activity sequence. |
| Decomposition fallback | `Assignment::split:1091` | Dismantles the currently failed path. An already admitted blocking path cannot be dismantled by augmentation merely because a later path needs its resources. |
| Sharing one owner | `Assignment::run:1161` | Sorts whole blocks by nominal start/finish, concatenates them, and richly schedules the result. No interleaving across those blocks. |
| Later insertion | `Search::sequences:806`, `block_sequences:915`, `on_route:1793` | Inserts new activities into copies of the old sequence. The old activities retain their global relative order. |
| Rich route descent | `../../work/fleet-coverage/candidate-12q-source/engines/routeforge-v3/src/rich_descent.rs`, `supported:18` | Declines this mixed multi-activity profile, so that descent does not later release these order choices. |

Proxy owner sets and nominal times are search hints. Full route admission is
still `Search::coverage_candidate` (`solver.rs:1147`) calling the original rich
`schedule` under the shared deadline. None of these proxy restrictions declares
a job mathematically infeasible or narrows its canonical eligibility.

## Why the scenario can expose this boundary

[generate.py](../fleet-quality-2026-10-19/scenarios/generate.py) constructs two-job
loading batches before their deliveries (lines 193-204), and four-activity cargo
jobs with two pickups and two drops (lines 61-65). `Job::edges`
(`../../work/fleet-coverage/candidate-12q-source/engines/routeforge-v3/src/model.rs`:455)
normally requires each pickup before each delivery; it does not impose the
extra interjob ordering selected by a bundle or an old global route.

The generator gives ordinary activities two windows separated by 1,800 seconds
(lines 230-235), heterogeneous capability/capacity profiles (75-85), finite
distance/shift limits (226-228), and driver breaks/handovers (244-254).
[materialize.py](../fleet-quality-2026-10-19/scenarios/materialize.py), `observe`
and `update`, compiles a common observed availability boundary, actual carried
work and an accepted prefix, then changes stops, capacity and travel conditions.
A nominal earliest-start chain is therefore not the same object as the remaining
operational schedule.

An admitted early depot batch can consequently occupy a route structure that
would need to be unpacked or interleaved differently to accommodate a later
scarce pickup. That is a generic reachable search limitation, not a demonstrated
explanation of any particular missing job. No optimizer rule should use the
generator's vehicle IDs, role indices, hidden sequences or witness.

## Proposed mechanism: rebuild the failed alternating component

When owner augmentation fails, retain the visited vehicles and the complete
paths currently blocking them. Reconstruct this bounded component, including
previously successful bundles, instead of only splitting the failing path:

1. Gather whole free jobs from its paths. Keep actual custody, carried jobs and
   accepted activity/place prefixes fixed. Retain the existing rich-valid route
   columns as rollback options.
2. Unpack pairings/path concatenations in the component. Nominate alternative
   complete orders using precedence-ready activities, multiple windows and
   shared rich prefix transitions. Existing per-job order can be retained in a
   narrower first experiment while releasing interjob global order.
3. Generate bounded rich-valid route columns for genuine compatible vehicles;
   choose columns jointly so every old obligation and the added missing work
   occurs exactly once. Ownership changes are proposal choices, never rewritten
   allowlists or inferred transfers.
4. Commit the complete component only for a strict coverage improvement, with
   exact job/activity accounting, all outer coupling checks, an unexpired caller
   deadline and final original-world replay. Otherwise retain the incumbent.

Component size, nominee count, frontier count, rich probes and master search
must be bounded inside the unchanged CPU/time budgets. This mechanism differs
from enlarging insertion nominations: it can dismantle a successful blocking
bundle and change old free activities' interjob order before final construction
ownership is committed. It is a research proposal, not implemented support or a
measured improvement.

## Constraint and evidence boundaries

The complete [constraint contract](CONSTRAINT-CONTRACT.md) remains binding.
Per-route transitions must continue using the existing rich scheduler for
capacity, passenger/cargo mixing, equipment/temperature, FIFO exposure, service,
windows, traffic/weather/closures, fuel, driver calendars/handovers and route
limits. Cross-route exact coverage, synchronized transfers and cumulative
custody exposure, factual history/residual identity and business admission remain
outer requirements. A prefix clone is not an independent fleet certificate.

An alternating-set deficit applies only to the tested path/route-column graph.
It is not a lower bound proving infeasibility of the original VRP, especially
when rich scheduling is bounded or a deadline interrupts edge exploration.
No 10k full-coverage, speed, distance or production claim follows from this map.

## Existing reorder nomination primitives

An earlier, unselected prototype already contains a multiway per-job chain
merge. In
`../../work/fleet-coverage/coverage_backbone_scarcity_repack_v5.rs`
(`DF87105086D1A0936DD123B8947478EA822415D170B3C62E1DCEFAE6CAE9BC7F`),
`preserves_event_jobs:1204` compares each old job's exact ordered StopRef vector,
all added whole-job vectors, and the unchanged accepted activity prefix.
`merge_route_events:1222` extracts one chain per old job after the prefix and
repeatedly chooses an available chain head. It retains old within-job order
while releasing interjob order. The proposed sequence is not a certificate;
outer callers still richly schedule it. It uses base travel, nominal propagated
clock, aggregate capacity screening and early/urgent window rankings. It does
not use the full original visit intervals to preserve or deliberately invert
selected interjob relations, and does not carry native cargo/fuel/driver labels.

`../../work/fleet-coverage/coverage_backbone_event_beam_v2.rs`
(`A88DF221FDC770DB51B82F153882EF259D34A51E79B8B5B549CB7DC705CF2CE4`)
extends the same chain representation with `event_beam_sequences:1538` and a
bounded beam. `merge_route_events:1610` sends completed nominees to the actual
rich scheduler. Its timing/exposure values remain approximate nomination
proxies; it is not shared native prefix physics and was not selected after its
earlier measured experiment. No new result for it is asserted here.

Actual route information is already available separately:
`event_nearness` (v5:1304) compares all pending activity endpoints/windows with
old visits' locations/service starts; `repack_headroom` (v5:1679) scans old
scheduled visits/load changes over a nominal pending pickup-to-drop interval.
Neither is a complete interjob reorder generator. Active
[coverage_pair::RouteIndex](../../engines/routeforge-v3/src/coverage_pair.rs):26
stores actual departure times and loads, but its `PairPlan` gaps explicitly
refer to the unchanged global old sequence, so it cannot release that order.

The reusable primitive is therefore the guarded per-job-chain merge plus its
exact preservation check. A distinct, unimplemented nomination extension could
use old service/occupation intervals only as ranking anchors, retain the
original order as fallback, and nominate a small number of deliberate interjob
inversions near a blocked pickup/drop interval. Old per-job order and factual
prefixes must remain exact; each complete candidate still requires rich
scheduling and outer admission. Original intervals become stale after any
reorder or membership/owner change, so they must never become hard precedence,
capacity bounds, frozen waits or claimed operational facts.
