# Initial fleet-business validation — 2026-10-19

The revised goal is in [GOAL.md](GOAL.md). This increment implements declared
cargo compatibility/refrigeration, fleet-level projected economics, and saved live
observation compilation. It does not complete every requirement in the goal.

## Completed checks

158 targeted tests pass: 101 Rust core regression tests, 12 business integration
tests, 20 saved-ingestion tests, 12 Python adapter tests and 13 scenario tests.
The core set includes cargo, constraints, dynamic state/backend, exact routing,
profiles, decomposition, rich transactions, session history and departure behavior.
This is a targeted suite, not every historical research test in the repository.

Strict Clippy passes for the core library/cargo tests and both new integration
crates' complete target sets. Formatting passes for task-owned Rust files and
both integration crates. Pre-existing formatting outside this task was preserved.
Independent source review found no blocking cargo/fast-path issues.

The first business run reproduced a real defect: a sub-tolerance edit of submitted
distance lowered a quoted charge from 2,000,001 to 2,000,000 minor units. Pricing
now uses the verifier's independent replay metrics and canonical clock. All 12
business tests pass after repair. A test-initializer Clippy finding was also fixed;
failed attempts remain in the evidence directory.

## Rich scale measurements

Release Rust 1.99.0, one worker pinned to CPU 4, sequential execution. Every case
includes cargo/passenger policies, service times, two pickup windows, capacity,
fuel and synthetic traffic/weather. All jobs are required, with fixed owners.
The economic portfolio deduplicates to one candidate. The solver reports zero
ALNS iterations in these cases; these measurements primarily exercise feasible
construction and insertion, rather than a large improvement search. They do not
measure general vehicle assignment, prize-collecting quality or road routing.

| Jobs | Activity stops | Available vehicles | Optimizer elapsed | Whole native process | Peak RSS |
|---|---|---|---|---|---|
| 300 | 600 | 120 | 0.038 s | 0.08 s | 10.5 MiB |
| 1,200 | 2,400 | 120 | 3.663 s | 3.77 s | 26.8 MiB |
| 300 | 600 | 10,000 | 0.042 s | 0.24 s | 77.5 MiB |
| 2,500 | 5,000 | 250 | 6.347 s | 6.55 s | 50.9 MiB |
| 5,000 | 10,000 | 1,000 | 3.041 s | 3.39 s | 103.5 MiB |

Every case serves all required jobs, stays inside its registered cooperative
budget and passes independent physical replay. A fresh audit process reloads
each saved request, witness and result, replays both plans and exactly reproduces
every economic evaluation. No violations were found in these five cases.
The 10,000-stop case has five jobs per used vehicle; the 5,000-stop case has ten.
Per-route complexity and fixed ownership explain why raw stop counts alone do
not predict difficulty. The 10,000-vehicle case uses only 300 of those vehicles.

Whole-process time includes fixture creation, witness construction/replay and
archive IO; optimizer time covers the business library call. Neither is a
production API latency SLA. No matched competitor comparison was performed.
All owned process groups were absent after completion. Frozen source and binary
hashes passed the cohort's postflight checks.

Release example SHA256:
`df4af59556253c83c5103d6299a819a28b05c105a288ef3c5ad1e2fb77cfd8b8`.

## Million-scale corpus

One million initial jobs, one million disruption events and 10,000 vehicles
produce 2,113,377 research records / 1,583,232,711 UTF-8 bytes. Count/hash/discard
generation took 17.69 s and 21,540 KiB peak RSS. Generation plus gzip took 26.03 s;
the 114,415,510-byte compressed corpus is retained locally in
`datasets/fleet-business-2026-10-19/`. Gzip CRC validation and independently hashing
the decompressed file both pass. See its manifest (`../../datasets/fleet-business-2026-10-19/README.md`).
This is generation/storage throughput, not million-stop optimization or live
ingestion throughput. The scenario schema includes explicitly proposed features.

## Remaining boundaries

General cargo exposure time/distance, temperature telemetry, cleaning-state
transitions, driver identities/rest/handovers, synchronized transfers and multi-
compartment scheduling remain open. Existing single shifts and limited paired
ride clocks remain supported. Unsafe observed load/equipment changes reject;
automatic recovery operations remain open. Contract settlement across revisions
belongs to an immutable host ledger; all values here are projected.

The Google adapter decodes saved responses only. Live HTTP, quotas, credentials,
GPS map matching and forecast calibration were not tested. The saved compiler is
capped at one million dense pairs (1,000 locations); larger live road problems
need a sparse or cached travel oracle. A million simultaneous rich jobs remains
unproven.

Evidence: `results/fleet-business-2026-10-19/validation-01` and `rich-scale-01`.
The latter preserves full worlds, requests, witnesses, plans, source, binary,
commands and resource measurements. `work/run-fleet-scale-01.py` reproduces the
registered cohort; `work/fleet-saved-audit` performs replay without optimization.
