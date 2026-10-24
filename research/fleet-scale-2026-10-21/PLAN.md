# Reproducible fleet activity-stop ladder — 2026-10-21

This plan defines attempts, not capacity results. The ladder targets **1,000;
5,000; 10,000; 25,000; 50,000; 100,000; 250,000; 500,000; 1,000,000 residual
activity stops**. Every selected size receives its own bounded preparation
attempt even after smaller cases fail. A generator success is never a solve
success. Native work belongs exclusively to the parent.

The governing [constraint contract](../fleet-coverage-2026-10-21/CONSTRAINT-CONTRACT.md)
and [fleet objective](../fleet-business-2026-10-19/GOAL.md) apply without relaxation.
No engine/source changes, builds, network calls, payments or installations are
part of this harness.

## Reused implementation and strata

[`tools/fleet_scale_ladder.py`](../../tools/fleet_scale_ladder.py) calls the existing
[`assemble()`](../fleet-quality-2026-10-19/scenarios/generate.py), live request
[`materialize()`](../fleet-quality-2026-10-19/scenarios/materialize.py), immutable
request [`inspect()`](../fleet-quality-2026-10-19/benchmark/freeze_requests.py),
source [`capture()`](../../tools/fleet/run-fleet-quality.py), emitted-feature inventory,
and unchanged native frozen-request runner. It adds orchestration and resource
guards, not another solver or a new canonical schema.

| Stratum | Oracle | Provenance and limits |
| --- | --- | --- |
| `synthetic-rich` | Fixed 64 locations; 8×8 grid, 100m Manhattan spacing | Fully fictional distances and operations. No road/provider claim. |
| `loggi-rich` | Original 1,001-node Loggi-n1001-k31 matrix | Published symmetrized road distances, converted from original10m units by the existing parser; synthetic12m/s durations, conditions and operations. Repeated locations beyond this pool. |

Both retain the canonical six heterogeneous vehicle roles, three capacity
dimensions, all required jobs, passenger eligibility/nonmixing, cargo class
conflicts, declared refrigeration/equipment, finite exposure and ride clocks,
paired and four-activity jobs, positive service, alternative windows, finite
shifts/distance limits, explicit drivers/forbidden work periods, buffered depot
handover, traffic/rain/closure and the synchronized crossdock. **Fuel stays on**,
including low initial fuel and eligible scheduled refuelling. The canonical
generator may reject a Loggi route beyond its tank or14h construction profile.
That is retained as generation failure; the harness never disables fuel,
extends shifts or fixes future owners to force success.

Fleet size is the canonical `max(18, ceil(activity_stops × .03))`. A1m activity
target therefore declares30,000 vehicles, not1m vehicles or1m jobs. The actual
job count depends on the two/four-activity mixture and is recorded. Both travel
matrices stay bounded independently of activity count. A1m repeated-location
case says nothing about1m unique roads or large unique-node provider ingestion.
Unique-node expansion is explicitly unsupported here.

## Arms and stage boundaries

Each case is serialized through these existing interfaces:

1. Generate the exact problem, seed order, arithmetic calibration and hashes.
   The unverified seed is construction information, not optimization evidence.
2. Attempt `initial-cold` directly from that unchanged problem, with no prior
   solution. Every vehicle has one **declared fictional initial state**: its
   start node, shift-start availability, initial fuel and assigned initial
   driver, zero consumed limits/history/onboard load. These are scenario
   assumptions, never witness-derived observations. Run, fresh native replay
   and emitted-feature inventory are separate processes.
3. Independently attempt native `witness`, which schedules and verifies the
   original full world. This stage never consumes the initial-cold output.
4. Materialize matched live warm/cold inputs from the successful saved witness.
   Preserve emitted custody/history and accepted prefixes. The existing
   materializer completes two activities and adds one two-activity required job,
   leaving the residual activity target unchanged. It records six synthetic
   update operations (new job, redirect, capacity, traffic, weather, closure),
   two completed activity records and one completed handover. These are not a
   million-event stream. Their exact counts are recorded independently.
5. Attempt native updated full-world witness. Failure blocks live warm/cold
   arms, but cannot suppress the independent initial-cold attempt.
6. Run warm then live cold sequentially, each followed by fresh native `replay`
   and emitted-feature inventory. Only `previous_solution` differs between
   matched live worlds. Warm failure cannot suppress cold. No post-run proof
   or cold solution becomes a warm hint. Initial-cold and live cold are distinct
   worlds and must never be compared as a matched optimization result.

The original and updated full-world witnesses do not prove later residual
feasibility. A failed bounded search/witness is not an infeasibility proof.
Native fresh `replay` calls `verify_replan` on the saved exact pair. This remains
mandatory even for an exit-zero or apparently complete result.

## Execution and receipts

`plan` prints an argv manifest and executes nothing. `generate` alone performs
Python fixture generation, suitable for a small preview; it does not impose
its own external guard. Use **`run` for large generation and every native
attempt**. The Linux supervisor gives each process8GiB address space, one
CPU4 affinity and thread-count environment1. This is a per-process AS limit,
not an aggregate cgroup RSS limit. No external services are started.

Generation/materialization/inventory receive120s; native witness/run45s;
fresh replay30s; identity10s. These are safety ceilings. Qualification retains
the original20,000ms/one-worker configuration and30,000ms inclusive pipeline
budget. A45s successful arm can still fail qualification. No automatic retry
or budget increase occurs. The complete selected ladder has a finite sum of
these per-stage ceilings; it is deliberately sequential.

The supervisor retains argv, UTC start, external wall/user+system CPU/peak RSS,
exit status, timeout flag, address-space ceiling and process-group cleanup.
All owned group members are killed on timeout and after leader exit. Live and
zombie PIDs are reported separately: an inert zombie is not reported as full
group absence. This boundary covers the known non-daemonizing tools; it is not
a sandbox for arbitrary programs that detach their sessions. SIGKILL can
prevent GNU time from flushing CPU/RSS, which remain `null`, never zero.

Cleanup settlement has a separate fixed5s confirmation window, beginning just
before the single existing SIGKILL of the newly launched owned group. Leader
reaping is nonblocking and shares that deadline with group observation; there
is no extra2s reap budget followed by another5s. The supervisor only observes
during settlement and never signals a reported member PID or a historical ID.
Live members, an unreaped leader or any cleanup error prevent confirmation
and terminate the whole ladder after attempting receipt publication. Cleanup errors
take terminal precedence over an earlier recoverable execution error.

Receipt publication errors do not change the observed cleanup outcome.
Terminal precedence is cancellation, then unconfirmed cleanup, then a
publication `OSError`, then any earlier execution error. `CleanupFailed`
carries the intended receipt path and original in-memory telemetry, so the
stage's recoverable I/O handler cannot replace known live state with a generic
failure and proceed. The root attempts `cleanup-failure.json` with that same
telemetry; cancellation uses `cancellation.json`. If the root publication also
fails, the terminal exception retains the record and stderr is attempted.
Missing/partial files are never treated as successful publication. A write
failure after confirmed cleanup retains the existing recoverable stage policy.
Cancellation raised while publishing or restoring handlers is enriched with
the same original telemetry and never starts a successor stage.
Round5 publication-fault evidence is retained under
`work/fleet-resume-2026-10-21/cleanup-settlement-r5/`:22 focused tests passed,
including the actual stage/root containment regressions. This is supervisor
evidence only and requires the parent's new independent review before routing
work resumes.

New receipts record `launched_pid` and `launched_pgid` (the PID established as
PGID by `start_new_session=True`), `process_wait_wall_s`, `cleanup_budget_s`,
`cleanup_elapsed_s`, inspections, initial/final live members, leader reaping
and `cleanup_outcome`: `not_started`, `settled`, `deadline_exhausted` or `error`.
`settled` confirms no live members and a reaped leader without cleanup errors;
zombies remain separately reported and do not imply full group absence.
Actual elapsed time is retained, including scheduler/inspection overhead.
External wall retains its inclusive meaning. A settled timeout remains a
failed timeout, and missing resource counters remain null. The20s search,
30s qualification and45s native outer timeout are unchanged; the cleanup
window grants no additional optimization time and cannot qualify a timeout.

SIGTERM and SIGINT during an active stage are latched without raising inside
process acquisition. The supervisor checks that latch during short waits,
kills the owned group, bounds the post-kill reap, persists a cancelled stage
receipt and stops the entire ladder. Repeated signals cannot interrupt that
stage's cleanup. Cancellation is terminal and is never converted into an
ordinary failed stage followed by another size. A top-level `cancellation.json`
identifies the retained stage receipt; CLI exits128+signal. SIGKILL cannot run
Python cleanup. Signals cannot guarantee prompt return from a stalled
`Popen()` constructor; the handle is retained and cleaned when it returns.

Each run pins the executable, captures the existing complete native source
map and requires the non-optimizing `identity` command's executable/source
digests to match. The parent must supply the source snapshot built into its
chosen binary. Additional harness/generator/contract/input SHA256s bind the
attempt. Source and binary immutability are checked again at completion.
No pre-existing output directory is reused or overwritten.

New runs retain the complete planned harness/generator/test/document source
bytes under `harness-source/`, separate from the existing native build source
capture. Every original and copied file must match the planned SHA256 before
native execution and again at completion. Older hash-only runs do not become
source archives retroactively; no exact recovery of the original
`25d5fe87…757cc` harness bytes is asserted here.

Request digests are frozen from the generator manifest or live input index
before native execution. Preflight and post-replay streaming SHA256 checks
require those original bytes; native metrics must match the same original
digest and each arm's expected hint flag. Live world hashes must agree with
the captured index. Canonicalization happens inside the bounded generator or
materializer; exact-byte equality then binds that world without reparsing a
million-activity input in the supervisor.

The original generation manifest and its digest are cached once in the case
entry. All four fixture files (`problem.json`, `seed-order.json`,
`calibration.json`, initial-cold request) are checked against those cached
digests before and after initial-cold, witness and materialization consumers.
Replacing a file and refreshing its on-disk manifest never replaces the cached
baseline. Direct `materialize()` likewise validates every manifest file before
calling the existing materializer and rechecks the same original references
afterward. Same-count capacity or route-order changes are integrity failures.

`summary.json` retains per-stage failures, blocked dependencies and per-arm
complete/partial/failure status. Initial-cold runs do not depend on witness
success. All requested sizes, including1m, continue after ordinary prior-case
failure. A systemic identity mismatch or surviving live owned descendant aborts
execution; the command manifest retains the still-unrun cases. Logs, partial
files and failure receipts are retained.
Completed stage checkpoints retain the original fixture references even if a
later stage is cancelled; cancellation never marks pending arms qualified.

Native metrics distinguish preparation, backend call, independent replay,
audit and search time. Parsing is included in the full pipeline but **not
separately instrumented**; the harness reports `parse_ms: null`. Generation,
materialization, native run, fresh replay and inventory each have external
receipts. Do not sum their RSS peaks or describe generation throughput as
optimization throughput. [MATHEMATICS.md](MATHEMATICS.md) defines accounting
and qualification.

## Commands for the parent

Run from the Linux/WSL project directory. Explicit resume14 paths override
the tool's older13h defaults; no native build is requested.

```bash
python3 -B tools/test_fleet_scale_ladder.py

# Dry run: prints all18 case manifests; no generation or native execution.
python3 -B tools/fleet_scale_ladder.py plan \
  --output results/fleet-scale-2026-10-21/resume14-ladder-r3 \
  --binary work/fleet-coverage/bin-resume14/frozen-request-benchmark

# Generator-only preview; use a fresh directory. No native feasibility claim.
python3 -B tools/fleet_scale_ladder.py generate --stops 1000 \
  --stratum synthetic-rich --output work/fleet-scale-1k-preview

# Next complete pipeline attempt, including independent initial-cold.
python3 -B tools/fleet_scale_ladder.py run --stops 1000 \
  --strata synthetic-rich \
  --binary work/fleet-coverage/bin-resume14/frozen-request-benchmark \
  --source work/fleet-coverage/candidate-resume14-source \
  --output results/fleet-scale-2026-10-21/resume14-1k-corrected

# All nine sizes in both declared strata, including bounded1m attempts.
python3 -B tools/fleet_scale_ladder.py run \
  --binary work/fleet-coverage/bin-resume14/frozen-request-benchmark \
  --source work/fleet-coverage/candidate-resume14-source \
  --output results/fleet-scale-2026-10-21/resume14-ladder-r3
```

For a single explicit1m attempt, add `--stops 1000000 --strata synthetic-rich`
with a fresh output name. There is no implicit downscaling or unique-node
substitution. Select the parent-owned exclusive native slot before `run` and
keep source files unchanged throughout it.

## Evidence and open requirements

The implementation agent ran small Python tests in WSL Ubuntu, including
deterministic1k structure, accounting, warm/cold serialization, failed/partial
qualification, frozen-input mutation rejection and timeout descendant cleanup.
These are harness tests,
not routing scale or native feasibility results. No native build/benchmark was
executed by this implementation agent.

The parent reported a retained first1k run at
`results/fleet-scale-2026-10-21/resume14-1k`: warm/live cold succeeded, while
initial-cold rejected missing vehicle observations. The initial fallback was
therefore defective, and its earlier structural test was insufficient. The
correction supplies explicitly declared initial vehicle states and validates
every vehicle/driver/fuel/history field in the unit test. This plan does not
promote that parent report into a new measured result or overwrite the failed
attempt. The corrected request requires the parent's fresh native execution.

An independent reviewer also identified that an input digest first computed
after execution could accept a pre-run mutation. The guard now binds the
original manifest/index digests before execution and after replay, checks
expected arm hints and captured common-world hashes, and rejects mutations
that retain identical job/activity counts. The original artifacts remain intact.

The second review identified separate fixture-byte and SIGTERM gaps. The
follow-up checks every original fixture file, including after consumer calls,
and adds a real Python supervisor/child/descendant SIGTERM regression. Test
results for this revision must accompany handoff; source inspection alone is
not cancellation evidence. The interrupted old ladder is retained without
claiming a successful exit or completed million-activity optimization.

The subsequent `resume15-ladder01` batch is also retained. Its250k warm arm
timed out at45s and the former~0.5s cleanup check still observed live PID842;
a later independent check found no such live process. The historical PGID
and cause are unknown. That receipt is unchanged, and this adjustment does
not establish a delayed-exit mechanism, OOM or a complete ladder result.
The before/after source, owned patch,17-test log and focused receipts for this
cleanup change are retained under
`work/fleet-resume-2026-10-21/cleanup-settlement-r4/`.
The0.75s late-settlement and shortened-bound exhaustion regressions use
synthetic group observations, with a real bounded Python command in both.
The error-precedence regression mocks process/inspection failures. Existing
real SIGTERM and timeout descendant tests also passed. These exercise the
supervisor policy, not the cause of the historical native timeout. No native
build, optimization or replay was executed for this cleanup adjustment.

Business objectives/reward accounting, thermal telemetry/setpoints/multiple
compartments/cleaning, arbitrary synchronized groups/transfer networks,
statutory driving/rest/qualifications/driver transport, live provider/GPS
acquisition/map matching/freshness, future equipment/capacity schedules,
emergency physical recovery and durable host publication remain explicitly
unsupported or unmeasured. Declared refrigeration and forbidden work intervals
do not establish those broader requirements. Feature presence is an input
inventory; actual feature use comes from saved emitted visits after replay.

Scoped cleanup reviewed only the four owned new files against starting
revision`a4d778128b1ab1e6360a56fdb78d8c848533e0e3`. The required-ID set is built
once rather than once per residual job. Existing canonical generator and
materializer loops were inspected; no other accidental quadratic scan was
found in the added accounting. Preflight uses streaming raw hashes so it does
not introduce an unbounded full JSON parse in the supervisor. Native solve
complexity and large memory remain
unmeasured. Unrelated working-tree changes were preserved.
