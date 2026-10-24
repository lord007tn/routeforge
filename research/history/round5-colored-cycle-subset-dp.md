# Potential bounded graph DP: checked-arithmetic proof

2026-10-17. Hand derivation and independent source review only. No DP code,
test, timer or native integration has run. The current weight producer keeps
the unchanged tested DFS. This is a possible later component optimization,
not a change to the active quality candidate.

The current graph has one root and up to four other route colors, with at most
three vertices per other color. A path may use each color once. Its future
eligible edges depend only on the visited nonroot-color mask and last vertex.
This permits an ordinary subset dynamic program; it is not a new routing
neighborhood or a new general mathematical result.

## State and overflow

For each reachable `(mask,last)`, retain the minimum prefix cost, the
lexicographically smallest rooted job-ID sequence attaining that minimum,
and the maximum prefix cost. Reachability must be explicit because both i128
endpoints are legitimate costs. Initialize `(0,root)` with both costs zero.
Process masks by increasing population count.

For each present eligible edge c, perform checked addition on BOTH extrema.
Refuse the entire call if either addition overflows. Otherwise propagate the
new extrema. Check both extrema against every present closure edge as well,
and continue processing all reachable states after finding an earlier winner.
Absent edges do not request an addition.

For a fixed c, the prefixes whose addition fits in i128 form an interval.
Every reachable prefix is in that interval exactly when its attained minimum
and maximum are in it. Thus these two checks detect every explored overflow
of the original DFS, including a losing or subsequently cancelling path.
Merging histories is sound because the mask/last pair gives identical future
eligibility and edge values. This preserves the generic overflow refusal;
retaining only a minimum would not.

For example, use five distinct colors and only these edges:

```text
r->a=0       r->b=0       a->r=-1
a->b=1       b->a=0
a->c=0       b->c=0
c->d=i128::MAX           d->r=-i128::MAX
```

After visiting `{a,b,c}`, the prefixes ending at c have extrema0 and1. The
minimum can extend to d; the maximum overflows, so the whole call must refuse.
The final return would cancel that large atom in mathematical integers, but
the original checked-prefix contract still refuses. The earlier valid r,a,r
negative cycle must not conceal this refusal.

## Winner and observable work

For one state, appending an identical continuation preserves prefix-cost order.
Among equal minimum prefixes it preserves lexicographic job-ID order. State
length is `popcount(mask)+1`. Comparing completed candidates by
`(closed cost,length,rooted job IDs)` therefore preserves the current winner.
Input indices are not a substitute for job IDs. Maximum paths need no stored
tie-breaking sequence.

For the complete maximum domain:

| Quantity | Bound |
| --- | ---: |
| Reachable states, including root |97|
| Eligible extension attempts |444|
| Closure checks |96|
| One-fetch-per-edge matrix reads |540|
| Fixed table cells |208 =16×13|

The nonroot states total `sum C(4,k)*3k=96`. Extension attempts total
`12+9*sum[k=1..3] C(4,k)*k*(4-k)=444`. Missing edges can only reduce reachable
states and these counts. Each present edge fetch needs up to two checked
additions. Validation, table iteration, tie comparisons and materialization
are outside these counters.

Current `Outcome.work` describes DFS operations, including2713 prefix states
and5424 matrix reads. A DP would intentionally change that observable work
contract and needs separately named/versioned counters. Only validation,
refusal and chosen-cycle equivalence could be claimed; complete Outcome
equality would be false. Prove this with the existing independent finite
oracle, direct DFS/DP result comparisons, overflow/cancellation cases and
permutation/tie tests before considering a replacement.

These are component operation counts. The producer's native arc requests,
selection, feasibility and canonical transaction costs remain separate. No
wall/CPU speed gain or engine quality benefit follows without measurement.
