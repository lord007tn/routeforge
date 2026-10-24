# Ordinary-tier coverage and post-compound education

This source-only static CVRP experiment starts from the frozen Quiet15 kernel:

`results/competition-round5/large-search/candidates/415cbacb46595f1074987f509b0b62433303cf777515673c1eb440a30e8c874e/source/engines/routeforge-v3/src/cross_route_cvrp.rs`

Its starting SHA256 is
`1fbdface1ba9107905452e7a143965b5324df907d6ae09bcd88f2abd2dc0c560`.
The owned candidate is [cross_route_cvrp.rs](cross_route_cvrp.rs). It is a full
experimental replacement for that one frozen source file, to be built within
the original captured dependency closure. It is not wired into the current
engine or copied from the later eight-route/seam variants. The current core,
published localized solver, selector, settings and frozen reference stay intact.

## Fixed candidate policy

For each nominated cross-route endpoint pair, ordinary education retains the
existing relocate and singleton-exchange tests, then tries the short-block
families `(2,0), (2,1), (2,2), (3,1), (3,2), (3,3)`. The starting family is
`iteration % 6`; remaining families follow cyclically. Extent-incompatible
families are skipped. The first strict improving feasible family commits and
ends the customer scan, so an earlier improvement can prevent later families
from being tried at that endpoint pair. Ordinary local-pass and active-root
limits remain unchanged. This is not an exhaustive global VND.

The old `blocks` algebra already supports3/3. For distinct routes, write the
outgoing fragments as `A=(a1,a2,a3)` and `B=(b1,b2,b3)`, with outer endpoints
`p,A,q` and `u,B,v`. Internal fragment edges survive the exchange and also
survive reversal in the admitted symmetric domain. For chosen orientations,

```text
delta = c(p,first(B)) + c(last(B),q)
      + c(u,first(A)) + c(last(A),v)
      - c(p,a1) - c(a3,q) - c(u,b1) - c(b3,v)

L_r' = L_r - demand(A) + demand(B)
L_s' = L_s - demand(B) + demand(A).
```

The existing operator chooses the lower boundary cost of each fragment's two
orientations, checks every resource and retains its penalty/fixed-cost rules,
journal and route refresh. The exact supported CVRP profile and full canonical
final admission remain unchanged. This algebra is not a rich pickup/drop,
passenger-occupancy or directed-reversal certificate.

After a successful **scheduled** cycle, chain or long-CROSS call, the candidate
temporarily isolates the endpoints nominated by that compound's existing
`activate` calls. Ordinary education processes that fresh frontier, including
newly activated endpoints, under the existing256-root and local-pass limits.
Then earlier active roots are merged back under the same limit. A failed
compound restores the original active order and marks without an additional
RNG draw. The pre-existing final intensification phase already calls ordinary
education and is left unchanged. Pair-SWAP* and capacity-repair controller paths
also retain their previous closure behavior.

The closure runs before the existing best-state and annealing decisions. All
row changes from the compound and its education share the original transaction
journal, so ordinary rollback restores both. Successful traversal and closure
consume different work and RNG draws; no identical-seed-trajectory claim is
made. There are no new runtime knobs or proposal families beyond the specified
3/3 coverage.

## Deadline and work accounting

One deadline check precedes a six-family scan. At most six extent-fitting
constant-size block evaluations run before its next check; a successful block
still uses the existing route-length-dependent journal/materialization/refresh.
Added compound education checks the deadline before and after each processed
root, as well as the block-scan checks. Expired entry starts no compound or
partial block. This is bounded cooperative cancellation, not a hard OS deadline
or a proof that unchanged operators cannot overrun. All candidate work must be
charged to the same complete budget in any future comparison.

The twelve new `usize` statistics count actual work:

| Field | Meaning |
| --- | --- |
| `tier_block_20_attempts`, `tier_block_21_attempts`, `tier_block_22_attempts`, `tier_block_31_attempts`, `tier_block_32_attempts`, `tier_block_33_attempts` | Calls of each extent-fitting family, including capacity and nonimprovement rejection. |
| `tier_block_deadlines` | A block scan refused at its deadline check. |
| `tier_compound_successes` | Scheduled cycle/chain/CROSS calls that actually changed the state. |
| `tier_education_calls` | Nonempty fresh frontiers entering ordinary education before observed expiry. |
| `tier_education_vertex_visits` | Actual processed roots during that education, including repeated passes. |
| `tier_education_moves` | Increase of ordinary move count during the added education. |
| `tier_education_deadlines` | Successful compounds whose education could not enter or finish before its cooperative check. At most one per successful compound. |

`education_calls <= compound_successes`, `education_deadlines <= compound_successes`,
and `education_moves <= moves`. An entered education can expire before its
first root, so calls do not imply at least as many visits. An entered call can
also expire later, so calls plus deadlines need not be bounded by successes.
Positive attempts for all six families plus positive education calls and visits
are activation evidence; they do not certify neighborhood completeness or gain.

## Authored tests and remaining evidence

All inherited Quiet15 algebra tests remain. Five new tests are authored:

1. Direct3/3 exchange versus all four independently rebuilt fragment
   orientations, using original input arcs/demands, varying capacities, complete
   coverage and transaction rollback. A3/3-first scan must accept that family
   before any other family when the independent oracle finds an improvement.
2. All six extent-fitting families attempted on a zero-distance nonimproving
   fixture, for every starting family.
3. A real scheduled three-route cycle on a fixed line fixture: original
   cost1012, cycle-only cost634, subsequent ordinary education cost632. The
   complete compound-plus-closure transaction must roll back.
4. A real nonimproving cycle preserves earlier active order, membership and RNG.
5. Expired added scans/closure publish no partial work and report actual refusal.

These tests and the isolated build have not been executed by the source author.
Root performs formatting, tests, strict Clippy and release provenance checks.
No timing, quality improvement, FILO2 win or rich-scale result is established by
this checkpoint. The hypothesis is that fuller ordinary coverage and closing
compound-induced opportunities can improve search quality per complete budget;
their added work may instead reduce useful iterations. A fresh controlled
comparison against frozen Quiet15 and FILO2 must decide that tradeoff.
