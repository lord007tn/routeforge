# Next warm projection change: carry accepted job commitments into residual constraints

2026-10-17. Source-only proposal. No imports, helpers, tests, compiler, native
optimizer or Git ran. This document and a new isolated candidate directory are
the only owned paths; accepted oracle/native sources remain untouched.

The next change should make the ledger residual express the job assignment and
required-service consequences of an accepted, still-unexecuted commitment.
This is a concrete omission at an already supported safe boundary. It prevents
literal comparison of locked residual jobs even with zero load, exact arithmetic
and no moving-edge ambiguity. Native preparation already implements these
consequences; this proposal changes the independent ledger projection only.

## Original and candidate mapping

The accepted oracle stores remaining accepted prefixes at `oracle.py:904`, and
consumes their heads only when the corresponding customer transaction executes
at 815–825. `residual()` emits those prefixes on vehicles at 1109. Its job owner
and required flag at 1087–1092 use only actual `_owners` and immutable required
IDs. Acceptance does not establish actual loading or completed service.

Native `dynamic.rs:617–645` separately maps each remaining locked activity,
checks its place and vehicle eligibility, sets its job's allowed vehicle IDs to
the committed vehicle and inserts the job into required IDs. Actual owner/onboard
restrictions were already added independently at 431–447.

The candidate keeps `owner` as the actual physical owner and adds
`committed_vehicle` and `allowed_vehicles` to each remaining ledger job. The
latter maps to native residual `allowed_vehicle_ids`; it preserves the original
allowed tuple when neither ownership nor commitment pins the job. A pin produces
the singleton tuple after checking original allowed/forbidden IDs. Other vehicle,
place, skill, passenger and capacity constraints remain separate original rules.

| Residual fact | Candidate rule |
| --- | --- |
| `owner` | Original actual owner; unchanged by accepting a prefix. |
| `committed_vehicle` | Vehicle appearing in the remaining accepted prefix for that job, or null. Multiple activities on that vehicle are one pin. |
| `allowed_vehicles` | Original allowed tuple/null, narrowed to the actual/committed vehicle when pinned. Conflicting pins or original ID eligibility reject. |
| `required` | Original required OR actual owner exists OR remaining commitment exists. |
| `initial`, `already_onboard` | Exact original existing physical-cargo rules; never derived from commitment. |
| Vehicle `commitments` | Exact remaining activity order and original place indices; unchanged. |

Do not merge committed ownership into `_owners`: doing so would fabricate an
execution/loading event and could replace an unexecuted job's original initial
load with zero. No snapshot, record, publication, loading, cancellation, drain,
future replay or native preparation policy changes are needed.

## Tiny independent counterexample

Use the existing fixture16 at `test_oracle.py:415–438`: vehicles `v` and `other`,
optional zero-initial-load job `j`, two zero-change visits, first original place
index1 at B, second place0 at B. Accept `v`'s route and both prefix entries, then
observe before execution. The expected constraints follow directly from the
accepted promise:

- Actual owner null, initial `(0,)`, onboard false, no completed service.
- Committed vehicle `v`, allowed vehicle IDs exactly `(v,)`, required true.
- Prefix exactly `[(j,one,1),(j,two,0)]`; no switch of vehicle, order or place.
- Publishing the same work on `other` rejects without changing physical facts
  or the retained commitment; the current ledger already enforces that rule.

The old residual instead says required false and has no allowed-vehicle field.
After first execution, actual owner becomes `v` even though load remains zero;
the second lock remains. After all activities complete, the job disappears from
the residual. Neither transition should invent cargo.

## Smallest implementation and first checks

Create `results/competition-round5/warm-ledger-commitment-v2/` with an exact copy
of accepted `oracle.py` changed only inside `residual()`, an exact unchanged copy
of all23 original tests, a separate focused test file and a source contract.
The implementation needs a local remaining-job-to-committed-vehicle map and the
small metadata change above. No adapter/frontend, native private wrapper,
optimizer call, place-map instrumentation or benchmark framework belongs here.

Focused cases must bind: fixture16 before execution and after zero-load service;
actual multi-resource onboard cargo plus a lock; wrong-vehicle publication;
an allowed release preserving locks; cancellation of a free job; rejection of
cancelling a locked job; and unchanged optional/original-required eligibility.
Expected values should be literal constraints, not output from native prepare.
Rejected world events remain terminal in this ledger: do not manufacture a new
safe residual after their failure. Keep every original test assertion unchanged.

This change closes one projection omission. It does not provide mid-edge state,
partial service, telemetry provenance, a native residual exporter, exact
binary64 overlap or HGS/FILO operational equivalence. Valid moving-world
comparison still starts at the existing drained common safe boundary.

## Source identities read for this proposal

| Source | SHA256 |
| --- | --- |
| `results/competition-round5/warm-ledger-oracle/oracle.py` | `82ebbbd20dde345b71f6fd3735679265013637e6a040c7dad0568e8a79a57ac6` |
| `results/competition-round5/warm-ledger-oracle/test_oracle.py` | `ddd6a795f594a3a8055623d4e9d6c221995b9bb6d0e7a8744c754be6221477be` |
| `engines/routeforge-v3/src/dynamic.rs` | `266ad7dcdd8b0543a7e5b4278ec62b84352ff227ab9d846850b5d2bdff652b8b` |
| `research/round5-warm-projection-adapter-audit.md` | `70cb862dd2783fcf14989f67ab75f6a213163398c91f155195b62d50ffe2e777` |

These are file-read identities, not executed source bindings. Root owns the
candidate freeze, exact diff/base verification and any first correctness GO.
