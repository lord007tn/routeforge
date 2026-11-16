# Strict planning-timebox mean trajectory screen

Registered before execution, 2026-10-18. Fresh seed27 compares cached and
uncached default mean trajectory search using the **same repaired Python
wrapper**, plus unchanged due-neighbor/HGS. It does not compare old and new
wrappers or isolate a causal timeout-repair effect. Robust scenario dominance
is disabled. All earlier raw results and resource-ineligibility corrections
remain retained.

## Identity and resource preflight

The cached native executable is fixed to
`c8f1e5180da6f501a9e865278a959cd21f8254f2305d8eb329e7fda3a0619255`;
the uncached reference is
`dfbcd1d751306d25b0aadd7d6fd17da61f190934f9b535557450414c7e61b0db`.
Both run default `--trajectory-stdio` and the same mean objective, request,
four-world forecast, nomination/ties, two-pass bounds and output schema.
The cached executable contains an unused opt-in robust branch; the default
mode must emit no robust metadata. No native rebuild or new native algorithm
is part of this screen.

Reuse both literal seed22 summary pins from the cache/robust protocols to
verify source, original input, HGS and old native identities only. Their known
historical planning-cap failures are not cleared by this preflight. Record
`reference_usage=source_input_binary_identity_only_historical_resource_eligibility_not_inferred`.
Current native source keys must equal that reference closure; exactly
`native/src/main.rs` and `native/src/trajectory.rs` differ. All Cargo/other
native files remain identical. Current Python source changes remain limited
to the declared robust set: benchmark, native transport selector and its
tests, controller, trajectory wrapper and its tests. Require all cache and
robust registration files and exactly the three new timebox registration
files; unexpected additions, deletions or immutable changes fail preflight.

Before any quality episode, root must run
`verification/trajectory-deadline-real-child.py` serialized and retain its
structured stdout as `verification/trajectory-deadline-real-child-result.json`.
The schema is `trajectory-deadline-real-child-v1`; all five declared cases
`normal_valid`, `slow_start`, `hang`, `late_valid`, `malformed` must pass,
with no skip or source drift. Bind exact hashes of `trajectory.py`,
`test_trajectory.py` and the producer script. Every real child must be reaped;
observed fixture clocks must meet .30 s. Late valid output must be retained
but rejected without admission; malformed output must hard-fail before HGS.
These are real Python process lifecycle fixtures with fixed sampler/floor
data and a checked synchronous HGS stub. They are not native search speed,
actual HGS timing or a hard general-purpose OS scheduling guarantee.

Record `real_child_qa` with passed status, original script/result paths and
hashes, source map, declared cases and scope. Copy both files into each case's
`source/resource-preflight/` by original basename and watch originals/copies.
Copy all current runtime sources, old native sources/Cargo, both seed22
summary bytes, original input, HGS and both native binaries. No saved actions
or optimized plans initialize the episodes.

## Six fixed outcomes

Fresh roots are `trajectory-timebox-development-v1-27`, `...-258`, `...-458`.
Profile is `trajectory-timebox-v1`, benchmark planning mode
`trajectory-timebox`. Both mean arms have actual controller policy
`lookahead` and actual planning mode `trajectory`.

| Original catalogue | Ordered row labels |
| --- | --- |
| `ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt` | `lookahead`, `trajectory_parent`, `due_neighbor` |
| `ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt` | `due_neighbor`, `trajectory_parent`, `lookahead` |

The candidate uses the cached native copy, the trajectory parent uses the
uncached copy, and the due arm's recorded old estimator override is unused.
HGS, one CPU16 worker, solver seed1, world seed27, .30 s total observed
planning, 3 s observation-through-complete-action-flush, and the HGS deadline
at observation start plus2.65 s are common. Forecasting, request persistence,
binary hash, spawn/communication/kill/reap, output persistence and complete
admission share the same planning interval. No child may overlap HGS.

The repaired wrapper cuts child communication off .040 s before the planning
deadline and subtracts .010 s launch/persistence headroom from native work.
This reserve mitigates synchronous cleanup delays; the observed postcondition
remains authoritative. A fallback or terminal epoch over .30 s is invalid,
even if its actual action meets the overall 3 s deadline.

Every mean receipt must provide `planning_resource_valid=true`, zero
`planning_overrun_s`, and finite nonnegative `planning_elapsed_s<=.30`.
Record exact stage fields `prepare_s`, `binary_hash_s`, `request_persist_s`,
`spawn_s`, `communicate_s`, `cleanup_s`, `retain_s`, `admit_s`, `total_s`.
Each stage is finite/nonnegative and bounded by total; total fits observed
planning. An attempted child has a positive integer PID, `native_reaped=true`
and a boolean timeout flag. A completed result must precede its child cutoff;
a delayed launch with negative remaining cutoff can only become an explicitly
timed-out, reaped fallback. No child means PID/reaped/cutoff are null. Terminal
and pre-native fallback stages are null; a prelaunch wrapper fallback may
retain preparation/hash/persistence stages with no spawn/communication work.

Each mean row records `timebox_work`: epochs, attempted/reaped/timed-out
children, completed/fallback/terminal epochs and maximum observed planning
seconds. Derive these only from checked complete receipt populations. Bind
every completed native receipt to its arm's SHA, independently replay all ten
model covers and actual executed actions, and require the same revealed day
across all three arms. Accepted native transactions and a changed actual
dispatch set are required to count the candidate policy as exercised.

## Retention and gates

The global reference/resource check runs before any episode. Missing, stale
or failed evidence records `failed_reference_preflight_no_work`. Individual
cases retain `case_record_only_await_six_outcome_aggregate`; no per-case
promotion is permitted. Preserve all six outcomes, including complete losing
or failed cases; continue case2 after a terminal first-case failure. Unknown
terminal owned work stops later execution with
`failed_incomplete_screen_no_expansion`.

Source/input/binary/resource-proof postflight and between-case dependency
equality are mandatory. Invalid declared evidence or any observed overrun
gives `failed_declared_screen_no_expansion`; no control is exempt. Require
both strict candidate wins versus due-neighbor and actual changed native
assignments, or record `stop_no_both_case_algorithm_quality_win`. Separately,
the candidate may not regress against its uncached parent in either case;
a parent loss after the quality gate passes gives `stop_parent_regression`.
Passing permits only `review_only_no_automatic_confirmation` and later audit.

Root retains all eight durable supervisor files, terminal state and absent
owned work, then stages exact raw bytes and runs saved-evidence/index audits.
No old archive or failed attempt is overwritten. This reused-catalogue fresh
world is not evidence of 5k/10k dynamic, moving/onboard fleets, rich passenger/
cargo policies, weather/traffic or superiority over routing competitors.
