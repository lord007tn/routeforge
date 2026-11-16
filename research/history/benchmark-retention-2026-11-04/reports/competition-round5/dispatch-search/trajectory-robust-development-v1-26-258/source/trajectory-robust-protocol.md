# Scenario dominance development screen

Source registration, 2026-10-18. Execution awaits root QA, a frozen source
checkpoint and reference preflight. This registration contains no measured
quality or speed claim. The previous cache screen's parent regressions remain
retained; this screen cannot replace them.

## Policy and mathematical boundary

The new `trajectory-robust` mode keeps the existing four sampled remaining-day
worlds, two transaction passes, nomination order, feasibility rules and route
cache. For world `s`, define `J_s = C_current + C_future_s`. A transaction that
improves the existing mean objective is accepted only when every `delta J_s`
is nonpositive and at least one is strictly negative. The current-cost change
is included in all four comparisons. This is a paired-scenario dominance
guard over these four forecasts; it does not prove improvement in an
unobserved world or worst-case robustness.

The public request is unchanged. Opt-in native `--trajectory-robust` calls
`trajectory::solve_robust`; default `--trajectory-stdio`/`solve` preserves the
existing trajectory policy. Only robust output adds `robust` metadata with
policy `paired_scenario_dominance_v1`, `checked_mean_improving`, `rejected`,
`rejected_toggles`, `rejected_swaps`, `rejected_by_world[4]`, `accepted`,
`initial_scenario_costs[4]` and `final_scenario_costs[4]`. Python admission
independently replays both scenario vectors and all ten initial/final model
covers. It checks directed clocks, departures, releases, latest dispatch,
capacity, exact coverage, costs and accepted transaction counts. Final
scenario costs must be elementwise no greater than initial costs.

Completed candidate receipts use policy and planning profile
`trajectory-robust`, status `native_trajectory_robust`, and artifact stem
`trajectory-robust`. Exact nonnegative integer work counters satisfy
`checked_mean_improving = accepted + rejected`,
`accepted = accepted_transactions`, and
`rejected = rejected_toggles + rejected_swaps`. Each per-world rejection count
is at most `rejected`; their sum is between `rejected` and `4 * rejected`.
A rejected mean-improving transaction has at least one adverse world; one
transaction can be adverse in several worlds.

## Reference and source freeze

Reuse the uncached seed22 native binary with SHA256
`dfbcd1d751306d25b0aadd7d6fd17da61f190934f9b535557450414c7e61b0db`.
Both literal seed22 summary pins and both old source/binary closures must
pass before any work. Under `results/competition-round5/dispatch-search/`:

| Summary | SHA256 |
| --- | --- |
| `trajectory-development-v1-22-258/summary.json` | `db98e3ba47c828b96e8bee17c3d47a78a20159df577fa6de009d3247ea4e9841` |
| `trajectory-development-v1-22-458/summary.json` | `6d34fd49eb4db53e6f4b9918a3038a006236f311cd8d5b05cdec109fffe130db` |

Current native source keys must equal the archived keys. Exactly
`native/src/trajectory.rs` and `native/src/main.rs` may differ from seed22.
Cargo files and other native files stay identical. The freshly built native
binary must differ from the old reference. Source review and native tests
must establish that default trajectory semantics remain unchanged; sharing
a binary alone does not establish that fact.

The declared existing Python changes relative to seed22 are `benchmark.py`,
`native_columns.py`, `test_native_columns.py`, `controller.py`, `trajectory.py`
and `test_trajectory.py`. Required added evaluation files are the three
registered cache screen files and the three robust driver/protocol/test
files. Any other addition, deletion or modification rejects preflight.
Official environment sources, original inputs and HGS remain pinned to
seed22. HGS SHA256 is
`7ace54f0a2dd5f7211963fa955361e0f83256bb8ebdb4e24129518f3cb3f9361`.
This allowlist describes the intended opt-in policy and its evidence; it is
not authorization to change forecasts, transport or the default model.

Each case copies current executed source, old native Cargo/source, both
seed22 summary bytes, original input, HGS, new native and old native binary.
Only new frozen binary copies receive Linux executable permissions; original
archives remain intact. Bind every completed native receipt to its arm's
actual binary SHA. No saved actions or optimized plans initialize episodes.
The separate cache equivalence diagnostic is not part of this runtime
closure and supplies no additional measured outcome here.

## Eight declared outcomes and equal budgets

Fresh world seed26 uses aggregate root `trajectory-robust-development-v1-26`
and case roots `...-258` and `...-458`. Profile is `trajectory-robust-v1`.

| Original instance | Ordered row labels |
| --- | --- |
| `ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt` | `lookahead`, `cache_parent`, `trajectory_parent`, `due_neighbor` |
| `ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt` | `due_neighbor`, `trajectory_parent`, `cache_parent`, `lookahead` |

All three joint arms use actual controller policy `lookahead`.
The candidate row `lookahead` uses `trajectory-robust`; `cache_parent` uses
default `trajectory` with the exact same newly built native binary;
`trajectory_parent` uses default `trajectory` with the frozen old uncached
binary. Force `DISPATCH_COLUMNS_BINARY` separately for each episode.
`due_neighbor` is unchanged HGS; its recorded old estimator override is
unused. All four arms use identical HGS and independent fresh episodes.
The default cached control separates the guard's effect from the compiled
native layout; the frozen uncached control retains the historical policy.

All arms use CPU16, one worker, solver seed1, strict 3 s from observation
through complete action flush, 300 ms total planning and the unchanged HGS
deadline at observation start plus 2.65 s. Forecasting, serialization,
native process I/O and work, admission, persistence and hashes all share the
planning allowance, including its 8 ms native finalization and 40 ms Python
response reserves. Preserve existing 150 ms native and 200 ms submission
reserves around HGS. No extra estimator workload or address-space cap is
introduced. Retain process wall/CPU time, submissions and reported RSS.
Independently replay actual actions against original revealed worlds and
require identical revealed streams across all arms.

## Retention and decision

Run global reference/source preflight before any episode. Record
`robust_reference_preflight` in aggregate and cases, with all seven source,
official, HGS and new/old native identity fields. Require all identities to
match across cases and source/input/binary postflight to pass after each
case and at aggregate completion. Drift fails the declared screen.

Retain all eight outcomes, including losses and invalid completed cases.
Known terminal owned work permits the second case even after a first-case
failure. Missing terminal evidence or a surviving owned process group stops
later work with `failed_incomplete_screen_no_expansion`. Root's durable
supervisor retains the plan, owned identifiers, stdout/stderr and terminal
receipt. Preflight failure launches no episode and records
`failed_reference_preflight_no_work`; malformed, incomplete declared
evidence or identity drift gives `failed_declared_screen_no_expansion`.
Individual case decisions remain
`case_record_only_await_eight_outcome_aggregate`.

Each candidate row records `robust_work`: `completed_epochs`,
`checked_mean_improving`, `rejected`, `rejected_toggles`, `rejected_swaps`,
`rejected_by_world[4]` and `accepted`, aggregated over completed robust
receipts. A valid zero-work or explicit-fallback episode remains retained
but cannot count as exercising the new guard. `native_policy_exercised`
requires positive completed epochs, checks, accepts and rejections, plus an
accepted transaction that actually changed the dispatch assignment.

The aggregate recomputes strict candidate wins versus due-neighbor in both
cases and requires actual guard exercise in both. Failure records
`stop_no_both_case_algorithm_quality_win`. Separately, neither candidate
episode may cost more than either its cached or uncached parent. Record
both parent deltas and both non-degradation gates; equality is allowed.
A parent regression after the quality gate passes records
`stop_parent_regression`. All eight valid, independent replayed outcomes,
both due wins, guard exercise and both parent gates permit only
`review_only_no_automatic_confirmation`, subject to root review and later
saved-evidence audit. There is no automatic promotion or expansion.

This is a new world seed on reused 258/458 road catalogues with fresh-depot
directed time-window deliveries and an unlimited fresh fleet. Sampled day
request counts can differ from catalogue size. It does not establish 5k–10k
dynamic performance, moving/onboard fleets, rich passenger/cargo constraints,
traffic, weather, 10k vehicles or state-of-the-art superiority.
