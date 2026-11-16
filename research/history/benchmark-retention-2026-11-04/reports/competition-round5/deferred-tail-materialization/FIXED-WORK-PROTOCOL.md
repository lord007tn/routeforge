# Deferred tail allocation: proposed local-work and CPU gates

Proposal only, 2026-10-17. This document authorizes no helper, overlay, build,
test, optimizer, profiler, timing or Git action. Root owns exact freezes,
fresh outputs and separate correctness/CPU GO decisions. Only this new document
is authored by this task; preserve other authors' work and existing results.

Root reports finite v2 PASS at804e1263: four Python tests and six new/five
original native tests, all children reaped. Its final artifact/metadata binding
belongs to the root receipt. This is not actual branch occurrence, paired full
search, optimizer speed or quality evidence.

## Exact sources and existing inputs

Control B is a fresh exact `baselines/baseline-release-4409/source` copy.
Candidate C is a separate fresh copy with only the finite-v2 deferred-tail
overlay. Use the original whole-source inventory in
`../large-global-order/integration-finite01/DECLARATION.json`, SHA256
`b911a8845abf569c6ca2907dbc39e4cacbc96d369288c428d049795f8197064a`.
Original localized source SHA256:
`31ec7cb6f2c2db808ccb0ed03525d8cce87ed3346065bca6e8622e002dfd3fec`.
Require exact overlay reversal; combine no other optimization or search policy.

Reuse the existing original Ghent inputs and provenance:

| Jobs | Input relative to competition-round5 | Raw SHA256 |
|---:|---|---|
|5000|`benchmark-lab/r5-two-path01-5000/holdout-ghent2-prefix-5000--baseline-4409--seed42/input.json`|`8e95a6741042dc79e47214ab017e4933d2c53bb5f449ffd12f074c724974f9b5`|
|10000|`benchmark-lab/r5-two-path01-10000/holdout-ghent2-prefix-10000--baseline-4409--seed42/input.json`|`ac040b432063859748080080c3acefb76f14cb85e7db5faaee88cff5d0178683`|

Reuse the occurrence adapter's exact validation, fresh original
`solve(floor)` with only `max_iterations=0`, complete-feasible/dispatchable checks,
vehicle-ID mapping and canonical empty-slot restoration. Each role constructs
its own complete physical start; require exact equality. No saved optimized
plan is a start. Use test-only Search initialization matching the original
native initialization, including actual KD neighbors, geometry guard and
refresh of every route. Freeze/review that initializer against original source;
do not duplicate or refactor the actual `local`/`improve_vertex` loop.

## Small actual-function equivalence gate

Source confirms `local` only shuffles active IDs, polls expiry and calls
`improve_vertex`; that function and its `blocks`/edge callees read no clock.
The full outer ILS does use elapsed-time annealing. We deliberately test the
local kernel, with no clock shim, replay framework or outer-loop speed claim.

For each large case run exactly64 independent actual `Search::local` calls,
ordinals k=0..63, width policy `wide=false`, original settings neighbors12,
temperature_factor3, strings/repartition/cycles true, stronger_strings false.
Only neighbors is used by `local`; this is not an outer ILS invocation.
Before EACH call restore every original mutable Search field to its constructed
start: routes, loads/costs/total, owner/positions, empty snapshots, saved/active
markers, RNG42 and original initial Stats. Recreate any Network cache rather
than retain query history. Immutable model/demand/neighbor/geometry data may
be reused without mutation; no previously improved route is reused.

Set `stats.iterations=k` solely to exercise the five original block modes;
activate exactly the256 distinct IDs `(257*k+t)%jobs`, t=0..255, in that order
through the original activation method. Do not claim that this covers every
job. Use the same real deadline for the call and Search, set60 seconds ahead
outside observation/timing. Require return BEFORE that deadline. Monotone time
then certifies every existing expiry poll was nonbinding. A late return fails;
no expiry normalization or replacement clock. Before/after both calls bind
exact physical buffers, RNG, all nine actual localized Stats, snapshots/saved
markers, active order/marks and cost/load words. Compare no pointer addresses
or intentionally absent rejected-candidate vector storage.

Add two small direct-function streams using the exact original fractional9
`algebra_tests::problem/search` fixture (source-bound literal copy, no change
to original tests). One retains capacities[10,10]; the second changes ONLY
vehicle/Search capacities to[4.5,1.6]. Initial three-job routes fit both;
four such jobs fit dimension0 and violate dimension1 in the tight variant.
Validate both models and canonically replay their literal initial orders.

Each stream uses seed129 and exactly the first512 iterations of the unchanged
original `random_local_moves_and_rollbacks_preserve_exact_coverage_load_and_cost`
driver recipe: actual `improve_vertex(j,8)`, original commit/rollback choice,
every-fifth cycle, and every31st ruin/reinsert/shuffle followed by the original
literal three three-job route assignments. This does not call `repartition`.
Preserve actual RNG draws, ordering and canonical checks. Keep the original
5000-step test and its acceptance-count assertions unchanged; this new512-step
probe uses the explicit branch gate below. No new move implementation is a
reference. Compare exact state/RNG/Stats after
each native call and commit/rollback in the paired streams. These are private
kernel fixtures, outside the product's greater-than2500 dispatch condition.

Common cfg(test) branch observation records every actually sampled tail
alternative: ordinal, indices/reversal, delta word, original delta rejection,
or all eight completed load words and exact capacity decision; then accepted
publication/return when it occurs. Hash logical proposed job sequences from
borrowed route slices. Do not materialize rejected vectors just for observation,
assert equal raw temporary storage, change RNG/Stats or add production flags.
Bind complete physical state after each local/direct call and transaction;
all other production bodies must reverse to original bytes. Use a rolling
whole typed event/state digest with exact counts, not huge per-neighbor JSON
or a sampled prefix. Freeze tiny independent encoder field/order-corruption
checks, exact Stats schema and observer-reset-on-unwind checks before execution.

Require exact B/C starts, typed histories/counts, floating words, RNG, all nine
Stats and terminal physical-state SHA256. At declared valid checkpoints the
native driver runs its original canonical assertions. The independent join
checks the complete typed frame grammar/digest and matching observed journals;
raw full-state/journal preimages are not emitted, so it cannot independently
canonical-replay those states or events. Hash equality is not a collision proof.
No sorting routes, scalar-only comparison, tolerance or counter projection.
Require at least one negative-delta capacity rejection in EACH large case;
both reversals must reach rejection somewhere across the full declared suite;
at least one actual feasible tail publication must occur; commit and rollback
must both occur in the direct streams. Report aggregate per-case/per-reversal
tail counts and separately observed transaction outcomes. The digest schema
does not attribute an individual tail publication to commit or rollback.
An absent required
branch is insufficient occurrence, not PASS. Preserve it and stop: no automatic
seed search, more iterations or alternative fixture. The already passed finite
fold cases remain the evidence for all resource dimensions/EPS adversaries.

Finally run the same64 large units and two512-step direct streams in B/C copies
with all detailed branch observers/counters compiled OUT. The harness can read
private Search state after `local`/`improve_vertex` returns without a native
per-attempt hook. Require exact terminal/state-stream equality to observed
runs and each other. These are the later timing artifacts. This small gate
has no full ILS/CLI, clock transcript or competitor campaign.

## Separate same-work local CPU screen

Only after every correctness requirement passes, freeze a separate CPU GO.
Use the observer-free artifacts above and only the two large cases. Each fresh
child constructs its start once, then executes exactly eight repetitions of
the64 declared independent units, restoring state/RNG before EVERY unit.
Time actual `local` only; restoration/activation, deadline creation, encoding
and canonical validation stay outside its search CPU bracket. Keep the same
start, neighbors, units, modes and RNG as correctness. No state from an earlier
improved result passes to another unit. Check each result against its frozen
semantic-unit binding outside the bracket; no reference plan seeds the search.

Predeclare six paired cohorts: `B,C / C,B / B,C / C,B / B,C / C,B`.
Each cohort runs5k then10k, sequentially:24 fresh children and512 actual local
calls per child. No warmup deletion, adaptive batch size, best-of selection,
optional stopping or rerun of slow results. Keep every first/partial result.
No competing solver/build/test/profiler on the worker or its SMT sibling during
costs; record topology/affinity, runtime identities and detected contention.

Measure process CPU(user+system) around actual local calls with one identical,
pre-frozen timer adapter; sum all512 brackets per child. Whole-child CPU comes
from the verified lifecycle helper/rusage. Wall time is a separate metric.
Freeze timer resolution before costs. If either role's summed local CPU is
below2 seconds OR below100 timer quanta in any child, report inconclusive;
do not silently enlarge the batch. Disclose timer/restore/validation overhead;
fit or subtract none of it. Same planned counts alone are insufficient: every
unit must finish before its deadline and match exact state/RNG/Stats binding.

For each size independently, compute six paired C/B local CPU ratios and
whole-child CPU ratios. Advance only if median local ratio<=0.97, at least
five of six local ratios<1, and median whole-child ratio<=1.00 for BOTH sizes.
These predeclared practical thresholds are not observed effects or a statistical
significance claim. Report all ratios/medians; do not pool sizes or choose best
samples. A miss is negative or inconclusive with no threshold/fixture repair.
A pass establishes only this local-kernel workload result. Whole-optimizer
speed, ordinary wall-budget solution quality and competitor superiority remain
unmeasured. A promising result may motivate a separate paired same30-second
CLI quality proposal with unchanged production clocks/settings/CPU budgets.

## Provenance, resources and stopping

Root must freeze the concrete initializer/observer/timer/checker/runner/GO,
this protocol, original inputs/inventory and finite-v2 receipt/artifact context
before execution. Verify reused helper buffers BEFORE executing them. Reuse
finite-v2 environment/linker-alias/config-ancestor safeguards, offline locked
one-job build, actual Cargo ELF/.d/fingerprint source closure, source reversal
and pre/postflight source/package/artifact checks. Outputs must be fresh
siblings outside both protected source trees; preserve finite01/finite02.

Proposed workerCPU5/coordinatorCPU21, one native test thread,8GiB address space,
per-childCPU180/181 seconds and real private-group wall240 seconds. Build bounds
remain separate finite-v2 limits. These are diagnostic ceilings, not desired
run times or aggregate cgroup guarantees. Reap every child/owned descendant on
all exits. Any mismatch, absent required branch, expiry, truncation, timeout,
leak or provenance drift stops the stage and preserves complete first/partial
evidence. No automatic retry, repair, production integration or promotion.

Source-only cleanup narrowed the first draft from a full ILS clock/history
framework to existing actual local functions, bounded fixtures and a kernel-only
CPU screen. No runner/native adapter is authored, applied, compiled or executed
by this task. Root must review the concrete implementation before either GO.
