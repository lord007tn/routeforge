# Future bounded SWAP* integration audit

Source review dated 2026-10-17. This document proposes one future v5 policy;
it implements and authorizes no native integration or execution. A completed v4
matched-quality decision permits the next source exploration whether its result
is positive or negative; v4 gate PASS is not a prerequisite for fixing weaknesses.
No cache or deferred-tail candidate is
combined with this proposal. Source reads and file-only hashes were used; no
imports, helpers, parsers, tests, compiler, native solver, profiler, or Git were
run for this audit. No performance or causal quality conclusion follows.

## Exact inspected foundation

The native source is the passed `convergent-education-finite01/package`, whose
APPLIED-PACKAGE manifest SHA256 is
`f2c88e049ce43c488f55ce4b586e4edfafe00de7dd758a4c1e50df3aa893e5c8`.
These are inspected source identities, not an independent execution result:

| Source | SHA256 |
|---|---|
| native `localized_cvrp.rs` | `d69f01b5a7ae81b5d1ab334d5627079a8983b6283e708032b0decbee042b2e40` |
| native `large_global_order_adapter.rs` | `b2ff685def085be55aaa018a70480e5785a3c84c43f602bc06b6e94768607004` |
| pure `swap_star.rs` | `b54022ef7773f399c857af1434ecd3b524dd4556477a4c1e64cc8857cf42904e` |
| pure `test_swap_star.rs` | `6c9249f8ed2cd5f8e7fb0441428b266dc39b11300cd621bbb41248e5e170671d` |
| pure `CONTRACT.md` | `f5f380b189b8b6ac747fb3e0c79678d75d24b25f3069cc86b8f34dd082c5d63b` |
| pure `math.md` | `1e38c9294e126e4ebf0ef0a9317433758f86b8a9c7ae4225329796ceb60ff508` |

Source links below refer to that frozen package:
native Search and original mutations (`results/competition-round5/large-global-order/convergent-education-finite01/package/src/localized_cvrp.rs:123`),
global profile and transaction adapter (`results/competition-round5/large-global-order/convergent-education-finite01/package/src/large_global_order_adapter.rs:23`),
and pure pair operator (`results/competition-round5/large-swap-star-v1/swap_star.rs:283`).

## The usable integer boundary

Ordinary `localized_cvrp::supports` (native lines 49-99) permits fractional
demands, capacity and distance weights. It inherits symmetric homogeneous planar
CVRP restrictions and a conservative temporal bound; it does not certify exact
integer loads or objective arithmetic. The `integer_geometry` flag alone
(lines 1039-1044) proves the guarded rounded raw distance calculation, not an
integer weight, demand, fixed charge or full objective. Do not cast ordinary
supported data into the integer API or extend v5 to an ineligible fallback.

The existing `GlobalOrderV1::certify` (adapter lines 248-322) is sufficient as
the immutable problem certificate for this narrower use, provided its actual
arc and current-state checks are retained:

- `supports(p)`, 1..10,000 jobs, 1..4 resources, integer geometry, integer positive
  distance weight, integer nonnegative fixed charge, identical positive integer
  vehicle capacities, and exact single-delivery load cancellation are required.
- `go_integer` (186-192) rejects nonfinite, negative, fractional or out-of-range
  values and checks the conversion back to binary64. Inactive dimensions are
  zero. `Job::initial` reads `initial_load` directly (model lines 351-352), so
  the native demand array and profile refer to the same delivery quantities.
- Each load dimension satisfies
  `8*(sum(all job demand)+capacity+1) <= MAX_EXACT`.
  The objective certificate requires
  `8*(n+fleet+1)*max(raw_bound*weight,fixed) <= MAX_EXACT`, and the corresponding
  raw-distance bound. `MAX_EXACT = 2^53-1` (split source line 7). These bounds
  cover the small signed edge expressions, full route sums, and subtraction /
  addition intermediates used in native cache updates; integer geometry by
  itself would not do so.
- The immutable geometry has integer coordinates bounded by one million and
  the native squared-diameter guard. The adapter's L1 diameter bounds raw arcs.
  Its `arc` (324-340) independently checks `Network::distance`, integer raw and
  weighted values, and exact `Search::edge` bits for each actual requested arc.
  A future v5 bridge must perform those checks for its own requested arcs.

Reuse the established profile, rather than weakening or recomputing a different
eligibility policy. Current routes still need private validation: certification
does not prove that a later route/cache/owner/position buffer is coherent.
The existing `replay` (342-395) demonstrates the necessary canonical checks,
including `schedule` at the actual vehicle slot and exact cache words.

On this certificate, unchanged route activation charges cancel in SWAP*: both
input routes and both final routes are nonempty. The pure helper must receive
weighted distance arcs only, not the fixed charge on each edge. A strict
negative integer delta improves by at least one, so it agrees with the native
`EPS=1e-6` comparison. The pure API's much wider u64 domain is not native support.
Explicitly require `pure.before + 2*fixed == native_old_pair_cost` and
`pure.after + 2*fixed == canonical_new_pair_cost` with checked integer arithmetic
before conversion to binary64. This handles two singleton routes as well.

## One proposed v5 policy

After the complete v4 matched-quality decision, propose exactly one
bounded pair attempt per successfully installed global child. Its call site is
immediately after the existing `s.local_after_repair(...)` at native line 1161
and before the unchanged optional cycles at 1162-1164. Keep the actual educated
candidate observation after cycles (1165), followed by the original protected
best and outer acceptance decisions (1166-1187). Ordinary repair/local search,
the two-pass default, global crossover/Split/activation, and the original cycle
policy remain the base behavior. Do not add another local pass after SWAP*.

This describes the change against the inspected v4 source, not a promotion of v4.
If v4 is negative, root may instead select the baseline as the next base under
a new frozen proposal; its exact source, call site, profile/transaction mappings
and finite expectations must be reviewed against that base. Do not silently
inherit v4's eligibility or integration proofs into a different baseline. The
actual v4 quality and promotion gates remain unchanged.

Eligibility for this one new attempt is `global_order.pending.is_some()` and
the already present certified profile. Require the existing full-child active
permutation/all marks, two coherent nonempty physical routes, and route lengths
at most 128 each. An ineligible, expired, refused, or oversized attempt simply
returns to the original continuation with its physical state unchanged. It
must not invoke a fallback route pair or another search policy.

Choose the pair without a new RNG draw: take the current owner of the already
drawn outer `seed`, then the owner of the first job in `neighbors[seed]` (its
existing order, at most 64 entries) whose owner is different. Use the smaller
physical route slot as R and the larger as S. If the selected pair exceeds the
length bound, skip it rather than scanning for a different eligible pair. Scan
all outgoing pairs and all replacement positions of that single selected pair
using the pure operator's deterministic ties. This adds one explicit route-pair
policy; it is not an exhaustive global SWAP* sweep or route-slot-invariant rule.

For `m,n<=128`, there are at most 16,384 outgoing pairs and 132,098 original
kernel arc requests (`8mn+4(m+n)+2`). Validation and storage are linear/loglinear
in at most 256 jobs. Conversion, canonical replay and physical staging add
work beyond that kernel formula. A whole-state staging copy can include up to
the already bounded 10,000 jobs and 10,000 physical route slots of an installed
global child. These are input work limits, not measured runtime promises.

## State ownership and atomic application

`Search` owns routes, loads, costs, owner, pos, snapshot/saved, active/marks,
total cost, RNG and Stats (native 123-146). Native job indices are 0..n; use them
as pure `Job.id` values. Map pure Depot to native `NONE` and hence the actual
common depot location; never map job zero to the depot. `loc[j]` maps a job to
its travel location. Separate job IDs may share a location or the depot point.

Original `remember`/`refresh`/rollback/commit (198-233) show required ownership.
An installed global child already has every original route in snapshot, every
saved flag true, and a separate exact `pending.before` backup (adapter 541-561).
The v5 attempt must retain that backup and those original snapshots. It must
not commit the outer transaction, replace its pre-child backup, clear active,
or restore consumed RNG / Stats. Existing outer rollback restores physical
values via `pending.before.install` (595-605); this is the correct outer owner.

Before planning, privately verify pair route IDs, uniqueness, owner/position
agreement, exact profile loads, original costs and total/cache coherence. Build
immutable pure job slices from the actual current route orders. Bind the result
to those same route vectors and profile; the pure function has no route-version
or canonical-native proof of its own. Native search is synchronous, but an
explicit unchanged-input check before publication prevents a future stale plan.

Prepare both resulting routes and all dependent physical values privately.
Replay both routes at their original vehicle slots through canonical `schedule`
with the deadline; validate pair coverage/cardinality, all active load dimensions,
raw distance, objective bits and the integer plan delta. Confirm the original
whole objective minus the two old route costs plus the two new costs agrees
with the staged total and is strictly smaller. Unchanged routes stay identical.

The existing `GlobalOrderPhysical` capture/install shape (39-57) is a concrete
staging option, not a second transaction manager: preserve snapshot/saved and
active/marks, replace only the two route buffers/caches, update owner and pos for
every job of those routes, and replace the total cost. Existing global activation
already marks every job; preserve its current shuffled active order rather than
inventing another activation policy. Prepare checked Stats/counter increments
before the final deadline check. Publish the already prepared buffers with no
poll, callback, allocation, schedule or other fallible operation in between.
Then continue the original cycles/best/acceptance path. Never use sequential
`remove`/`insert` calls with intervening deadline returns as a partial apply.

Use distinct v5 work/refusal counters and observation fields. Calling the
existing mutating global `arc`/`replay` directly would change its decoder/replay
counter meanings (adapter 328 and 382); share or repeat only the small immutable
checks in a clearly scoped v5 bridge, preserving old counter behavior. Count one
new native move only on complete successful pair publication. Define candidates
as outgoing pairs actually examined, including capacity rejections, and report
partial attempted work on cancellation; do not count every insertion position as
a different native move. Keep RNG unchanged by v5 itself. Do not increment outer
accepted/improvements/cycles/repartitions or touch protected best in this helper.
The original outer loop owns those decisions. Their later outcomes may change
because v5 changes the candidate.

## Cooperative cancellation is required

The frozen pure helper has no poll parameter. Its cost callback can abort arc
requests, but this alone cannot interrupt validation, a capacity-blocked pair
scan, or materialization (pure 124-163, 243-278, 309-343). A pre/post native poll
does not make that computation cooperative.

Future v5 therefore needs a separately frozen cancellable fork of the original
pure source, retaining the exact successful-domain math and tie rule, plus an
explicit cancellation result and no partial plan. Keep the four original pure
files intact. Poll at least once per validation job, original edge/removal,
top-three gap, outgoing pair even when infeasible, and materialized job; poll
before/after each native arc/canonical replay and before publication. Every
phase must preserve a complete work/refusal witness. The v5 counters must not
reuse the old global poll counter or forced-expiry test hook.

The native staging allocations and a few bounded stores remain ordinary finite
blocks. This is cooperative cancellation, not a hard real-time guarantee.
An expiry before publication discards private buffers and leaves physical values,
pending backup, active order, RNG and protected best unchanged. Attempted-work
Stats/counters follow their explicitly declared accounting; they are not rolled
back or disguised as zero. After publication, the original outer commit/rollback
still owns the candidate even if the deadline is reached later.

## Required evidence before any quality conclusion

1. **Finite source and mathematical checks.** Preserve the original 15 pure
   tests and literal all-position oracle. For the cancellable fork, require exact
   unlimited-poll agreement on the same 12,498 cases and D1..4/capacity/singleton/
   tied-gap/wide-atom cases. Exercise forced cancellation at every reached poll,
   especially validation, all-capacity-blocked pair scans, and materialization.
   Verify the one-pair/128-bound rule and deterministic pair/tie ordering.
2. **Native private finite checks.** Preserve existing native tests. Reject
   fractional demand/weight/capacity/fixed cost, bad cancellation, geometry and
   load/objective bound failures; test 1..4 resources, zero demands, depot-coincident
   jobs, duplicate/stale owner/pos/cache state, empty/oversized selected routes,
   and pair selection without an alternate-pair rescue. Check exact weighted
   atoms and fixed-cost cancellation against independent canonical schedules.
   Use a literal capacity-barrier witness where a chosen pair improves through
   reinsertion, alongside strict-no-improvement and unchanged-RNG cases.
3. **Native application and expiry checks.** At each reachable pre-publication
   poll, require unchanged full physical words and original pending/snapshots.
   A successful application must update both complete routes, all positions and
   owners, every load and cost word, with one move and truthful work counters.
   Force both original outer commit and rollback and compare full physical state;
   preserve consumed Stats/RNG behavior. Confirm the actual post-cycles educated
   candidate observation contains the v5 result, including eventual rejections.
4. **Actual occurrence before a matched campaign.** On the separately frozen
   native package, record actual selected route slots/orders, profile, pair
   lengths, work/polls, original and staged costs, apply/refusal, and outer
   decision. Independently replay both before/after native routes and join them
   to the actual outer candidate, including rollbacks. A source witness or an
   attempted call is not an actual improving native occurrence. A missing
   occurrence stops advancement rather than broadening pair selection silently.
5. **Quality only after occurrence and v4's decision.** Predeclare the exact
   selected base (v4 or a newly frozen baseline proposal), v5 source/binary
   bindings, same constructors/settings/seeds, original
   budgets and matched evaluation protocol. Wait for unrelated long work to be
   reaped before timing. Compare canonical quality, failures/refusals, work and
   deadline behavior under those unchanged budgets. Finite agreement and an
   occurrence do not establish quality, throughput, dominance or causal benefit.

The smallest proposed source footprint is one post-local call in native
`localized_cvrp.rs`, one private v5 native bridge/tests, and one separately
included cancellable pure fork/tests. The global profile and existing outer
transaction remain the authority. No integration code, native flag, model
converter, fixture execution, or new campaign is delivered by this audit.

Source-only cleanup reviewed the owned document for unsupported measured claims,
duplicate policy proposals, counter contamination, fractional-data casts and
partial transaction application. No prior source or candidate was modified.
