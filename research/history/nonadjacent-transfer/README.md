# Non-adjacent two-for-one transfer

This isolated candidate starts from the **exact frozen Quiet15**
`src/cross_route_cvrp.rs`, SHA256
`1fbdface1ba9107905452e7a143965b5324df907d6ae09bcd88f2abd2dc0c560`,
under candidate binary415cbacb46595f10. Only this copied kernel is changed.
The current engine and every earlier source, binary and negative result remain
intact. It adds a bounded non-adjacent two-for-one SWAP* neighborhood; it does
not introduce another global Hungarian assignment or a new runtime setting.

Two separated customers u,v leave route A and one customer y leaves route B.
At least one surviving customer lies between u and v in A's current order.
Insert y at its best gap in A minus u,v. Insert u,v jointly at their best
positions in B minus y; they need not stay adjacent or retain their order.
All other customer order is preserved. Both routes remain nonempty, so their
used-fleet status and fixed vehicle charges are unchanged.

For every resource d, require

```
load_A[d] - q_u[d] - q_v[d] + q_y[d] <= Q[d]
load_B[d] - q_y[d] + q_u[d] + q_v[d] <= Q[d].
```

Cached-load screening is followed by fresh residual and final-row sums;
nonfinite, negative or over-capacity loads refuse the proposal. Bounds use the
unchanged model EPS, including its existing floating-point tolerance. This is
exact enumeration of the specified insertion choices under the guarded static
profile; arbitrary-f64 exact arithmetic is not claimed. It does not ignore or
implement rich passenger, pickup/drop or time-dependent constraints: the
original conservative Quiet support guard and final canonical scheduler stay
in place.

On saturated scalar routes, this allows `q_u+q_v=q_y`, such as1+1 for2 or1+2
for3. A cycle with only one outgoing/incoming job at each completely full route
instead forces equal demand around that cycle. Previous block matching removes
one *contiguous* token per route and reinserts that token whole; it cannot
remove separated u,v or insert them independently in a single transaction.
Ruin/recreate and other sequences may reach the same result through other
paths. This is a neighborhood distinction, not a novelty or superiority claim.

## Joint insertion in linear time

For an original residual gap g=(a,b), let
`I_u(g)=c(a,u)+c(u,b)-c(a,b)`, and similarly for v.
When the two customers enter different original gaps, the costs add. The two
smallest `(cost,gap ordinal)` values for each customer suffice to find the
minimum with different gap ordinals. If they enter the same original gap,
check both chains explicitly:

```
c(a,u)+c(u,v)+c(v,b)-c(a,b)
c(a,v)+c(v,u)+c(u,b)-c(a,b).
```

A single gap scan computes those values and both top-two lists. It then
checks at most four distinct-gap combinations. Adjacent gaps sharing a
residual endpoint are still distinct arcs and their costs are additive.
The empty residual has one depot-to-depot gap and uses the same-gap branch.
Tie order is first u-gap, then v-gap, then u-before-v. Materialization uses
original residual gap ordinals together; sequential insertion cannot shift
the second recorded index. Independent insertion of y takes another linear
scan, choosing the first minimum gap.

A triple costs O(length(A)+length(B)+resources), including fresh loads,
materialization and physical two-row cost calculation. Only a selected strict
improvement receives the final coverage, load, cost and version checks. No
quadratic gap-pair enumeration, global distance matrix, persistent new cache or
matching solve is used. Candidate nomination bounds do not bound route lengths.

## Fixed nomination and controller placement

No new RNG draw or knob is introduced. Within each call:

1. The existing iteration's seed j is the fixed outgoing u in A. Rank its
   non-adjacent partners by descending singleton deletion saving, then job ID;
   retain at most six.
2. Traverse the first48 existing nearest customers of j. Retain the first four
   distinct nonempty foreign owners in discovery order.
3. Within B, group by the **exact finite first-resource value**, normalizing
   signed zero. If there are at most three classes, take up to three jobs per
   class by descending deletion saving/job ID, visiting classes in ascending
   value order. If more than three classes exist, use the global top nine
   deletion-saving jobs instead. This is a deterministic bounded nomination
   rule, with no assumption that demands are integers or restricted to1/2/3.
   Every acceptance checks **all** resource dimensions.
4. Visit owners, partners and recipient nominees in those orders and commit
   the first fully checked strict physical improvement. At most216 nominated
   triples are attempted per call. Nomination is heuristic, not exhaustive.

The one new production call is only in the non-penalized specialization with
`settings.cycles`, at `iteration % 256 == 0`, immediately **after the existing
cycle call** and before the existing chain/CROSS, best-state and annealing
logic. Existing operators, construction, settings and timers keep their bodies.
The final intensification branch remains unchanged. Quiet's exact25 controls
and one-million iteration ceiling are retained by the separately owned screen.

The new call temporarily isolates its changed endpoint frontier. On success,
the existing ordinary local education processes that frontier, then earlier
active vertices are merged back under the old256 cap. Failure restores the
old active order/marks and does not consume RNG. The same parent transaction
journal contains the earlier reconstruction/cycle, transfer and education;
ordinary rollback restores the complete transaction. There is no extra commit
or independent best publication inside this operator.

All candidate work is pure until a full plan is checked. The apply path checks
both route versions, exact customer multiset, duplicate absence, fresh complete
resource loads and independently recomputed physical cost. It then remembers
both old routes before replacing either. Deadline checks precede nomination,
every attempted triple, every16 gaps, and final mutation. Expiry discards the
uncommitted proposal. Mutation/refresh is a short non-interruptible transaction;
this is cooperative cancellation, not an OS-level hard deadline. External
whole-process limits remain authoritative.

## Actual counters and tests

The six new unsigned counters are:

| Counter | Meaning |
| --- | --- |
| `nonadjacent_calls` | Actual operator entries. |
| `nonadjacent_attempts` | Nominated triples actually examined, including capacity refusal. |
| `nonadjacent_feasible_pairs` | Triples whose freshly recomputed two final loads pass every dimension, before gap search. |
| `nonadjacent_commits` | Fully checked transfers applied to the private working state. |
| `nonadjacent_moved_jobs` | Exactly three per transfer. |
| `nonadjacent_cancelled` | Calls observed to expire before applying a transfer; at most one per call. |

`attempts<=216*calls`, `commits<=feasible_pairs<=attempts`,
`moved_jobs=3*commits`, and `cancelled<=calls`. The ordinary candidate/move
counters also include this work. Counters count private transactions; later
annealing rollback can undo them, so they are not final objective gains.

Seven new regular tests are authored in the isolated kernel. An independent
oracle physically inserts customers at every gap/order and sums the original
Network arcs rather than using this operator's formulas. It checks288 small
pair-insertion cases and144 complete two-row placements, including fixed costs,
empty residuals, depot gaps, ties and distinct-gap optima. A real Euclidean
full-route fixture has old cost580 and new cost220; no contiguous two-for-one
token between its two fixed full orders is capacity feasible. It does **not**
claim other operators or a prior 2-opt reorder cannot solve that fixture.
Additional tests cover second-resource refusal, stale versions, complete
transaction rollback, expired apply/call/frontier restoration and the bounded
fractional-class nomination fallback. All inherited Quiet tests remain.

The source author has run no tests, compiler, benchmark or native program.
Root owns formatting, strict Clippy, test/build provenance and any timed
screen. The proposed seed82 cold comparison uses strict complete30s budgets
and fresh controls; this source checkpoint contains no timing, quality win,
integration, rich-scale or deployment claim.
