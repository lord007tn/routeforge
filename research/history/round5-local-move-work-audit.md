# Local-move work: defer 2-opt* route materialization

Source-only audit, 2026-10-17. One concrete redundant-work candidate exists in
release4409: improving-by-boundary-delta 2-opt* proposals copy both complete
candidate routes before checking their capacities. A narrow optimization can
scan the same ordered route segments first and allocate the candidate vectors
only after the unchanged capacity test succeeds. This preserves the existing
search policy and binary64 load-addition order; it does not make feasibility
constant time.

No helper, import, parser, profiler, compiler, test, optimizer or Git command
was run for this audit. Only this report is authored. Live education-occurrence
and guarded-cache work, source, gates, controls and results remain untouched.
There is no measured frequency, allocation count, speedup or causal explanation
of a competitor gap here.

## Source identity and comparison boundary

The inspected source is
`baselines/baseline-release-4409/source/src/localized_cvrp.rs`, SHA256
`31ec7cb6f2c2db808ccb0ed03525d8cce87ed3346065bca6e8622e002dfd3fec`.
File-only hashing refreshed this identity during the audit.

The local FILO2 study pin is
`17b8f844b4779832d673b59d6ba28aedee1cba52`, recorded in
`research/SOURCES_ROUND5.json:138-152`. That registry explicitly preserves a
historical tracked-status observation; this audit makes no fresh Git-cleanliness
or comparator-binary identity claim. Its GPL-3.0 source is inspected as a
reference. No implementation is copied, translated, linked or proposed for
reuse in the engine.

Refreshed file-only SHA256 identities:

| FILO2 source under `third_party/FILO2/` | SHA256 |
|---|---|
| `localsearch/TailsExchange.hpp` | `86b31d3ae8743cf62c17faba0225c4af509e06d866b1c39fc3e10a448a40c339` |
| `localsearch/SplitExchange.hpp` | `adbddfdb8fe1022f178a41b455d7c6364f7f3fd779511ce92f0744729fc60d2d` |
| `localsearch/AbstractOperator.hpp` | `421bad6295e0db0b8cbae94cd09dcaab7755e4fa3a05a3e5762658a33ba45d40` |
| `solution/Solution.hpp` | `19b5cc415c0cedfba43780672ca6e49c2bae0498ba5e9b7326ba6298b37aafee` |

## The one selected gap

In release4409, `improve_vertex:760-935` already performs constant-size edge
delta tests for ordinary relocation, balanced exchange and bounded block
families. `blocks:562-635` checks small-block loads and boundary delta before
materializing its at-most-three-job blocks. It is not an unconditional
whole-route-copy target.

The distinct 2-opt* branch is sampled by the existing RNG draw at879. For each
existing `rev=false,true` alternative,887-895 computes the boundary/fixed-charge
delta and rejects a non-improvement first. After that gate:

* 898-907 constructs both full proposed orders using `to_vec`, extension and,
  for the reversed alternative, another collected vector. The initial copy of
  the second route's prefix at899 is discarded by reassignment at902 when
  `rev=true`.
* 908-919 scans both constructed routes to recompute all four resource loads.
* Only920 tests capacity. An overload therefore discards route-sized allocations
  and copies that were used only to provide an iteration order for this sum.
* Activation, original snapshots, route replacement, refresh and move accounting
  occur only after that capacity test, at921-930.

For route lengths Lr and Ls, each such rejected alternative visits Lr+Ls jobs
for load checks and copies at least that many job IDs into candidate orders.
Vector growth may add more copying; this audit does not measure it. The
reversed alternative also makes the discarded prefix copy identified above.
The source does not establish how often this branch reaches overload rejection.

FILO2 separates feasibility from mutation. Its tails operator uses a fixed
number of cached boundary costs (`TailsExchange.hpp:18-31,85-123`) and checks
capacity through cumulative-load queries (`:34-48`). Its reversed split
operator similarly uses cumulative loads (`SplitExchange.hpp:18-44`) before
execution. These are O(1) capacity queries only after the relevant route cache
is current: `Solution.hpp:572-590` lazily rebuilds a dirty route, and928-946
performs the route-length rebuild. Accepted tails/split operations are still
route-length work (`:630-693`) and dirty both touched routes at656-657/692-693.

FILO2 also stores move deltas and reuses per-vertex partial data during neighbor
processing (`AbstractOperator.hpp:183-217`). It executes feasible candidates
then refreshes affected descriptors (`:83-112`); the update scope is driven by
affected vertices and endpoint update bits (`:525-544,777-791`). This is not
evidence that its complete local-search call is O(1), nor a reason to replace
our candidate order, random sampling or acceptance policy.

## Equivalent candidate and its limits

Let the current routes be R=A||B and S=C||E, where A ends at i and C ends at z.
The existing candidate sequences are exactly:

| Existing alternative | New first route | New second route |
|---|---|---|
| `rev=false` | A||E | C||B |
| `rev=true` | A||reverse(C) | reverse(B)||E |

The prospective change uses borrowed segment iterators in precisely these
orders. It computes the same `la` and `lb` left folds from positive zero, with
the same job order and per-dimension additions as908-919. It applies exactly
the existing920 comparison, including EPS, before constructing the vectors.
On success it materializes those same orders and continues through921-930
unchanged. Rejected alternatives allocate no candidate route vectors. No
additional edge query, random draw, neighbor, move, pass or expiry poll is added.

This candidate requires no persistent cache and therefore no new invalidation
scheme. Its feasibility scan remains O((Lr+Ls)D); its extra rejected-path storage
becomes O(D), rather than route-sized vectors. Accepted candidates still pay
for materialization, snapshot copies and `refresh:194-211`. Those accepted-path
costs are not claimed removed.

Do not silently substitute `total-prefix` or add/reassociate cached prefix and
suffix loads. The baseline supports fractional loads, including the existing
fractional fixture at1221-1223. Binary64 cancellation and regrouping can change
the920 decision near EPS. A constant-time load-cache proposal would require a
separate exact-integer certificate or a proof preserving the original floating
folds, together with invalidation for every route mutation and rollback. It is
not part of this candidate.

The candidate's load iteration needs no symmetry assumption, but the enclosing
reversal delta already does: baseline `supports:46-57` accepts only synthetic
Euclidean travel, and the boundary-only reversed delta at887-893 omits internal
arc-reversal costs. FILO2's inspected `instance/Instance.hpp:68-76` likewise uses
rounded Euclidean costs. Its operator `is_symmetric` flag distinguishes ordered
versus unordered move descriptors; it is not a certificate for arbitrary
directed road costs. No directed/rich-model extension is proposed.

Under a fixed work scope with nonbinding clocks, the intended equivalence is
the same evaluated alternatives, load words, decisions, RNG/Stats and physical
results. Under a binding wall clock, less work can change how far the original
loop runs; `local:938-959` polls only at every64th active index. Whole-run
trajectory or timing equivalence is therefore not claimed. Any future code
and correctness/CPU scope need their own root freeze and authorization. This
report authorizes no execution, implementation, promotion or quality campaign.

The exact control-flow promise is bounded. Keep the existing owner/neighbor
checks, earlier move families and `pick(8)` call in their current positions.
Visit `rev=false` before `rev=true`; evaluate the original fixed charge and
delta expression first; keep `delta >= -EPS` rejection unchanged. Then finish
both four-component sums in the same child-job orders before applying the
original capacity predicate. Do not short-circuit the summation on an early
overload or reassociate additions. An infeasible alternative advances to the
same next alternative/neighbor with no mutation. A feasible alternative creates
the same orders before the original activation, `remember`, assignment,
`refresh`, moves increment and first-improvement return. `Stats::candidates`
is already incremented at803 for this cross-route neighbor; no counter is
added to the proposed preflight.

No clock is read inside the proposed preflight. The original shuffle and
per64-index deadline checks at938-950 remain where they are, including the
shuffle before an already-expired first check. Snapshot and saved-marker
ownership remain with194-199 and the original commit/rollback at213-227.
The same statement applies when a global installation has already saved all
routes: the new private sum must not overwrite or create a snapshot. Allocation
failure behavior and binding-clock progress are outside the mathematical
equivalence claim; complete ordinary supported calls are its target.

## Prospective independent finite checks, not executed

The reference should materialize the two literal old candidate vectors first
and directly left-fold their job demands, as898-919 does. It must not use the
new segment iterator, a prefix cache or prefix subtraction. Compare every
component's `to_bits()` and the capacity decision, rather than only comparing
the eventual scalar objective. The finite cases should include:

1. Every cut position in two small nonempty routes, both existing reversal
   alternatives, and differing job orders. Include singleton routes; one empty
   suffix; both suffixes empty; and the reversed alternative that merges both
   routes and leaves the second empty. Verify the precise candidate sequences
   in the table, full coverage and unchanged within-segment directions.
2. Resource counts1,2,3,4 with unused dimensions padded exactly as the native
   Search does. Put the only overload in each represented dimension in turn,
   including a later dimension after earlier dimensions fit. Include all-zero
   demands, exactly full loads, and an empty resulting route.
3. Exact represented values below, at and above the original `capacity+EPS`
   boundary. Include fractional sequences such as0.1/0.2/0.3, mixed-scale
   nonnegative loads and different reversed addition orders that expose
   reassociation/cancellation. The old literal fold defines the expected word;
   a mathematically real-valued sum does not replace it. Exercise cases where
   one candidate overloads while its paired alternative fits.
4. Native fixtures where the earlier unchanged move families reject and the
   sampled 2-opt* branch is reached: non-improving boundary delta, negative
   delta with overload, and an accepted feasible alternative. Compare original
   first-winner order, route/owner/position/load/cost words, RNG and every Stats
   field. Include the both-tail-empty fixed-vehicle-charge case. Preserve the
   original sample draw even when capacity later rejects.
5. For accepted moves, test original commit and exact rollback, both with an
   ordinary first snapshot and with all-route saved markers from a pending
   global installation. No new persistent cache or invalidation state should
   exist. A rejected proposal must leave all physical fields unchanged.
6. An already-expired actual `local` call must still consume its initial shuffle
   draws, perform no move and return at the existing first deadline poll. For
   nonbinding finite calls, compare full route buffers, RNG and Stats. Confirm
   by source reversal that no deadline poll, outer acceptance/best rule or
   activation behavior changed. This is separate from any measured clock run.

An implementation would remain a separate equivalence optimization. It must
not combine geographic parent ordering, full-activation changes, a larger
neighborhood, a prefix-load cache or a different education policy. Root will
choose whether and when to freeze its first finite scope. These written checks
have not been authored as executable tests or run by this audit.
