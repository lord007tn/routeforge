# Dedicated cross-route assignment moves

The source map identified short-block exchanges that the bounded generic
rooted-path search does not enumerate directly. V5 implements an independent
Rust kernel in `engines/tour-search/src/blocks.rs`, retaining the original
constructor and descent controller. It does not enable the rejected ILS policy.

For contiguous strings A and B on different routes, with outside neighbors
u/v and r/s, the symmetric-metric exchange delta is:

```
delta = c(u,first(B)) + c(last(B),v)
      + c(r,first(A)) + c(last(A),s)
      - c(u,first(A)) - c(last(A),v)
      - c(r,first(B)) - c(last(B),s)
L1_new = L1 - demand(A) + demand(B)
L2_new = L2 - demand(B) + demand(A)
```

Each string has one to three customers, with at least one length greater than
one. Both orientations are enumerated; internal costs cancel under the
certified symmetric metric. A zero-length B means relocation of length two or
three into a different route gap. The overload delta replaces only the old
and new excess of those two routes. These formulas are exact within the
admitted model, not valid substitutes for rich time/fuel/precedence scheduling.

Sparse anchors include at most 32 nearest customers, immediate neighbors,
route boundary depots and two deterministic fleet slots. For forward A, the
anchor is B's predecessor; for reversed A it is B's successor. The introduced
root-to-anchor edge, removed boundaries and some insertion terms are reused.
This is restricted enumeration, not an exhaustive pair scan or optimality
certificate. Applying an accepted move still reconstructs and replays the
entire Tour; constant-size deltas do not make accepted mutation constant-time.

## A genuine assignment barrier

Take a depot at x=0, two vehicles of capacity 8, and these jobs on a line:

| Job | x | Demand |
| ---: | ---: | ---: |
| 1 | 10 | 2 |
| 2 | 10 | 3 |
| 3 | 100 | 1 |
| 4 | 100 | 2 |
| 5 | 100 | 1 |
| 6 | 100 | 4 |
| 7 | 10 | 3 |

Initial routes `[1,2,3,4]` and `[5,6,7]` each carry 8 and cost 200, total 400.
Every cross-route singleton relocation overloads its destination. A feasible
singleton swap between saturated routes needs equal demands, and every such
pair here is at the same coordinate. Within each original membership, the
route already achieves its line-metric lower bound. Hence no feasible atomic
relocation/swap improves this plan.

Exchange A=`[3,4]` (demand 3) with B=`[7]` (demand 3). The routes become
`[1,2,7]` and `[5,6,3,4]`, with the same loads and costs 20+200=220.
The public sparse probe and the complete `improve_blocks` loop both reach this
known result in tests. This does not prove the entire legacy engine can never
reach an equivalent grouping: depot-marker relabeling, other path topologies
and multiple search steps can matter. It proves the new dedicated transaction
and its integration cross this particular singleton barrier.

## Registered validation

V5 uses seed 57, the existing 5k/10k Ghent development cases, CPU 4, one worker,
30s whole-process wall/CPU and 8GiB. The candidate reserves 2s inside that cap
for original replay and canonical publication, reducing native search time.
The unchanged parent/native reserves remain 350ms/150ms. The larger reserve
responds to a retained publication failure; arbitrary I/O latency is not
bounded by this choice.

All 60 Rust tests, strict all-target Clippy, release build and 11 bridge tests
pass before execution. Five kernel tests cover all tiny helper moves, all
public sparse-probe roots on 120 tiny partitions, both string orientations,
three-for-three exchanges, empty fleet slots, corrupt predictions and deadlines.
The registered protocol (`../../engines/tour-search/verification/protocol.md`) fixes
all four arms and failure gates before execution. A useful operator witness
does not establish superiority on large benchmarks or dynamic routing.

## Completed v5 screen

The frozen seed57 outcomes (`../../results/competition-round5/tour-search/global-tour-blocks-ghent2-57/summary.json`)
are four valid complete solves, two paired losses and passed identity postflight.
The screen stops with `stop_no_quality_win`.

| Stops | Savings start | Rust final | Fresh FILO2 | Rust disadvantage |
| ---: | ---: | ---: | ---: | ---: |
| 5000 | 150501 | 142663 | 133812 | 8851 (+6.615%) |
| 10000 | 265303 | 261402 | 243482 | 17920 (+7.360%) |

The native search gains7838/3901 over its selected construction. The new block
kernel evaluates156378983/153570728 orientations, accepts663/698 transactions
and spends7.392261461/7.500218658 seconds in its probes, about27.242%/28.123%
of measured search wall time. This is executed compound search; its presence
does not establish an end-to-end benefit.

Overloaded moves account for2395/4011 and3047/4450 working accepts, about59.711%
and68.472%. Chain probing takes3.078434502/0.380055623 seconds and accepts347/317
complete repairs. Total admitted full-tour rebuilds are4738/4788. These measured
differences identified working-feasibility control as a useful ablation,
not a proven cause of loss. That separately controlled policy screen is now
recorded below, including its failed declared outcome.

Positive block working-distance decreases sum to4755/4450, and accepted chain
working-cost decreases sum to4289/5291. Neither sum attributes the published
cost to that operator: working trajectories can undo a decrease or accept more
distance to repair overload. The original feasible incumbent remains protected.
Full resources, telemetry, verification logs and cumulative retained outcomes
are in the result report (`../../engines/tour-search/verification/RESULTS.md#dedicated-short-block-exchanges-seed57`).
No older screen is relabeled, and different seeds/reserves prevent a causal
comparison of v5 against preceding variants. Static block results supply no
dynamic or rich-constraint performance evidence.

## V6 controlled feasible-policy outcome

The seed58 six-arm receipt (`../../results/competition-round5/tour-search/global-tour-feasible-policy-ghent2-58/summary.json`)
contains five valid outputs and one5k global-diagnostic native-publication
failure. Postflight identities pass. The whole registered screen fails with
`failed_declared_screen_no_expansion`; it cannot establish its required5k
common-constructor control. Both successful feasible candidates descriptively
lose to FILO2:143145 versus134121 at5k, and259923 versus242840 at10k.

The10k global diagnostic costs257512. Its actual ordered constructor rows match
the feasible arm exactly, with both complete original-model replays at265303
and SHA-256
`07800fc2215d7893bd6638e7f6b8642af42ddc2fe2fc9e9c85c87900b38d0b43`.
The available same-start10k outcome is2411 worse for the feasible policy.
There is no5k diagnostic constructor publication to compare, and a matching
older constructor cost cannot substitute for its missing rows.

Feasible arms attempt192638/186324 roots with zero infeasible roots, zero
overloaded normal accepts, zero penalty updates and zero final working excess.
They accept190/44 block transactions and203/130 capacity chains. The10k global
diagnostic attempts151380 roots,68474 from overloaded working tours, and accepts
2791 overloaded moves. Internal path/chain exploration may still overload;
feasibility applies to committed working tours and kicks. The changed dominating
penalty also changes search ranking and removes adaptation, so this is not a
pure isolated test of admission alone.

The failed native process rejects publication at its own deadline and exits1
inside the overall30s cap. It leaves no valid native output, canonical result
or cost receipt. Existing150ms internal publication headroom did not prevent
that failure; the retained logs do not isolate its timing cause. Full
resources, constructor proof, telemetry and validation evidence are in the
v6 result report (`../../engines/tour-search/verification/RESULTS.md#controlled-feasible-working-policy-seed58`).
All older outcomes remain retained. A separate transport-only seed59 six-arm
screen was preregistered while pending. Its completed outcome below leaves the
failed seed58 cohort and its denominator unchanged.

## V7 completed pipe-publication screen

The fresh seed59 receipt (`../../results/competition-round5/tour-search/global-tour-pipe-policy-ghent2-59/summary.json`)
contains all six valid complete outcomes and passed identity postflight. The
four Rust arms publish their native JSON through a captured stdout pipe; both
official FILO2 controls retain their original adapter. All six solves publish
within the same registered caps, but both feasible candidate comparisons lose.
The screen stops with `stop_no_quality_win` and does not repair v6's failed gate.

| Stops | Identical Rust start | Global diagnostic | Feasible candidate | FILO2 |
| ---: | ---: | ---: | ---: | ---: |
| 5000 | 150501 | 142795 | 144087 | 134052 |
| 10000 | 265303 | 259445 | 259970 | 242926 |

Actual ordered constructor rows, physical vehicle assignments, hashes and full
original-model replays match between the Rust policies at both sizes. Feasible
cost is 1292/525 higher than the global diagnostic, and 10035/17044 higher than
FILO2. This compares complete policy bundles: dominating penalty also changes
ranking, removes adaptation and restricts kicks. It does not isolate the effect
of overload admission or identify a general cause of the solver gap.

Feasible policies attempt 216034/195935 roots with zero infeasible roots,
overloaded accepts, penalty updates or final working excess. They accept 175/45
block transactions and 165/121 chains. Global publishes feasible incumbents while
its final private working tours retain overload 7/5; those are not violations of
the published plans. Full resources, detailed counters, the 65 Rust and 14 bridge
test results, and the passed archive audit are in the
v7 results (`../../engines/tour-search/verification/RESULTS.md#pipe-publication-controlled-screen-seed59`).

These observed publication successes do not guarantee arbitrary deadline or
filesystem latency and do not prove the cause of earlier failures. Seed changes
prevent an isolated cross-screen timing attribution. Across all eight screens,
36 outcomes are declared, 33 valid and three failed; 14 designated candidate/FILO2
output pairs are valid and none wins. Static and dynamic superiority remain
unproven, and no richer constraint support is inferred from these CVRP results.
