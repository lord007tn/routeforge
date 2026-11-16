# Frozen mean trajectory confirmation

Preregistered before execution, 2026-10-18. Root explicitly reviewed the
audited seed 27 development results and authorized this separate confirmation.
The two development wins do not authorize automatic scale expansion. This
confirmation freezes the runtime, algorithms and resource policy used there.
It tests new world seeds on the same two road catalogues.

## Twelve fixed outcomes and fresh roots

The aggregate root is `trajectory-timebox-confirmation-v1-28-29`. The four
case roots are `trajectory-timebox-confirmation-v1-{seed}-{size}` for exactly
the schedule below. All five roots must be absent before any work begins.
No alternative name, repeated attempt or automatic seed expansion is allowed.

| World seed | Catalogue | Ordered row labels |
| --- | --- | --- |
| 28 | `ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt` | `lookahead`, `trajectory_parent`, `due_neighbor` |
| 28 | `ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt` | `due_neighbor`, `trajectory_parent`, `lookahead` |
| 29 | `ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt` | `due_neighbor`, `trajectory_parent`, `lookahead` |
| 29 | `ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt` | `lookahead`, `trajectory_parent`, `due_neighbor` |

Cached mean and due-neighbor each lead twice; the uncached parent stays in
the middle. All four cases contain the three arms,
for twelve declared outcomes. Profile and benchmark mode are respectively
`trajectory-timebox-confirmation-v1` and `trajectory-timebox-confirmation`.
Actual controller policy is `lookahead` and actual planning mode `trajectory`
for both mean arms. Due-neighbor uses unchanged HGS. Registration is:

```json
{
  "world_seeds": [28, 29],
  "declared_suite_outcomes": 12,
  "required_candidate_wins": 4,
  "reference_native_sha256": "dfbcd1d751306d25b0aadd7d6fd17da61f190934f9b535557450414c7e61b0db",
  "candidate_native_sha256": "c8f1e5180da6f501a9e865278a959cd21f8254f2305d8eb329e7fda3a0619255"
}
```

Per-case and aggregate records use `confirmation_registration`. The aggregate
declares twelve outcomes; each case declares three. No old actions, native
outputs or optimized plans initialize these new episodes.

## Seed 27 runtime and resource pins

Before any episode, verify both literal case summary hashes:

| Seed 27 summary | SHA256 |
| --- | --- |
| `results/competition-round5/dispatch-search/trajectory-timebox-development-v1-27-258/summary.json` | `119dce9a6ec44f59e057b19c55a17aec674562a7d109ce9ec983cc189e684412` |
| `results/competition-round5/dispatch-search/trajectory-timebox-development-v1-27-458/summary.json` | `485bc7f11152b088f41ac2bd4d934a91412f22e8b9955572dd6f1bb23d25bd98` |

Hash all captured Python, candidate/reference native source and Cargo,
official environment/controller, original input, HGS and both native
executables against those summaries. Current runtime/native/Cargo/official/
input/HGS identities must equal the captured seed 27 identities exactly.
Across seed 27 to confirmation, only `benchmark.py` and the evaluation helper
`trajectory_timebox_screen.py` may change. Exactly three source entries may
be added: `trajectory_timebox_confirmation.py`,
`test_trajectory_timebox_confirmation.py` and
`trajectory-timebox-confirmation-protocol.md`. Missing entries, additional
entries, runtime edits, source differences between development cases or
changed native binaries reject preflight.

The helper change adds keyword-only expected seed/profile/mode/preflight-key/
case-decision parameters. Its defaults preserve seed 27 behavior. The new
driver reuses that qualifier with explicit confirmation metadata, including
the same native schema, lifecycle and strict observed-resource checks.

Reuse the exact source-bound five-case real-child proof captured in seed 27,
including its script/result hashes and source map. Validate all five cases,
no skips, reaping, strict observed clocks, rejected late valid output and
malformed complete output hard error before HGS. Current wrapper/test/producer
hashes and archived proof bytes must remain identical. This proof uses real
isolated Python children with fixed sampler/floor fixtures and a checked
synchronous HGS stub. It does not prove native speed or unconditional OS
scheduling. Do not rewrite the proof to make preflight pass.

The shared `timebox_confirmation_preflight` object is identical across the
aggregate and all four cases. It preserves the original timebox reference
fields, `real_child_qa`, and the historical identity-only reference usage,
then adds `confirmation_development_seed=27`, `runtime_development_pins` and
`runtime_evaluation_changes`. Evaluation change values have `development`
and `confirmation` SHA fields. The old seed 22 identities remain checked
for source/input/binary provenance; known historical resource-ineligible
cohorts are not cleared by these identity checks.

Every new case copies the two pinned seed 27 summaries to
`source/timebox-development/development-258.json` and `development-458.json`,
and preserves the old reference summaries under `source/reference-estimator/`.
Copy current executed sources, original input, official sources, candidate
and reference native source/Cargo, HGS and both executables. Preserve the
unchanged real-child proof under `source/resource-preflight/`. Watch both
original and copied dependencies. Each case verifies postflight; the driver
also verifies the complete watched closure after all attempted cases and
requires identical executed source/binary identity maps across all four.

## Unchanged algorithm and observed budgets

One worker runs on CPU 16. Solver seed 1, four public sampled future worlds,
default mean objective, nominations, ties, two-pass bounds and HGS execution
remain frozen. Robust scenario dominance is disabled. Both mean arms use the
same repaired wrapper, with 40 ms response reserve and 10 ms charged launch
headroom; only the cached versus uncached native implementation differs.
No native rebuild, algorithm change or threshold tuning is part of confirmation.

Every outcome has a strict 3 s observation-through-complete-action-flush
limit. HGS keeps the observation-start plus 2.65 s deadline. Every mean epoch,
including fallback and terminal, must have finite nonnegative observed
`planning_elapsed_s <= .30`, `planning_resource_valid=true` and zero overrun.
Forecasting, serialization, hashing, request/output persistence, process
creation, communication, kill/reap and admission share that planning clock.
No cleanup or unfinished native work may overlap HGS. A fallback or an overall
action under 3 s does not excuse planning beyond .30 s.

Reuse the unchanged `trajectory_timebox_receipts` qualifier and exact
`timebox_work` fields for each mean row. Validate stages, cutoff, attempted/
reaped child identities, timeout/fallback consistency, terminal no-child
behavior, binary hash and default mean schema. Independently replay every
completed model's ten initial/final current/future covers and bind native
dispatch IDs to the actual executed actions. Recompute all row totals from
the full receipt population. Original-world replay and identical revealed
requests across all three arms remain mandatory.

## Retention and final gates

Global reference/resource failure records
`failed_confirmation_preflight_no_work` before any episode. A per-case
preflight rejection explicitly records zero executed arms, empty rows and
`postflight_identity_check=not_started`; it is retained as an invalid case
with no native work. Completed cases record
`case_record_only_await_twelve_outcome_aggregate`. A case may never promote
itself based on a partial suite.

Retain every completed losing or invalid outcome, then continue the fixed
schedule. If owned work is live or its terminal state cannot be proved,
record `failed_incomplete_screen_no_expansion` and stop later cases. No
replacement seed, alternative budget or silent retry is permitted.

The final validity gate requires all twelve outcomes, all four valid cases,
exact registration/order/seeds/resources, original-world and identity checks,
global postflight, and equality of executed dependencies across the suite.
Failure records `failed_declared_screen_no_expansion`. Separately require
four strict cached-mean cost wins against due-neighbor and actual changed
native assignments, or record `stop_no_all_four_algorithm_quality_wins`.
Then require cached mean cost no greater than uncached mean cost in every
case, or record `stop_parent_regression`.

Passing all gates records only
`confirmation_passed_review_only_no_automatic_expansion`. Root retains the
eight durable supervision files, terminal exit and absence of owned work,
then audits saved evidence and exact archived/index bytes independently.
No outcome is implied by this preregistration. The comparison is between
cached and uncached mean search under the same frozen repaired wrapper;
it is not a causal old-wrapper comparison. Reused catalogues and fresh seeds
do not establish universal or consistent superiority, 5k–10k dynamic stops,
10k vehicles, moving/onboard/committed fleet repair, gender/nonmixing cargo
policies, fuel, traffic or weather. HGS remains the real route kernel.
