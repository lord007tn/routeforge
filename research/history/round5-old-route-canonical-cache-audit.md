# Old-route canonical certificate reuse in the actual colored policy

This is a source-only audit of the actual f5 static colored-policy package. No
project module, parser/helper, test, compiler, optimizer, profiler or timer was
executed. No algorithm source or frozen artifact was changed. This note does
not identify a measured bottleneck or authorize an implementation or campaign.

## Decision

A successful canonical certificate for an OLD selected route can be reused for
the exact physical vehicle index and exact ordered `Vec<usize>` of job indices,
within the same valid native problem/controller scope. Preserve every current
shape, ownership, position, geometry, demand, capacity, raw/native arc, cost and
load check. Cache only the successful canonical comparison, not the entire
`colored_route_value` result or selected-route metadata.

The smallest bounded candidate is a private cache owned with `ColoredPolicy`,
passed only to OLD-route canonical validation. Keep at most the existing
`MAX_ROUTES` five certificate entries, each with at most 128 job indices; use a
fixed deterministic eviction order and no RNG or setting. The cache then holds
at most 640 job indices plus five small summaries and uses at most five exact
order comparisons per lookup. Eviction can only cause a new canonical replay.
This capacity is a conservative implementation proposal, not an observed best
cache size or hit-rate claim. A single most-recent entry per vehicle is also
sound, but retains up to m entries and 128m job indices: historical cached
routes can share jobs, so their total lengths are not bounded by the current
job count.

Putting the cache inside the profile through `RefCell` could preserve existing
read-only function signatures, but would introduce interior mutation and require
explicit clone/cache ownership semantics. Keeping the numerical profile
unchanged and owning its associated cache in the controller avoids changing the
meaning of `ColoredNativeProfile::clone`. Either placement must preserve all
existing numerical certification and must not add fields to Search merely to
track route mutations.

An exact order key handles initial polishing, arbitrary mutations, empty-route
reuse, accepted moves and rollback without maintaining route versions. A key
containing only route ID, load, objective, length, locations, an unordered set or
a hash is insufficient. If a hash is used to reject misses cheaply, full vector
equality must still establish every hit. Vehicle indices remain in the key even
though the admitted vehicles are homogeneous: the canonical predicate also
checks the particular vehicle ID.

## Actual source and lifetime

All source references below are inside
`results/competition-round5/large-colored-policy-package01/src/`, unless an
explicit record path is given. The actual package manifest is
`large-colored-policy-finite01/APPLIED-PACKAGE.json`, SHA256
`0f0e5fcd87549cd98cc64c48928edf7e0ee9f059b52bf67c3900afb885e88df0`.
The ordinary f5 build binding is
`large-colored-policy-ordinary01/NATIVE-BUILD-BINDING.json`, SHA256
`c91cfd53a3a4c8a1a7f79b85fa0b70f3baef5dc8579322d28106ab991b9b699c`.
These records identify the source inspected; this audit is not a new build.

| Source | SHA256 |
| --- | --- |
| localized_cvrp.rs | bea93929990519ab32d6ca698d20810de4412d43a2c6a15596500b7443fe9dc2 |
| large_colored_certificate.rs | cca20f4fa95d1c623084e9ad7aa342b6fa8f5c4af16e1894b89e396760f5c976 |
| large_colored_transaction.rs | 71c9ff1a791b24d9dc057531d0aa1194885da39c34f75de4dfd3f7762d158674 |
| large_colored_policy.rs | 258fb629221669d83de673c1985e9a9a8fcea17c2b83ffc567d4f333ecb0114f |
| large_colored_travel_cache.rs | 568bfc94bc48cc731da6d682d38621743ee4530c84472882e6c2b13cad4b8281 |
| schedule.rs | 532088631e1197b05bcae336e9a46120314120eb96e8e5d966a1ebf41c70a9bb |
| travel.rs | 76c698d13efa6070b23fc8d57181db0d9de16d3af74a6b07482d01d8eeeaddc2 |

The sole actual CLI call is `solver.rs:2087–2106`, after the public
`solve_seeded` validation boundary at `solver.rs:2294–2295`. It enables the
existing cycles setting and passes the existing final deadline. Search is
constructed once at `localized_cvrp.rs:1050–1076`; `ColoredPolicy::new(&s)` is
called once at 1080–1084. Initial `intra` polishing and its commit occur later
at 1088–1095. The profile is initially empty of route-specific certificates;
eagerly certifying or assuming those initial orders remain current would be
wrong.

`ColoredNativeProfile` stores `&Problem` and numerical demand/capacity/objective
data (`large_colored_certificate.rs:15–24`). Its explicit precondition is a
validated problem and original native Search constructor, not arbitrary private
Search state (`:1–4`). `ColoredPolicy::new` makes one certificate attempt
(`large_colored_policy.rs:54–62`); the actual loop reuses that controller every
eighth iteration (`localized_cvrp.rs:1146–1151`). There is no production profile
clone or rebuild in that loop. The current type derives `Clone` and ties the
profile to the Problem lifetime, not to a unique Search identity. A new cache
must therefore have an explicit controller/scope owner rather than assume the
type system prevents use with another Search. Preserve the existing Problem
pointer check. A deadline stamp can conservatively make accidental use under a
different Search deadline a miss; it must not introduce a new refusal for an
otherwise supported existing profile call.

## Immutable canonical inputs and the actual static admission proof

`Problem` contains owned model data and no interior-mutable model field
(`model.rs:60–84`, `:88–101`, `:148–176`, `:202–222`). Search and Network borrow it
immutably (`localized_cvrp.rs:120–143`, `travel.rs:19–25`). During the production
Search scope, the constructor-derived `loc`, `demand`, `cap`, `points`,
`integer_geometry`, `net.problem` and deadline are never reassigned. The
production mutation methods change routes, derived metadata, journals, active
sets, Stats and RNG; they do not change the problem or static travel indexes.
This is a source invariant for this particular constructor and call path, not a
universal promise about private test mutations or future code.

Admission is stronger than integer distances alone:

- `static_search.rs:944–960` excludes traffic conditions, fuel, locked/visited
  state, onboard jobs, ride limits, vehicle restrictions, skills, multiple
  activities, places or windows and binding place-count constraints.
- `savings.rs:9–34` requires synthetic geometry, positive distance-only
  objective, common round-trip depot, common capacity/shift, no stop/distance
  restriction, nonbinding duration limit and a window covering the full shift.
- `localized_cvrp.rs:46–87` additionally bounds every all-job permutation's
  travel plus service duration by that common shift; `:1024–1029` guards the
  exact native integer geometry.
- `large_colored_certificate.rs:35–107` retains these guards, 1–4 resource
  dimensions, exact integer deliveries/cancellation, homogeneous fixed-start
  mode and the existing safe load/objective bounds. Nonfixed-start vehicles
  remain eligible; adding a fixed-start-only admission rule is unnecessary.

The current canonical call is exactly
`schedule(s.p, net, vehicle, stops, Some(s.deadline))`
(`large_colored_transaction.rs:126–135`). Its semantic inputs are the immutable
Problem, selected physical vehicle, exact activity-zero stop order, static
Network indexes and the computation deadline. Windows, services, shifts,
objective weights and scheduler configuration all come from the immutable
Problem. Search ownership/load/cost caches are not inputs to `schedule`; they
must nevertheless be checked again to establish the current native state.

`schedule.rs:595–605` recomputes sequence loads and departure candidates before
the labels. Its broad sequence checks are at`:68–210`, and the successful Route
is assembled at`:774–796`. The cached proof needs only the exact properties
currently consumed by `colored_route_value`: same stop references, correct
vehicle ID, canonical raw-distance bits and objective-cost bits. Do not store
or substitute a complete Route, visits, departure times or duration. Those
fields are not required by this check and would expand the proof unnecessarily.

## Retain the native checks and the transaction boundary

The OLD-route call is `large_colored_transaction.rs:202`. Before it,`:145–199`
rechecks shape, problem identity, numerical profile shape, depot and selected
geometry, capacities, exact selected job uniqueness, owner/position and demand
words. Within `colored_route_value`,`:101–125` checks the domain, polls through
the original load/arc fold, checks every raw/native arc and compares the exact
native route objective. `large_colored_certificate.rs:110–130` includes the raw
Network/native-edge agreement. After the canonical step,`:203–206` still checks
the current selected `costs` and `loads` words. None of these checks is cached.

For a hit, perform the same stop construction and keep the two existing owner
`expired()` calls at`:127` and`:131`, in the same order around certificate
retrieval. Compare the retained successful canonical summary against the newly
computed raw distance/cost, and preserve exact order/vehicle certification.
On a miss, run the unchanged actual scheduler in the existing RAII scope. Publish
an entry only after the post-schedule expiry poll, scheduler success and all
canonical comparisons at`:132–136` succeed. Do not add or remove owner callbacks
or move them across the current raw validation.

The changed-route call at`:253` must remain uncached, even if its prospective
order happens to equal some previously certified old order. Old-only dispatch
must be explicit at the caller; globally memoizing the shared value function
would silently widen this proposed scope. Share the existing raw/value body
rather than duplicate it. No change is needed to graph generation, selection,
installation, journals or Stats. Final stale checks and publication remain
`:310–362`, including current order, owner, position, demand, geometry, costs,
loads, active state and deadline comparisons.

## Mutation coverage: exact keys versus versions

| Actual route mutation | Source anchors in localized_cvrp.rs | Consequence |
| --- | --- | --- |
| Initial/repeated intra-route reversal |540–556,780–795,1088–1095 | Changed order must miss; profile existence does not freeze routes. |
| Ruin/reinsert and sampled free-insertion swap |231–256,811–817,848–856 | Same route slot may have a different length, membership or order. |
| Repartition, including empty pieces |515–534 | Route ID is reused; empty/oversized routes retain current refusal/selection behavior. |
| Contiguous blocks, legacy three-cycle, singleton swap, tail exchange |628–634,747–754,839–844,924–929 | Every participating physical route can change. |
| Colored install |large_colored_transaction.rs:356–359 | Every winning route changes and is refreshed after the final poll. |
| Rollback / commit |213–226,1141–1144,1169–1174 | Rollback restores exact prior order; commit only clears journal/active state. |

Existing mutators refresh affected routes, so a version in `refresh` is a
possible alternative. It would require a new invariant across every current
and future write, correct handling of initialization and restored vectors,
overflow-safe versions, and a decision whether rollback increments or restores
versions. A missed increment can create a false hit; an extra increment merely
loses reuse. Exact vector equality avoids these obligations and permits a still
retained A certificate to be reused after an A→B→A rollback. Never restore a
version merely because the journal rolled back without proving its certificate
association. There is no need to add mutation-version plumbing for this scope.

## Deadline, RAII, refusal and unwind limits

`Network` has only one interior-mutable field: its departure memo
(`travel.rs:19–25`). Static indexes are constructor-owned (`:27–66`). A canonical
miss still uses `with_colored_private_departures`; that helper moves the original
map aside and restores values and capacity on return/unwind without cloning
(`large_colored_travel_cache.rs:9–29`). A hit does not touch the Network map at
all. The ordinary 100000-entry clear in `travel.rs:119–123` is not a reason to
remove RAII on misses or to share its private temporary memo across calls.

Cache no `Err`, timeout, owner expiry, partial schedule, canonical mismatch or
negative answer. A later expired/refused prepare does not invalidate an earlier
fully checked certificate for an unchanged key. It is coherent to retain such
earlier successful entries; document that the new private cache may grow even
when a later selected route refuses. Search values, Stats, RNG, journals and
the original Network map must still satisfy the existing refusal guarantees.
Do not claim the private certificate cache itself is transactionally unchanged
unless writes are separately staged. On a panic before publication, publish no
entry for that in-flight route; the existing RAII guard must still restore the
Network. Prior good entries may remain. Do not hold a cache borrow while calling
the expiry predicate or scheduler. Inconsistent state still disables the
component through `large_colored_policy.rs:85–89`; dropping its cache is natural.
Abort/OOM recovery remains excluded as in the current native component.

Preserving owner callback count/order is feasible because `schedule` receives
the Instant deadline, not the private `expired` closure. However, it also reads
the actual clock internally (`schedule.rs:483–485`,`:547–548`,`:620–625`, plus
FuelSearch). A hit skips that work. A past successful certificate remains a
feasibility witness for identical static inputs; it does not reproduce whether
a fresh replay would exhaust its computation deadline now. The existing
post-owner poll must still return Expired when true. No identical wall-clock
trace, same iteration count, same near-deadline refusal sequence, same full
trajectory or quality outcome follows. No new clock, refreshed deadline,
admission restriction or post-install cancellation is proposed.

## Existing tests and necessary new finite coverage

Keep all existing assertions. The actual native tests already cover read-only
prepare/install (`large_colored_native_tests.rs:152–170`), every observed owner
poll cut (`:273–285`), stale state (`:303–323`), wrong problem (`:328–339`), actual
rollback journals (`:344–370`) and unrelated slots (`:374–389`). Their snapshots
explicitly exclude Network memo capacity, which is covered separately (`:94–111`).
Policy tests retain one profile buffer across repeated no-move calls
(`large_colored_policy_tests.rs:22–33`), cover every owner-poll cut while keeping
the profile (`:132–146`) and disable on inconsistency (`:150–162`). The six actual
Network tests cover success, saturation, error, later expiry, unwind and nesting
(`large_colored_travel_cache_tests.rs:41–149`). They remain necessary on misses.
They do not demonstrate an old-certificate hit because that cache does not exist.

A future focused test set should additionally establish:

1. A cold actual prepare and a repeated unchanged prepare have identical
   deterministic result/physical snapshot, native work counters and owner poll
   sequence. A private test-only schedule-call count shows only OLD calls are
   omitted on hits. In the four-route witness, a cold prepare has four old and
   four changed canonical calls; a repeated read-only prepare must still replay
   all four changed routes. A no-move fixture must still validate all old routes.
2. Exact reorders, membership/length changes, another physical vehicle and an
   equal-but-distinct Problem cannot hit the old key. Include distinct jobs at
   shared coordinates and zero demand so location/load/cost-only keys fail.
   Exercise actual remove/insert, initial intra, repartition/empty-slot reuse,
   a legacy-positive mutation, colored install, commit and A→B→A rollback.
3. After warming, corrupt each existing selected native metadata/input field
   independently. The original refusal still occurs before cache reuse; no
   cached cost/load/ownership result can mask it. Preserve stale install tests.
4. For both cold and warm paths, cut at every observed owner poll, including
   immediately before and after the canonical interval. The exact callback
   prefix, Search/Stats/RNG snapshot and original Network map/capacity remain
   correct. A post-canonical expiry must not publish that in-flight certificate.
   Test failed canonical publication and unwind, without weakening admission to
   fabricate an eligible production failure. Keep earlier successful-prefix
   entries' retention contract explicit.
5. Fill beyond the fixed bound, prove exact eviction/miss behavior and bounded
   storage, and recheck a previously evicted route by actual replay. Repeated
   misses cannot accumulate history. Disabled/ineligible policy remains inert;
   an inconsistency drops or disables cache reuse with the existing policy.

These are written proof obligations, not executed tests. A later proposal must
bind its actual base, make its source delta reviewable and pass focused native
correctness before a separate performance/quality decision. This audit does not
compose the memo or DP candidate, change a default, or infer why f5 throughput
was lower.
