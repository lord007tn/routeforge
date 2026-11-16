# Exact global detour insertion: decisions before cost

This is an isolated algorithm change from immutable4409 localized CVRP. It is
not a continuation or combination of the rejected broad-recreate, predicate
cache, two-path, inline, frontier or boundary implementations. Authorization
currently covers source, correctness and build work only; no CPU or quality
measurement follows from this document.

## Selected repair policy

Select policyA: exact deterministic global insertion on the original guarded
integer geometry with per_distance_m exactly1. All original capacity dimensions
and original fits/EPS rules apply. Outside that guard, preserve the complete
old repair, including blinking, local nominations, counters and RNG history.

Within the selected profile, compare every feasible current edge conceptually,
without blink draws. Order equal costs by the canonical sorted undirected pair
of endpoint job IDs, using NONE for the depot. A singleton's duplicated depot
edge resolves to gap0. Empty routes have key(NONE,NONE), follow all nonempty
keys, and select the first empty route ID. Preserve the original empty-route
cost expression and finite per_vehicle value, including fractional fees.

The indexed implementation and an independent dense-global reference implement
this SAME policy. They need not match the old stochastic/local repair. Existing
Stats.candidates remains the actual evaluated leaf/gap count and is the ONLY
legacy counter allowed to differ between these two implementations. Do not
invent conceptual evaluation counts to force equality. All routes, float words,
working/best state, transactions, RNG, decisions and other legacy counters must
agree. Disabled/fallback comparisons retain EVERY legacy counter.

## Mathematical and maintenance requirements

For rounded Euclidean integer edges, insertion delta can be -1. The triple
(0,0),(1,1),(2,2) gives1+1-3. Clamping bounds to0 is invalid.

An index node contains complete segment bboxB, canonical endpoint bboxesU,V,
maximum rounded edge lengthC, maximum ceil integer raw lengthL, and minimum
edge key. For queryx let h=floor(distance(x,B)). Safe integer lower bound:

    max(-1, isqrt(L*L+4*h*h)-L-1,
        R(distance(x,U))+R(distance(x,V))-C)

Here R is the exact original nearest integer Euclidean edge rule. All squared
operations use checked ranges guaranteed by the original integer guard. Bounds
must be tested independently against every descendant edge. Equal-bound pruning
must respect the fixed minimum edge key, rather than dropping a possible tie.
Leaves use the original left-associated edge expression, derive current owner,
position and adjacency, and perform fresh capacity checks. No stale owner/load
summary or optimistic unchecked gap is allowed.

Each refresh diffs its old/current sorted edge multiset into signed pending
deltas. Pending equals current graph minus indexed graph. Transfers cancel
before the next query; rollback produces inverse diffs. Commit does not clear
pending. Flush before querying, remove only applied entries if interrupted,
and never query stale or partially synchronized bounds. An aborted query must
trigger the original transaction rollback and cannot be reported as exact.
Keep bounded O(jobs+vehicles) storage, including pending records, route caches,
empty-route set and recyclable tree slots. Worst-case query work can be linear.

## Correctness before timing

Retain the257-nearby-customer counterexample (old and broad detour2, global0),
tiny exhaustive reference comparisons, negative rounded detours, bbox/rounding
adversaries, ties, fractional fees, multidimensional fresh capacity, singleton,
empty and depot cases. Exercise every mutation and rollback path, interrupted
flush, deadlines, removed jobs, repeated transfers and node recycling. Prove
that no insertion can run between partially refreshed multi-route updates.

Use common transparent test-only fixed-clock hooks for complete deterministic
LNS comparisons. They must not appear in native builds. Compare intermediate
state and decision hashes plus terminal raw state, and independently verify
canonical complete plans. No algorithm switch, counters or per-attempt reads
may be inserted into the native reference merely to mask candidate overhead.

## Evaluation order, revised before any execution or cost

No detour source generator, build, correctness helper, optimizer or timer has
run at this revision. Root now fixes the order as: focused correctness/build,
the complete large semantic comparison below, then the original matched-budget
two-size native quality screen. This changes the earlier CPU-first scheduling
decision before any cost observation. The engine changes repair policy; direct
end-to-end quality is the user's objective and must establish whether the wider
search pays for all of its overhead. A speedup relative to exhaustive global
repair alone cannot answer that question.

The first native screen remains exactly the original Ghent5k/10k development
rows, seed42, fresh candidate/release4409/FILO controls, CPU4/outer21/one thread,
30s nominal and40s external CPU/wall/8GiB. Use candidate/release/FILO at5k and
FILO/release/candidate at10k. Every one of the six outcomes must be complete,
eligible and independently canonically feasible. The predeclared quality screen
passes only if the candidate costs strictly less than BOTH fresh controls at
EACH size. A negative or ineligible screen stops this source before expanded
quality or fixed-work throughput runs; retain every adverse result. Equal caps
are not identical consumed CPU. A two-row win is development evidence only.

Only a complete positive screen permits the separate fixed-work computational
comparison below, followed by the existing broader development/confirmation
requirements. A failed computational threshold prevents an acceleration claim;
it does not erase already observed end-to-end quality. No source/code/threshold
tuning or repeated favorable screen follows either outcome. Native quality
still requires a separate root GO after complete correctness and pin review.

## Future fixed-work CPU comparison

Freeze the original Ghent development input files from
benchmark-lab/r5-two-path01-5000 and r5-two-path01-10000, each under its
holdout-ghent2-prefix-SIZE--baseline-4409--seed42/input.json. Bind their current
bytes before running. Do not use any competitor solution. For each backend,
construct the same complete floor using the exact frozen own solver constructor
with max_iterations0; then run exactly2048 LNS iterations, seed42, neighbors12,
temperature_factor1e-300, strings/repartition/cycles true, stronger_stringsfalse.
Use a common fixed logical clock so physical trajectories are deterministic;
real process watchdogs remain nonbinding. These are test-only settings, not a
claim about native annealing or production behavior.

The correctness gate must bind both large trajectories to the exact test binary
before cost. The timed mode retains full terminal raw signatures but does not
serialize per-iteration JSON. Whole-child measurement includes input loading,
constructor, index build, every refresh/diff/flush, all local search/rollback,
canonical verification and terminal serialization. Dense-global has no index
or artificial maintenance. Report actual candidates separately.

CPU4, coordinator21, one thread. For each size, one entire dense/indexed warmup,
then three pairs dense/indexed,indexed/dense,dense/indexed. Preserve both sizes,
all repeats and every adverse outcome. Use the established private-session
cleanup/runtime/source freeze and report per-process600s CPU/8GiB address-space
limits plus600s whole-group wall watchdog without claiming aggregate caps.
All compilers/tests/profilers/helpers/other solvers HOLD during measurements.

For EACH size separately, median new/old GNUtime whole-child CPU must be<=0.90,
and every measured dense child must consume>=2s whole CPU. All8 cohorts per size
must be complete, canonically valid and semantically equal under the one explicit
candidates-counter exception. Report wall/RSS and every ratio. No trimming,
extra repeats, post-cost calibration or changed work. A failed/inconclusive
computational comparison produces no acceleration claim. It neither establishes
nor invalidates the distinct, already measured native quality outcome. Broader
development and untouched confirmation remain necessary; neither this comparison
nor the two-size development screen proves consistent wins or production readiness.
