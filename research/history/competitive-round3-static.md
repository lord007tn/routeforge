# Round 3: large static geometry, candidate access and construction

This is a research ledger, not a universal winning claim. The released 0.3.1
control remains immutable at
`baselines/baseline-release-cd714/bin/routeforge`, SHA256
`cd714cb3a4b8e7a543eaced61a051d3cbe2768236566dbd54d092d8e3f398f86`.
The first selected prototype is an independently written exact planar index
inside the existing guarded static search; angular seeds and active-frontier
search are separate experiments. These are geometric CVRPLIB benchmarks, not
measured road, traffic or weather travel.

## Initial failure analysis

The large-instance neighbor generator first sorted customers by x coordinate,
then considered only the 96 predecessors/successors in that ordering. This has
linear storage but is not a nearest-neighbor algorithm in two dimensions.
An elongated-band regression reproduces its omission of more than half of the
true 32 nearest neighbors. A compact balanced kd-tree with bounding rectangles
finds the exact Euclidean neighbors without an N-by-N distance allocation.

The diagnostic reproduces Rust's unstable x sorting from the control rather
than substituting Python's different tie ordering. On 512 sampled customers:

| Ghent2 prefix | Old pool recall of exact 32 IDs | Old selected distance sum | Exact sum | KD rank mismatches against all customers |
|---|---:|---:|---:|---:|
| 5,000 | 56.57% | 1,017,327 | 596,120 | 0 |
| 10,000 | 44.45% | 927,633 | 432,157 | 0 |

Distance ties from nearest-integer rounding are handled separately: different
IDs at the same actual distance cutoff are not counted as rank errors. Index
construction took about 0.5/1.0 ms, all queries 24/47 ms, and persistent index
nodes occupied 320/640 KB, respectively. The caller's coordinates, output lists
and temporary linear build IDs are additional allocations.

Better proximity access alone does not explain the full quality deficit.
Among missed sampled relocation proposals, all 24 distance-improving proposals
on the 5k incumbent failed capacity replay. Only five out of 37 such proposals
on 10k were feasible improvements, each saving at most five units. The benchmark
agent independently found that CD's routes were unusually compact around
customers and paid much longer depot legs than strong competing partitions.
These observations point to capacity barriers and global partition changes as
well as neighborhood access. No competitor route is used as an engine seed.

Raw diagnostics: `results/competition-round3/large-search/diagnostics/`, including
the standalone binary hashes, sampled-neighbor JSON and accepted-move replay
evidence. `spatial_probe` verifies the input solution and replays each proposed
changed route through the full canonical scheduler.

## Original implementation and invariants

`src/spatial.rs` stores a balanced node array, subtree boxes and the minimum
point ID in each subtree. It uses `hypot`, avoiding overflow in squared-distance
comparisons for large finite coordinates. Search prunes a subtree only if its
distance lower bound cannot beat the current kth candidate; equal distances
also require the subtree's minimum ID to lose the deterministic tie break.
Coincident points therefore remain deterministic without exhaustive tie scans.
This is an exact geometric index. It is not an exact nearest-cost index for
arbitrary directed road matrices or time-window proximity penalties.

`ActiveIndex` adds three integer arrays and a live mask. Removing a customer
decrements active counts up its ancestors. Empty subtrees are then skipped
while constructing a giant tour. Monotone nearest-multiple benchmark rounding
is applied to both rectangle bounds and candidate lengths. `prefer_high=false`
matches the old full scan's first equal-ID `min_by` choice. The farthest initial
customer remains selected by the original constructor. The constructor's
capacity partition and every feasibility check can remain unchanged.

Full-tour identity was checked against the old O(n²) nearest-unused scan:

| Customers | Full scan | Active KD including build | Same tour |
|---|---:|---:|---|
| 5,000 | 304.94 ms | 3.50 ms | yes |
| 10,000 | 1,236.55 ms | 7.23 ms | yes |

These are isolated CPU0 tour-construction timings, not complete solve speeds.
They identify a concrete cause of the frozen control's 5-second 10k failure:
its constructor receives only a quarter of the budget, times out while building
the tour, and its fallback repair cannot cover the remaining work in time.
An exact faster tour is preferable to changing the optimization problem.

Six independent spatial tests cover randomized aspect ratios, duplicates,
exhaustive nearest-list comparison, all-coincident 10k tie behavior, huge finite
coordinates, arbitrary external queries, removal idempotence, a full 2k
deletion tour, and rounded deletion tours under both index tie policies.

## Controlled cold results

All runs below use one logical CPU, 30 seconds including input parsing and
construction, the same canonical input bytes per pair, and immutable binaries.
Input `max_iterations` remains 1,000,000 for both engines. The prototype
internally invokes the canonical constructor with zero search iterations,
then spends the remaining original deadline in its copied static backend.
It checks the Rust verifier before and after search; the harness independently
replays all jobs, loads, time windows, routes, return legs and costs in Python.
Every entry in this table is complete and valid.

| Case | Seed | Frozen CD cost | KD-only prototype | Change |
|---|---:|---:|---:|---:|
| Ghent2 5k | 42 | 146,842 | 146,199 | -0.44% |
| Ghent2 10k | 42 | 266,431 | 260,862 | -2.09% |
| Ghent2 5k | 43 | 147,526 | 145,899 | -1.10% |
| Ghent2 10k | 43 | 263,901 | 260,860 | -1.15% |
| Ghent1 5k | 42 | 264,726 | 261,596 | -1.18% |
| Ghent1 10k | 42 | 494,538 | 487,764 | -1.37% |
| New Antwerp1 5k | 42 | 422,484 | 420,291 | -0.52% |
| New Brussels1 10k | 42 | 371,502 | 367,249 | -1.14% |

The first immutable KD-only prototype binary is
`results/competition-round3/large-search/kd-angular30s/variant-5fc5b720b7d4cdeaf9fa62df14278af47d0c006f95fa9495a69f3612ade5ee2c`.
Invoke with `STATIC_SPATIAL=kd STATIC_SEED=base` and arguments
`problem.json cold solution.json 30000`. Its full source snapshot and per-case
source/input/output SHA256 values are archived beside the receipts. Seed43
uses a subsequent prototype containing disabled opt-in frontier code; its
different hash and source snapshot are recorded independently.

Receipt groups under `results/competition-round3/large-search/`:

- `kd-screen5s`: two seeds, CD/old-copy/KD/symmetric-KD controls.
- `kd-angular30s`: first 30-second paired cold results.
- `frontier-seed43-30s`: second seed and opt-in frontier comparisons.
- `ghent1-30s`: existing independent geometry and different route-size regime.
- `fresh-shapes30s`: newly acquired Antwerp/Brussels shapes; uses the frozen
  first prototype and its matching archived source snapshot.

The prototype's `construction_s` includes parsing, construction and seed
verification. `elapsed_s` includes backend cache/index setup, local search and
final replay. `total_elapsed_s` covers their combined deadline. None of these
should be relabeled as separately measured pure search time.

## Experiments retained, not promoted

**Symmetric KD edges:** adding reciprocal neighbor links increased work and
was weaker than directed nearest32 on Ghent2 5k at 5 seconds. Seed42 KD148,361
versus symmetric149,903; seed43 KD148,519 versus symmetric148,994.

**Active frontier:** an anchor's complete candidate set depends only on its
own route and the current routes of its correlated customers. Route-change
timestamps can skip an anchor whose dependent routes have not changed. The
experimental descent resets these timestamps after perturbation/rebuild, stamps
both committed routes, and evaluates SWAP* on every active scan. It skipped
34,165 stable anchors on 10k and reached perturbations earlier. Seed43 30s cost
260,453 improved over KD260,860, but 5k146,045 regressed versus KD145,899.
More iterations are not themselves evidence of better route quality.

**Angular sector NN + capacity Split:** customers are ordered by polar angle,
then nearest-neighbor tours are built inside consecutive load-bounded angular
sectors. The original Split recurrence is

`D[j] = chain[j-1] + return[j-1] + fixed + min_i(D[i] + out[i] - chain[i])`,

where a sliding demand-prefix window enforces capacity and a monotone deque
maintains the minimum. Multiplying distance terms by the distance objective
weight and adding fixed vehicle cost preserves the stated objective. This
finds the optimal unconstrained-fleet partition of that one fixed order.
A separate route-count penalty/bisection searches for a feasible fleet count;
that part is heuristic and carries no exact certificate. Exhaustive cut-set
tests through 13 customers agree with the unconstrained deque result. Every
constructed route is fully rescheduled before accepting a seed.

The portfolio solved all 10k Ghent2 jobs under a five-second total budget where
CD served only about 600–700, with complete costs 281,253/280,926. At 30 seconds
the seed42 angular+KD result260,181 improved on KD260,862, but Ghent1 10k492,244
was worse than KD487,764 and both 5k cases were weaker. This remains an isolated
constructor experiment. The exact active-KD tour acceleration offers a smaller
semantic change for addressing the cold coverage gap.

## Stronger opponent and remaining gap

The initial KD10k result improves on the earlier HGS263,594 sample. That is not
a strongest-solver win: newly built, untouched official FILO2 at 30 seconds
achieved Ghent2 5k133,972 and10k242,097, independently feasible with exact
replayed costs. The KD10k sample remains about7.75% higher than FILO2. See
`results/competition-round3/benchmark-lab/filo2-ghent2-seed42/` and its pinned
native build receipt. These are samples, not universal rankings or certificates.

The additional source is [FILO2](https://github.com/acco93/filo2), pinned at
`17b8f844b4779832d673b59d6ba28aedee1cba52`, GPLv3. Its implementation remains
isolated under `third_party`; no implementation is copied into the Rust engine.
The [authors' paper](https://arxiv.org/abs/2306.14205) describes scaling CVRP
search through acceleration and pruning. Read-only inspection identified
localized activity and affected-move invalidation as useful research directions.
Our timestamp prototype and index are original implementations, with their
mixed and negative outcomes retained above. Further progress must address
capacity barriers and depot-oriented route partitioning under the same complete
budget, rather than hiding infeasible work or borrowing competitor incumbents.

## Combined production-path candidate and later isolated throughput work

After the eight paired wins above, the parent approved only the geometric
nearest-neighbor index and the exact nearest-unused constructor acceleration.
The production static source is frozen at
`10d0cac0596d880faa47eeaa125d60cac96b53c98bc228c0a02c8aa23b4a3bb5`;
spatial source at
`a55671e0ddf5c465051b8750c9fe913ec487d326708f43f57a07afbcfba530e1`.
The standard main CLI candidate is archived with all core source at
`results/competition-round3/large-search/candidates/a61a10788af76f74925a40a743e29b7fa9de87c6b1032def14f3f2e5b9c00cb7/`.
This is a combined candidate, not a published release or an attribution of all
its behavior to one module. The parent owns integration and subsequent release.

Actual main CLI five-second smoke, seed42 on CPU2, same canonical inputs:

| Ghent2 prefix | Frozen CD | Combined main candidate |
|---|---|---|
| 5k | complete,149692 | complete,147820 |
| 10k | 699/10000 served; distance not ranked | complete,273977;104vehicles |

All four plans passed the independent Python verifier and the engine's actual
`validate` CLI. Receipts are `main-a61-smoke5s/`. The generic harness's
`release8d` engine label was overridden with the exact frozen CD binary; the
recorded full binary identity is authoritative, not that generic label.

Subsequent experiments remain isolated in `static_large.rs`:

- **Prefix/suffix segment labels:** cache the aggregate maps at every endpoint;
  return those in O(1), directly compose blocks of at most three leaves, retain
  the segment tree for other intervals. Space is linear. Every interval and
  reversal of a 30-stop directed route is compared with the original tree by an
  independent test. On 10k seed42 the budget allowed44.5M proposals instead of
  about28M, reaching four perturbations and one feasible ruin/recreate. Costs
  remained near-identical:260849 versus260862;5k146192 versus146199. Seed43
  5k145884 tied its control,10k260858 versus260860. Throughput alone did not
  eliminate the partition gap. See `prefix-cache30s/` and
  `prefix-cache-seed43-30s/`.
- **Bounded descent:** first descent receives at most six seconds/one quarter
  of the available backend time, later descents700ms. Strict feasible best is
  retained throughout. Seed42 improved 5k146192→146075 and10k260849→260248;
  seed43 regressed5k145884→145987 and barely changed10k260860→260853.
  The 10k seed42 run reached58 feasible perturbations, but this is not a robust
  quality win. See `sliced-cache30s/`; no default promotion.
- **Radial route-union rebuild:** experimental selection of three/four nearby
  polar directions, biased toward compact routes with expensive depot legs,
  optionally includes one unused vehicle. Own concatenated, nearest-neighbor,
  angular and radial-serpentine giant tours are capacity-partitioned and all
  selected routes replayed. Only strict joint improvement commits, with whole
  jobs conserved and remaining routes untouched. This is intended to cross
  capacity/partition barriers rather than perform another tiny pair exchange.
  A regression checks arbitrary original job/vehicle indices, full load replay,
  profile refusal and deadline refusal. Results are recorded separately after
  the initial implementation; this paragraph is not a quality claim.

All labels, frontier and radial experiments use original Rust implementations.
No GPL source was copied or linked. They do not alter the frozen main candidate.

### Cache promotion evidence and final local-experiment decisions

Four additional independently replayed, paired30s checks using the same frozen
cache prototype and same per-pair CPU/input:

| Profile | Existing KD | Exact prefix/suffix/short cache |
|---|---:|---:|
| Loggi400 supplied directed matrix | 3,446,570 | 3,445,010 |
| New Loggi500 supplied directed matrix | 1,799,570 | 1,798,280 |
| Antwerp1 5k | 420,292 | 420,289 |
| Brussels1 10k | 367,249 | 367,219 |

Together with both Ghent2 sizes/two seeds, these checks found no material quality
regression and demonstrated substantially more proposals under the same budget.
The parent approved only the exact cache promotion. Production static source
after that change is
`bfda559c6ea6beb87286176afdcc161d990754397bcc010879ff225df0c72b33`.
This supersedes the earlier KD-only static source hash, while the immutable a61
main candidate remains unchanged. A new integrated build requires its own pin.

The production oracle compares every forward/reverse interval against the
original segment tree and a sequential composition. It additionally checks
canonical replay on binding, directed time-window routes with a fixed start,
including empty intervals and all initial loads. The floating-start label
models the mathematically best departure; the existing scheduler samples a
bounded set of departure candidates, so exact duration-cost agreement is not
assumed for that distinct case. That preexisting difference can cause rejected
search candidates; canonical commit/final replay and incumbent cost floors
prevent an invalid or worse published result. Independent integer departure
enumeration remains the floating-start label's math oracle.

Final radial union screen (`radial-reunion30s/`) was mixed: seed42 improved
5k146086→145980 and10k261109→259704, while seed43 worsened5k145668→145864 and
improved10k261723→260866. These timed sliced trajectories are nondeterministic
at slice boundaries and should not be conflated with a fixed iteration count.
No radial or sliced default was promoted.

The final isolated local-penalty experiment remaps a complete two-route union
(at most256jobs), optionally adding one empty vehicle, into a compact geometric
Problem. It preserves original stable IDs, demands, windows, depot endpoints,
distance rounding and speed; global route indices are restored only after a
full canonical replay. Pair selection mixes nearby angles, nearby centroids
and different radial positions within nearby angles. The unchanged original
penalized-population backend receives a bounded200ms local slice, including
all mapping, setup and validation within the original global deadline. A test
checks foreign/unselected jobs, arbitrary vehicle/job indices, required IDs,
exact arc rounding, deadline refusal and the strict feasible incumbent floor.

Paired30s results (`local-penalty30s/`), all complete/independently valid:

| Ghent2 | Seed | Sliced-cache control | Local penalty union |
|---|---:|---:|---:|
| 5k | 42 | 146,131 | 145,935 |
| 10k | 42 | 260,049 | 260,497 |
| 5k | 43 | 145,733 | 145,900 |
| 10k | 43 | 260,724 | 260,713 |

The10k seed42 run accepted4,793 infeasible private moves and12 improving local
rebuilds, but still lost to its complete control. This is another explicit
negative/mixed result, not a selected large-instance algorithm. The code and
receipts remain for research; the production engine does not call this local
wrapper. Cache/frontier/slices/radial/local comparisons are separate mechanisms,
and their individual budgets are never added to claim a matched win.

## Sparse savings seed: rejected blanket constructor replacement

The parent's original textbook savings constructor was tested independently
through its standard CLI against the new cache-enabled main binary. For a
common symmetric geometric depot, joining endpoints a,b saves
`(d(0,a)+d(0,b)-d(a,b))*per_distance + per_vehicle`. Its64-neighbor graph,
capacity-checked DSU endpoint merges and bounded residual fleet repair were
inspected read-only; no GPL implementation was used. Full route replay is
mandatory and a failed sparse construction falls back, not a feasibility proof.

Four same-input, same30s-budget seed42 pairs on dedicated CPU0–3, all complete
and independently plus CLI validated:

| Case | New cache main1f8 | Savings prototype d880 |
|---|---:|---:|
| Ghent2 5k | 146192 | 147410 |
| Ghent2 10k | 260846 | 261733 |
| Fresh Antwerp1 5k | 420289 | 418118 |
| Fresh Brussels1 10k | 367219 | 366102 |

The parent rejected production promotion: lower initial cost and more descent
cycles did not imply better final quality. Both Ghent2 regressions remain in
the ledger; no additional favorable-seed search was conducted to hide them.
All artifacts, original complete pinned source, harness and binary identities
are closed in `results/competition-round3/large-search/savings-firstseed30s/`.
The manifest covers125artifacts. Detailed guard/math review and exact hashes:
`results/competition-round3/large-search/savings-review.md`.

The measured d880 example retains empty-problem termination and zero search
statistics from its solution template. Actual proposal/constructor metrics are
reported in its stdout; the stale template fields must not be used for phase
claims. This does not alter the independently replayed costs. Any subsequent
example metadata repair requires another identity and leaves d880 untouched.

The review also records a concrete existing floating-departure limitation:
with directed travel `[[0,7,12],[8,0,5],[6,2,0]]`, routea→b, service2/3,
windows[10,30]/[18,45], shift[0,100], and objective distance+2duration+5,
the generic scheduler samples departure0/3 and emits cost71. Feasible departure4
has cost69, which agrees with the exact static label and an independent integer
departure scan through the actual scheduler. Canonical commit/final replay
protects publication, but this can lose feasible improvements and tight-duration
assignments. A future guarded exact static departure candidate belongs in the
canonical scheduler; this round leaves that code unchanged. The fixture and
runtime JSON are preserved under `savings-floating-departure*` beside the review.

The final small static API change adds `improve_seeded(p,routes,deadline,seed)`
without cloning or altering the input problem. Existing `improve` passes the
configured seed, preserving one-worker behavior; the caller can now give fully
seeded parallel workers separate RNG streams. Its partial-incumbent regression
runs four explicit seeds, preserving required/served jobs and canonical costs.
After that API change the static source hash is
`a8f9b7d375c342c4bd12efcc72dc32bb0d0b771132ab381350971d06972b0904`.
This is a later source revision than every measured binary above; those binary
identities and observations remain intact. The parent owns final integration,
new compiled identity, and any guarded scheduler fix for the documented issue.

The parent subsequently approved that one bounded scheduler improvement.
`schedule.rs` adds an extra latest-feasible departure by a backward pass:
start with the shift end, then subtract the next arc and current service and
intersect each stop's upper window; finally subtract the first depot arc.
For a static fixed sequence the finish is `max(start+T,C)`, hence duration
`max(T,C-start)` never increases as departure is delayed. The extra candidate
retains all original start candidates and still goes through full scheduling.

The new guard is deliberately narrow: atomic delivery/visit, one place/window,
no ride limit/onboard work/locked or historical operation/fuel/conditions,
flexible departure, and positive duration cost or a binding route-duration cap.
Distance-only unbounded benchmarks and dynamic/rich paths are unchanged. Four
crate-local regressions pass, including69cost instead of71, the previously lost
23.5duration-bound assignment, all six fractional directed three-stop orders
against an independent quarter-second departure grid, and guard refusals.
Targeted Clippy is clean. Schedule source is frozen at
`532088631e1197b05bcae336e9a46120314120eb96e8e5d966a1ebf41c70a9bb`.
When that exact candidate exists, its at most three deterministic start labels
are retained through both prefix and final pruning. Both the69-cost and
23.5-duration-bound regressions pass with beam1 and8; generic pruning outside
the guard remains unchanged. This is exact departure optimization for that
fixed static sequence, not a global routing optimality claim. The old71-cost
runtime witness and all earlier binary receipts remain unchanged historical
evidence. The final new binary identity and full suite are the parent's work.
