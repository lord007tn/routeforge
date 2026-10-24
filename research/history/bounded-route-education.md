# Bounded route education instead of complete descent

Registered source hypothesis, 2026-10-18, before seed 66 execution. This changes
the complete search policy; it is not a speed measurement or a claim of better
routes. The seed 65 factorial screen (`../../results/competition-round5/tour-search/route-focused-chains-ghent2-65/summary.json`)
still favors FILO2. Its combined policy enqueues 2,670,000/3,660,000 roots through
full sweeps, out of 3,418,562/4,162,345 enqueue events at 5k/10k. Those operation
counts do not establish their share of CPU time.

## The scheduling difference

The parent uses a changed-route queue, but outgoing and incoming sparse edges
can activate customers on further physical routes. During a wide phase, any
improvement leads to a full-fleet resweep, followed by expanded Cartesian
SWAP* work until a complete no-gain pass. Seed 65 records 509/359 pair-phase
calls and only 32/7 completed no-gain passes. A periodic wide phase can therefore
consume much of the remaining solve without another recreation proposal.

The new controller (`../../engines/tour-search/src/route_descent/localized.rs`) uses:

| Phase | Candidate width | Root cap | Accepted move cap | Physical owner scope |
| --- | ---: | ---: | ---: | --- |
| Initial education | 8 | n | n | Global |
| Each checked recreation | 8 | 256 | 32 | The same at most eight owners throughout |
| Every eighth proposal, additional education | 32 | 1024 | 64 | Global, seeded from the changed region |

Each proposal then receives one existing capacity-directed ejection batch,
which may cross the local owner boundary. Its existing limits remain 64 roots,
24 overlay states per root and depth four, and it returns after its first
accepted transaction or exhausted batch. It does not restart education after
an improvement. The new controller omits expanded Cartesian route-pair passes;
nearest-customer SWAP*, short strings, tails and intra-route 2-opt remain.
Consequently this is a bounded controller/portfolio bundle compared with the
focused-chains parent, not an isolated measurement of one scheduling edit.

The constructor, randomized regret repair and record-to-record rule remain:

```text
accept a completed feasible proposal when
C(working) <= C(best) + max(1, floor(C(best)/300)).
```

Accepted basins may be worse than the previous accepted basin. A separate
verified best retains improvements even from a later rejected proposal.
Caps finish an education phase; they do not certify any local optimum.
The new controller also consumes different repair RNG draws over a timed solve,
so a cost difference cannot be assigned causally to any one accepted move.

## A fixed owner set is an enforced constraint on the search

Let S be the physical owner IDs in the complete checked recreation. Freeze S
before committing that repair. For each local probe root u and candidate v,
require owner(u) and owner(v) in S before evaluating the operators. The same
filter applies to actual empty supplied owners and to incoming/outgoing queue
reactivation. Rejecting only the final best Move would be incorrect: a better
forbidden move could conceal a legal improving move. The [shared probe and
queue](../engines/tour-search/src/route_descent.rs) therefore filter nominations
first, and the controller asserts both proposed owners before checked apply.
No accepted local edit can expand S. A later global phase or chain is explicitly
outside this local guarantee.

Every move still materializes only its affected rows, verifies current route
versions, exact customer identities, scalar capacity and integer distance, and
commits atomically. Rollback uses the existing independent row replay and newer
versions, preserving insertion-cache validity. Leftover roots are cleared before
the next frozen region. Only the initial global phase uses Queue::all.

The root and accept caps bound nominated work, not total instructions or wall
time. A single long route can require linear insertion-cache construction and
row replay; clearing an unfinished queue, snapshots and final verification
also cost work. All phases share the original cooperative deadline, with the
same 10ms final-kernel replay reserve and outer publication/supervision reserves.
The owner mask is fleet-sized; no near-linear runtime claim follows from it.

## FILO2 inspiration and experiment boundary

FILO2 seeds cached move descriptors from recently changed vertices and updates
affected descriptors. Its default recent-vertex cache size is 50; it is not a
physical-owner bound. Its randomized neighborhood passes have tier restarts,
and operators can accept several heap moves. See the [control and storage
map](filo2-to-rich-engine.md). The explicit owner and work caps here are a
separate policy inspired by selective work, rather than a reproduction of its
complete controller.

The registered protocol (`../../engines/tour-search/verification/protocol.md`)
declares seed 66, six outcomes, unchanged 30s wall/CPU and 8GiB, one worker on
CPU 4, original inputs and fresh FILO2. Compare actual ordered constructors
against the focused-chains diagnostic at each size. Retain losses and failures;
only the designated new candidate can pass the FILO2 gate. This geometric
scalar-capacity experiment has 110 supplied vehicles and does not establish
rich passenger/cargo, moving-fleet, weather, road or 10k-vehicle performance.
At registration, QA and measured quality were pending. The execution update
below records their actual outcomes.

## Execution update

The complete unchanged-code rerun (`../../results/competition-round5/tour-search/route-local-ghent2-66-r1/summary.json`)
validates all six outcomes, both ordered-constructor comparisons and every
frozen identity postflight:

| Stops | Bounded education | Focused-chain parent | FILO2 |
| ---: | ---: | ---: | ---: |
| 5000 | 138022 | 141486 | 133657 |
| 10000 | 250773 | 256370 | 242385 |

The candidate improves its parent by 3464/5597 but still loses to FILO2 by
4365/8388. Its registered quality decision is `stop_no_quality_win`.
It completes 4946/4664 proposals, compared with the parent's 239/79, and
performs only one initial full enqueue. These phases contain different bounded
work and cannot establish an iteration-speed multiplier. The native chain's
immediate accumulated gain also includes revisited and rejected trajectories;
it is not the chain's causal contribution to the final best cost.

The first attempt (`../../results/competition-round5/tour-search/route-local-ghent2-66/summary.json`)
stopped after three 5k rows, with no original postflight or complete screen
decision. No owned process remained when independently checked. Its separate
recovery receipt (`../../results/competition-round5/tour-search/route-local-ghent2-66/interruption-recovery.json`)
retains six declared outcomes, three valid saved rows and three unrecorded
failures. The full fresh rerun neither resumes it nor combines its costs.
All 35 source entries, two input entries and three frozen binaries matched at
the separately dated recovery check; that is not the missing original
postflight. The rerun uses the exact frozen binaries and source, without tuning.

QA passes 112 regular Rust tests, 14 bridge tests, strict Clippy and release
compilation. The full results (`../../engines/tour-search/verification/RESULTS.md`)
retain resources, education bounds and the interruption. A detached session
supervisor now retains the actual process exit and terminal receipt; its
positive, negative and duplicate-launch checks pass. Launch success alone
does not establish a completed or valid benchmark.
