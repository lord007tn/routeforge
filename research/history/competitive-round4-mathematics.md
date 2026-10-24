# Round 4: mathematical contracts for faster and stronger search

This note describes the algebra and experimental hypotheses. Results and
candidate identities live in each round4 ledger; a mathematically correct move
operator is not by itself evidence of better routing.

## Publication contract

The caller's Problem remains unchanged. Search keeps a separate best complete
feasible assignment. A private state may violate capacity or single-window
timing only inside an explicitly supported static profile. It cannot become a
dispatchable output until canonical scheduling and independent whole-solution
verification succeed. Every job/activity and physical vehicle identity is
preserved; a deadline-truncated repair keeps the verified incumbent.

The engine's outer priority remains required obligations, unassigned priority,
unassigned count, then configured cost. The benchmark compares complete
hard-feasible coverage first. Private penalties are a search device rather
than a change to the user's objective or constraints.

## Exact directed block costs

Let a block `u...v` have predecessor `a` and successor `b`. Moving it without
reversal into a distinct remaining gap `x->y` changes distance cost by

```
delta = c(a,b) - c(a,u) - c(v,b)
      + c(x,u) + c(v,y) - c(x,y).
```

Internal block arcs cancel. Same-route gaps touching/inside the removed block
need explicit exclusion or their own overlap formula. A reversed block also
changes its internal directed arcs; assuming symmetric travel would be wrong
for the general matrix contract. A prefix sum of
`c(next,current)-c(current,next)` gives that internal reversal difference in
constant time. Capacity differences use the complete resource vector, not a
single weighted demand.

The intended benefit is that rejected proposals perform bounded arithmetic
and do not allocate or clone full routes. Accepted proposals rebuild only the
changed routes and invalidate their cached ownership/position/labels. Exact
delta oracles compare against complete recomputation, including directed,
nonmetric and endpoint cases.

## Composable private time-warp labels

A static single-window sequence has label `(D,W,E,L)`: duration, accumulated
time warp and its admissible earliest/latest start domain under the private
warp-clock convention. Arc and service units remain the original seconds.
For left label A, right label B and connecting travel `t`, define

```
shift = D_A - W_A + t
wait  = max(E_B - shift - L_A, 0)
warp  = max(E_A + shift - L_B, 0)
D     = D_A + D_B + t + wait
W     = W_A + W_B + warp
E     = max(E_A, E_B - shift) - wait
L     = min(L_A, L_B - shift) + warp.
```

Distance adds the connecting directed arc; delivery resource loads add.
An empty sequence acts as the identity. Prefix, suffix and short-block labels
therefore score candidate fragment concatenations without traversing every
customer again. Associativity follows from composing the same waiting and
late-clock maps, rather than from treating lateness as an operational ETA.

The native single-window/static guard is essential. Multiple windows, alternate
places, pickup precedence, ride clocks, onboard history, locks, fuel and supplied
traffic/weather do not satisfy this compressed model and retain the rich path.
Private warped arrival times are never published as valid service clocks.
Sequential directed-window arithmetic and zero-warp canonical scheduling are
separate oracle obligations.

## Why three insertion gaps suffice for distance-only SWAP*

For a fixed destination route, precompute the three cheapest distinct gaps for
inserting an incoming customer. Removing one resident customer destroys at
most two old gaps and creates one new bridge gap. Thus the cheapest unaffected
old gap must be among those three; evaluate the bridge as an additional option.
Each route can choose its insertion gap independently, since exchanging the
same two deliveries fixes capacity changes regardless of position. Add the
two removal and insertion costs to obtain the exact exchange distance delta.

This proof covers additive directed distance costs and position-independent
delivery loads. It does **not** justify the same cache for time-warp penalties:
removing a customer can change downstream timing costs at an otherwise
unchanged gap. The dynamic candidate instead evaluates full fragment labels
for its bounded all-gap exchange. Boundary and all-gap Cartesian oracles test
these two implementations against their respective mathematical contracts.

## Search topology, not merely a larger proposal counter

The inspected FILO2 source and paper localize changes and subsequent search
around affected vertices. The useful hypothesis is that many cheap basin
transitions can outperform a few full-instance descents. Original round4
experiments use transactional route snapshots, ruin/reinsert and bounded
affected-area search. This is informed by the primary [FILO2 paper](https://arxiv.org/html/2306.14205v1)
and the pinned isolated source, without copying or linking its implementation.

Adjacent route-string removal is a different way to create both spatial and
capacity slack. Greedy insertion with randomized skipped opportunities can
rebuild a different grouping. These mechanisms are described in the primary
[SISR paper](https://pubsonline.informs.org/doi/10.1287/trsc.2019.0914);
whether they help this engine is an empirical question under the same budget.

Route-inheritance crossover preserves coherent pieces of several good
assignments, then repairs missing customers. Penalties permit temporary
capacity/window violations that strict feasible descent cannot traverse.
Late acceptance changes which repaired trajectories are retained. These are
distinct mechanisms and are evaluated separately, rather than assuming that
adding all of them always helps. The research PyVRP checkout and installed
wheel have separate identities; present source architecture is not silently
attributed to a different binary version.

When penalties change, historical penalized values must be rescored from
their components or restricted to feasible states, where violation penalties
are zero. Comparing stale scalar scores under different penalty weights would
not implement the claimed acceptance criterion.

## Evidence boundary

All-orders clock certificates on road CVRP preserve the feasible set: at most
`N+1` arcs plus the sum of services fit the minimum source clock bound. The
PyVRP matrix adapter additionally proves its rounded clock bound and exact
integral objective/demand/capacity. Source geometry supplies hints only.

Original Loggi distances are symmetrized roadway data, not a demonstration of
one-way-road behavior. Their durations remain synthetic. Native EURO arrivals
are simulated and dispatch fresh depot vehicles. Operational continuing-route
replans, already-onboard work and accepted prefixes remain separate contracts.

See the round4 protocol (`../../results/competition-round4/PROTOCOL.md`) for exact
budgets, CPU ownership, declared seeds, control-cohort handling and reproduction.
