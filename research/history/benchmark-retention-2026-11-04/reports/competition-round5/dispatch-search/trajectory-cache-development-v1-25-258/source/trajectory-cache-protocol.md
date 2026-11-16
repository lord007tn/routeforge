# Native trajectory cache development screen

Source registration, 2026-10-18. Execution is pending root QA and a frozen
source checkpoint. This registration supplies no measured speed or quality
claim and does not replace the saved seed22 development or seed23/24
confirmation results.

The candidate changes only the native trajectory implementation's private
route feasibility caches. The public request, output and counters, Python
forecast distribution, trajectory model, nomination order, ties and pass
bounds remain unchanged. A fixed-departure insertion can use cached prefix
times and latest suffix bounds; a changed departure uses full replay. A
selected insertion is fully replayed before acceptance. Native source review
and the cache implementation's tests remain prerequisites to timing.

## Frozen reference and source boundary

Use the old native binary with SHA256
`dfbcd1d751306d25b0aadd7d6fd17da61f190934f9b535557450414c7e61b0db`
from `trajectory-development-v1-22-258/binaries/dispatch-columns-dfbcd1d751306d25`.
The paths in this section are under
`results/competition-round5/dispatch-search/`. Both original seed22 summary
bytes must match these literal pins before any episode:

| Summary | SHA256 |
| --- | --- |
| `trajectory-development-v1-22-258/summary.json` | `db98e3ba47c828b96e8bee17c3d47a78a20159df577fa6de009d3247ea4e9841` |
| `trajectory-development-v1-22-458/summary.json` | `6d34fd49eb4db53e6f4b9918a3038a006236f311cd8d5b05cdec109fffe130db` |

Both archived native source maps and binaries must agree and every archived
native source must still match its recorded digest. Current native source
keys must be identical to that reference closure, with exactly
`native/src/trajectory.rs` changed. Cargo files and all other native files
remain byte-identical. The candidate binary must differ from the reference.
Official sources, original inputs and HGS must match the seed22 identities.

The only permitted existing Python evaluation changes are `benchmark.py`,
`native_columns.py` and `test_native_columns.py`. Required new evaluation
sources are `trajectory_cache_screen.py`, this protocol and
`test_trajectory_cache_screen.py`. Any other Python/reference source change,
addition or deletion rejects the preflight. Model, transport, forecast,
controller and paired planner sources remain pinned.

Copy the old Cargo/native sources and both seed22 summaries verbatim into
each new case archive, alongside current executed sources, original inputs,
HGS and both native binaries. Make only the new frozen binary copies
executable on Linux; never modify the reference archives. No old decisions,
actions or optimized plans initialize the new episodes.

## Eight declared outcomes

Use fresh world seed25 and fresh roots
`trajectory-cache-development-v1-25`, `...-258` and `...-458`. Profile is
`trajectory-cache-v1`. Each case has four arms in this fixed order:

| Original instance | Ordered row labels |
| --- | --- |
| `ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt` | `lookahead`, `trajectory_parent`, `paired`, `due_neighbor` |
| `ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt` | `due_neighbor`, `paired`, `trajectory_parent`, `lookahead` |

`lookahead` uses the new cached native trajectory estimator.
`trajectory_parent` is a row alias: its actual controller policy is
`lookahead`, planning mode `trajectory`, with the frozen old estimator.
`paired` uses the unchanged paired planner and frozen old estimator.
`due_neighbor` uses unchanged HGS. All four use the same HGS binary.
Force `DISPATCH_COLUMNS_BINARY` separately for each episode: candidate copy
for `lookahead`, old reference copy for the other three arms. The due arm's
override is unused. Validate each completed native trajectory or paired
receipt against that arm's expected binary SHA; a row label cannot substitute
for the actual native policy. Explicit fallback and terminal bypass receipts
remain recorded and cannot count as native assignment changes.

CPU16, one worker, solver seed1 and a strict 3 s from observation through
complete action flush apply to every arm. All preparation, forecast draws,
serialization, process I/O, native work, persistence, independent admission
and hashes share the existing observed 300 ms planning limit. Preserve the
8 ms native finalization and 40 ms Python response reserves within it.
Unchanged HGS collection ends at observation start plus 2.65 s with the
existing 150 ms native and 200 ms submission reserves. No additional
estimator workload or new address-space cap is introduced. Retain complete
process timing, CPU and reported maximum RSS records.

The unchanged Python admission replays all ten native model covers against
the submitted request: directed clocks, releases, latest departure bounds,
capacity, coverage, costs and assignment counters. Retain requests and
receipts for a later independent saved-evidence audit. Independently replay
actual actions against each original revealed world and require identical
revealed streams across the four arms. A routing-only gain does not establish
an assignment change.

## Retention and decisions

Global reference/source preflight runs before any episode. Freeze identities
before work and verify source, input and all binary identities after each
case and after the aggregate; between-case identity maps must agree. A
preflight rejection is `failed_reference_preflight_no_work`. Identity drift
or invalid declared evidence is `failed_declared_screen_no_expansion`.

Retain all eight outcomes, including losses and failed runs. A completed
losing or invalid first case still requires the second case. Unknown terminal
owned work or a surviving owned process group stops subsequent work with
`failed_incomplete_screen_no_expansion`. Root's detached supervisor records
the plan, owned process identifiers, logs and terminal receipt; no live or
interrupted work is upgraded to a completed result.

Only the aggregate can decide the screen. It recomputes costs and deltas
from all eight rows. The algorithm quality gate requires a strict candidate
win versus due-neighbor in both cases and at least one accepted native
transaction with a changed dispatch assignment in each candidate episode.
Failure gives `stop_no_both_case_algorithm_quality_win`. Separately, the
candidate may not cost more than the frozen trajectory parent in either
case; a regression after passing the quality gate gives
`stop_parent_regression`. Paired deltas remain diagnostic. Passing both gates
gives `review_only_no_automatic_confirmation`, subject to root review and a
later independent audit. No result automatically promotes the implementation
or authorizes a confirmation screen.

This tests fresh-depot directed time-window delivery episodes with an
unlimited fresh fleet, using the original 258/458 physical catalogues. The
number of requests in a sampled day can differ from catalogue size. It does
not establish moving or onboard fleet correctness, rich compatibility
constraints, weather or traffic behavior, 5k–10k dynamic stops, or 10k vehicles.
