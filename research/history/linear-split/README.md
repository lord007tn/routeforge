# Exact limited-fleet capacity Split in O(k n)

This research kernel finds the minimum-cost **contiguous partition of one
fixed customer order**, using at most `k` nonempty routes. It does not optimize
that order or solve the full CVRP. The single implementation now lives at
`engines/routeforge-v3/src/capacity_split_linear.rs`; `linear_split.rs` here is
only its standalone test entry point. The experimental current cross-route
module imports it privately. Published `localized_cvrp`, the library selector
and frozen benchmark/baseline sources remain unchanged. No integrated quality
or speed result follows from this source checkpoint.

The algorithm is established: Vidal's [Split algorithm in
O(n)](https://arxiv.org/html/1508.02759v2), Sections 3 and 4.1, describes a
linear deque decoder and its O(k n) limited-fleet extension. This implementation
uses the separable fixed-order route cost and positive-demand feasible window
directly; it does not translate competitor source code or claim novelty.

## Existing source boundary

The inspected published foundation,
`baselines/baseline-release-4409/source/src/localized_cvrp.rs::split_order`
(line 409), and the frozen quiet15 foundation's
`engines/routeforge-v3/src/cross_route_cvrp.rs::split_order` (original line 536), nest
route count, endpoint and reverse feasible predecessor scans. They use the
classical O(k n B) recurrence, where B bounds customers in a feasible segment.
Their ordinary related experimental variants retain that scan.

`engines/routeforge-v3/src/split_population.rs::Decoder::split` first builds
explicit feasible route arcs, including time-window/return checks, then runs a
layered limited-fleet fallback over those arcs. Its tests include a directed,
nonmetric later-depot-return witness. That richer decoder is not replaced by
this capacity-only file. The inspected `VecDeque` uses in the routeforge-v3
foundation belong to session or dirty-work scheduling, not linear Split.
No equivalent linear limited-fleet implementation/test was found in this
bounded source search; this is not a claim about every historical artifact.

Before integration, the current cross-route file exactly matched the frozen
quiet15 kernel SHA256
`1fbdface1ba9107905452e7a143965b5324df907d6ae09bcd88f2abd2dc0c560`.
The immutable quiet15 copy remains under
`results/competition-round5/large-search/candidates/415cbacb46595f1074987f509b0b62433303cf777515673c1eb440a30e8c874e/source/engines/routeforge-v3/src/`.
The current experimental cross-route file is the integration target; editing it
does not retroactively alter that artifact or its recorded performance.

## Inputs and exact domain

`capacity_split_linear.rs` uses only `std`. The `Input` contains:

- strictly positive `u64` demands and one homogeneous `u64` capacity;
- directed depot-out and depot-back costs for each ordered customer;
- the `n-1` directed costs between consecutive ordered customers;
- a nonnegative `u64` fixed charge per used vehicle and a maximum fleet count.

All cost inputs may be zero. Asymmetry and failure of the triangle inequality
are allowed: route feasibility here depends only on total capacity, and route
cost is the sum of the explicitly provided arcs and fixed charge. Fleet size
is clamped to `n`, because empty routes are excluded. A zero-capacity or zero-
vehicle nonempty problem is infeasible. An empty order has cost zero and no
routes, including with no available vehicles.

The interface does not represent pickup/drop precedence, multiple resources,
time windows, passenger policies, cargo incompatibility, traffic, fuel, route
duration, heterogeneous vehicles, locked work or soft overload. Such models
must not be projected into this API by discarding constraints. Gibbons,
Ventresca and Ombuki-Berman's [2026 Split
extension](https://arxiv.org/html/2601.17572v1) studies additional pickup/delivery
and time-window cases with specific assumptions; those results do not turn
this implementation into a rich-constraint decoder. In particular, its
time-window extension needs depot-related travel-time triangle conditions.

## Recurrence and deque proof

Positions are zero based; a route is `[s,e)`. Define

```text
L[t] = sum(demand[i], i < t)
A[0] = 0
A[t] = sum(internal_arc[i], i < t),  0 < t < n

route(s,e) = depot_out[s] + A[e-1] - A[s]
             + depot_back[e-1] + fixed_vehicle_cost
```

Let `D[r,e]` be the cheapest cost of the first `e` customers in exactly `r`
nonempty routes, with only `D[0,0]=0` initially reachable. At a fixed layer:

```text
D[r,e] = A[e-1] + depot_back[e-1] + fixed_vehicle_cost
         + min(phi(s): s < e, L[e]-L[s] <= capacity)
phi(s) = D[r-1,s] + depot_out[s] - A[s]
```

Only reachable predecessors enter the deque. Starts arrive in increasing
order, and strictly positive demands make their load prefixes increasing.
An expired front can never become feasible at a later endpoint. A new start
with no greater potential dominates an older start: it costs no more at every
common future endpoint and has at least as much capacity slack. Remove such
older starts from the back. Remaining potentials are strictly increasing,
so the first feasible deque entry is an exact minimum.

Equality removes the older start, preserving the old reverse-start scan's
largest-start tie. Each DP predecessor then recursively preserves that rule
for its own prefix. The final minimum is scanned in increasing route count
with strict improvement, so equal objective values choose fewer vehicles.
Equivalently, tied equal-count partitions maximize the vector of route starts
read from last route to first. The exhaustive oracle uses this independent
partition ordering rather than copying the DP recurrence.

Each predecessor is pushed once and removed at most once in a layer. There
are at most `n` front extensions per layer, giving O(k n) work, including
initializing/reconstructing the predecessor table. Two cost rows and the deque
use O(n) space; the predecessor table uses O(k n). No n-by-n distance table or
explicit feasible-segment graph is built. This is a theoretical operation
bound, not a measured speedup over the current engine.

## API, arithmetic and cancellation

```rust
pub fn split(input: Input<'_>, deadline: Instant)
    -> Result<Option<Split>, Error>
```

`Some(Split)` contains half-open position ranges, the exact `u64` objective,
and actual kernel operation counters: layers, endpoints, pushes, front/back
pops and front extensions. `None` proves capacity/fleet infeasibility for this
fixed order. An error returns no partial partition.

Load prefixes use checked `u128`. Internal-cost prefixes, DP costs and signed
potentials use checked `i128`, allowing negative potentials and intermediate
costs above `u64`. The published optimal objective must fit `u64`; otherwise
the result is `Error::Overflow`, rather than a wrapped or saturated score.
Dimensions, allocation sizes and counters are checked; allocation failures
are explicit. On a wide-arithmetic failure the method refuses the input,
without claiming infeasibility. It does not silently discard overflowing
candidate labels. A large internal prefix can exceed `u64` even while the
selected singleton-route solution costs zero; this case is tested.

Cancellation is cooperative at preprocessing, allocation, DP/deque and
reconstruction boundaries and before returning either a partition or normal
infeasibility. An expired call returns `Error::Deadline`. Allocation/fill and
OS scheduling are not preempted, so this is not a hard wall-clock guarantee.
The private expiry callback supports deterministic tests of every cooperative
stop in a completed sample call; it is not a production timing override.

## Authored independent checks and root-owned execution

There are 13 ordinary tests in this file. The independent oracle enumerates
all cut masks, sums demands directly and adds every route's original depot,
internal and fixed-cost arcs. It has no Bellman table, distance-prefix
subtraction or deque. It records enumerated partitions and actual arc additions
separately from the kernel's operation counts.

The authored cases cover all positive-demand vectors over `{1,2,3}` through
length five with multiple capacities/fleets/cost families; all binary directed
cost arrays through length three; every cut mask for additional orders through
length nine; tied duplicate costs/zero arcs, fixed charges, nonmetric directed
costs, empty/infeasible/limited fleets, malformed arrays, zero demands, wide
prefixes, output overflow, expiry at every sample checkpoint, and a 512-job
operation-count bound with all capacity intervals feasible. Root observed all
13 optimized standalone tests pass with warnings denied and formatting checked
before moving this unchanged algorithm/test body into the shared source file.
Root subsequently builds the isolated candidate and observes all29 optimized
example tests pass, including these13 kernel tests and six new integration
tests. Strict release Clippy with warnings denied and formatting checks pass.

Root can run without Cargo or external dependencies, from the lab root:

```text
rustfmt --check engines/routeforge-v3/src/capacity_split_linear.rs research/linear-split/linear_split.rs
rustc --edition=2021 --test -O -D warnings research/linear-split/linear_split.rs -o work/linear-split-tests
work/linear-split-tests --test-threads=1
```

Use an appropriate executable suffix/path on Windows. This standalone test
binary does not modify a production build/source closure. The actual candidate
CLI and canonical publisher also pass a tiny triangle compatibility check at
cost12. That check claims neither linear activation nor route-quality gain.
Richer-constraint decoding and a measured causal decoder-speed improvement
remain unverified.

## Guarded experimental eight-route policy

Current `cross_route_cvrp.rs` imports the one kernel source with a private
`#[path]` module. The existing integer-geometry certificate must already hold;
the integration does not copy or alter the metric. Admission additionally
requires exactly one resource, a unit distance objective with zero time/fuel
weights, positive integer demands, positive integer capacity, and a nonnegative
integer fixed vehicle cost. The selected region has at most eight nonempty
routes and 1,600 jobs. All demands, capacity and their regional sum must fit
the exact-integer range through `2^53-1`.

It is not sufficient for only the final DP score to fit that range. Every
rounded arc is bounded by `M=2^20` under the pre-existing geometry certificate.
For `n` regional jobs, at most `k` routes and fixed charge `F`, the guard requires

```text
(2*n + 2*k + 1)*M + k*F <= 2^53-1.
```

This bounds all nonnegative DP labels, internal prefixes and the old
left-associated `previous + out + internal_end - internal_start + back + F`
intermediates before subtraction. Hence the guarded integer recurrence has
the same values and largest-start/fewest-route ties as the original f64 DP,
including its integral-load capacity comparison with EPS. Each actual arc is
also checked before conversion; a bad certificate or unexpected value refuses
the operator. No float is silently rounded into the integer input domain.

At the existing 256-iteration regional nomination, the eight closest nonempty
routes are tested for this domain. If they fail admission, the original four-
route, 800-job Bellman path is retained, including its existing row polish.
Admitted regions keep the existing angular/nearest-neighbor construction and
RNG calls, then use exact linear Split. Their complete decoded partition is
checked for ordered coverage, capacity and physical cost before any route edit.
The same first-improving reversal order and five-pass polish cap run on private
rows. An observed expiry discards those rows. Only a complete staged result is
published through the original journal/refresh/activation mechanism; there is
no cooperative cancellation point halfway through publication. OS scheduling
still prevents a hard wall-clock guarantee.

The outer acceptance/RNG policy, original `intra()` outside this staged path,
final four-percent pair phase and final canonical admission remain unchanged.
This is a **whole policy variant** with a larger regional neighborhood and
transactional polish, not a pure decoder-speed ablation or novel mathematics.

New counters attest actual linear calls, complete partitions, refusals,
deadlines and maximum admitted regional routes/jobs. Work fields explicitly
named `linear_split_completed_*` sum only the completed kernel's endpoints,
pushes, pops and extensions; they do not estimate work before an aborted call.
`regional_deadlines` counts expiry of the private polish. Local move/candidate
counters still describe attempted search work, including staged work that can
be discarded, as other rollback search work already does.

Six focused integration tests pass in the owned cross-route file:
integer linear/Bellman/cut-mask agreement, numeric/domain rejection, original
fractional multidimensional fallback, a known positive eight-route case with
full scheduled coverage and rollback, 1,600-job/arithmetic admission boundaries,
and expired decode/private-polish nonpublication. The 13 independent kernel
tests remain in the single shared implementation. No new environment knob,
Cargo dependency, public selector or example source is added.

Root's completed build isolates the quiet15 manifest's exact 27-entry source
closure and substitutes only this current cross-route file and the added
kernel. Other current working-tree files can differ from quiet15; compiling
them all would not establish this narrowly scoped candidate's identity.
The optimized candidate SHA256 is
`0c6f5ca41b0c9386a52b3377cbb0b1b7bd65c6f3e48a5f57d84669946ed1cacc`.
Its retained28-source/25-Rust compiler dependency closure, exact optimized
non-test artifact and final successful build receipt are independently admitted
in the build evidence (`../../../results/competition-round5/linear-regional-build-01/optimized-artifact-admission.json`).

## Observed development screen: reject this eight-route policy

The seed76 archive (`../../../results/competition-round5/tour-search/route-regional-ghent2-76/summary.json`)
contains six valid fresh cold outcomes under the fixed complete30s wall/CPU,
CPU4, one-worker,8GiB contract. The candidate loses to both controls at both
sizes, so `stop_no_both_size_quality_win` rejects promotion.

| Stops | Eight-route candidate | Quiet15 | FILO2 |
| --- | ---: | ---: | ---: |
|5000|134334|134214|134093|
|10000|243933|243752|242348|

Actual activation is demonstrated:5k records557 calls,117 completed decodes,
440 refusals and max8 routes/847 jobs;10k records619 calls,74 completed,
545 refusals and max8/838. Both report zero decoder/private-polish deadlines.
Completed decodes are not necessarily accepted global improvements. Both
runs reach the original one-million iteration ceiling; the complete outer
wall/CPU cap remains authoritative. The compound refusal counter covers
domain/arc conversion, kernel infeasibility/errors and replay rejection.
It cannot retrospectively prove how many nominated orders were infeasible.
No fixed-work decoder speed comparison was run.

The source creates one angular or random-start nearest-neighbor order per
regional call and decodes it once. Total load at most `k*Q` does not ensure
that this order has a feasible contiguous partition: with capacity10 and two
vehicles, old rows `[6,4] / [6,4]` are feasible, but order `[6,6,4,4]` needs
three routes. This establishes a limitation of fixed-order nomination, not
the measured cause of the quality loss or a defect in exact Split.

A bounded next diagnostic is cyclic seam feasibility, before introducing
another runtime policy. On a doubled positive-demand order, two pointers
compute each start's farthest feasible endpoint in O(n). Greedy farthest
prefixes give the minimum route count for a fixed seam; at most `k` jumps
classify each of `n` seams in O(k n). Keep the original seam if feasible;
otherwise one deterministic feasible seam can be nominated and decoded once.
The example above is rescued by rotation; `[6,6,6,4,4,4]` at capacity10 with
three vehicles has no feasible rotation, so no seam rescue is guaranteed.
The fixed-order cost optimum is still computed by the same exact decoder;
choosing a seam by depot-break cost would be a heuristic nomination.
Explicit refusal-reason counters and exhaustive cut/seam oracle tests are
needed before measuring rescue frequency and fresh quality. This diagnostic
is proposed, unimplemented and unbenchmarked at this checkpoint. It applies
only to the existing certified capacity domain, not rich pickups/windows or
mixing policies.

## Subsequent source checkpoint: capacity-only cyclic seam rescue

The next experimental source revision implements that bounded proposal only
after an admitted region's original exact Split returns `Ok(None)`. A feasible
original order is returned unchanged; numeric errors, deadline errors and
domain or materialization refusal do not trigger rescue. There are no new RNG
calls, settings, soft loads or broader selector changes. Before editing, both
current files matched frozen build01:

```text
cross_route_cvrp.rs       4a85f21a00c779d2cc03a725fab73637834a1ba35ee9d9576d8d6e1bf6e4f1cc
capacity_split_linear.rs 9b825e7f9fe5d257b9552c6522b854c37e5a6ca2412c802ee4aaa10d9bc94077
```

The pure helper duplicates the strictly positive demand order, builds checked
load prefixes and computes each doubled position's farthest capacity-feasible
successor using a monotone two-pointer scan. For each cyclic start, at most
`min(k,n)` greedy jumps decide whether its next `n` jobs fit the fleet. A final
jump may pass the target: truncation removes positive demand, so that last
route remains feasible. Every start is classified on normal completion,
including a no-feasible-seam result. Capacity zero, no vehicles and individually
oversized jobs yield no feasible seam. Empty or malformed/zero-demand input
is refused rather than assigned a fictitious cyclic predecessor.

The established greedy proof is capacity-only: after a given number of routes,
taking each longest feasible prefix reaches at least as far as any feasible
partition. The farthest-successor map is nondecreasing, giving the induction
step. Thus reaching the target in at most `k` jumps is equivalent to existence
of a capacity-feasible at-most-`k` partition of that rotation. The right pointer
advances at most `2n` times; all classifications use at most `k*n` jumps and
O(n) storage. This is not novel mathematics.

If start zero is feasible, it is preserved regardless of other nomination
scores. Otherwise select a feasible seam by the smallest signed integer
depot-break penalty, with smallest original index on ties:

```text
depot_out[start] + depot_back[previous] - cyclic_arc(previous,start)
```

This score is a deterministic nomination heuristic, **not the minimum exact
Split cost over all rotations**. Fixed charges and all final cuts affect that
cost. Integration guards the new last-to-first arc under the same certified
metric bound, rotates IDs and all ordered input arrays once, and runs exactly
one additional Split. It does not enumerate candidate decodes or add a random
draw. Complete capacity/cost/coverage replay, private polish and atomic
publication remain mandatory. Incomplete classification or second decoding
publishes no rescued partition.

Legacy `linear_split_calls` still counts regional attempts including preparation;
new `linear_split_decode_calls` counts actual decoder calls, at most two per
regional attempt. Legacy `linear_split_refusals` still includes the original
infeasible-order event even if later rescued; it is not a final failed-operator
count. Its events are separated by `linear_split_original_infeasible`,
`linear_split_domain_refusals`, `linear_split_decode_errors` and
`linear_split_materialization_refusals`. Added seam fields are:

```text
linear_seam_calls           linear_seam_rescued
linear_seam_no_feasible     linear_seam_deadlines
linear_seam_errors          linear_seam_classified
linear_seam_window_advances linear_seam_greedy_jumps
```

`rescued` attests a complete exactly replayed nominated partition; subsequent
private-polish expiry can still discard it. Classifier work is actual work,
including the part completed before cancellation. A normally complete call
classifies `n` starts, with at most `2n` pointer advances and `n*min(k,n)` jumps.
Aborted exact-Split work is not invented in the unchanged completed-kernel
counters. Deadline counts can coexist with a completed kernel when subsequent
materialization expires.

Six new pure-kernel tests independently enumerate all rotations and cut masks
for small positive-demand arrays. Their nomination oracle adds complete
open-path costs, without copying the greedy recurrence or break formula.
They include `Q=10,k=2,[6,6,4,4]` rescue; `Q=10,k=3,[6,6,6,4,4,4]` with no
feasible seam; original preservation, index ties, signed/extreme-u64 costs,
wide loads, singleton/zero-capacity/zero-fleet/oversized cases, malformed arrays,
every cooperative expiry point with partial-work accounting, and consistent
rotation followed by direct-arc exact decoding. All original 13 tests remain.
Two new integration tests exercise an actual nearest-neighbor rescue,
scheduled coverage and rollback, feasible-original preservation, unchanged
fractional/multidimensional fallback and an out-of-bound closing arc under a
deliberately corrupted test certificate.

This checkpoint authors 19 kernel and 18 cross-module tests. Parent QA passed
29 integrated tests; these eight additions and the revised candidate are
unrun at source handoff. Isolated candidate02 must use the same frozen quiet15
source base as parent build01, substituting only current cross/helper sources.
The negative seed76 screen remains intact. No new quality, speed, rich-domain
or fresh-cohort win is claimed.

## Subsequent root execution: reject seam rescue for quality

The unexecuted source handoff above is superseded by
[root's completed build, QA and seed77 screen](../seam-rescue-findings.md).
Build02 retained its Clippy failure; build03 supplies the tested candidate
after a private enum rename. All37 native tests, strict Clippy, formatting,
154 verification tests and independent replay of all eight outcomes pass.
Rescues393/550 are observed at5k/10k, yet costs134562/244383 lose to the parent
134259/244000 and FILO2's134113/242117. The negative gate is retained. This does
not extend Split to rich constraints or prove a decoder speed improvement.
