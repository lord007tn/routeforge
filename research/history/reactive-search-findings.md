# Annealing and recent-change activation: completed static screens

Measured on 2026-10-18. Neither candidate beats FILO2 or its matched
`routes-local` parent at either size. Both registered decisions are
`stop_no_quality_win`; neither earns promotion. These are two separate
development screens with different seeds, so differences between the screens
are not paired evidence of improvement.

| Screen / stops | Candidate | Matched parent | Fresh FILO2 | Candidate minus parent |
| --- | ---: | ---: | ---: | ---: |
| Annealed, seed72 / 5000 | 139975 | 139717 | 134488 | +258 |
| Annealed, seed72 / 10000 | 254729 | 250657 | 243139 | +4072 |
| Reactive, seed73 / 5000 | 137385 | 137246 | 133803 | +139 |
| Reactive, seed73 / 10000 | 249933 | 249475 | 242502 | +458 |

All twelve declared outcomes validate. Each process has a complete 30s wall/CPU
budget, one worker pinned to CPU4 and 8GiB. Construction, transport, original
canonical replay and publication are charged. Within each screen, both Rust
arms have exactly matching ordered physical constructor routes: costs150501
and265303. FILO2 constructs its own fresh solution. The original inputs,
sources, compiler receipts, binaries, resource receipts and all losses are
retained in the seed72 archive (`../../results/competition-round5/tour-search/route-annealed-ghent2-72/summary.json`)
and seed73 archive (`../../results/competition-round5/tour-search/route-reactive-ghent2-73/summary.json`).
Both postflight identity checks pass; terminal receipts and absence of the
original owned process groups were checked before further native work.

## What changed

`routes-annealed` changes admission of a completed feasible basin. For cost C
and the last accepted reference R, accept C<=R directly; otherwise accept when
`ln(U)<-(C-R)/T(t)`. Temperature cools geometrically to one hundredth of its
calibrated initial value. Calibration and acceptance have separate RNGs from
repair. A separate protected feasible best is published, including improvements
observed before basin rejection. Construction, operator families, activation,
owner masks, repair and education budgets retain the parent policy. The
registered calibration and contract (`../../engines/tour-search/verification/annealed-protocol.md`)
describe the finite sampling and clock precisely. The pinned FILO2 implementation
already uses reference-relative annealing; adopting this rule alone was not
enough for our controller.

`routes-reactive` changes local activation and its root budget together. After
a checked transaction, C contains the actual changed owner/predecessor/successor
vertices. It queues C, their current predecessors, outgoing candidate neighbors
and incoming sources, filtered through the original physical-owner mask. Queue
insertion appends; an already queued vertex is not promoted to a global priority.
Local work has a64-root/32-accept cap rather than the parent's256/32. Initial
education, width8 local probes, every-eighth width32/1024-root/64-accept global
phase, existing ejection batch and record-to-record basin admission remain.

Edited owners remain pending for conservative rescue when the FIFO drains.
This matters because a distant load change can revive feasibility, and an
equal-load route permutation can change a SWAP* insertion gap. A changed spare
owner pair wakes the original allowed owners. A cap with pending work is
reported as capped, never drained. Seven added native tests exercise these
cases, deadlines and old-mode invariance. This is a finite scheduling/budget
bundle, not a completeness proof or an isolated cache optimization. See the
registered reactive contract (`../../engines/tour-search/verification/reactive-protocol.md`).

## Measured work and its limits

| Seed73 / stops | Mode | Completed basins | Local roots | Accepted moves |
| --- | --- | ---: | ---: | ---: |
|5000|reactive|5105|326720|28858|
|5000|parent|4947|1217411|28870|
|10000|reactive|4923|315068|30136|
|10000|parent|4575|1133678|28118|

Reactive reduced processed local roots and completed more basins, yet returned
worse routes. At5k/10k it performed1623/1414 rescue flushes and stopped with
pending rescue3674/3701 times. Counts establish that the new path was exercised;
they are not CPU-time shares, equal-work measures or proof that an individual
mechanism caused the quality change. Neither root counts nor basin counts are
interchangeable with FILO2 iteration counts.

FILO2 still differs in operator-specific partial delta reuse, descriptor
updates, adaptive incident-edge breadth, local edit/undo storage and operator
order. Our insertion/removal caches and descriptor/closure experiments already
exist, so saying we lack all caches, heaps or compound moves is incorrect.
The [current source map](filo2-audit-2026-10-18/algorithm-map-followup.md)
and [neighborhood map](filo2-neighborhood-map.md) identify the actual differences.
Their runtime contributions need profiling. A post-screen tool inventory found
no installed perf, valgrind or samply; no production hot-path timing share is
claimed by this checkpoint.

## Constraints and acceptance

These adapters first prove a capacity-only geometric CVRP contract. They reject
passenger policies, pickups, live state, fuel and other unsupported active
constraints. Those rich checks therefore cannot explain these static losses.
The rich engine separately implements vehicle group eligibility and checks
simultaneous passenger occupancy at each boundary. Generic cargo incompatibility
and route-wide class bans remain missing; the
[exact integer conflict-graph algebra](filo2-audit-2026-10-18/compatibility-algebra.md)
is a tested research model, not an implemented production feature.

Final native QA passes171 regular Rust tests (five diagnostic tests ignored),
formatting and strict Clippy. The final Python checks pass15 pipeline and82
verification tests; the earlier annealed source/build receipts are retained
separately. Source cleanup and reciprocal contract review found no actionable
slop in the two opt-in changes. No unrelated historical metric module was used
or changed. These results establish neither unseen-road superiority, dynamic
5k/10k performance nor10k moving vehicles.
