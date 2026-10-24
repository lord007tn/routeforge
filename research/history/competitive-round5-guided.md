# Round 5: guided assignment search

This original experiment extends our MIT localized CVRP implementation. It
does not change the published0.3.3 executable or its model. The classical
inspiration is Voudouris and Tsang's
[Guided local search and its application to the traveling salesman problem](https://www.sciencedirect.com/science/article/pii/S037722179800099X).
That work studies dynamically augmenting local-search costs with feature
penalties. Our CVRP experiment retains its own moves, constraints and caches.

For a complete feasible working assignment S and undirected customer arc e,
the search uses

    H(S) = C(S) + lambda * sum_e p_e * 1[e occurs in S].

Here C is the original configured distance plus fixed vehicle cost, p is an
integer nonnegative memory counter, and lambda is a fixed multiple of the
initial mean arc cost. At scheduled boundaries, four current customer arcs
with high utility d(e)/(1+p_e) receive an increment. Depot arcs are excluded
from this particular experiment because our previous read-only gap analysis
found worse customer grouping despite already shorter depot legs. This is a
declared hypothesis, not a theorem that depot penalties are always harmful.

Each customer stores a sparse list of penalized neighbors. Both orientations
receive exactly the same count. Thus H remains a symmetric sum of arc terms,
and existing reversal, block, tail and cyclic boundary-delta cancellations
remain algebraically valid even though the augmented weights need not form a
metric. The temporal certificate continues to use original physical distances.
Capacity and all profile guards are unchanged.

The implementation maintains separate per-route and total caches for C and
H. Every transaction refresh and rollback restores both. Updates to penalties
recompute H only and leave C unchanged. Only C chooses the best complete
assignment; canonical scheduling, replay and the original incumbent floor
control publication. Penalty terms never appear in returned objectives.

Two new oracle checks exercise symmetric memory, depot exclusion, exact real
and augmented caches across moves and rollbacks, and repeated guided searches
with canonical non-degradation. Together with inherited geometry, fragment,
Split, rich-refusal and coverage checks, ten targeted tests pass. Focused
Clippy denies warnings. The first immutable example pin is
`0d664b51e1f47e18a58b742ff6eb730fc614ed2963a58422a007580a722796a8`,
with its actual27-file Cargo compilation closure preserved.

The initial screen fixes neighbors12, temperature3, normal strings, Split and
three-route cycles, plus lambda factor0.2 and a four-feature update every128
iterations. Both Ghent5k and10k seed42 use the same executable/configuration,
CPU4,30s nominal search,40s outer wall/CPU and8GiB. Fresh0.3.3/FILO2 controls
use exactly that CPU and allocation. Further settings, negative outcomes and
model/config/source identities must be retained; no per-size best-run choice
constitutes a win. Results and commands are under
`results/competition-round5/guided-search` and the common benchmark ledger.

The thread goal remains unachieved until broader repeated matched comparisons
show consistent gains against both FILO2 and HGS. Successful oracle checks or
an attractive search formulation alone do not satisfy that goal.

## Negative development screens

All rows use the same immutable executable and CPU4, original inputs, seed42,
30s nominal/40s external wall and CPU/8GiB. Complete independent replay passes
for all returned plans with no missing jobs or hard violations. Values are
the original objective, with lower better.

| Fixed configuration | Ghent5k | Ghent10k |
|---|---:|---:|
| Fresh release0.3.3 control |134980|245200|
| Fresh FILO2 control |134699|243537|
| Guided factor0.20, period128 |135579|245423|
| Guided factor0.05, period512 |135472|247423|
| Guidance disabled, same dual-cache implementation |135511|245685|

The disabled ablation also loses to the release: copying and extending the
kernel is not itself an improvement. The first enabled configuration is only
68 worse on5k and262 better on10k than this ablation. These short, single-seed
observations cannot isolate augmentation from throughput and trajectory effects.
The first enabled10k run reports108437 iterations,847 penalty updates and3388
feature increments. Neither settings screen supports promotion or broader
confirmation. Both losses and the disabled ablation remain in the common
benchmark ledger; no best-per-size configuration is selected.

The next independent constructor experiment instead changes the assignment
basin, without adding augmented edge-cost work to every local move.
