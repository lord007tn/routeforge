# Certified tail capacity prefilter

This isolated experiment implements the root-owned proposal in
`research/round5-tail-prefilter-proposal.md`, declared before this implementation
or its measurements. All original source, models, previous losses and watched
closures stay immutable. No competitor implementation is copied. The source
preparation started while the stall confirmation and road native campaigns
were active; root subsequently released source generation and focused
correctness/build checks only. Performance and native quality require separate
root cues after the gates below.

The base is our frozen4409 localized kernel, SHA256
`31ec7cb6f2c2db808ccb0ed03525d8cce87ed3346065bca6e8622e002dfd3fec`.
The candidate adds one demand certificate, a lazy per-route prefix cache,
invalidation at EVERY original `refresh`, and one overload rejection after the
unchanged negative tail delta and before original vector construction. Every
passing candidate retains the original vectors, sequential sums, predicate,
transaction and return. Settings, constructor, RNG, neighborhood, sampling,
annealing, timing and publication policy stay unchanged. The native example
contains the frozen main body with only import routing changed and binds the
actual frozen solver/decomposition. It aliases only `crate::localized_cvrp`.
There is no separate native constructor. The frozen solver's legacy Stats event
is byte-exact; extra work counters are exposed only through direct diagnostic
Stats. No native environment tuning or optional native disable is added.

Each demand must be finite, nonnegative, integral and individually at most2^53.
Each resource's total is accumulated using checked u64 integers and must be at
most2^53. A floating sum never certifies this bound. Negative zero passes as
integer zero. All four dimensions, including unused zero dimensions, are
checked. Fractional, negative, nonfinite and extreme demand falls through to
the original path. Prefixes compute nonnegative tails before checked candidate
sums. Exact integers convert losslessly and use the complement of the original
ALL-dimension `load <= cap + EPS` predicate. Capacity can be fractional. The
guard does not replace any passing full sum or canonical publication check.

Cache refresh clears a validity flag and retains allocated storage. A prefix is
rebuilt only on a negative tail query; invalid buffers are never read as facts.
Rollback uses original refresh, so it invalidates as well. Retained allocation
tracks historical per-route capacity, not a claimed tight current-route memory
bound. Diagnostics distinguish all refresh requests from populated-valid cache
invalidations, prefix builds/nodes, negative candidates, early rejects,
candidate order elements avoided, reversed temporary prefix elements avoided
and checked fallbacks. Avoided node counts are work counts, not CPU attribution.

`prepare_source.py` reconstructs candidate, independently compiled frozen
reference, native example and integration tests from immutable own inputs and
the retained text fragments. The reference deliberately includes shared
cfg(test) fixed-clock and full-state hooks; it is not an uninstrumented binary.
`source_proof.py` checks exact formatted reconstruction, unchanged original
functions, Settings/profile guards, narrow edited function projections, direct
frozen bindings and source hashes. It also retains a native-only diff. No live
library module, Cargo manifest, default binary or other experiment is edited.

Focused correctness retains every original integration/kernel oracle and adds
an independent u128 certificate oracle; both cut orientations at every gap,
empty/singleton routes, several resources, fixed charges and tight fractional
capacities; exact-bound failure cases; and cache mutations through actual
remove/insert/block/reversal/repartition/cycle/refresh/rollback/commit paths.
Small deterministic prefixes compare original ENABLED-reference with both
enabled and disabled candidate on integer and fractional fallback inputs. The
comparison includes complete state, float bits, routes, owner/position, RNG,
legacy counters, energy and accepted/rollback history. Only new cache/work
diagnostics are removed. Tests assert actual early rejection, full requested
iteration and pre/post or repair-failure counts, canonical feasible floors and
explicit before/after nonbinding watchdog checks. Mode1 serializes this full
history. Mode0/2 create no per-iteration JSON; mode2 retains one complete final
state. This test-only instrumentation is common to both timed entrypoints.

Before performance, freeze one release-profile test executable plus native
release example and their actual Cargo local source union. The pin stores live
and saved source bytes, test/native binary/dependency identities, and rejects
sources newer than either executable. Source proof, test sources/fragments,
full fixture inputs/raw/geometry/catalog, checkers, interpreter, GNUtime,
taskset, plan and protocol are watched before and after every child. Every
source fix invalidates the prior freeze and must precede a fresh pin.

The fixed-work declaration is exactly the original audited Ghent5k/10k inputs,
seed42,32768 iterations, width12, common tiny temperature1e-300 (effective
original floor), strings/Split/cycles on and stronger strings off. Both use the
same frozen max_iterations0 constructor and full physical fleet alignment.
One whole-cohort warmup visits old5k/old10k/new5k/new10k. Three measured cohort
pairs use old→new, new→old, old→new, with both sizes in fixed5k/10k order. There
are4 warmup children and12 measured children, no selection or calibration.
Every measured reference child must use at least2s CPU; otherwise this gate is
inconclusive. Root must hold all other builds/tests/timers. Launch the Python
runner without an initial taskset: its initial affinity must allow4 and21, it
then pins itself21 and every child4. Each child has600s wall and CPU caps and
8GiB address-space cap; an explicit3600s internal watchdog must stay nonbinding
and all32768 iterations must finish. Timeout processes are killed as a process
group and reaped, with receipts retained.

Every warmup and measured run must match complete terminal kernel state
signature (including float bits/RNG/history/immutable data), constructor routes
and cost, legacy counters, negative tail candidates and canonical final cost.
Rust canonical and unchanged Python rich_check both require full coverage and
zero unassigned. The full final state JSON/signature, frozen constructor,
search, canonical verification and output are INCLUDED in actual whole child
GNUtime CPU/wall/RSS. Python independent replay is outside that measured child.
This supports a whole computational-profile comparison, not phase speed or a
native deadline claim. Retain all per-size losses, warmups, resources and three
paired ratios. Median of the three paired cohort CPU ratios must be at most.90
to advance; otherwise retain the negative result and stop before quality.

Only a passing correctness/equality/CPU gate makes a future native pair eligible.
That separately frozen pair uses unchanged common width12/temp3 with
strings/Split/cycles on/stronger off, fresh4409/FILO2 controls, original5k/10k
seed42, CPU4,30s nominal/40s external wall+CPU/8GiB, reversed orders and original
model/checkers. Strict wins over BOTH controls at BOTH sizes are required
before an eight-row cohort. Static confirmation seeds remain untouched. No
promotion or superiority claim follows from any computational gate.
