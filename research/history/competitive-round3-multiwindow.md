# Round 3: multiple windows, small-fleet partitions and route columns

The project New York gap is a route-assignment and window-choice basin. The
released cd714 plan costs 356,936 in the original retained sample, while the reference solver's
independently feasible plan costs 348,940. Neither is improved by the diagnostic
enumeration of reversals, consecutive blocks of length one through three,
single exchanges and two-route tail exchanges with full scheduler replay.
Several cheap-looking exchanges fail the actual window or capacity constraints.
This read-only diagnosis never supplies the the reference solver plan as a starting solution.

The new Rust implementation is `src/route_pool.rs`. It combines exact
assignment-conditioned route optimization, feasible route columns, three-route
job cycles, whole-route vehicle matching and bounded iterated search. This is
an original implementation. The general use of DP for multiple-window move
evaluation is discussed in [Larsen and Pacino](https://arxiv.org/abs/1905.04114)
and [Schaap et al.](https://doi.org/10.1287/trsc.2021.1120). Those papers do not
constitute a correctness proof or a competitive result for this implementation.

## Supported model and exact subproblem

The operator accepts at most 60 atomic preloaded delivery/visit jobs, eight
physical vehicles and four load dimensions, with at most 11 jobs per optimized
route. Distance and fixed vehicle costs are supported. Directed, nonmetric
distance and duration matrices remain distinct. Every actual vehicle retains
its start/end depots, capacity, shift, eligibility, stop/place bounds and
distance bound. Multiple service windows remain disjoint unions.

Traffic/weather, fuel, passenger seating/mixing, onboard history, accepted
prefixes, alternative places, multi-activity jobs and ride clocks are rejected
by this specialized operator and remain on the rich scheduler/search path.
A binding flexible-start route-duration bound is also rejected: an earlier
completion label alone is insufficient for that clock. Fixed-start duration
bounds and provably nonbinding flexible duration bounds are supported.

For a fixed job set, a DP cell `(S,last)` contains nondominated labels
`(distance, earliest_departure, predecessor)`. Extending a label uses the actual
directed travel duration, then the earliest service start in the union of
windows, then service time. Label A dominates B only if A's distance and
departure are both no greater. Earlier arrival can wait in this static model;
with the stated objective and duration guard, discarding B cannot lose a
better feasible continuation. Floating comparisons used for dominance are
conservative exact comparisons, without an epsilon that could erase a
narrowly feasible label.

At the complete set, the actual vehicle return leg, shift, route distance and
duration are checked. An infeasible intermediate return to the depot is never
used to prune an extension: that would be unsound for a directed nonmetric
matrix. Capacity, compatibility and place counts are checked for the complete
assigned set. Each generated route is replayed by the canonical scheduler
before entering the column cache.

A completed DP is exact **only for that assigned set and physical vehicle**.
Deadline or label-cap exhaustion returns `Aborted`, never a cached proof of
infeasibility. There is no global optimality certificate for the VRP.

## Crossing partition barriers

Single transfers and job swaps search over exact routes for the resulting
sets. A three-route cycle simultaneously sends one job from each route to the
next, preserving each cardinality while allowing improvements inaccessible
through feasible pair moves. All three replacement columns must exist before
anything is committed.

Whole-set reassignment solves a separate matching DP over up to eight physical
vehicles. Its state is the subset of route sets already assigned; the next
vehicle chooses one remaining set. This can cross a three-depot assignment
cycle even when every pair swap is worse. A deterministic test has initial
cost 30, every pair swap costs more, and the jointly feasible cycle costs 3.
This matching is exact for the current sets, not for all possible partitions.

For three vehicles, retained disjoint columns can also be recombined through
set complements. Enumeration targets a 20 ms slice including preparation;
sorting and bounded work between deadline checks can add overhead. It searches
the retained pool rather than the complete set-partitioning model.
Rejected columns are borrowed instead of copying all scheduled visits. Only
an actual improvement copies replacement routes. Iterated search adds several
disjoint feasible exchanges before descent and occasional cardinality-preserving
random restarts. It keeps a separate best feasible solution throughout.

Publication conserves the exact job multiset and compares actual scheduled
objective cost with the input incumbent. Unsupported/truncated work leaves the
incumbent available. The caller performs independent whole-solution replay.

## Experiments, including failed versions

All cold prototypes construct their own incumbent; no the reference solver/reference routes are
fed to search. Parsing, construction and search share the configured deadline.
Process overhead and separately executed external validation remain visible.
All completed rows below serve all jobs without hard violations.

| Cold New York, 30 s / one CPU4 | Seed42 | Seed43 | Seed44 |
|---|---:|---:|---:|
| First exact-route/pool version | 356,695 | 348,940 | 356,695 |
| Multiple disjoint kicks, larger cache | 356,695 | 348,940 | 348,940 |
| Vehicle matching and random restarts | 356,695 | 348,940 | 348,940 |
| Three-route cycles | 348,940 | 348,940 | 348,940 |

The first version stopped after about six seconds at a column-count limit,
despite a 30-second allocation. This weak point was fixed explicitly. A new
same-CPU8 comparison separately confirmed all three isolated cycle samples at
348,940; those receipts are prototypes and are not relabeled as default-main
runs. The default-main selector is independently benchmarked under
`results/competition-round3/benchmark-lab/newyork-main-f47-seed*/`.

Three synthetic holdouts were declared together before evaluation, using
generator seeds 101, 211 and 307: 20 jobs, three distinct depots, capacity seven
and two disjoint service windows. They are synthetic planar matrices, not real
roads. At five seconds / CPU4, frozen cd714 versus default-main f47 costs were
421 versus 421, 407 versus 407 and 523 versus 469. All six plans have complete
coverage and pass both independent Python replay and native validation. No
witness or competitor solution was supplied as a seed.

The public default selector applies this operator only to eligible static
multiple-window cases above 16 jobs with at least a 1.5-second budget and a
complete incumbent. Other profiles keep their existing search paths. This
threshold is a bounded-work policy, not a new mathematical constraint.

Evidence is retained under `results/competition-round3/root-pool/` and
`results/competition-round3/benchmark-lab/pool-unseen-mtw5/`. Four targeted
Rust tests include 1,440 full permutation/scheduler oracle cases, a real window
hole, a nonmetric return counterexample, aborted/unsupported guards and the
three-vehicle matching barrier. Competitor parity on this one project case is
not evidence of universal superiority or a proof that 348,940 is optimal.
