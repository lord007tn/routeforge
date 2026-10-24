# Exact capacity rejection before tail materialization

Root source-only proposal, declared before implementation or measurement of
this mechanism. The regional width experiment failed its native pair screen;
that frozen loss is retained. This proposal changes computation rather than
the move neighborhood, sampling, annealing or feedback rule.

## Observed own-source work

Frozen4409 `localized_cvrp.rs::improve_vertex` first checks a negative symmetric
tail-exchange arc delta, then constructs both complete candidate order vectors
and sums every demand in both, finally rejecting an overload. It does this
before the next candidate without mutation or RNG. The source comment mentions
incremental prefix loads, but this code actually materializes and scans the
orders. This is an observed implementation fact, not a profile proving it is a
major bottleneck. No new competitor source or algorithm text is copied.

## One conservative policy

Clone our own frozen localized kernel into an isolated module. Add lazily
computed per-route prefix demand arrays, invalidated on EVERY `refresh`,
including mutation and rollback. Allocate/build a route's prefix only when a
negative tail candidate first requires it. Do not maintain full prefixes on
every cheap local move. Untouched route prefixes may be reused until refresh.

Enable early rejection only when every loaded job demand in every resource is
a nonnegative integer and its exact integer total over ALL jobs is at most
2^53. Verify each finite integer bound before converting to u64, and accumulate
totals as checked integers; a rounded floating sum cannot certify the bound.
For every other input use the original materialize/sum/compare path unchanged.
The original profile guard and full canonical publication remain unchanged.

Let P_R(i) be load of the first i jobs and Q_R the full load. For cut positions
i+1 and z+1, ordinary tail exchange has candidate loads

    A = P_R(i+1) + Q_S - P_S(z+1)
    B = P_S(z+1) + Q_R - P_R(i+1).

The existing reversed prefix/suffix exchange instead has

    A = P_R(i+1) + P_S(z+1)
    B = Q_R - P_R(i+1) + Q_S - P_S(z+1).

Compute tails before the final sum, keeping every intermediate nonnegative
and within the global demand total. Under the integer certificate each sum and
difference is exactly representable in binary64, as is the old sequential
candidate demand sum. Thus the unchanged `load <= cap + EPS` predicate has the
same result. The capacity itself need not be integral. No distance/fixed-cost,
descriptor, route, owner, RNG, active frontier, legacy counter or acceptance
arithmetic changes.

Reject an overload before constructing vectors. For every passing prefix test,
retain the ORIGINAL materialization, demand sum and final feasibility test
before committing. This intentionally keeps accepted-candidate behavior and
the original transaction exact. The extra certificate only skips a branch
that would have no mutation or RNG. Preserve original deadline-check positions;
there is no partial-result or weaker-constraint publication.

## Pre-cost eligibility

First reconstruct all unchanged own functions against the exact frozen source.
Use an independently compiled frozen reference with explicit test-only fixed
clock/trace hooks. Disabled and ENABLED prefilter must match complete fixed-work
state, float bits, RNG, routes, owner/position, legacy counters, energy and
accepted/rollback history on integer fixtures; fractional/negative/extreme
fixtures must take the original fallback. Assert full requested trace length
and nonbinding watchdogs. Cache state/work-only diagnostics are extra fields,
not silently omitted original state. Retain original kernel oracles.

Independent oracles enumerate both orientations and all route cuts with several
resources, singleton/empty routes, fixed costs and tight capacity, comparing the
certificate to full candidate construction. Test cache invalidation after
remove/insert/block/reversal/repartition/cycle/rollback; every original refresh
must invalidate. Test exact-bound edge cases such as [2^53-1,1] passing and
[2^53,1] or [2^53-1,2] refusing, plus fractional/negative/nonfinite values.

Before any native quality cost, freeze one test executable for the original
Ghent5k/10k models, seed42,32768 outer iterations and the common tiny-temperature
diagnostic used for regional fixed work. Both backends start from identical
constructor routes. Extra counters report negative tail attempts, cache builds,
early infeasible rejections and avoided candidate-node materialization, without
per-iteration JSON allocation during measurement. Outcomes/full legacy work
must be exactly equal at fixed work; counts of skipped allocations may differ.

Use one whole-cohort old/new warmup, then three paired repeats with alternating
old/new order, CPU4/one thread, outerCPU21, external600s wall/CPU/8GiB diagnostic
caps and a distant nonbinding internal deadline. Hold ALL other builds/tests/
timers. Capture actual whole child CPU/wall/RSS, including construction/final
verification/output. Require every reference measurement >=2s CPU and every
outcome valid/full coverage; median paired total CPU ratio <=0.90 to advance.
Retain all slower observations. This computational profile establishes neither
a hard native deadline nor a native quality gain.

Only after those correctness and CPU gates, freeze the native release-profile
candidate and one common config (width12,temp3,strings/Split/cycles on,stronger
strings off). Reuse the unchanged original5k/10k seed42 pair screen with fresh
release4409/FILO2, CPU4,30s nominal/40s external wall+CPU/8GiB, predeclared
reversed orders and unchanged model/checkers. Advance to the eight-row cohort
only on strict wins over BOTH controls at BOTH sizes. Every failure stays in
the ledger; no source or environment selection per size. Static confirmation
seeds remain untouched. No production or superiority claim is authorized.
