# Capacity-window long CROSS in the bounded route controller

Registered hypothesis, 2026-10-18, before seed67 execution. This is an
integration experiment, not a novel claim about CROSS or a measured win.
The previous seed66 controller still loses to FILO2 by 3.27%/3.46% at
5k/10k stops. Its sparse ordinary string exchanges stop at length three.
Tail exchanges cover suffixes, rather than arbitrary internal fragments.

## The assignment barrier

The original scalar demands sum to 8520/17002 with capacity170, implying
route-count lower bounds ceil(8520/170)=51 and ceil(17002/170)=101.
Both the bounded Rust and FILO2 seed66 final plans already attain those
counts. Eliminating a whole route below those counts is impossible on these
two inputs. This does not explain the remaining distance gap: membership
and ordering within the necessary routes still matter.

The proposed regression has depot0 and all customer coordinates on a line:

```text
capacity20
A = 10(demand8), 100(demand1) x4, 10(demand8)
B = 10(demand4), 100(demand8), 100(demand8)
```

Both loads are20, and the original cost is400. Exchanging the four-customer
internal block in A for the single near customer in B produces costs20+200,
or220. The test must independently check that current dense-neighbor SWAP*,
length<=3 blocks, tails and 2-opt cannot make a strict improvement. It also
checks unconstrained singleton relocation deltas: a strict-negative first
relocation cannot initiate the existing capacity-directed chain here.
These are test requirements until the actual native run verifies them.

## Exact capacity window and delta

Let route loads be L_A,L_B, common capacity Q, and nonnegative scalar
fragment demands d_X,d_Y. Both new routes fit exactly when

```text
d_X - (Q-L_B) <= d_Y <= d_X + (Q-L_A).
```

For each fixed pair of fragment starts, endpoint prefix loads on B are
nondecreasing. Two partition points therefore locate the complete feasible
endpoint interval for a chosen X. Zero-demand jobs can create equal prefix
values; the interval must include all equal endpoints, not one binary-search
match. Every actual endpoint remains bounded by the route, rather than a
24-customer fragment cutoff.

For A=P_A+X+S_A and B=P_B+Y+S_B, remove the four old boundary arcs and add the
four corresponding arcs for A'=P_A+Y+S_A and B'=P_B+X+S_B. The combined internal
cost cancels, including independent reversal of either fragment, because
this admitted profile has symmetric static distances. This constant-boundary
formula is invalid for general directed or departure-dependent travel.
Every selected move still materializes, version-checks and independently
replays both affected rows for exact cost, load and customer conservation
before atomic commit.

## Bounded integration and comparison

The opt-in `routes-long-cross` retains the complete `routes-local` constructor,
regret repair, local/global education, record-to-record rule, feasible best
and existing chain batch. After every eighth proposal's wide education it
adds one long-fragment phase. The phase nominates sparse cross-route starts
using a customer as the predecessor of one fragment and a nearby customer as
the start of the other; reversal variants are heuristic nominations, not a
claim that every variant introduces that same edge. Both fragments must be
nonempty, and pairs whose lengths are both at most three are omitted here.

One phase bounds attempted roots at64, nominated anchors at512 and oriented
capacity-passed evaluations at8192. There is no fixed fragment-length cutoff.
It retains a strict improving proposal from the completely evaluated prefix,
or leaves the incumbent unchanged. Deadline expiry cannot publish a partial
move. These are work bounds, not constant wall-time or local-optimality
certificates. Root/anchor coverage and the effect on total proposal throughput
must be measured; the new phase can cost more than its route-quality gain.

The original scalar-capacity guard remains unchanged. This does not implement
passenger mixing, pickup/drop precedence, cargo conflicts, fuel or live-state
constraints in the geometric kernel. Unsupported rich models remain refused.

The registered protocol (`../../engines/tour-search/verification/protocol.md`)
declares seed67 and six cold outcomes: new candidate, unchanged bounded parent
and fresh FILO2 at both5k and10k, with reversed arm order at10k. All retain
30s whole-process wall/CPU, CPU4, one worker and8GiB, including parsing,
construction, search, checks and publication. Ordered constructors must match
between the Rust arms. Preserve every failed or adverse result and freeze all
executed dependencies. Only strict new-candidate wins at both sizes pass the
quality gate; parent improvements do not substitute for FILO2 wins.

## Retained antecedent

[Earlier round5 work](competitive-round5-large.md) already implemented long
CROSS up to24 customers in a different engine/controller. CROSS16 cold
candidate02 cost134783/243747 and had mixed results against its release.
Later extra-budget continuation gains are diagnostics, not cold ranking.
This experiment differs in capacity-interval endpoint enumeration, unrestricted
route fragment lengths and integration into the current bounded controller.
Those changes do not guarantee a win or isolate one causal mechanism.

QA and seed67 measured results were pending at registration.

## Pre-benchmark verification

Root's first native run passes117 regular Rust tests (101 library,12 CLI,
four integration), with one pre-existing manual diagnostic ignored. All five
new tests pass, including the400→220 barrier against the complete existing
dense-neighbor probe, the zero-demand endpoint oracle, unequal25↔27 and
whole35↔33 fragments, all four orientation replays, stale-version refusal,
expired/no-gain preservation and an actual8192-trial cap. The existing
eight-proposal controller test now checks both disabled and enabled modes;
only the enabled mode performs one added phase after its eighth proposal.

Strict all-target Clippy and the locked offline release build pass. All14
bridge tests pass, including native-mode attestation and startup/publication
reserves for the new mode. Source cleanup and independent review precede the
timed run; harness tests and measured quality remain pending here.

- Rust tests (`../../engines/tour-search/verification/rust-test-long-cross-v8.log`)
- Bridge tests (`../../engines/tour-search/verification/python-test-long-cross-v8-bridge.log`)
- Clippy (`../../engines/tour-search/verification/clippy-long-cross-v8.log`)
- Release build (`../../engines/tour-search/verification/build-long-cross-v8.log`)

## Executed seed67 result, 2026-10-18

The complete six-outcome screen (`../../results/competition-round5/tour-search/route-long-cross-ghent2-67/summary.json`)
fails the registered quality gate with `stop_no_quality_win`. All six plans
are valid and complete, with no recorded original-model violations. Both
actual ordered Rust constructor comparisons and the source/input/binary
postflight pass. The candidate has mixed quality against its parent and
therefore is not promoted.

| Stops | Long CROSS | Bounded parent | Fresh FILO2 | Candidate versus parent | Gap above FILO2 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 5000 | 137425 | 137778 | 134054 | -353 (-0.2562%) | +3371 (+2.5147%) |
| 10000 | 251064 | 250843 | 242730 | +221 (+0.0881%) | +8334 (+3.4334%) |

Every plan uses the necessary 51/101 routes. The exact common Rust
constructors remain 150501/265303; the candidate improves these by 13076/14239,
and its parent by 12723/14460. These fresh controls determine this screen;
comparing costs across earlier seeds does not isolate an algorithm effect.

All arms remain within the same 30s whole-process wall/CPU, one-worker CPU4
and 8GiB limits, with exit0 and no external timeout. Full-arm wall seconds
are 27.983959/27.924372/28.336113 for candidate/parent/FILO2 at 5k and
28.129085/28.407872/28.386741 at 10k. Corresponding user+system CPU seconds
are 27.39/27.46/28.04 and 27.51/27.52/28.04. Reported maximum process RSS is
45352/45228/49588 and 66656/66480/84700 KiB. Full resource and sampled tree
memory tables are retained in the verification results (`../../engines/tour-search/verification/RESULTS.md#capacity-window-long-cross-seed67`).

| Long-CROSS observation | 5k | 10k |
| --- | ---: | ---: |
| Calls / cap stops | 623 / 623 | 548 / 548 |
| Roots / directed boundary anchors | 2408 / 63717 | 2409 / 61856 |
| Capacity-feasible endpoint pairs | 1275904 | 1122304 |
| Oriented evaluations | 5103616 | 4489216 |
| Accepted transactions | 21 | 31 |
| Immediate accumulated gain | 153 | 216 |
| Maximum tested fragment length | 108 | 108 |
| Maximum roots / anchors / orientations per call | 14 / 287 / 8192 | 11 / 321 / 8192 |
| Expired calls | 0 | 0 |

Every call spends exactly 8192 evaluations, covering an average of only
3.865/4.396 roots. Acceptance is 3.371%/5.657% of calls, or 4.115/6.905 accepted
transactions per million orientations. The maximum tested length 108 confirms
that enumeration passes the historical 24-customer cutoff; accepted fragment
lengths are unknown because that distribution was not recorded. Immediate
gain 153/216 cannot be attributed as a causal share of final quality: later
search trajectories, repair and basin admission differ.

Candidate/parent completed proposals are 4989/4967 at 5k and 4391/4527 at 10k:
0.443% more and 3.004% fewer, respectively. A uniform slowdown is not proved.
The counts are different amounts of search work, and no isolated phase CPU
measurement exists. The measured weakness is that the scan consumes its
whole cap on roughly four roots; improving root allocation or endpoint
ordering under an unchanged total work budget is a hypothesis for a future
experiment. This result does not justify a larger evaluation cap.

Actual QA now verifies the 400-to-220 barrier and all five new tests, within
117 regular Rust tests, 14 bridge tests, six protocol tests, strict all-target
Clippy and a locked offline release build. The existing manual diagnostic
remains ignored. The exact barrier proves that the added neighborhood can
escape one existing local-search trap; it does not prove cold-run superiority.

The eight retained supervision files (`../../results/competition-round5/tour-search/route-long-cross-ghent2-67/supervision/terminal.json`)
record a completed wrapper428/screen429 run with exit0 after 175.027735s,
13:13:48–13:16:43 UTC. Root separately checked Linux for owned processes and
found none after termination. The runner duration covers six sequential arms
and is separate from the per-arm budget.

The current archive audit (`../../engines/tour-search/verification/archive-audit-long-cross-current.log`)
passes across 11 static/dynamic and aggregate roots: 36 declared outcomes,
33 validated, three retained failures, 1439 SHA checks, five constructor pairs
and 1509 exact files/index blobs. Seed67 itself contributes six valid outcomes,
two pairs, 63 SHA checks and 134 exact files. Three saved historical regression
groups also pass: default 19/18/1 declared/valid/failed with 560 SHA checks and
723 exact files; focused/polished 18/18/0 with 457 and 575; cache/anchors/paired
32/32/0 with 955 and 1159. These audit receipts check saved evidence and exact
index bytes without rerunning solvers or full constraint replay. Audit PASS
preserves failed quality decisions and the interrupted seed66 failures; it
does not convert them into successful screens.
