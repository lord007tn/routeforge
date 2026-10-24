# Lazy exact route rows: source and ownership audit

Status: source-only audit on 2026-10-17. This is a standalone, unimplemented
hypothesis derived from immutable enabled fc716d4f, not a composition with the
qualified accepted-cache5c52 candidate. No helper, probe, compiler, formatter,
test, profiler, solver or network research was run. Only this new document was
written; engines, old references, protocols, the prior DST audit, benchmark
artifacts and the running native campaign remain untouched.

The idea is sound at the source/ownership level. Keep the original per-row
floating expression graph, build row0 for the stored route score, and memoize
each other complete forward/reverse row on its first query. This removes the
need for reassociation and an integer-domain restriction. A warm row query
does no additional `then` arithmetic, unlike the disjoint sparse-table idea.
It does add an initialization check and pointer indirection, and moves O(m-a)
uninterruptible work into the first query of row a. Worst-case work remains
quadratic. Performance, deadline behavior and native route quality are unknown.

## Actual parent contract and call sites

All source anchors in this section refer to:

`results/competition-round5/stall-nomination/candidates/post-instrumentation/fc716d4fddc3165349463bab69c1a1374955c4166e93cb91aafc15a766280153/source/engines/routeforge-v3/src/stall_nomination_memetic.rs`.

`Label::then` is at181, immutable `Data` at225 and its constructor at236.
`CachedRoute` is at369, its full constructor at377, and `label` at400.
`State`/`State::new` are at413/420. The original cache creates two square
arrays, then for each a runs:

    f = EMPTY; r = EMPTY
    for b = a..m:
        f = f.then(node[jobs[b]], data)
        r = node[jobs[b]].then(r, data)
        forward[a,b+1] = f
        reverse[a,b+1] = r

Its stored score is exactly `data.finish(forward[0,m])`, using the literal
EMPTY when m==0. The current `label(a,b,reverse)` is a half-open interval query;
each empty diagonal is EMPTY and unused square cells also remain EMPTY.

The inspected native code accesses range arrays only through `label`. Direct
array reads/writes outside the constructor/accessor occur in test-only
diagnostic serializers, hash observers and deliberate mutation adversaries.
The call-site responsibilities are:

| Source | Behavior relevant to deferred rows |
|---|---|
|484 `score_fragments`|Queries each descriptor in order, then performs the unchanged fragment fold and `finish`.|
|493 `fragment_bound`|Queries the same labels before deciding whether `attempt` needs full scoring; a rejected attempt can initialize rows.|
|535 `attempt`|Computes old score, bound and exact proposal before materialization. It materializes both job vectors, increments moves, rebuilds/installs left then right caches, updates positions and accepted Stats.|
|589 `moves`|Produces chain relocation, exchange, tail and reversal descriptors with many possible row starts; all pass through `attempt`.|
|716 `best_exchange`,745 `swap_star`|Enumerate full recipient gaps via bound/score, so a cold route may quickly acquire many rows even without acceptance.|
|880 `relocate_star`|Queries donor deletion and every recipient gap. A complete uncached pair forces every row of both routes under this policy; existing clock polls surround evaluations, not each range row.|
|1181 `split`|Builds its own ordered labels directly; leave this DP unchanged. Its final `State::new` uses the new cache representation only after reconstruction.|
|1216 `route_cross`,1273 `aligned_cross`,1429 `best_of_cross`|Create children from job vectors; aligned repair repeatedly asks for prefix/suffix labels and reconstructs the changed cache at1412.|
|1487 `ruin_regret`|Builds a fresh state, asks for prefix/suffix labels per gap and replaces a whole cache at1579.|
|1922 `construct`|Starts with empty routes; repeated insertion asks for prefix/suffix labels and replaces the cache at1966.|
|1792 `recombine`,2299 `reassign`,2711 `boundary_exchange`|Use scores/jobs and separate assignment/exchange structures; their returned job vectors go through `State::new`. No direct route-range-array read was found there.|
|1020 `capture`,1247 route-cross fallback,3151/3167 walk/repair|Clone complete states. Lazy clone behavior is part of the design, not an incidental implementation detail.|
|1586 `add`,1637 `select`,1668 `Archive::observe`|Read route jobs and cached scores/signatures. Archive columns store jobs/cost/stamp, not cache cells or Data references.|
|3004 `improve_seeded`|Owns one Data on its stack, then all best/population/walk/children/repair/archive states within that invocation. Public output is routes/Stats, not a State borrowing Data.|

Only deliberate test corruption mutates a cached route's job vector in place
(for example4438). Native route changes construct and assign a whole new
`CachedRoute`. That invariant must remain: changing jobs in place without
replacing every row invalidates memoization. Row filling must not update a
route stamp, owner, position, move count, score, RNG, penalty or existing Stats.

## Exact row construction, without numeric narrowing

For row a, allocate storage only for b=a+1,...,m, in both directions. Begin
with the exact original EMPTY f/r and execute the **unchanged original loop**
from physical node a through m-1. Store both cumulative labels after every
step. Query[a,b) then selects offset b-a-1 from that completed row.

Induction on physical b gives identical operands, original `then` operation
order, connector edges and resulting fields for every cell. Reverse r must
remain `node.then(r)`, not `r.then(node)` or a transformed forward aggregate.
There is no aggregate concatenation, inverse subtraction, row transfer from
another cache, arithmetic simplification or opposite-direction copy. Thus
fractional loads/travel/service/windows, signed zero, private warp and large
floating values do not require an extra integer/magnitude eligibility guard.
The existing original support and canonical validation contract stays intact.
Exact compiled-artifact `to_bits` checks are still required, including the
original infinity/NaN cases where these arise; this note did not execute them.

For m>0, construction builds **the complete row0 in both directions**, then
uses its forward final cell for the unchanged `data.finish`. For m==0 there
are no numerical rows and the score is `data.finish(EMPTY)`, exactly the old
default. Every valid empty query returns the original literal EMPTY without
initializing a row. Logical unused cells in the old lower triangle and final
row remain EMPTY; they are not allocated lazy rows. Any eventual access
adapter/observer must preserve those defined old grid values while enforcing
the same valid interval/index contract as the old native callers.

The row granularity is fixed by the original recurrence: initialize both full
directions of an entire requested row once. There is no benchmark-selected
route-length threshold, partial-row cutoff, row eviction or adaptive warm-up.
The row0 choice is required by the existing score contract, not an observed
performance choice. No new native configuration or algorithm counters are
needed to express this hypothesis.

## Safe Rust ownership that fits the source

A direct borrowed design is sufficient and avoids cloning/sharing the large
Data allocation. A conceptual type sketch, not implemented code, is:

    CachedRoute<'d,'p>:
        data: &'d Data<'p>
        jobs: Vec<usize>
        rows: Vec<OnceCell<Row>>
        score: Score
        stamp: usize
    Row:
        forward: Vec<Label>
        reverse: Vec<Label>
    State<'d,'p>:
        routes: Vec<CachedRoute<'d,'p>>
        owner/position/moves: unchanged owned values

Data continues borrowing the Problem through 'p. The stack-owned Data in
`improve_seeded` outlives every 'd State; no State or CachedRoute escapes the
invocation. `label(&self,...)` can use an interior `OnceCell::get_or_init`
whose initializer reads only `self.jobs` and `self.data`, produces owned Row
vectors and never recursively asks the same row for a label. Rows contain no
references into jobs, themselves, temporary vectors or another route cache.
This is ordinary immutable borrowing plus safe interior initialization, not
a self-referential struct. No unsafe code or Data clone is required.

Returning functions must explicitly tie their State lifetimes to their Data
borrow, for example `split`, `construct`, `route_cross`, `aligned_cross`,
`ruin_regret`, `recombine`, `reassign` and `boundary_exchange`. State-valued
arguments/results in `choose_child`, `best_of_cross`, `capture`, population
add/select and diagnostic observers must use compatible lifetimes as well.
`Column`, `Archive`, `AssignmentLabel` and `ExchangeTable` need no new cache
references merely because State gains lifetimes. Public Problem/routes/Stats
interfaces can stay unchanged. Actual compilation has not checked this
propagation; treating `&Data<'_>` as a magic lifetime-free reference in a
returned State would be an incomplete design.

Rust lifetimes guarantee reference validity, not that two different Data
values are the same world. Every cache must use its **stored** Data for row
initialization, and all states combined by existing functions must retain the
original same-Data invariant. Keep one root Data borrow per invocation and
test identity explicitly when adversarial fixtures mix worlds. A cache cannot
be retargeted just because two Data values have equal dimensions or lifetimes.

An alternative is one `Arc<Data<'p>>` allocation per world and an Arc clone in
each cache. It is also sound and avoids a second outer borrow lifetime, but
adds reference-count ownership traffic to route construction/state cloning
and propagates Arc handles through cache-producing paths. It does not remove
the Problem lifetime. Arc must wrap the **single already constructed** Data;
`Arc::new(data.clone())` per cache/offspring, a per-route Problem clone, leaked
`'static` data or raw pointers are unacceptable substitutes. The borrowed
design above is enough for this private sequential State graph; implementing
both alternatives or an ownership framework has no demonstrated need.

The inspected private State graph is sequential inside each invocation; it
does not spawn threads or share one State across them. `std::cell::OnceCell`
therefore fits that scope and permits `label(&self,...)` to return a copied
Label without a `RefCell` borrow guard. It makes the cache non-Sync. If an
actual compiled caller/trait contract requires shared concurrent State reads,
`OnceLock<Row>` is the corresponding safe choice, with its synchronization
cost included in measurements. Do not add a mutex, runtime concurrency mode
or unsafe Sync implementation. This audit has not compiled the trait graph.
Data itself does not retain the temporary `Network` built in `Data::new`.

The constructor can build a local row0 from local `&jobs`/`&data`, compute the
score and install that complete Row into its fresh cell before returning the
finished CachedRoute. It need not create a partially initialized self or
borrow one field through a self pointer. Empty routes skip that path.

## Clone behavior and nonperturbing observations

Clone must preserve the initialized-row pattern and deep-copy every completed
Row's two label vectors, while leaving uninitialized cells uninitialized.
Jobs, score and stamp are copied as before; the borrowed Data reference is
copied without cloning Data. This can use a verified `OnceCell<Row>:Clone`
contract or an explicit clone that inspects `cell.get()` and copies only an
existing value. It must not use `get_or_init` on the source as part of cloning,
reconstruct every row, or reset all rows to cold as an unannounced policy.
The row vectors must not share mutable initialization state between clones.
State cloning already deep-copies route caches in the parent, so sharing an
`Arc` to an entire lazy cache across population/best/repair states would be a
different hypothesis with cross-state warming and retention behavior.

Important clone paths include feasible-best `capture`, route-cross's exact
fallback, seed/walk initialization, late-accepted walk and private repair.
Archive observation reads only jobs/scores, and archive `Column` cloning
copies job vectors, not route caches. An accepted replacement installs fresh
row cells for the new physical jobs; none may refer to an old route vector.
Keep a borrowed Data alive until **all** such states/clones have dropped.

The old test observers directly enumerate `r.labels` and `r.reversed`:
`diagnostic_state` at3478 and `trace_state_digest` at4084. Their mutation
adversaries at4390 also edit those dense vectors. A lazy cache cannot honestly
retain that raw-layout identity. A replacement test observer must keep two
separate evidence layers:

- Raw implementation storage: old dense vectors as actually stored; new row
  count, each cell's initialized/uninitialized status and the actual stored
  forward/reverse words, lengths, jobs, score, stamp and same-world identity.
  Read lazy cells with `get()` only. Raw structures are not asserted equal.
- Logical equivalence: take an independent **deep clone** of each state, then
  materialize every valid forward/reverse interval and the old defined EMPTY
  grid cells on those clones for the exact-word comparison. Preserve endpoints,
  all five temporal/distance floats, all four loads and every relevant index.
  The old dense constructor is an independent oracle, not the lazy builder
  called twice. Preserve the native originals' initialized masks and raw
  stored words before and after observation to prove they were not warmed.

Do not fill the real lazy cache during tracing, fabricate native dense arrays,
ignore rows merely because they are currently cold, or compare only published
cost. A clone that shares its OnceCell containers would invalidate this
observer design even though every returned numerical value is correct.
Deliberate corruption tests need separate raw-row and logical-answer targets;
existing signed-zero and field-bit coverage must not disappear with the old
vectors. Logical EMPTY cells are identities, not invented allocated rows.

Full equivalence observation can itself cost quadratic work. It belongs in
the declared correctness profile and must not silently prewarm timed native
states. Timing entrypoints must disable those observers during search and
state their actual post-run verification/serialization boundaries, including
whole-child CPU. Any timed terminal binding must retain physical routes,
scores, RNG and the complete original Stats schema as well as the separate
lazy raw-state attestation established by the correctness run. No inherited
field exclusion or representation normalization may hide changed decisions.

## Deferred work, deadlines and transactions

A previously cold row query does2(m-a) original calls and allocation before
returning its one requested Label, even if b-a is one. This is intentional
complete-row memoization. A warm nonsingleton or singleton query performs the
cell-readiness check and indexed copy; no extra floating combine is added to
every rejection. Empty queries need no row. The initializer must publish one
complete immutable Row only after both directions are finished. It must not
recursively initialize its own cell or expose a partial vector.

The first cold read can occur inside `fragment_bound`, exact scoring, SWAP,
relocate or constructor gap enumeration. Those callers currently expect an
infallible Label value and do not have a row-construction cancellation result.
The original `CachedRoute::new` also has no internal deadline checks, but its
work was previously eager. Moving work changes the location and size of
bursts, not the established clock contract:

- `educate` polls at job/neighbor boundaries; `moves` can evaluate several
  attempts between polls. SWAP gap loops have no new row-level clock poll.
- `relocate_star` polls around gap evaluations and before its accepted
  transaction. A cold row can finish after a deadline before the next
  existing poll notices it. A completed/truncated pair's original stamp,
  completion-cache and Stats semantics must remain intact.
- A first bound rejection is allowed to leave newly initialized **memo rows**.
  It may not change logical jobs, score, owners/positions, stamps, RNG or add
  algorithm Stats beyond the original attempt's evaluation/rejection updates.
  Warming a row must not invalidate the stamp-keyed relocate proof cache.
- Do not return EMPTY, an approximate bound, a partial row or a successful
  completion fact when a clock expires during initialization. Adding new
  cancellation/clock sites or changing `label` into a fallible API would be a
  separate algorithm/contract change, not this exact-row hypothesis.

The intended first version therefore leaves the existing native clock sites
unchanged and completes each row atomically. One cold row has O(m-a) work, but
a whole unpolled caller can initialize several rows and still accumulate
quadratic work. It does not establish a real-time latency bound or prove that
native20ms education becomes more responsive. External watchdogs, actual
elapsed/CPU and every overrun must be retained by any future campaign.
Fixed-work equality is limited to nonbinding clocks; native short-budget
trajectories can differ because computation finishes at different times.

On acceptance, the fc parent materializes both proposed job vectors before
its first route install. A standalone lazy constructor must depend only on
those new jobs and the shared immutable Data, never old cache cells or
fragment provenance. Both new row0/score caches can be staged before either
route install, without retaining an old State reference. If that staging is
implemented, its exact source delta must preserve the original successful
move/stamp/position/accepted-counter behavior and same-route construction
once. Unlike5c52, no second cache needs old first-route rows for prefix reuse.
There must be no newly added deadline abort between two installations.

Safe initialization can leave a cell uninitialized if a test initializer
unwinds; partially built owned vectors then drop. Allocation failure in a
native process remains a process/resource failure, not permission to publish
a fake label or quietly use another objective. Do not introduce panic-catching
success fallbacks. A deliberate test-only failure must demonstrate that no
partially initialized Row or half-installed logical plan escapes. This audit
does not claim identical wall-clock or allocation-failure timing to eager
construction, or propose native failure injection.

## Exact work and memory bounds

For a route with m>0 let I be the initialized row-start set, with0 in I. Then
the standalone cache construction plus all successful first initializations
for this particular cache instance use exactly

    original then calls = 2 * sum_(a in I) (m-a)
    nonidentity combines = 2 * sum_(a in I) (m-a-1)
    stored Label cells = 2 * sum_(a in I) (m-a).

The identity calls count both original f/r first steps. Add O(m) jobs and
row-cell headers, cached score/stamp and Data reference. If only row0 is read,
stored labels and build work are2m, with O(m) headers: linear. Initializing a
new row a adds exactly2(m-a) calls/cells; reading an initialized row adds O(1)
lookup work. A query's cold versus hot costs must not be conflated.

If all rows are used, I={0,...,m-1}, calls and stored cells equal m(m+1), with
m(m-1) nonidentity combines. The arithmetic work is then the same as the
original eager loop, merely deferred. The original eager allocation had
2(m+1)^2 cells because it allocated both full squares, including unused cells.
Lazy triangular storage saves those unused cells in principle, but it adds
row headers and up to two heap vectors per initialized row, allocation
fragmentation, initialization checks and pointer chasing. This is no universal
speed or measured byte/RSS saving. All-row workloads can be worse.

Clone costs depend on the current I: copy jobs/headers plus exactly the
initialized row contents. Each independently cloned cold cell can later pay
its own initialization; amortization is per cache instance, not globally per
route sequence or across offspring. Route replacements reset to row0, so
there is no global bound of m row builds across an entire search. Deferred
work is also possible for a population/best state long after its creation.
There is no historical row eviction or cross-world cache in this design.

There is a concrete all-row path in the unchanged default algorithm, not just
a hypothetical worst case. For one **complete uncached** `relocate_star` pair
(a,b) with nonempty donor, the donor loop visits every i. Native nomination
at966 uses owners of actual jobs and supplies nonempty donors. Its deletion score requests the donor
suffix[i+1,la); the incoming singleton is[i,i+1). Between those queries every
donor row start is visited. The recipient gap loop visits gap0..lb and asks
for suffix[gap,lb), visiting every nonempty recipient row start. Hence every
row of both routes is initialized by a completed pair, including when it
finds no improving move. Cached completed pairs skip that work, but the rows
were already warm from their original complete scan unless the cache object
was replaced. Complete full-gap insertion scans in `construct`, aligned
repair and `ruin_regret` likewise request every suffix start of each fully
scanned recipient route. This is visible directly in the loops; no frequency
or timing is inferred.

The possible savings are therefore concentrated in cache instances replaced,
dropped or cloned while still partially cold, and in row0-only score users.
It would be incorrect to assume that stalled gap-complete education can
retain a small initialized-row subset indefinitely. `relocate_star` remains
enabled under the original profile; disabling it to make row laziness appear
effective would change the algorithm and the declared comparison.

Fleet/state memory is a sum over actual route lengths and initialized rows,
plus O(vehicle count) empty slots. An empty route has no numerical row and
the same default score; thousands of empty slots still consume State metadata.
Thousands of stops distributed over thousands of short routes do not create
one long route's m^2 cost. Existing2..256 fixed-work bins are total wave jobs,
not initialized-row or maximum-route-length measurements. This audit did not
observe I, the cold/hot query distribution, allocations or peak retention.
The existing Data arc matrix remains O(N^2) and is shared once, not cloned
away or solved by lazy route rows. No5k/10k/10k-vehicle scalability follows.

## Separate conditional refinement: boundary arrays plus interior DST

This is a second **unimplemented** source hypothesis, not an optimization
quietly added to the all-float lazy design above. Under the sufficient actual
Data integer/finite/+0/magnitude guard proved in
`research/round5-integer-range-cache-audit.md`, four linear prefix/suffix
arrays can give direct-copy boundary answers; a disjoint sparse table is then
queried only for true interior intervals. Out of that guard, retain the
unchanged eager-fc cache and its original floating folds. No reassociation is
claimed for that fallback, and support is not narrowed merely to make the
guard pass. This is not combined with accepted-cache5c52.

For the physical route A[0..m), with exact EMPTY seeds, define:

    PF[0] = PR[0] = EMPTY
    PF[b+1] = PF[b].then(A[b])
    PR[b+1] = A[b].then(PR[b])

    SF[m] = SR[m] = EMPTY
    SF[a] = A[a].then(SF[a+1])       (a descending)
    SR[a] = SR[a+1].then(A[a])       (a descending).

PF/PR are the old complete forward/reverse row0 recurrences and are exact
even for general floating data. SF is the forward physical suffix[a,m), while
SR is that suffix in physical reverse order. Their linear recurrences use
different associations from the old per-row forward-left/reverse-right folds.
The exact guarded semigroup proof makes those different associations
bit-identical. Both recurrences retain the correct directed connector: a to
a+1 in SF and a+1 to a in SR. Reverse does not mean symmetric distance/time.

Without the guard, these suffix recurrences are invalid replacements. For
example a proper suffix with loads[1,1,2^53] inside a longer route has old
forward fold2^53+2 but backward-built SF can give2^53; old reverse-right fold
can similarly differ from SR's append fold. Fractional association examples
also apply. Integer-looking JSON, integral distance alone, a zero-warp label
or a cost tolerance cannot fix that. Computing all original suffix rows by
their original folds is still quadratic; no general floating O(m) suffix
recurrence is established here.

Use a structural query dispatch, with no benchmark-selected thresholds:

| Shape[a,b), valid0<=a<=b<=m | Answer |
|---|---|
|a==b|Literal original EMPTY.|
|b==a+1|Literal original Data node A[a].|
|a==0|PF[b] or PR[b], selected by reverse.|
|b==m|SF[a] or SR[a], selected by reverse.|
|0<a<b<m and b-a>=2|One guarded disjoint-sparse-table query in the requested physical direction.|

Empty and singleton shortcuts themselves preserve original floating words
without any associativity assumption; they are also useful to define the
logical contract precisely. The full route falls into the prefix case and
uses its original row0 association for score. Reverse interior[a,b) maps to
the reversed-sequence table[m-b,m-a), as in the prior audit. Ordinary
overlapping RMQ blocks, prefix subtraction and opposite-orientation aggregate
copy remain incorrect.

The sufficient guard must examine actual constructed nodes, all four loads,
stored arcs and start/end fields, reject negative/signed-zero/nonfinite or
nonintegral atoms, and use checked8*K*B<=2^53-1 with K=N+2 and cache length<=K.
Keep all original support, Config, weights, RNG, Stats and expression order
outside cache lookup. Fractional post-label objective/penalty weights need not
be integers when their existing operations are unchanged. Computing this
guard may add an O(N^2) arc-validation pass or equivalent work during the
already existing arc construction; it is not a free assumption. Eligibility
rate and guard cost have not been observed. Data ownership/identity and
artifact/rounding proof obligations from the earlier audit still apply.

### Symbolic operator shapes, not observed frequencies

Let I mean a true interior interval of length>=2. The following are maxima
per indicated descriptor/score call, allowing boundary, empty or singleton
degeneracies to reduce them. A bound plus subsequent exact score repeats
these range queries; original fragment-concatenation arithmetic is unchanged.

| Parent code/path | Range lookup shapes | Maximum I lookups |
|---|---|---:|
|`relocate_star` donor deletion score|Prefix[0,i), suffix[i+1,la).|0|
|`relocate_star` recipient insertion score|Prefix[0,gap), incoming singleton[i,i+1), suffix[gap,lb).|0|
|`construct`, aligned repair, `ruin_regret`, per job/route/gap|Prefix[0,gap) and suffix[gap,m), around a direct node.|0|
|`educate` explicit empty-route single-job move|Donor prefix/suffix and incoming singleton.|0|
|Cross-route chain relocation in `moves`|Donor prefix/suffix; recipient prefix, moved block[i,i+c), suffix.|1; zero for c==1|
|Same-route chain reinsertion in `moves`|Prefix, moved block, intervening middle interval, suffix.|2|
|Same-route reversal in `moves`|Prefix, reversed interval[lo,hi), suffix.|1|
|Cross-route block exchange in `moves`|Each route has prefix, incoming block, suffix.|2 across both routes; zero when both blocks are singletons|
|Normal two-route tail exchange|Each new route is a prefix followed by a suffix.|0|
|Rich reversed tail exchange|Prefix/reversed-prefix on one side; reversed-suffix/suffix on the other.|0|
|`best_exchange` one placement from `exchanged_fragments:690`|Prefix, singleton incoming, one middle interval, suffix.|1|
|Winning SWAP replay through `attempt`|Two selected four-fragment placements.|2 across both routes|

The SWAP middle interval is[gap,remove) if gap<=remove, or
[remove+1,gap+1) otherwise; only that middle piece can be a true interior
because the actual `swap_star` incoming descriptor is a singleton. Rich cheap
relocation/exchange blocks and same-route intervals can be genuine interiors;
the conditional cache must not silently omit their DST cost. Split's own
ordered dynamic-programming label loop remains unchanged.

For a complete uncached relocate pair with route lengths la>0,lb, before
winner replay the exact number of range queries is

    2*la + 3*la*(lb+1) = la*(3*lb+5).

They are all boundary/empty/singleton queries: **zero interior DST combines**.
Winner replay adds five bound queries and, if its bound survives, five exact
queries, also with zero interior combines. A full insertion scan on one
m-job route adds2*(m+1) boundary queries per candidate job, again zero interior.
These are source loop counts, not measured run counts or a claim that these
paths dominate CPU. They explain precisely why the conditional boundary
arrays avoid the all-row-initialization trap of the simple lazy policy on
those paths. They do not prove a net improvement.

For a generic attempt with H true interior descriptors across its two output
routes, a direct guarded hybrid adds H `then` combines to a bound rejection,
and up to2H if exact scoring follows. Boundary queries add shape-dispatch and
array-read overhead but no additional full Label combination. Compared with
the generic DST audit's G count over all nonsingleton fragments, H<=G and can
be zero. Each added internal combine still performs original temporal/load
arithmetic and a Data arc lookup. Symbolic counts do not give a hit rate.

Four arrays cost4(m+1) Label cells and4m calls including their identity steps.
An eagerly built two-direction DST for interior queries still costs
O(m log m) cells/build work; using it only on interior **queries** does not
make its construction free or reduce total storage to O(m). Storing boundary
arrays additionally duplicates some table values. Clones copy that actual
storage. A lazily constructed DST would be a further variant with a large
first-interior-query deadline burst; it is not silently assumed here. The
original O(N^2) Data matrix and per-query eligibility/shape dispatch remain
real costs, and short routes may lose to dense lookup despite asymptotics.

Before considering this refinement, separately prove all four arrays and
every dispatch shape against the exact original full cache, including reverse
proper suffixes and strict guard-boundary/fallback adversaries. Preserve raw
boundary/DST storage separately from all-range logical equivalence, and keep
observers from changing actual state or clocks. The same full fixed-work and
both-control CPU gates below apply to this distinct frozen source. No native
quality, implementation or performance allocation is authorized here.

## Necessary checks before considering native quality

All checks below are proposed; none was executed for this hypothesis.

1. Tiny all-interval exact-word oracles against an independent original eager
   constructor: empty/singleton routes, every a/b and both directions, directed
   arcs, duplicate locations, grow/shrink, private warp/overload, all four load
   dimensions, fractional values, signed zero, large magnitudes and original
   reversal/association traps. Unqueried rows must remain cold. Query in many
   orders and repeat queries; one first initialization must fill both exact
   directions once. Test the old defined unused EMPTY cells separately.
2. Safe ownership/clone checks: no dangling references, Data clone per route,
   unsafe code, self reference or accidental cross-Data calculation. Clone a
   partially warm cache; assert the same initial warm mask/words, then warm a
   previously cold row in one clone and prove the other does not change.
   Exercise all population/capture/walk/repair and cache-producing paths.
   Compile the actual lifetime and Send/Sync contracts; select OnceLock only
   if a real type/usage requirement demands it, not after benchmark tuning.
3. Observer adversaries: snapshotting/hash observation must leave native raw
   masks/words unchanged. Mutating each stored Label word, jobs, score, stamp,
   row length/presence and owner/position/RNG/Stats must be detected by the
   appropriate raw or logical proof. Materializing logical answers on a
   shallow shared clone must deliberately fail the no-warming test. Do not
   delete old floating-word and signed-zero coverage because the layout changed.
4. All original operator descriptor and exact transaction tests: rejected
   bound/exact proposals may warm rows but change no extra logical state;
   accepted cross-route moves stage/install valid independent row0 caches,
   same-route moves construct once, and no stale rows survive changing jobs.
   Deterministic test-only initialization failures and existing relocate
   truncation adversaries must preserve logical publication/transaction rules.
   No partial row or missing completion fact can be disguised as success.
5. Full fixed-work semantic comparisons with immutable fc and qualified5c52:
   use complete existing workloads, original Config/support/RNG/Stats and
   nonbinding diagnostic clocks; compare every logical range answer and all
   physical routes, cached scores, owner/position/stamps, decisions, penalties,
   complete raw counters and RNG histories. Retain each backend's different
   raw storage separately. Trace-free terminals must bind to that proof
   without materializing/warming real caches during the timed search.
6. Before **any native quality campaign**, a separately declared and approved
   CPU experiment must compare this standalone source against **both** its
   immutable eager fc parent and qualified accepted-cache5c52, with the same
   work, CPU/time budgets, all inputs and fresh controlled orders. The prior
   accepted-cache CPU pass is not this candidate's pass. Passing only against
   the weaker eager parent is insufficient to claim advancement. Root must
   fix thresholds, measurement boundaries, semantic binding and advancement
   rules before observations; no timing budget is allocated by this report.
   Include row-heavy and row-light outcomes, actual route lengths, clone and
   constructor work, whole-child CPU, memory, guard-free completeness and
   every failed/partial/slow result. No favorable subset or observer warm-up.

Recommendation: retain the simple safe borrowed OnceCell design as a
conditional alternative, with a strong source-level reason for caution: a
complete native uncached gap-complete pair forces all lazy rows of both
routes. Its potential value
depends on how much work occurs in caches that die or are cloned while cold,
before that path erases arithmetic savings and leaves extra lookup/allocation
overhead. That fraction is unknown. The separate guarded boundary-array/DST
refinement avoids extra range combines on those gap scans, but still pays its
guard, build, clone, memory and dispatch costs and retains the exact floating
fallback. This report does not justify changing the default algorithm or
allocating an experiment without the independent gates above. It is a source
assessment, not implementation acceptance, an
algorithm-quality improvement, a real-time guarantee or a comparative win.
HOLD remains in force.
