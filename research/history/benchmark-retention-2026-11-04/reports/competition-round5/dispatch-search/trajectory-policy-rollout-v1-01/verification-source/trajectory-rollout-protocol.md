# Canonical nonanticipative rollout: fixed offline experiment

2026-10-18, orchestration base `33afdb0`, following the tested evaluator at
`176b1d7a`. This is a separate offline value diagnostic, not a production ranking
change or a claim of measured benefit. Root ran 60 regular Rust tests and 12
Python admission tests; all pass, as do formatting and strict Clippy. Logs are
`trajectory-rollout-{rust,python,fmt,clippy}-attempt01.log` in this directory.
**No saved-suite rollout values, timings or HGS teacher results exist yet.**
The newly authored exporter, serialized launcher and independent finalizer are
registered below. Their sixteen focused fixtures await root's execution; source
readiness is separate from an admitted complete experiment. The evaluator,
production default response and production native executable are unchanged.

## Value definition

For a sorted observed dispatch set D preserving all mandatory current jobs,
build its current cover canonically at actual epoch 0. In sampled world s,
initialize the pending queue with the original observed jobs not in D,
preserving release 0, and that world's synthetic arrivals at their original
release epochs. Ignore the duplicate observed optional copies in the old
future encoding; do not rewrite the original jobs' releases.

For each future epoch e from 1 through H:

1. Expose only pending jobs with release at most e.
2. Apply the existing public `due_neighbor` policy to that revealed prefix.
   At the final epoch, force every pending revealed job.
3. Construct the selected cover at **actual departure e**, remove exactly
   those identities, and continue to the next epoch.

```text
V_pi(D) = C_canonical_current(D) + (1/4) sum_s C_rollout_s(D)
scaled_value = 4*C_canonical_current(D) + sum_s C_rollout_s(D).
```

Every future epoch contributes a complete record, including empty epochs.
Every original deferred or synthetic job must be served exactly once per
world. Duplicate physical locations remain distinct request identities.
The constructor is a deterministic function of request attributes, epoch
and selected identities; it receives no old accepted route rows. This
removes accepted-route-history dependence from the value definition.

The old `F=4*C_current+sum(C_future)` remains a captured reporting value only.
Its covers can use unrevealed future jobs jointly and depend on accepted row
edits. New rollout rows must never be passed to the old `_admit`, whose
departure contract is max(release), rather than actual epoch e.

## Exact prefix policy and constructor

The policy source is
`results/competition-round4/dynamic-search/euro_round3.py::due_neighbor`,
installed by `engines/route-master/euro_pool.py`. The original due set is
fixed for the selection call. An optional job is selected if its combined
demand with an original due job fits capacity and either feasible pair order
has detour at most `.35 * direct`. Selected optional jobs never become new
due anchors. Preserve the reference's binary64 `.35` multiplication and
its inclusive comparison, rather than silently changing boundary arithmetic.

The reference pair policy starts at zero in windows relative to the current
epoch. In original-relative seconds its pair clock starts at `3600*e`.
Actual route feasibility is independently stricter: departure is
`max(depot_window[0],3600*e)+depot_service`, every job satisfies
`release<=e<=latest_dispatch`, and capacity, service starts, windows and depot
return are fully replayed. This distinction preserves the existing selection
rule while respecting depot opening/service in actual routes.

Use the unchanged three constructor sort orders, descending release primary
key, 16-owner nearest nomination and `(signed delta,owner,gap)` tie order.
Retain the first constructor on equal total cost. Every route uses actual e.
Existing `Route::new`/insertion caches may be used only with that fixed
departure and every inserted release at most e. The changed-release fallback
to old canonical replay is explicitly guarded out. Materialize and replay
the chosen insertion at actual e before keeping it. No deletion or old edit
helper may backdate a route to max(release).

The Python checker uses independent full scalar replay at **every candidate
gap**, reconstructing the same deterministic three-order constructor without
the Rust cache. It checks the final canonical rows, not only feasibility and
reported cost. That expensive offline check is intentionally outside the live
300 ms planning budget and is not a speed comparator.

## Separate response and diagnostic input

Production `Request`, the default 19-field response and native executable
are unchanged. The new Rust child module is registered only with `#[cfg(test)]`.
Its output schema is `trajectory-policy-rollout-v1`, policy
`due_neighbor_035_prefix_v1`, with fields:

- `dispatch`, canonical `current`, exactly four `worlds`, `current_cost`,
  `world_costs`, integer `scaled_value`, `horizon`, and `complete=true`.
- Each epoch records `epoch`, sorted revealed `available_ids`, `selected_ids`,
  `deferred_ids`, routes and driving cost.
- Each route records jobs, `actual_departure_epoch`, `depot_departure_s`, every
  visit's arrival/service-start/departure/load, return clock and driving cost.

The Python admission reconstructs prefix membership, exact due selection,
canonical rows, scalar clocks, complete epoch coverage and all sums. It
rejects old row schema, boolean numeric fields, unknown/unrevealed/repeated
identities, missing work, late/backdated departures and malformed values.

The ignored Rust filter is
`trajectory::rollout::saved_common_state_rollout_values`. It requires explicit
`TRAJECTORY_ROLLOUT_MANIFEST`, with input schema
`trajectory-policy-rollout-input-v1`, `cases` in frozen order, and each case
containing `id`, relative `request_path` and one to three distinct candidate
objects with `labels` and sorted `dispatch`. Inputs keep original request
bytes and `work_ms` unchanged. Each pure evaluator receives a separate
nonbinding 30 s deadline; this is an offline functional allowance, not the
live planning budget. It emits `TRAJECTORY_ROLLOUT_VALUE` records with a
separate `trajectory-policy-rollout-result-v1` envelope, case/candidate binding,
output or error, and observed elapsed nanoseconds. Candidate evaluation
errors are emitted and counted; no partial value is admitted. A failed
candidate causes the ignored test to fail after retaining available records.

Twelve regular Rust fixtures and twelve Python fixtures are authored for
waiting with max(release)<actual e, poisoned unrevealed tails, fixed due
anchors, nonmetric latest-dispatch bounds, asymmetric travel, depot opening/
service, duplicate physical identities, empty/final epochs, exact clocks,
canonical rows and initializer-history independence. Rust also checks an
already expired deadline and every fixed-e insertion gap against scalar replay.
The root-run logs above cover the regular evaluator and admission fixtures.
They do not establish a complete saved-suite experiment or value improvement.

## Registered six-case saved-suite experiment

The one fixed fresh root is
`results/competition-round5/dispatch-search/trajectory-policy-rollout-v1-01`.
No automatic retry, replacement root, seed search or live promotion is allowed.
The source helper is `trajectory_rollout_experiment.py`; its only phases are
`prepare`, `run`, and `finalize`. Root alone executes them and serializes all
workloads. A failed or unknown owned process is inspected and retained before
any further work. There is no teacher in this experiment.

Predeclare all epochs from these six case archives, without choosing only
the losing case or looking at realized later arrivals/day costs:

| World seed | Catalogue sizes | Saved profile |
| --- | --- | --- |
| 27 | 258, 458 | `trajectory-timebox-development-v1-27-{size}` |
| 28 | 258, 458 | `trajectory-timebox-confirmation-v1-28-{size}` |
| 29 | 258, 458 | `trajectory-timebox-confirmation-v1-29-{size}` |

Literal case-summary pins remain in `trajectory_rollout_value.py::CASES`.
Preparation checks and hashes all captured source, official, native, original
input and binary closures, plus every artifact in both mean arms. It copies
the relevant raw evidence and provenance into the new archive. This hashing
does not turn later realized arrivals or day costs into value inputs.

Every case contributes six scheduled epoch pairs: epochs 1..6 for catalogue258
and epochs0..5 for catalogue458, in seed-major order. All36 pairs appear in
`inventory.json`, including missing files, malformed receipts, terminal,
incomplete, resource-ineligible, nonmatching-observation and nonmatching-request
reasons. A completely excluded inventory is still persisted; preparation returns
failure and native launch is forbidden. No epoch is selected by realized score.

Eligibility requires both receipts' default mean/native completion, strict
integer exit0, exact binary and request hashes, attempted/reaped real child with
no timeout, declared .30s and observed finite nonnegative planning time at most
.30s, and resource-valid flags. Both default19-field outputs' ten old covers and
F sums are independently replayed against their original requests. Receipt model
and native fields/costs must agree. The observation bytes must be identical and
all parsed request fields except `work_ms` equal.

Freeze the **cached arm's exact original request bytes**, including its unchanged
`work_ms`, by fixed rule. Deduplicate initial, parent-final and cached-final sets
in that order. Keep every alias and every captured ten-cover F record, including
both initial records. No optimized old row enters the rollout input. Candidates
sharing a dispatch set receive one canonical evaluation, independent of accepted
row history. The manifest contains only case IDs, exact request paths and
candidate labels/dispatch identities.

Before launch, capture current native sources, evaluator/checker/driver/tests/
protocol, detached launcher, exact manifest/inputs and a copied optimized Rust
library-test executable. `trajectory-rollout-release-build.jsonl` must begin with
the root-authored `trajectory-rollout-build-source-pins` record for the complete
native source closure and end in successful `build-finished`. Its one
`dispatch_columns` lib-test artifact must have test=true, opt_level3 and debug
assertions=false. The source pins must equal the captured current sources; keep
the build stderr too. Current native sources must equal each original cached
archive, except the exact `#[cfg(test)] mod rollout` registration and new test-only
rollout child. The production executable must retain SHA
`c8f1e5180da6f501a9e865278a959cd21f8254f2305d8eb329e7fda3a0619255`.

The run helper must itself be on Linux CPU16. It launches the existing detached
screen with exact command: single-worker environment (`OMP_NUM_THREADS`,
`OPENBLAS_NUM_THREADS`, `MKL_NUM_THREADS`, `RAYON_NUM_THREADS` all1), GNU time,
taskset CPU16, the frozen test binary, `--ignored --exact
trajectory::rollout::saved_common_state_rollout_values --nocapture
--test-threads=1`, and `TRAJECTORY_ROLLOUT_MANIFEST` pointing to the frozen input.
No production library/module is imported. Root is responsible for excluding
other workloads; the helper does not claim to detect unrelated CPU use. The
prelaunch receipt binds exact plan bytes and command; finalization checks that
binding, every original/copied hash and the complete manifest/inventory counts.

After terminal receipt and absence of live members of the original owned process
group are proven, retain all eight supervision artifacts and GNU resource data.
Missing, duplicate, malformed, unexpected and explicit failed native outcomes
remain errors. Keep one admission row for **every** declared candidate, even on
failure. Native nonzero exit is never upgraded by partial output. Store original
native stdout/stderr, extracted records, independent admission, full inventory,
summary and an exact all-files SHA index (excluding only the index itself).

`admit_rollout` reconstructs every admitted current/world/epoch cover and canonical
gap decision independently. This expensive Python work happens **after** the
native process and outside every native evaluator's30s clock. Its elapsed time
is separately recorded. Native per-candidate timing and whole native-process
wall/user/system/RSS are descriptive offline resources, never a live300ms claim.
Every expected candidate must be admitted and all identity/resource/supervision
checks pass for `complete_independently_admitted`; otherwise the summary retains
`failed_diagnostic_evidence` and stops.

The report compares captured old F and canonical V_pi ranks only within each
common state, retaining each F when route histories differ. Ties and pairwise
disagreements are explicit. These are disagreements between two sampled value
definitions, **not** accuracy against realized arrivals, evidence that one policy
is better, or a new optimization result. No HGS teacher or day-score comparison
is included.

Root's commands, in sequence after the source tests pass:

```text
python -B engines/dispatch-search/verification/trajectory_rollout_experiment.py prepare
taskset -c 16 python -B engines/dispatch-search/verification/trajectory_rollout_experiment.py run
# After the detached command is terminal and its owned group is absent:
python -B engines/dispatch-search/verification/trajectory_rollout_experiment.py finalize
```

## Optional HGS teacher: not implemented yet

Root may later explicitly authorize a separate teacher run, only after the
cheap rollout's complete suite is admitted. For every candidate and selected
prefix epoch, use the same due-neighbor policy, seed 1, one CPU 16 worker and
50 ms nominal HGS routing call. Preserve the constructor floor. Fold actual
depot departure/opening/service into the static projection, and independently
replay the returned rows against original windows/releases/latest bounds.
HGS may see only currently selected prefix jobs. A teacher result cannot alter
future selection using unrevealed jobs. Charge and retain projection, spawn,
collection, cancellation/reaping and admission separately; nominal 50 ms is
not a measured hard cap. Any OS overshoot remains explicit offline resource
evidence, with no overlap into a live 300 ms planning claim.

No production reranking, new live screen or superiority claim follows source
readiness. The finite four due-control wins and parent loss remain retained.
New value fidelity still requires the admitted complete diagnostic,
teacher evidence if authorized, and a separately registered fresh matched
screen. No 5k–10k dynamic, 10k vehicle or rich-policy scale claim is made.
