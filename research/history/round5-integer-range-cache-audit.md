# Exact integer labels and disjoint sparse route caches: source audit

Status: source-only mathematical audit on 2026-10-17. This is a separate,
unimplemented hypothesis. No helper, generator, compiler, formatter, test,
profiler, solver or network research was run for this audit. No engine, frozen
reference, accepted-cache source, protocol or benchmark result was changed.

The conditional mathematics is viable: on a conservatively guarded domain of
the **actual constructed** finite integer label/arc fields, `Label::then` can be
reassociated without changing any floating word. A disjoint sparse table can
therefore replace each route's quadratic range-label storage with
O(m log m) storage/build work and one extra `then` per nonsingleton range query.
This is not evidence of a speed or route-quality improvement. The additional
query work occurs on rejected proposals as well as accepted moves, and may
outweigh the saved cache construction. The accepted-cache candidate and its
pending native quality campaign remain unchanged.

## Inspected source and existing evidence

The immutable parent is
`results/competition-round5/stall-nomination/candidates/post-instrumentation/fc716d4fddc3165349463bab69c1a1374955c4166e93cb91aafc15a766280153/source/engines/routeforge-v3/src/stall_nomination_memetic.rs`.
Its `Label`/`then` starts at lines148/181, `Data::new` at236,
`Data::finish` at329, and `CachedRoute::new` at377. The same relevant algebra
and original constructor are in
`engines/routeforge-v3/src/accepted_cache_memetic.rs` at148,181,236,329 and377.
The accepted-only delta is `accepted_cache_route` at523 and its two staged
installations in `attempt` at635. The frozen native candidate identity is
`5c52ec3d0e43a5a967786578dff5a7b2526fad4ad82a8e1c5d19a4447295c7a3`.

Other anchors:

- `accepted_cache_memetic.rs:400`: half-open forward/reverse `label(a,b,reverse)`
  lookup, with the exact `EMPTY` identity for a==b.
- `accepted_cache_memetic.rs:484`: `score_fragments` folds fragment labels in
  order; `fragment_bound` at493 separately fetches them before exact scoring.
- `accepted_cache_memetic.rs:590`: `attempt` executes the lower bound first and
  the exact fragment score only if that bound survives.
- `accepted_cache_memetic.rs:1441`,1606,2010: construction/insertion also asks
  for route prefix and suffix labels repeatedly.
- `travel.rs:126`: `Network::base` reads matrix fields or derives a rounded or
  unrounded Euclidean distance and **distance / speed_mps**. Integer JSON
  coordinates or rounded integer distance do not imply integer travel time.
- `model.rs:351`: `Job::initial` reads each initial-load dimension or supplies
  +0. `Data::new` stores four load dimensions, not merely the first resource.
- `accepted_cache_memetic.rs:2037`: support additionally requires the existing
  penalized/split backend contract and at most four resources. This audit does
  not broaden that contract to rich warm-fleet, pickup or multiple-window data.
- `accepted_cache_memetic.rs:5521`: the existing independent reversal trap uses
  positive loads1,1,2^53 and distinguishes the two floating associations.

The retained `results/competition-round5/accepted-cache/CPU-DECISION.md` records
the completed eight-cohort fixed-work campaign: median search CPU ratio
0.8006738875762555 and whole-child CPU ratio0.7988319273199221 against its frozen
fc parent, with all three size-bin gates passing. That result belongs to exact
accepted-prefix reuse, **not** to sparse tables. Its diagnostic cohort is68
units with structural total job counts2..256 and fixed36 offspring under a
nonbinding diagnostic clock. It is neither a measurement of this hypothesis
nor a large-route memory bound. It is the stronger existing computational
baseline a future isolated hypothesis must respect. Native quality is a
separate campaign; no pending outcome is inferred here.

## Real-valued algebra and endpoints

Write a nonempty label as (D,W,E,L), with E<=L, plus distance, load, first and
last. Put q=D-W, and let C_E,L (`../t`)=min(max(t,E),L). Its two clock functions are

    H(t) = q + C_E,L (`../t`)
    Z(t) = W + max(t-L,0).

H is the departure clock after waiting/late-clock correction; Z is the total
time warp given an entering clock t. A node with service s and window[e,l]
has q=s,W=0,E=e,L=l, exactly its clamp-then-service operation.

For left A and right B, let c be the directed travel time from A.last to
B.first and delta=qA+c. The concatenated functions are

    H_AB(t) = H_B(H_A(t)+c)
    Z_AB(t) = Z_A(t) + Z_B(H_A(t)+c).

Set x=EB-delta, y=LB-delta,
wait=max(x-LA,0), warp=max(EA-y,0). Because x<=y and EA<=LA,

    E_AB = C_EA,LA (`../x`) = max(EA,x)-wait
    L_AB = C_EA,LA (`../y`) = min(LA,y)+warp
    q_AB = qA+qB+c+wait-warp
    W_AB = WA+WB+warp
    D_AB = DA+DB+c+wait.

These are the actual `then` equations over exact reals. The clamp-composition
identity yields H_AB; the elementary identity

    (t-LA)+ + (C_EA,LA (`../t`)-y)+
      = (EA-y)+ + (t-C_EA,LA (`../y`))+

yields Z_AB, where u+=max(u,0). Thus generated labels stay E<=L.

The pair (H,Z) uniquely determines finite E,L,q,W, including E==L: the kink and
baseline of Z determine L and W; the high limit of H determines q; the low
limit then determines E. Hence two parenthesizations of the same ordered node
sequence have exactly the same real temporal fields, since function
composition and accumulated warp are associative. D=q+W then agrees as well.
Distance and each of four loads are ordinary ordered sums over the same
nodes/arcs, so they also agree over reals.

This does not assume symmetric travel or commutativity. Every grouping joins
the last physical node of its left subsequence to the first physical node of
its right subsequence. It therefore inserts the same directed connector once.
`first` and `last` are the original sequence endpoints in every grouping.

`EMPTY` is a separate exact two-sided identity because `then` returns before
reading an arc whenever either first==NONE. Its late=+infinity is not a real
finite interval and is **not** passed through the clamp proof. Empty queries
must return the literal original `Label::EMPTY`; singleton queries must return
the original node label unchanged.

## Why an unguarded rewrite is incorrect

Real associativity is insufficient for binary64. With zero connector distance
and time, valid broad windows and loads[1,1,2^53], the original forward fold can
produce load2^53+2 while the opposite association produces2^53. This is already
exhibited by the parent-derived test at5521. Every atom is an integer; merely
testing `fract()==0` without a magnitude/growth bound fails.

Fractional inputs also fail: the load sequence[1,2^-53,2^-53] has
((1+2^-53)+2^-53)==1 in round-to-nearest/ties-to-even, while
1+(2^-53+2^-53)==1+2^-52. Checking integer distances alone cannot protect loads,
service or time-window arithmetic. Missing arcs can become(+infinity,+infinity)
in `Data::new`; subsequent infinity subtraction can create NaN. Those cases
cannot enter this proof. Signed zero must be considered as a floating word,
not silently normalized away.

## A sufficient conservative exact-bit guard

The following is sufficient, rather than maximally permissive. It can be
checked once against an immutable `Data` snapshot, with a route-length check
at each cache construction. It changes neither units nor input values.

1. Retain every original backend support/validation requirement. Require
   consistent `nodes`, `arcs`, `width`, start/end indices and exactly four
   stored load dimensions; inspect all four, including unused +0 dimensions.
2. Inspect the **stored** node/start/end fields and every stored arc pair after
   `Network::base` and `Data::new` have computed them. Each nonempty node must
   have integer service>=0, finite integer window0<=early<=late, zero warp and
   zero internal distance. Each stored load must be a nonnegative integer.
   Each arc's distance and travel time must be finite nonnegative integers.
   Zero in any of these atom fields must have the +0 bit pattern. A negative
   sign bit, including -0, rejects this guarded backend; values are not changed.
   `is_finite`, numerical integrality and a checked bounded integer conversion
   are all necessary; an unchecked float-to-integer cast is not the guard.
3. Let B=max(1, all those nonnegative integer atom magnitudes). Let K=N+2,
   computed with checked integer arithmetic, where N is this Data's job count.
   Require each constructed cache's route length<=K. Require the checked
   integer product8*K*B<=2^53-1. Overflow or failed comparison selects the
   unchanged dense fallback. The bound must be evaluated with sufficiently
   wide checked integer arithmetic, not a rounded f64 multiplication.
4. The immutable Data identity must remain the same for all stored blocks and
   queries. Do not reuse a table across traffic/matrix/window/job changes or
   retain its eligibility flag after changing any checked atom. Query indices
   must obey0<=a<=b<=route length, as the old cache requires.
5. Ordinary binary64 operations and the original `then` body remain in use,
   with the target's round-to-nearest/ties-to-even and no fast-math or changed
   reassociation flags. Source reasoning alone does not verify the runtime
   floating environment or compiled artifact. A later implementation must
   bind its actual build/target before claiming this exact-bit result.

There is no requirement that objective multipliers, capacities, normalized
penalties or adaptive penalty weights be integers. They are applied **after**
the queried label and must keep the original operations and operand order.
An identical cached label therefore feeds the identical original
`Data::finish`, `Score::penalized` and bound code, including when those later
operations are fractional. This does not permit rewriting them or changing
their summation order. The start/end atom checks above are deliberately
conservative; original `finish` concatenation need not be reassociated.

Why the growth bound is sufficient:

- For every nonempty k-node subsequence, its H is a composition ending with
  the last node's clamp-then-service map. All windows lie in[0,B], so
  0<=H(t)<=2B for every finite t. Its first-window domain stays inside[0,B],
  by the clamp equations. Consequently -B<=q<=2B.
- For a concatenation, delta=qA+travel lies in[-B,3B], wait<=2B and the new
  local warp<=4B. Induction from singleton D<=B,W=0 gives
  0<=D<=(4k-3)B and0<=W<=4(k-1)B under **any** parenthesization.
- The existing left-associated intermediate expressions in `then` also fit:
  `D-W`, `+travel`, both subtractions in wait/warp, both endpoint expressions,
  partial sums in D and W, and distance/load sums have absolute value<=8KB.
  Distance is at most(k-1)B and each load at most kB. The spare factor is
  intentional; tighter bounds are unnecessary for this sufficient guard.
- All atom fields are exact integers. Addition/subtraction produces another
  exact integer within the binary64 consecutive-integer range at every
  primitive operation; min/max chooses an existing exact value. Induction
  therefore equates each floating operation with the real operation. In the
  stipulated rounding mode, cancellation gives +0. No multiplication,
  underflow, infinity or NaN enters these nonempty-label expressions.
- Associativity over reals now implies equal binary64 values and equal zero
  signs, hence all equal floating words, not merely equal final route costs.
  The original first/last and all four loads also agree. Empty identity fields
  remain exact literal copies, including their +infinity sentinel.

This guard is a viable proof domain, not an observed eligibility rate. It may
reject an entire real instance because one unused arc is fractional, missing
or has -0. That is acceptable for an initial conservative fallback. Do not
round, rescale, clamp, remove unsupported constraints or replace a missing arc
to force eligibility. Large integer atoms and fractional/signed-zero test
cases must continue through the unchanged dense cache path.

## Disjoint sparse-table formulation

Let a route's physical node sequence be A[0..m), and write X then Y in that
physical order. The operation is associative on the guarded domain but need
not be commutative or idempotent. An ordinary overlapping RMQ sparse-table
query is incorrect: combining[A0,A1] and[A1,A2] repeats A1, its load and its
incident travel. No inverse-prefix subtraction exists for the clamp/warp
fields either.

For every level k>=0, partition positions into aligned blocks of length
2^(k+1), each with midpoint h=block_start+2^k. Precompute, in physical order:

    S[i] = A[i] then ... then A[h-1],      i in the block's left half
    P[i] = A[h] then ... then A[i],        i in the block's right half.

Build S backwards by `A[i].then(S[i+1])`, seeded with A[h-1]. Build P forwards
by `P[i-1].then(A[i])`, seeded with A[h]. Clip the final block to m; a missing
half needs no table entries. No synthetic node or arc is inserted at a block
boundary. Each then call uses the actual directed endpoint connector.

For a half-open query[a,b):

- If a==b, return exact EMPTY, with no arc lookup or floating combine.
- If b==a+1, return the exact original A[a], with no floating combine.
- Otherwise set l=a,r=b-1 and k=msb(l xor r). At the highest differing bit,
  l is in the left half and r in the right half of the same aligned block.
  Return `S_k[l].then(P_k[r])`.

The two stored subsequences are exactly[l,h) and[h,r+1): they are disjoint,
cover the query once, and preserve physical order. The result needs **one**
additional original `then`, not O(log m) combines. Correctness is independent
of whether query length is a power of two; singleton and empty queries avoid
the undefined msb(0) case. Correct handling of clipped final blocks and index
arithmetic is an implementation obligation, not established by this note.

Build a separate table for the physically reversed route
B[i]=A[m-1-i]. The original reverse query[a,b) is B[m-b,m-a). Its physical
order is A[b-1],...,A[a], so the directed arc orientations are correct.
The old reverse cache used `node.then(r)` and is right-associated in that
order; a table query can use another association **only because the exact-bit
guard proves equivalence**. Copying an opposite-direction floating aggregate
outside that domain remains invalid. Reversal does not swap distance/time
fields or assume edge symmetry.

## Cost tradeoff and relevant scale

For one m-job route, the original full constructor allocates and initializes
two(m+1)^2 Label cells, including EMPTY/unused cells. Its two interval loops
make m(m+1) then calls, of which m(m-1) are nonempty/nonidentity combines. The
accepted5c52 constructor reduces some calls by copying contained forward
prefixes, but retains square allocation/initialization and quadratic worst
case copy/reconstruction work. Its existing measured saving must not be
ignored in favor of comparison only with a weaker full-rebuild parent.

Two directional disjoint tables use O(m log m) cells and build combines, with
at most O(m) entries per level per direction. A full new route, accepted move,
state clone, constructor or crossover would pay that new storage/build cost
under an eventual implementation. Do not allocate the old quadratic vectors
alongside the tables in native code and claim the asymptotic memory saving.
Jobs, stamp, score, slot identity and accepted installation semantics must
stay unchanged; no persistent table/tree framework is needed for this idea.

The old `label` query is a scalar cell lookup; a guarded nonsingleton query
adds an entire `then` evaluation, including a directed arc lookup, four load
additions, time-window arithmetic and two table reads. In `attempt`, let G
count the queried fragments of length>=2 across both proposed routes:

- A bound-rejected proposal adds up to G new combines, since `fragment_bound`
  already requests the labels before it can reject the move.
- A proposal reaching `score_fragments` adds up to2G, because those range
  queries are repeated there. The existing concatenation and finish combines
  remain; they are not replaced or credited as savings.
- Repeated construction/insertion prefix/suffix queries also add up to two
  combines per evaluated gap. Empty/singleton fragments add none.

Those bounds describe a direct replacement. There is no unimplemented
distance-only prefix optimization, memoization, changed bound or fused score
assumed in this audit. In particular, an O(1) query can still be slower than
the old O(1) cell lookup. Rejected proposals are numerous in this source, while
cache rebuilding occurs on acceptance; asymptotic savings do not settle that
ratio. Table allocation, clones, staging peaks and cache locality also need
actual measurement. No speed claim follows from cell counts.

Fleet-level cache work is a sum over **route lengths**:
sum_v m_v^2 versus sum_v m_v log m_v, with sum_v m_v=N. A10k-stop fleet with
thousands of short routes is different from one long10k-stop route. The
existing2..256 bins classify total structural jobs per wave, not maximum
route length. This audit did not measure their route-length distribution or
the range-query/rebuild ratio. The guard uses the conservative global K for
proof, but that does not make all cache builds size K.

This hypothesis also leaves `Data::new`'s width^2 arc matrix and all-job
neighbor construction in place. It does not remove the dynamic backend's
overall quadratic data storage, solve the separate static5k/10k backend, or
prove scalability to10k vehicles. Replanning after a changed immutable Data
snapshot requires new guarded tables; cross-world reuse is forbidden.

## Required exact checks before any future allocation of performance work

No items in this section have been executed for this hypothesis.

1. Independently check the real equations against an exact integer/rational
   node replay, then exhaustively test small sequences, all binary
   parenthesizations, both directed orientations and connector edges. Include
   early/late equality, disjoint/overlapping windows, large waiting, large
   private warp and all four independent load dimensions. The oracle must not
   simply reuse `then` as its own mathematical proof.
2. Test every guard acceptance/rejection rule against actual constructed
   fields: integral JSON with fractional derived travel; unrounded Euclidean
   arcs; fractional service/window/load; one fractional dimension among four;
   missing/infinite arc; NaN in direct unit fixtures; negative and signed-zero
   atoms; checked bound just below/at/above eligibility; checked products and
   index overflow. Retain the1,1,2^53 and fractional association traps and
   assert dense fallback rather than relaxed numeric equality.
3. For guarded fixtures, compare every logical forward/reverse[a,b) answer's
   complete `to_bits` fields with an independent original full constructor,
   including empty and singleton queries. Exhaust all intervals, odd lengths,
   clipped blocks and sizes around every power of two. Use directed arcs,
   duplicate locations, depot endpoints and exact-zero cases. Include ranges
   crossing each midpoint and physical reversal at least three nodes long.
4. Storage intentionally differs. A test-only observer must retain each
   implementation's **actual raw storage separately** and independently
   materialize every logical forward/reverse range answer for equivalence.
   Do not claim raw dense-array identity, fabricate legacy arrays as native
   storage, or omit range proof. EMPTY/unused old cells can be checked against
   their defined old constructor semantics without pretending a sparse table
   allocated them. Actual table entries should also be checked against their
   declared ordered subsequences.
5. Check all original operator descriptors, accepted cross-route staging,
   same-route changes, owner/position maps, stamps, empty-route activation,
   shrinking/growing/reversed routes, constructors and cloned states. Compare
   fixed-work decisions, every logical label, physical routes/load/score,
   RNG, all original raw Stats fields and canonical publication with the
   unchanged parent. Fallback must retain original floating words even on
   fractional and signed-zero data. No matching observer may hide a decision,
   bypass a deadline, alter native code or create a fake native cache layout.
6. A future root-reviewed measurement would require its own frozen source,
   build and workload declaration after correctness. Compare against both
   original fc and the eligible accepted-cache implementation as appropriate
   to isolate value, with identical work, raw outputs, CPU/time limits and
   all failures retained. Include short-route as well as long-route cases;
   state actual route lengths, guard/fallback rates, memory and whole-process
   costs. Diagnostic clocks do not establish native trajectory equivalence.
   No benchmark, tuning budget, timing gate or implementation is authorized
   by this source report. Pending accepted-cache results remain untouched.

Recommendation: retain this as a mathematically plausible guarded storage
hypothesis. It is not a replacement for the current candidate or evidence of
winning against HGS/FILO2. The decisive unresolved issue is query-heavy native
cost versus accepted-rebuild savings; only a separately authorized isolated
implementation and complete equal-budget experiment could resolve it.
