# Compact two-for-one: synthetic reuse works, real constructor frontiers drain

The registered component comparison (`../../engines/tour-search/verification/two-one-protocol.md`)
completes on 2026-10-18. All 210 triple records, covering 630 arm executions,
have identical selected slots, deltas, affected rows, physical prefixes, final
costs and stopping conditions. Its performance decision is
**`stop_no_registered_component_benefit`**. The module remains test-only and
the production executable is unchanged.

All six real constructor frontiers accept zero moves. Compact setup cannot
amortize there, and every frontier fails both registered drained-call overhead
limits. The separate synthetic sequence accepts 32 exchanges and favors compact
updates in 29/30 pairs. That result does not replace the absent real-search
benefit or establish improved routing quality.

See the complete raw summary (`../../results/competition-round5/tour-search/two-one-ghent2-01/summary.json`)
and [mathematical contract](two-one-mathematics.md). These are six frontiers on
two reused Ghent2 inputs plus one deliberately synthetic witness, not seven
independent real-world datasets. Thirty repetitions reuse each exact trajectory.

## Every declared result

Each real registry has 64 nominated roots, 512 fixed edges and two ordered
two-for-one directions per edge. The same registry and 32-accept cap apply to
all three methods. The full oracle constructs both replacement rows and
recomputes their costs. The primary comparator is the capacity-first direct
scan with shared endpoint partials and edge costs. Compact updates use fixed
endpoint-role incidence and a phase-local improving heap.

| Fixture / seed | Accepts | Final cost | Full median ms | Direct median ms | Compact median ms | Median paired compact/direct ratio | Paired p95 | Compact wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5000 / 17 | 0 | 150501 | 0.465197 | 0.125899 | 0.154586 | 1.1945 | 1.6708 | 9/30 |
| 5000 / 31 | 0 | 150501 | 0.450178 | 0.124155 | 0.143814 | 1.1233 | 1.7836 | 6/30 |
| 5000 / 47 | 0 | 150501 | 0.441959 | 0.122686 | 0.146167 | 1.1398 | 1.5358 | 4/30 |
| 10000 / 17 | 0 | 265303 | 0.574378 | 0.243733 | 0.272815 | 1.1156 | 1.5321 | 11/30 |
| 10000 / 31 | 0 | 265303 | 0.592447 | 0.235095 | 0.264901 | 1.1024 | 1.3283 | 10/30 |
| 10000 / 47 | 0 | 265303 | 0.656723 | 0.232534 | 0.272963 | 1.1038 | 1.4564 | 10/30 |
| Synthetic 224 / 0 | 32 | 7040 | 0.090875 | 0.061384 | 0.039841 | 0.6337 | 0.7914 | 29/30 |

Ratios are calculated within each paired repetition before taking their median
or nearest-rank 95th percentile. They are not ratios of the two median totals.
The synthetic median paired ratio is about 36.6% lower; this applies only to
the synthetic fixture. Its independent barrier exchanges change cost from
12,800 to 7,040 under a separate 128-accept guard, then exhaust the registry.
They are not an ejection chain or a sample of observed fleet behavior.

These timers are approximately 40–273 microseconds for the direct/compact arm
totals. Repeated cyclic orders retain timing variation, but these measurements
are not stable production speed ratios, a statistical independence claim or
an end-to-end solver throughput estimate. Beating the slower physical oracle
is a correctness diagnostic, not the performance admission criterion.

## Why the registered gate fails

The requirements were declared before timing and remain unchanged:

- **Equivalence and provenance pass.** All 210 triples and the adversarial
  tests pass; the synthetic witness reaches its exact known result.
- **Active real coverage fails.** No real frontier at either size accepts a
  move. Benefit on real active phases therefore remains unproved.
- **Drained overhead fails on all six frontiers.** Every median paired ratio
  exceeds 1.10 and every nearest-rank p95 exceeds 1.25.
- **Real-size summed medians fail.** At 5k, compact totals sum to 0.444566 ms
  versus direct's 0.3727385 ms. At 10k, they sum to 0.810679 ms versus
  0.711362 ms. These are sums over the three nominated calls, not estimates
  of their frequency in the production controller.
- **Synthetic active performance passes.** It exceeds the required 24/30
  strict paired wins and has a median ratio below one. The real-case failures
  still prevent admission.

Zero accepts means no improving feasible move in this nominated operator
neighborhood at those constructor states. It does not prove a complete
two-for-one local optimum, show what happens after ruin/repair, or explain the
whole FILO2 quality gap.

## What the phases and counters actually show

The retained component records (`../../results/competition-round5/tour-search/two-one-ghent2-01/component-results.jsonl`)
include cold setup, selection, update, checked apply and original-metric replay.
Direct reuses its scratch allocation between sweeps and filters capacity before
computing join costs. Compact pays its initial endpoint/role arrays and heap
even if no move is accepted. Every arm pays the same State construction,
adjacency/owner tracker and checked transaction/replay overhead.

On the six real frontiers, both methods build 513–559 endpoint partials once.
Direct checks all 1,024 slots, finds 224–280 structurally valid candidates,
and computes only 18–45 join deltas after capacity filtering. Compact also
refreshes all 1,024 slots initially and computes 224–280 signed deltas before
capacity admission, preserving any infeasible negative candidates for revival.
No negative entry enters its heap on these frontiers: heap pushes, accepted
moves, dirty updates and blocked wakeups are all zero.

Median compact setup is 0.088808–0.093090 ms at 5k, versus direct's
0.056981–0.058528 ms. At 10k it is 0.154984–0.161500 ms versus
0.110585–0.112358 ms. Compact then observes an empty heap; that tiny selection
timer is not evidence of a faster complete call. Final original-metric replay
still takes roughly 0.052–0.055 ms at 5k and 0.103–0.113 ms at 10k across the
two methods. The phase timers explain the measured calls; they do not isolate
an exact causal share for each allocation or arithmetic operation.

The synthetic sequence supplies actual reuse. Across 33 sweeps, direct builds
2,112 endpoint partials, checks 2,112 slots and computes 528 signed deltas.
Compact builds 128 partials, checks 128 slots in total and computes 32 deltas;
it refreshes 64 dirty slots after the 32 accepted exchanges. Its median setup
is higher, 0.008377 versus 0.004480 ms, but the sum of its selection and update
phase medians is about 0.010971 ms versus direct selection's 0.036166 ms. Checked apply and final
replay remain charged. Counter ratios count work; the reported time savings
come from the timers, not from dividing these counters.

## Verification and actual execution

All 149 regular Rust tests pass, including the six new operator tests. Strict
Clippy and the release test build also pass. Tests include 120 tiny permutations checked
against physical-row cost/capacity replay, load-only negative revival, absent
and same-owner recovery, owner/index shifts, predecessor-role changes, depot
boundaries, ties, expiry and zero work. Separate 32- and 48-exchange fixtures
give exact three-arm prefixes; the latter exceeds 32 actual operator accepts.
Four Python evidence tests reject forged deltas, ties, owners, coverage,
stopping conditions, edge costs and descriptor bindings.

Independent saved-data verification checks each selected best feasible
descriptor and its tie from the current rows, reconstructs the exact operator
transformation, and uses integer square-root rounding independently of native
floating-point distance calculation. There are 39 external prefix replay
entries: six canonical constructor entries and 33 synthetic prefixes. The six
real entries contain only two distinct real constructor states. Their 30
repetitions do not provide additional real search trajectories.

Preflight verifies exact copied original/compact/constructor bytes, original
business identity restoration and canonical replay. All 24 captured
source/protocol files, ten verification source/build receipt files, nine input/manifest
files and the frozen test executable pass postflight. The timed test binary
is `0b178e131d2d3b71`; the production binary remains `53e5f325491e749d`.

The terminal receipt (`../../results/competition-round5/tour-search/two-one-ghent2-01/supervision/terminal.json`)
records the frozen manifest, explicit single-thread environment, CPU4 affinity,
the exact ignored test `route_descent::two_one::fixed_work_ghent_two_one`,
`--nocapture` and `--test-threads=1`. The finalizer requires the registered
command to match the supervisor plan, running and terminal receipts, and checks
the associated wrapper/screen identities. It records exit 0 and absence of the
original owned process group.

Native process resources are 0.74 s wall, 0.29 s user CPU, 0.02 s system CPU and
17,092 KiB peak RSS. Durable supervision records 0.7612854 s wall. Common
geometry/nomination, registry and result serialization, and cross-arm checks
are outside arm totals but remain in whole-process resource measurement. The
unchanged shared nomination builder's unused 44-shape allocation is likewise
explicit common work, not a compact-only free setup.

## Next: test real proposal trajectories and activation

The next useful question is whether real ruin/repair creates enough consecutive
useful moves in the changed region to repay an operator phase. Another cache
measured only on these drained constructor frontiers would not answer it.

An actionable next experiment is to retain a preregistered sequence of actual
post-recreation states from the unchanged control, before local education.
The insertion point exists after the checked recreation commit in
`localized::round` (`../../engines/tour-search/src/route_descent/localized.rs#L161`)
or `descriptor_round` (`../../engines/tour-search/src/route_descent/localized.rs#L299`).
Capture fixed proposal ordinals and their changed jobs/owners, including
unfavorable and drained proposals; do not select snapshots for good costs or
long descents after observing them.

Use recent changed endpoints to nominate a declared active region, then compare
full/direct/compact on identical real states and identical operator registries,
charging each cold setup and retaining every prefix. Report activation coverage,
active/drained frequency and consecutive reuse separately. This changes the
states and activation question, rather than making another generic index tweak.
FILO2 initializes operators from its recent-vertex cache
(AbstractOperator.hpp:265 (`../../third_party/filo2/localsearch/AbstractOperator.hpp#L265`))
and adapts per-vertex activation under success/stagnation
(main.cpp:344 (`../../third_party/filo2/main.cpp#L344`)); these are source differences,
not a measured explanation of our quality losses.

Any later operator-tier controller changes the search trajectory and needs its
own equal-total-budget cold comparison with the Rust parent and FILO2. This
component's failed gate provides no production integration, new FILO2 win,
rich passenger/cargo feasibility, road performance, dynamic scaling or 10k
vehicle claim.
