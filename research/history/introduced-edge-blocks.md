# Introduced-edge nomination for short blocks

2026-10-18. This note records source semantics and an exact small witness. It
does not establish a benchmark improvement, a complete local-search barrier,
or the frequency of this omission on the 5000/10000-stop data.

## Reference and source map

The FILO2 dependency receipt (`../../benchmarks/dependencies/round3-filo2-build.json`)
records source commit `17b8f844b4779832d673b59d6ba28aedee1cba52` and the isolated
official binary. The comparison below comes from the checked-in source at that
recorded pin; no FILO2 implementation was copied into the Rust engine.

The Rust links in the original source map below point to the immutable seed63
source snapshot. Live cache links in the final section refer to the later
no-gain stamp implementation; its added lines do not change the historical
source anchors.

For a descriptor `(i,j)`, `prev`/`next` refer to the incumbent route order:

| Operator | Transaction nominated by `(i,j)` | Pinned source |
| --- | --- | --- |
| E11 | Exchange `i` with `prev(j)` | [OneOneExchange.hpp:27–38](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/OneOneExchange.hpp#L27-L38), execution at 98–102 |
| E20 | Move `[prev(i),i]` before `j` | [TwoZeroExchange.hpp:25–33](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/TwoZeroExchange.hpp#L25-L33), execution at 90–93 |
| RE20 | Move `[i,prev(i)]` after `j` | [RevTwoZeroExchange.hpp:25–33](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/RevTwoZeroExchange.hpp#L25-L33), execution at 92–95 |
| E21 | Exchange `[prev(i),i]` with `prev(j)` | [TwoOneExchange.hpp:25–38](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/TwoOneExchange.hpp#L25-L38), execution at 111–118 |
| RE21 | Exchange reversed `[i,prev(i)]` with `next(j)` | [RevTwoOneExchange.hpp:25–37](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/RevTwoOneExchange.hpp#L25-L37), execution at 117–124 |

Each introduces the edge `i–j`; the descriptor is not simply the pair of
customers removed. These operators declare asymmetric descriptor roles even
though the travel metric is symmetric. FILO2 initializes both `(i,j)` and
`(j,i)` in [AbstractOperator.hpp:264–313](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/AbstractOperator.hpp#L264-L313).

Our original occupied-neighbor calls in
route_descent.rs:1172 (`../../results/competition-round5/tour-search/route-anchors-ghent2-63/source/engines/tour-search/src/route_descent.rs#L1172`)
start blocks at the root/neighbor positions. Relocations try gaps immediately
before and after the neighbor. Reversing a selected string changes its order;
it does not change its original start to the root's predecessor. An E20 block
`[a,i]` inserted in gap `(b,j)` therefore needs an old sparse edge from `a` to
`b` or `j`, in either direction. The introduced edge `i–j` alone does not
nominate that transaction. The exact E21 start pair similarly needs `a–b`.
Other roots recover cases only when those different sparse edges exist.

The expanded route-pair phase (`../../results/competition-round5/tour-search/route-anchors-ghent2-63/source/engines/tour-search/src/route_descent.rs#L1270`)
already enumerates every customer pair for SWAP* on nominated route pairs.
Thus it covers cross-route E11's `(i,prev(j))` exchange with exact reinsertion;
it does not enumerate two-customer relocation/exchange blocks.

## Exact nearest1 witness

Use depot `0=(0,0)`, unit demands, capacity 5 and two supplied vehicles. All
customer y coordinates are zero. Nearest1 ties use increasing native ID:

| ID | Name | x | Nearest customer |
| ---: | --- | ---: | ---: |
| 1 | v | -11 | 5 |
| 2 | j | 12 | 3 |
| 3 | i | 11 | 2 |
| 4 | a | 10 | 3 |
| 5 | b | -11 | 1 |
| 6 | u | -10 | 1 |
| 7 | c | 13 | 2 |

Start with `A=[6,4,3,1]`, `B=[5,2,7]`, omitting the depot at both route ends.
Their rounded Euclidean costs are 64 and 48, total 112. The block `[4,3]` is
interior to A, and sparse edge `3–2` exists. No cross-route sparse edge touches
its original start 4.

| Descriptor | Resulting A / B | Total | Delta |
| --- | --- | ---: | ---: |
| E20(3,2) | `[6,1]` / `[5,4,3,2,7]` | 70 | -42 |
| RE20(3,2) | `[6,1]` / `[5,2,3,4,7]` | 74 | -38 |
| E21(3,2) | `[6,5,1]` / `[4,3,2,7]` | 48 | -64 |

For E20, the three removed boundary costs are `20+22+23=65`; the introduced
boundary costs are `1+21+1=23`, so the exact change is −42. Internal edge `4–3`
moves with the string and cancels. The old block call sites cannot nominate
these specific E20/E21 placements on this graph. Other transactions can still
improve the start; this is not a claim that the full old engine is trapped.

This graph is genuinely nearest1, **not nearest32 with seven jobs**. A natural
nearest32 example needs additional customers, or an omission count measured
on a real sparse graph. The witness establishes the indexing issue only.

## Rust enumeration and admission

The new opt-in
improve_anchored_route_pairs (`../../results/competition-round5/tour-search/route-anchors-ghent2-63/source/engines/tour-search/src/route_descent.rs#L1606`)
uses cached route-pair search with the original repair selector. For a sparse
edge joining source position `s` and target position `t`,
anchors::visit (`../../results/competition-round5/tour-search/route-anchors-ghent2-63/source/engines/tour-search/src/route_descent/anchors.rs#L17`)
enumerates source length `lA=1..3`, target length `lB=0..3` and permitted
orientations. Let `f` mean the inserted source string begins at the edge
endpoint, and `r` mean that string is reversed:

```
source start = s                  if f != r
             = s + 1 - lA        otherwise
target start = t + 1              if f
             = t - lB            otherwise
```

Out-of-range strings are skipped. The first case puts the inserted first
customer beside the surviving target predecessor; the second puts the last
customer beside its surviving successor. The parent visits both source roles.
Both target-string orientations are included when its length exceeds one.
Length 1/1 remains delegated to SWAP*. Length 0 means a target gap, including
before its first or after its last customer. Existing real-empty-owner handling
is retained separately. The occupied-neighbor block rule is replaced in this
mode; a strict superset of the old nomination set is not claimed.

The shared evaluator checks `LA-dA+dB <= Q` and `LB-dB+dA <= Q`. Its exact delta
is the added boundary-edge sum minus the removed boundary-edge sum, with the
empty target block contributing one removed gap edge. Internal string costs
cancel under the symmetric metric. Legacy
blocks (`../../results/competition-round5/tour-search/route-anchors-ghent2-63/source/engines/tour-search/src/route_descent.rs#L1092`) still hoists capacity
and removed-boundary work once per length pair; the new path and oracle compose
the same block_removed/block_oriented (`../../results/competition-round5/tour-search/route-anchors-ghent2-63/source/engines/tour-search/src/route_descent.rs#L998`)
helpers. No dense distance matrix or approximate cost is introduced.

`anchor_block_trials` counts capacity-passed oriented evaluations, a subset of
`block_trials`. Private move provenance defaults false; anchored accepts count
only after the existing affected-row transaction (`../../results/competition-round5/tour-search/route-anchors-ghent2-63/source/engines/tour-search/src/route_descent.rs#L1233`)
passes coverage, capacity and cost replay. The visitor can stop before any
commit, and the complete protected incumbent survives expiry.

## Validation scope and limits

The seed63 test source (`../../results/competition-round5/tour-search/route-anchors-ghent2-63/source/engines/tour-search/src/route_descent/anchors.rs#L153`)
compares both source roles against exhaustive materialized-route edge sets for
lengths 1–4. Separate tests compare all block deltas with independent original
coordinate costs and loads, including zero arcs, empty target slots and source
emptying; check the 112→70/48 transactions; and preserve the expired floor.
Those tests were included in the completed seed63 QA: 92 regular Rust tests
(76 unit, 12 actual CLI and four integration), 14 bridge tests, strict
all-target Clippy and the locked offline release build passed. The
retained QA/result record (`../../engines/tour-search/verification/RESULTS.md#introduced-edge-block-nomination-seed63`)
links the logs. This does not validate an unexecuted later cache change.

The mode remains certified static, symmetric, nearest-integer Euclidean CVRP:
positive demands, identical capacity, supplied physical slots and bounded
integer coordinates. Native validation (`../../results/competition-round5/tour-search/route-anchors-ghent2-63/source/engines/tour-search/src/model.rs#L20`)
and the adapter certificate (`../../results/competition-round5/tour-search/route-anchors-ghent2-63/source/benchmarks/cvrp_contract.py#L6`) retain that
boundary. Directed roads, time windows, pickup/drop occupancy, gender/cargo
compatibility, fuel, traffic and weather are not implemented by this block
kernel. Any competitive quality claim still needs the registered matched
whole-process screen and its saved validation/postflight evidence.

## Completed screen and scheduling diagnosis

The seed63 six-outcome receipt (`../../results/competition-round5/tour-search/route-anchors-ghent2-63/summary.json`)
is complete: all six plans are valid and postflight passes. With identical
ordered Rust constructors, anchors cost 146018/261649 at 5k/10k, compared
with cached control 142933/259111 and fresh FILO2 133857/242942. The registered
decision is `stop_no_quality_win`. Anchors completed 10/0 basins versus
118/12 for cached. These timed trajectories do not isolate whether enumeration,
move selection or later basin history caused the quality difference.

There is a concrete source-level work difference. Assume both customers are
far enough from row boundaries for every length/orientation to exist, and
capacity admits every shape. For one occupied cross-route candidate edge:

| Block helper work | Introduced-edge mode | Cached start-anchored control |
| --- | ---: | ---: |
| Oriented relocations | 20 | 20 |
| Oriented exchanges, excluding 1/1 | 96 | 24 |
| Total oriented evaluations | 116 | 44 |
| `Problem::distance` calls in the block helpers | 888 | 224 |

For one introduced-edge source role, length 1 gives ten placements and lengths
2/3 give 24 each: 58. Visiting both source roles gives 116, comprising 20
relocations and 96 exchanges. The old exchange call has
`(1+2+2)^2-1=24` orientations, and its four relocation calls have
`4*(1+2+2)=20`.

The introduced-edge helper composes removal and insertion work for each
oriented placement: six distance calls per relocation and eight per exchange,
giving `20*6+96*8=888`. The control hoists removed boundaries once per length
pair: 68 removal calls plus 156 added-boundary calls, total 224. These are
conditional source counts, not measured runtime factors. Border clipping,
capacity rejection and interruption reduce work. SWAP*, tails, empty-owner
probes, clocks, map operations and all other search work are excluded. The
larger neighborhood also contains distinct placements, so its extra work
cannot all be described as duplication.

Some duplication is exact. Each anchor scan visits both source roles. If
both sparse directions `u→v` and `v→u` are visited while the affected routes
remain unchanged, the second call repeats the same set in a different order.
A relocation may also be nominated by either of its two introduced customer
edges; an exchange can have four. When all are customer edges and reciprocal
rows exist, the same transaction can therefore recur across up to four/eight
candidate-edge calls. Subsequent full queue sweeps can repeat unchanged edges
again. The existing physical-route-pair stamp only skips its SWAP* phase.

Pinned FILO2 uses a different work schedule. Its
[asymmetric descriptor initialization](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/AbstractOperator.hpp#L264-L330)
starts from the solution vertex cache, prepares root partials once, skips a
reciprocal descriptor already handled in that initialization, and computes
both directional deltas together. E20's
[Cache12 and paired delta](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/TwoZeroExchange.hpp#L102-L148)
reuse removal terms and the nominated edge's
[stored symmetric cost](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/movegen/MoveGenerators.hpp#L414-L416).
After edits, affected-vertex and role bits restrict descriptor updates
([AbstractOperator.hpp:500](https://github.com/acco93/filo2/blob/17b8f844b4779832d673b59d6ba28aedee1cba52/localsearch/AbstractOperator.hpp#L500-L572)).
This is source evidence of reuse, not a claim that FILO2 keeps an unlimited
persistent heap or that copying its schedule alone would close the quality gap.

## No-gain edge stamps

The separately registered follow-up adds
improve_cached_anchored_route_pairs (`../../engines/tour-search/src/route_descent.rs#L1701`).
The uncached anchor scan and its visitation/tie order are preserved. No move
proposal is cached and no RNG draw is added. Other modes leave the optional
stamp map absent and call the original scan directly.

For the unordered customer edge `e={u,v}`, put its smaller ID first and record
the current physical owners `o(u),o(v)` and their monotonically increasing
route versions `V(o(u)),V(o(v))`. The
stamp (`../../engines/tour-search/src/route_descent.rs#L191`) is valid only when
all four values match. A full anchor scan checks both source roles and all
capacity-admissible placements. Only if it finishes with no strict negative
block delta does the dispatcher (`../../engines/tour-search/src/route_descent.rs#L1184`)
store that no-gain fact. A private anchor-only best prevents an equal or
better proposal from another operator from hiding an improving anchor move.
An interrupted scan returns before inserting or refreshing a stamp.

The feasibility and cost of these placements depend only on the fixed problem
and the two endpoint routes. Thus an unchanged stamp permits skipping that
anchor scan, including a reciprocal nomination, without changing its output.
Every checked row replacement (`../../engines/tour-search/src/route_descent.rs#L470`)
increments the current physical route version. Regret recreation uses those
checked replacements, and basin restoration (`../../engines/tour-search/src/route_descent.rs#L691`)
also advances versions instead of restoring old numbers. Owner IDs are needed
in addition: a moved customer can arrive on another route with the same
numerical version. Old stamps then miss; no global clearing is required.

Let `E` be the unordered union of the immutable first 32 neighbor entries for
all `n` customers. Production cache keys are a subset of `E`, so
`entries ≤ |E| ≤ 32n`. There is one entry per edge, with refreshed versions
replacing its old value. Versions do not grow the key set. Each hit checks
two owner/version pairs and a map lookup; each miss runs the original
enumeration until completion or its deadline, plus bounded cache bookkeeping.
It does not remove distinct-edge
nomination duplicates, reduce the 116-placement maximum of an uncached scan,
or guarantee more search progress under the whole-process deadline.

`edge_cache_hits` and `edge_cache_misses` count actual lookups; hits add no
block-trial credit. `edge_cache_invalidations` counts misses observing an
older same-edge stamp, including repeated misses while a new strict gain
prevents refreshing it. `edge_cache_peak_entries` records actual storage.
The mode flag is `edge_cache_search`; no cache counters are credited to
disabled modes.

Four source regressions (`../../engines/tour-search/src/route_descent.rs#L2606`)
compare deterministic complete probes, commits, rollback and repair RNG
between cached/uncached modes; check reciprocal hits without trial credit,
physical-owner collisions and either-row invalidation; retain the known
112→48 strict gain when an outer proposal masks replacement; and reject
stamp insertion/refresh after interruption while preserving the expired
input floor. They do not establish a throughput or quality improvement.
Root QA passes 96 regular Rust tests (`../../engines/tour-search/verification/rust-test-edgecache-v5.log`),
14 bridge tests (`../../engines/tour-search/verification/python-test-edgecache-v5.log`),
strict Clippy (`../../engines/tour-search/verification/clippy-edgecache-v5.log`)
and the release build (`../../engines/tour-search/verification/build-edgecache-v5.log`).
The completed seed64 screen (`../../results/competition-round5/tour-search/route-edgecache-ghent2-64/summary.json`)
retains six valid outcomes with matching ordered constructors and passing
identities, under30s/one CPU/8GiB per arm:

| Stops | No-gain stamp policy | Uncached anchor control | Fresh FILO2 |
| ---: | ---: | ---: | ---: |
| 5000 | 142949 | 146125 | 134084 |
| 10000 | 258764 | 261434 | 242710 |

The new policy improves its control by3176/2670 but loses both FILO2 pairs.
It records39,120,363/41,014,016 hits, peaks at55,518/83,979 edges and completes
121/40 basins versus0/0. Anchor evaluations are50,467,888/22,460,789 versus
108,316,984/131,703,538. These are measured complete-policy trajectories;
they do not isolate a per-operator speed factor or causal share of final
cost. The decision remains `stop_no_quality_win`. The seed63 receipt and its
archived source remain unchanged. Neither screen tests the richer cache
invalidation needed for traffic, weather, passenger policy or live-state
changes; this stamp is admitted only by the fixed static CVRP profile.
