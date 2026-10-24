# Independent Rust routing after a shared dispatch decision

This is a source preregistration. No new result, native test pass or quality win
is asserted. The experiment uses the preserved fd17 Rust route optimizer rather
than the HGS routing kernel used by the cached c8 dispatch policy.

The fresh cohort is seed31 on the original ORTEC258 and458 catalogues, with four
complete rolling-day outcomes. The258 order is Rust then HGS;458 reverses it.
Both arms use the same frozen cached c8 dispatch planner, four public forecast
worlds, solver seed1, one CPU16 and one native thread. The planner retains its
strict300ms allowance from observation and the unchanged3s submission contract.
The absolute execution deadline remains observation+2.65s. No future realized
arrivals or hindsight data enter either arm. Root's new external controller
patches only `trajectory._execute`; current controller and policy sources remain
unchanged. The HGS arm calls the original `balanced._execute`.

Each corresponding epoch must have the same original revealed observation,
selected request set **and ordered supplied current route floor**. Merely using
the same nominal planner is insufficient: its finite native budget may produce
different decisions. An identity mismatch invalidates comparability; it does
not authorize changing the dispatch decision, taking a competitor's solution,
replacing a failed outcome or selecting favorable epochs. All four declared
outcomes and every failed, refused, cancelled and terminal epoch remain visible.

## Exact native domain and immutable artifact

`rust_routes.execute(instance, initial_routes, directory, deadline, seed)` matches
the `balanced._execute` boundary. Inputs and outputs use original epoch-local
node indices. The adapter selects exactly the supplied floor's requests, filters
the original matrix and vectors in sorted node order, and retains the inverse
epoch map alongside global `request_idx` and physical catalogue `customer_idx`.
Repeated physical customers remain distinct requests. Unselected optional work
is not sent to the native solver. This is warm reuse of a current cold-depot
solution, not a moving-fleet or onboard residual model.

Only the ten original revealed EURO fields are admitted: `is_depot`,
`customer_idx`, `request_idx`, `coords`, `demands`, `capacity`, `time_windows`,
`service_times`, `duration_matrix`, `must_dispatch`. Unknown fields, including
release tables, rich fleet policies, traffic, weather, onboard loads, locks,
skills and gender constraints refuse. One homogeneous capacity, a single
service-start window per request, zero depot service/load, original nonnegative
integer directed driving seconds and no more than256 selected requests are
required. The frozen native guard is2..256; zero/one request returns its verified
floor without starting native work. The public observation guard remains1500;
it does not raise the native limit or establish5k/10k routing support.

The binary is
`results/competition-round5/dynamic-empty-pair-ordinary01/target/release/examples/stall_nomination_memetic`,
SHA256 `fd17d4fef779272e8d407189e6627e7fb793f96d98e2cb555b9b532d0e1aea57`.
Its literal-pinned BUILD-BINDING, DECLARATION and RECEIPT establish the original
24-Rust production compiler closure,27 production files including Cargo/lock/
toolchain, and the28-file complete source inventory including one uncompiled
test file. Original Cargo argv was not retained; no reproducible rebuild claim
is added. `native_identity()` verifies these files and returns their exact pins
for the new cohort to capture before any world.

The command is the frozen example's actual CLI:

```text
<fd17> improve problem.json hint.json solution.json 20 40 full 0 4 14 0 8 6 8
```

The supplied floor becomes the actual canonical hint. It is never replaced with
singleton routes or a solution obtained from HGS. Original directed seconds are
used identically as durations and objective-proxy distance weights; no physical
metres are claimed. Global request IDs become canonical job IDs, each with one
delivery activity and exact initial/load-change quantities. One potential
homogeneous depot vehicle per selected request preserves the unlimited-fleet
profile. The original depot departure floor, windows, services and all matrix
entries are retained. No metric, symmetric, Euclidean or triangle assumption is
introduced.

## Charged lifecycle and output admission

Before requesting the first observation, **both backends** call
`rust_routes._checkers()` to preload the same fixed, literal-pinned official
validator and independent canonical replay modules and their dependencies.
This is shared controller startup; no instance conversion, route replay,
native optimization or future observation is performed there. Startup remains
charged in whole-process wall and CPU measurements. Every execution still
performs its actual source/binary checks, input conversion and floor/result
replay inside the absolute2.65s execution allowance; preloading does not cache
an instance proof or skip a per-call identity guard.

All selection, conversion, source/binary preflight, encoding, launch, native
construction/search/publication, independent replay, postflight and receipt
writes are charged to the same absolute execution clock. After conversion,
the native millisecond grant is
`floor(1000 * (deadline - .040s - .150s - allocation_observed_at))`;
at least10ms must remain to launch. The150ms is paid native finalization time:
the frozen fd17 frontend performs canonical scheduling, verification and final
file publication after its configured search deadline. The parent's child
cutoff remains `deadline - .040s`; the40ms is paid cleanup/admission time.
Both reduce available native search and add no time. Their receipt fields are
`native_finalization_reserve_s`, `admission_reserve_s`,
`allocation_observed_at`, `search_budget_ms` and `child_cutoff` on launched work.
Root must test this allocation with a real
child before any world; no guaranteed hard bound follows from the source.
The unchanged external150ms publication and200ms submission reserves are not
spent as extra native search time.

The optimizer inherits one Linux CPU, has one configured worker and fixed
thread environment. Ambient LOCAL_, ROUTEFORGE_ and GUIDED_ controls reject.
It starts in its own session, with PID/PGID and command saved before waiting.
The harness must provide an existing absolute arm-owned directory through the
safety-only `DYNAMIC_WARM_PROCESS_LOG` environment variable. A duplicate immediate
ownership marker there retains child/session/start-ticks and parent identity
even if an outer controller kill prevents scratch archival. Missing or invalid
ledger configuration refuses before launch. The external harness must inspect
and clean every recorded private native group before later arms, including
outer timeout/error paths; checking only the official controller group is
insufficient.
At the owned cutoff the adapter kills its group, synchronously reaps the leader,
and requires Linux/proc to show no live group member. Z/X states are excluded.
Unknown termination or surviving work is a hard error and prevents later work.
Cleanup/replay/resource overruns are failures, never a valid timed comparison.

Only one complete final native output is eligible; no partial snapshots compete.
A normal nonzero exit, malformed/unsupported response, duplicate/omitted request,
wrong seed/vehicle, infeasibility, objective mismatch, worse-than-floor output or
source/input/binary drift raises and retains a failure receipt. A legitimate
owned cutoff retains the supplied independently verified floor with explicit
`verified_floor_owned_deadline` status. Missing output, an empty/whitespace file,
or an unfinished object-shaped prefix may remain as raw evidence only. A prefix
starts with`{`, does not end with`}`, and the decoder has no completed first JSON
value. `cutoff_output_status` distinguishes `missing`, `empty`,
`unfinished_prefix` and `complete_valid_not_selected`; normal paths record
`not_late`. Any complete late JSON solution must still validate and is
never selected after cutoff. A complete first JSON value followed by garbage
(`Extra data`) is a hard failure, including after owned cancellation. This
fallback is not an optimization success.
A normal exit0 observed after the internal cutoff is independently validated
but cannot replace the supplied floor. It records `observed_late_complete_floor`
and `observed_exit_after_cutoff=true`, while the actual cancellation flag stays
false. An OS wait timeout is not accepted as an exact clock proof. Missing,
malformed or bad complete output on a normal exit remains a hard failure.

Both original literal-pinned official `tools.validate_static_solution` and the
current literal-pinned independent `rich_check`/`rich_replay` must validate a
complete native result. Python optimization mode is refused because these
checkers use assertions. Original capacity/clock/coverage and directed cost are
checked again; canonical visits and reported totals are independently replayed.
Only a strict improvement replaces the supplied floor; a tie preserves its
original order. Source and input identities are rechecked after every child.

## Evidence and decision

The adapter writes the full original observed instance, exact selected mapping,
filtered instance, canonical problem/hint, native stdout/stderr, immediate
process ownership record, complete or partial solution, and success/failure
receipts. The top receipt includes initial/final cost, selected original nodes,
the nested native lifecycle/admission receipt and exact original-input hash.
The external cohort must retain full planner/HGS/native inputs, source/binary/
checker closure, original observations/actions, per-epoch resource receipts,
independent world replay and final owned-process absence. Shared c8 policy wins
against due-HGS are not independent Rust routing wins.
Any retained `failure.json` invalidates its execution, including a final receipt
write that crosses the absolute deadline after earlier checks succeeded.

The four worlds must all be complete, comparable, source-bound and valid, with
zero hard violations and original-matrix replayed costs. At least one actual
supported warm native invocation per size is required. Floor-only epochs are
retained and counted, with no claim that native search ran there. The candidate
must strictly beat HGS on each of the two complete-day totals; ties fail.
Passing permits review only, with no automatic promotion or expansion. Invalid
evidence or a valid loss stops this development candidate. No retries, selected
prefixes, changed budgets or post-result expansion are permitted.
