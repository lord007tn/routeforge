# Native warm residual diagnostic: source audit

2026-10-17. This is a source-only design and comparison audit. No adapter,
generator, Python import, syntax check, native build, solver, test, profiler or
benchmark was run for this audit. Only this new document is owned here. Shared
engine sources, the 23-test ledger and frozen campaign contracts are unchanged.

The smallest useful next instrument is a **prepare-only diagnostic**. It must
emit the exact native residual plus source/data bindings, then compare that
output with the independently replayed ledger. Calling `replan()` is an
unnecessary optimizer invocation; calling `verify_replan()` repeats the same
private compiler and cannot independently establish physical provenance.

## What was actually inspected

- `engines/routeforge-v3/src/dynamic.rs`: request types at 18–88, private
  `Prepared`/`prepare` at 135–153, history/observation checks at 154–374, residual
  jobs at 376–502, vehicles/locks at 516–649, validation/seed/audit at 652–707,
  and public replan/verification at 769–837.
- `src/model.rs`: serializable model/defaults at 60–348, effective precedence
  at 350–391, validation at 394–831; `src/verify.rs`: independent future-route
  replay, especially 104–126, 134–176 and 446; `src/travel.rs`: directed/global
  conditions and whole-arc origin closure holding at 135–269.
- `results/competition-round5/warm-ledger-oracle/oracle.py`: definitions at
  59–177, snapshots at 494 and 594–599, physical/provenance checks at 632–710,
  publication/commitments at 836–903, and stable-ID `residual()` at 1056–1113.
  Its `PROTOCOL.md`, all 23 fixture bodies, and `RESULT-first.md` were read.

`RESULT-first.md` reports the frozen focused suite's first execution as 23/23
passing. This audit did not rerun it. That result covers the declared exact tiny
ledger profile; native serialization and residual equivalence remain untested.

## Concrete projection differences

### Accepted locks are missing from ledger job metadata

Native `dynamic.rs:617–645` maps each remaining committed activity, restricts
its job's `allowed_vehicle_ids` to that vehicle, and inserts the job into
`required_job_ids`. This also happens before its first activity executes and
when its current load is zero. `oracle.py:1087–1096` derives job `owner` and
`required` only from `_owners` and `Definitions.required`; `_owners` is set by
depot loading or executed customer transactions, not by accepting a prefix
(`oracle.py:710`, 816–828, 898–903).

Thus fixture 16 immediately after the first `publish(accepted)` is an exact,
already specified counterexample to literal residual equality: ledger job `j`
has `owner=None`, `required=False`, and locks on `v`; native preparation must
produce `allowed_vehicle_ids=["v"]`, required `j`, and those locks. Ledger
publication itself enforces the owner/order/place prefix; this is an incomplete
projection of its accepted obligations, not evidence of an executable move.

Keep three fields separate in any comparison: `actual_owner` from loading or
completion; `committed_vehicle` from remaining accepted locks; and
`effective_allowed_vehicle_ids` after both restrictions. Expected required is
original-required OR actual-owner OR remaining-lock. Conflicting owners/locks
must reject. Preserve the literal ledger output and report this expected
metadata mismatch rather than silently filling it from native output. A future
ledger correction would need its own source change and focused test.

### Lifetime budget is different from effective unavailability

Ledger `residual()` retains physical remaining stop/distance/duration budgets
and exposes `available=False` for mode `ended` (`oracle.py:1100–1109`). Native
sets an unavailable vehicle's end to its observed location, collapses its shift
end to the fixed start and forces `max_stops=0` (`dynamic.rs:546–550`, 648–649).
It still subtracts elapsed duration and distance first. A parked vehicle can
therefore have a positive ledger `remaining_stops` and native `max_stops=0`
without restoring or losing any physical lifetime allowance.

The diagnostic must retain the raw native values. The comparator should report
both `physical_remaining_stops` and `effective_max_stops`; only the latter is
zeroed on unavailability. Ledger's projection omits effective shift end and end
location, so obtain independently expected values from immutable definitions
and the snapshot, not from native output. Safe worlds past the original shift
end are unsupported by the ledger, while native preparation can collapse a
late/unavailable shift after moving its start. Do not extend the overlap by
clamping ledger time or ignoring its failure state. Native unavailable-but-loaded
emergency states are also outside this ledger's `ended` profile: its end action
requires empty cargo. Do not map an emergency state to an invented empty end.

### A fixed start is a clock and a flag

Ledger `fixed_start` is the absolute ready/activation boundary
`max(now, original_shift_start)`; native uses `fixed_start=true` together with
`vehicle.shift.start_s=max(available_from_s, original_shift_start)`
(`dynamic.rs:543–545`). They are not equal-shaped fields. For the common-boundary
profile, map `available_from_s=now`, including unloaded vehicles. Preserve
`route_started_at_s` as the original start-visit ready clock. Closure-delayed
`Leg.departure_s` cannot replace it: native duration uses final departure minus
initial start-visit departure (`verify.rs:446`) and preparation subtracts the
elapsed ready-clock duration (`dynamic.rs:575–586`). Fixture 08 exercises this
distinction. A pre-shift loaded observation must reject, not be advanced without
charging holding fuel (`dynamic.rs:369–373`).

### Original place indices cannot be reconstructed by location

Native carried ride deadlines clip delivery windows, remove empty alternatives,
and build a private original-to-residual place map (`dynamic.rs:448–500`). Native
`Problem` only serializes compacted places; it has no original-place ID. Ledger
deliberately retains `(original_index, Place)` (`oracle.py:1071–1080`). Multiple
alternatives may share every place field, and distinct location IDs can have
zero distance (fixtures 16/19). Matching by location or place equality is unsafe.

The frontend should expose the **actual local mapping built by prepare** using
a tightly reviewed instrumentation delta in its isolated copy, or the comparator
must independently derive the ordered retained-index map from original windows
and history and label that map as independently derived. The initial minimal
variant can choose the latter and preserve raw residual arrays; it must not
claim that its independently reconstructed map was returned by native prepare.
If two retained alternatives are indistinguishable in raw serialization, this
minimal variant cannot observe which original identity native internally gave
each unlocked alternative. Report that observability limit; a map reconstructed
from expected policy is not evidence that the hidden native map matched it.
Fixture 04 pins original alternative 1 -> compacted alternative 0 and clipping
to `[5,6]`, `[10,11]`; extend it with a remaining lock on original alternative 1
to test native lock remapping. A lock on removed alternative 0 must reject.

## A layout that fits Rust privacy

Proposed ownership, entirely in a **new**, separately frozen diagnostic folder:

```text
results/competition-round5/warm-projection-native/
  PROTOCOL.md, SOURCE-MANIFEST.json, FIXTURES.json
  frozen-engine/                 # complete unchanged native Cargo/source closure
  frontend/Cargo.toml, Cargo.lock
  frontend/src/main.rs
  frontend/src/native_dynamic.rs # original dynamic.rs bytes + appended wrapper
  fixtures/                      # fixed exact ledger/event inputs + native requests
  receipts/                      # only after a separate first-execution GO
```

The frontend depends by path on `../frozen-engine`. At its crate root use tiny
module reexports `mod model { pub use routeforge::model::*; }`,
`mod solver { pub use routeforge::solver::solve_seeded; }`, and
`mod verify { pub use routeforge::verify::verify; }`. Declare the extended module
with ordinary `mod native_dynamic;`. Native `use crate::{model::*,
solver::solve_seeded, verify::verify}` then resolves to the same frozen library
types and functions. Request deserialization uses the request type defined by
that original module prefix, with native `Problem`/`Solution` field types.
Its own Cargo package needs direct pinned `serde` with derive `=1.0.229` and
`serde_json =1.0.154` with `float_roundtrip`, because transitive dependencies do
not put derive imports into this new crate. Use an explicit unique package name,
edition 2024, and its own frozen lockfile. The complete native path dependency
keeps the original package/model/solver identity and lock resolution recorded.

Append a `pub(crate)` wrapper **in the same module** after the unchanged original
bytes. It may call private `prepare()` and access private `Prepared` fields.
Return an explicitly serializable diagnostic object containing its problem,
seed and preparation audit. The wrapper calls no `solve_seeded`, `replan`,
`verify_replan`, future-route verifier or audit-finisher. Existing compiled
functions can remain uncalled. A binary/example that merely imports
`routeforge::dynamic` cannot access private `prepare` or `Prepared`; making the
shared engine function public is outside this design. Do not use textual
`include!` on the file with its leading inner module documentation and assume
it compiles; a normal module file avoids that inclusion-context issue.

This is a proposed, source-inspected privacy/import design, **not a compiled
proof**. Freeze the full native library dependency closure, exact Cargo lock,
frontend/wrapper and source-prefix relationship before compiling it. The
wrapper must have an exact reviewed delta: unchanged original module byte prefix
plus the appended projection entrypoint. If exposing private local maps is later
needed, that is a separately identified compiler instrumentation delta, not an
unchanged native-prepare claim. No generator should rewrite the shared source.

## Request mapping for the first overlap profile

Only a ledger `snapshot()` at its common safe boundary is exportable. A failure,
open transaction, partial service or last-valid-states collection is not a new
observation. Use the original immutable definitions, append only actually
released new jobs, retain completed/cancelled definitions, and export only the
latest exposed forecast. Never reimport a residual as the original problem;
that would subtract history and budgets again.

| Ledger source | Native request field / rule |
| --- | --- |
| Snapshot revision | `revision`; explicit `previous_revision` from retained publication/event history, or null for a declared initial diagnostic. Native only requires it to be smaller; the ledger independently binds actual history. |
| Common boundary `now` | `now_s`, and every `VehicleState.available_from_s`. |
| Definitions.locations/resources | Preserve their tuple order in native arrays. Build and publish ID-to-index bijections; no lexicographic reordering or co-location merging. |
| Definitions vehicles/jobs/activities | Preserve original collection order; use stable IDs verbatim. Native activity precedence uses indices; independently map original ID edges to original activity indices. |
| Snapshot completed | All actual customer completions, original place indices and departure clocks, in actual completion order. Refuel/end/holding are not completed customer records. |
| Snapshot state | vehicle ID, current indexed location, actual fuel, cumulative distance, customer activity count, original activation clock, unique visited customer location IDs mapped to indices. |
| State onboard | Positive per-job resource vector in original resource order and actual pickup departure if applicable. Do not aggregate jobs or replace vector loads with seats. |
| Snapshot cancellations | All still known cancelled stable job IDs; retain their definitions in original `problem.jobs`. |
| Remaining accepted commitments | `request.committed_prefixes`, original stable activity IDs/place indices; original `problem.vehicles[].locked_prefix=[]` in the first profile. |
| State mode | `available = mode != "ended"`; no future-availability shortcut for loaded vehicles. |
| Original vehicle/job data | Explicit capacity, end, shifts, all lifetime limits, fuel rates/reserve/tank, skills, passenger groups, no-mixing, depot-loading policy, eligibility, places/windows/service, and original initial load. |
| Original required obligations | `problem.required_job_ids=Definitions.required`; prepare adds active/onboard/locked obligations. Do not prefill its expected additions to hide a compiler defect. |
| Forecast directed arcs | Matrix `[location_index][location_index]`: paired distances/durations, absent arcs null/null, diagonals zero. No Euclidean conversion or silent unreachable arc completion. |
| Forecast conditions | Preserve order, kind, start/end, directed indexed arc or global null, duration/fuel multipliers, closure flag and source. |
| Forecast source/horizon | Explicit native provenance fields plus external forecast ID, released-at and exact forecast hash. See provenance limits below. |

Use `problem_type="GVRPMTW"` initially, matching the general rich ledger profile.
Native preparation rewrites all output types to GVRPMTW (`dynamic.rs:376–378`).
Native source catalogue type and output residual type must remain distinct. A
DARPMTW original paired-job fixture can be added without inventing an incomplete
original DARP job; after its pickup the residual delivery alone is GVRPMTW.

Initial original jobs use `already_onboard=false`. Only explicit observed cargo
permits prepare to set that flag true (`dynamic.rs:431–432`); positive original
depot `initial_load` is not proof of observed loading. In the first profile use
`previous_solution=null`: the ledger's accepted plan is not a native `Solution`
and no fabricated native visit/timing/cost fields should be manufactured to
populate a seed. Seed translation and warm-search quality are separate work.

Explicitly serialize every native field/default rather than relying on omission:
schema 1, job priority 1, default objective weights `(1,0,0,0)`, valid fully
declared Config, all optional limits/eligibility/ride/fuel fields, all booleans,
empty locks/history lists and initial vectors. Native Config defaults include
5000 ms, 2000 iterations and `allow_partial=true` (`model.rs:314–348`), but a
prepare-only diagnostic never spends a search budget. Give unknown input fields
a native deserialization error (`deny_unknown_fields`); do not strip them.
For the first declaration, serialize the entire existing default Config:
`time_limit_ms=5000`, `max_iterations=2000`, `seed=42`, `parallelism=1`,
`candidate_vehicles=12`, `insertion_positions=16`, `insertion_beam=24`,
`schedule_beam=8`, `regret_batch=8`, `fuel_station_candidates=6`,
`max_refuel_hops=2`, `destroy_fraction=0.12`, `allow_partial=true`. The decimal
configuration value is native control metadata, not an exact rational world
quantity; retain its parsed raw word, and do not invoke search.

Original `Problem::validate()` runs **before** preparation (`dynamic.rs:154`).
If testing inherited `problem.vehicles[].locked_prefix` later, original locked
jobs must already be required (`model.rs:791–823`). That is a distinct fixture
from explicit `committed_prefixes`; the first profile should not synthesize
inherited locks by mutating immutable ledger definitions. Pre-existing native
visited locations and historical pickup seeding also lack a ledger definition
field/profile and remain unsupported.

## Output and evidence boundaries

Emit untouched native `Prepared.problem`, `Prepared.seed` and `Prepared.audit`
as raw diagnostic JSON, not a fabricated `ReplanResult` with fake solution or
timings. Preserve actual error vectors and input-deserialization errors. Audit
assignment/successor fields are initialized to zero at prepare time
(`dynamic.rs:685–701`); zero here does not establish zero operational churn.

Alongside raw output retain: exact request bytes/hash; original ledger fixture,
event/attestation input hashes; snapshot and record-chain hashes; definition and
forecast hashes; diagnostic/wrapper/source-manifest identities; executable hash;
Cargo/rustc/target/profile/effective flags; actual command, exit and stdout/stderr.
Output a native typed floating-point word inventory (`to_bits`) for every f64
field with its actual native array coordinates, in addition to JSON. Attach
stable job/activity IDs and separately identified original-index maps; do not
pretend compacted place indices are original indices. Keep native raw array
order; the independent comparator can separately sort stable-ID set fields.
No hashes or executable identities are computed or claimed by this audit.

The native comparator must not call native `prepare` to manufacture its expected
state. It compares exported raw data with independent snapshot/definitions and
literal ledger `residual()`, retains the literal-mismatch findings above, and
reports each extra expected semantic projection explicitly. A small independently
written expected projection is acceptable only with fixed fixtures, review and
its own first tests; copying native compiler branches would defeat this check.

The current literal ledger residual is only a partial schema. It does not emit
job skills, passenger group, original allowed/forbidden vehicle sets, priority,
or all vehicle capacity/skill/passenger/fuel-coefficient/shift/end fields. Those
are available in immutable ledger definitions and must be compared as unchanged
pass-through fields, after the explicitly declared native effective-state
transformations. Otherwise equal projected fields could hide a lost eligibility
or passenger policy. Likewise initial visited history and input fixed-start
configuration have no ledger immutable-model fields: the supported pristine seed
exports empty visited history and an explicit false original fixed-start flag;
the residual must then show native's observed fixed start.

Maintain separate result columns:

1. **Parse / native model+prepare validation**: native accepted this request and
   produced this residual, or preserved its actual error.
2. **Independent execution/provenance validity**: original ledger replay,
   loading attestations, immutable definitions, transaction continuity,
   revelation ordering and exact snapshot comparison passed, or failed.
3. **Residual comparison**: all declared fields and mappings agree, an expected
   current projection omission is observed, arithmetic overlap is unsupported,
   or there is an unexpected mismatch.

Native prepare checks observed fuel range but does not derive it from prior fuel,
travel/refuel/idle history (`dynamic.rs:207–224`); history only constrains stop
count from below and visited locations by containment (`dynamic.rs:518–527`).
It checks local location/start-clock consistency, not physical continuity from a
previous observation (`dynamic.rs:528–541`). Depot cargo with matching original
initial load can be supplied onboard without a loading attestation
(`dynamic.rs:253–258`, 315–335). These are reasons to preserve column 2 even if
native preparation accepts a forged request. Native acceptance is not a claim
that it independently authenticated odometer, cargo, forecast or telemetry.
Completed history validation checks stable IDs, original place index, departure
order/upper bounds, precedence and load accumulation; it does not replay the
historical travel/window/service/fuel path (`dynamic.rs:265–313`). Actual onboard
capacity/passenger-policy checks at 342–367 also do not constitute the ledger's
original loading provenance or a full historical skills/eligibility replay.
Native cancellation of a fully completed job also has a broader local acceptance
path: the empty-remaining branch runs before active/required cancellation checks
(`dynamic.rs:393–415`). Ledger `expose()` rejects cancelling any owned job,
including a completed owner (`oracle.py:984–988`). Treat such a request as outside
the ledger's accepted event profile; do not mutate its history to obtain parity.

`verify_replan()` calls `prepare()` again (`dynamic.rs:803`) before future route
replay and compares serialized residuals (`dynamic.rs:810–815`). This is a
strong result/request consistency check; it is not an independent world-history
compiler. Native `verify` checks future static load/fuel/locks/ride/constraints
from the supplied residual. Neither can restore missing loading provenance.

## Arithmetic and forecast overlap must be explicit

Ledger arithmetic is exact Fraction; native arithmetic is binary64 with EPS
`1e-6`. Exporting a decimal approximation of every Fraction and asserting equality
is invalid. The first exact-comparison subset should require all exported scalar
values and independently expected residual arithmetic to be exactly representable
as finite binary64, with nonzero cargo/load changes well clear of EPS and no
near-EPS comparison boundary. Record and reject unsupported values before native
serialization. Do not alter a ledger fixture to make its values convenient.

Even representable inputs do not prove every travel/fuel primitive stays exact:
native divides idle rates by 3600 and driving rates by 1000. A prepare-only test
compares already independently observed fuel without rerunning travel, so such
fuel must be exactly representable at its exported boundary; this is not proof
of complete exact equality between the native and ledger travel integrators.
Non-dyadic values can later have a separately declared numerical-error test,
retaining rational references and raw bits. They cannot be quietly folded into
an exact comparison with a new tolerance after a failure.

Native forecast fields have no forecast revision ID, release timestamp, event
ordering or started-transaction hash. `Provenance` contains source strings,
optional `valid_until_s` and `require_horizon_coverage` (`model.rs:105–113`).
Conditions contain a source, but native validation does not authenticate it or
prevent unreleased future data. Preserve these facts in the external envelope;
ledger column 2 checks them. Its forecast permits a horizon shorter than an
original vehicle's whole shift provided actually replayed travel stays within
the forecast; native `require_horizon_coverage=true` requires every original
shift end to be covered (`model.rs:756–765`). First fixtures already use horizon
1000 and matching shifts; predeclare horizon coverage or report unsupported
coverage, rather than set the flag false only when validation rejects.

`prepare()` clones current matrix/conditions and does not replay old completed
legs under the new forecast. Fixture 09 should therefore compare unchanged
actual boundary facts plus changed future matrix/conditions. No native field
represents a partially traversed old-forecast arc; a safe drain is mandatory.

## Fixed first fixtures, derived from the existing suite

These are **proposed**, unexecuted diagnostic comparisons at named existing
checkpoints. Freeze the complete list and inputs before any frontend execution;
do not pick positive checkpoints after seeing native behavior.

| Existing test | Checkpoint / independently expected comparison |
| --- | --- |
| 01 | After hold to 5: location S, distance 100, no customer completion, loaded owner/cargo retained, activation 0, fuel 39/4. Compare each existing forged observation separately; ledger rejects it even if a locally valid native request can pass prepare. |
| 02 | After drain B=10: no midpoint export; current B, distance 100, completion departure 10. Reject an open-transaction export. |
| 03 | Common B=20: both availability clocks 20, actual completions 10/20, both owner/vector loads retained and earlier holding fuel paid. |
| 04 | After pickup departure 3: delivery only, owner v, initial seats 1, already_onboard true, no remaining ride scalar, original place 1 -> residual 0, windows `[5,6]`, `[10,11]`. The lock-remap extension described above is a new fixed finite fixture, not a result of existing test 04. |
| 05 | After partial drop: only drop2, owner v, required, initial `[1,3]`, no residual precedence edge referencing removed activities. Transfer/cancellation remains invalid. |
| 06 | After two customers plus refuel: max_stops 0, visited C once, max_places remains lifetime 1, fuel 10. Refuel must not become a customer completion. |
| 08 | After B=20: original activation 0, fixed start 20, remaining duration 0. Early drain at 4 keeps unstarted location A and activation null; no fabricated departed state. |
| 09 | After old transaction drains at 10 and releases a/b: exact old physical/completion facts, latest exposed forecast only, no unrevealed `not-revealed` job. |
| 10 | After complete refuel at B=5: no customer completion or place consumption; fuel 10, original activation clock retained. Partial refuel export remains unsupported. |
| 11 | After releasing real pickup/depot demand and attesting only idle cargo: departed v has depot_loading_allowed false, idle loaded owner is pinned, unstarted pickup remains zero-initial and unowned. |
| 12 | Loaded male owner retained with policy fields unchanged. Forged erased cargo must fail independent provenance comparison; conflicting onboard groups can also fail native prepare. |
| 13 | After infeasible future forecast and rejected plan: physical snapshot and onboard required drop remain exportable; preparation may succeed even though no feasible future route exists. No optimizer feasibility claim follows. |
| 16 | Before first execution: preserve the explicit commitment projection mismatch. After first execution: original place 1 is completion history, owner v, remaining second lock. Test inherited-lock mode separately only under its original-required precondition. |
| 19 | Ended vehicle after two distinct zero-distance customer nodes: two completed activities and visited IDs A/B, zero distance, unavailable dispatch cap 0; do not deduplicate places geometrically. |
| 15, 20–23 | Rejected stale/malformed publication or invalid loading changes no actual physical/provenance inputs. Failed-world case 22 and exhausted-world case 18 must not export a new safe snapshot. |

Tests 07/17 principally check scalar travel arithmetic; they do not become native
world/residual equivalence tests automatically. Test 17's positive-distance,
zero-time arc is explicitly rejected as a native world. Test 14's idle-CVRP
enumeration is still not an adapter certificate. No HGS/FILO operational warm
comparison is enabled by this diagnostic: their existing interfaces cannot
encode this full onboard/provenance/multi-activity/locked/traffic/fuel profile.

## Next evidence needed

Root must first finish and reap the currently owned measured campaign, then
issue a separate source/fixture/build/test GO. Before any native quality campaign,
the diagnostic needs frozen-source prefix/import proof, build/Clippy evidence,
first focused positive and adversarial comparison logs, raw float/map fixtures,
and explicit handling of the currently known commitment metadata mismatch.
No performance result, native integration, optimizer improvement, large-fleet
acceptance or operational dispatch claim follows from this document.
