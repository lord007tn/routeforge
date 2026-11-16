# Ascending million-scale matrix — 29 October 2026

120/120 outputs passed fresh independent physical replay; 99/120 plans were complete and dispatchable. 40/40 three-seed profile/rung expectations passed. Expected overload controls are counted separately from completed plans.

These are fictional, cold construction/coverage measurements with declared hard constraints. They are not production road-network or global optimization results.

| Million profile | Input jobs / stops / vehicles | Complete seeds | Used routes | Solve process wall s | Fresh replay s | Maximum native RSS GiB |
|---|---|---:|---:|---:|---:|---:|
| `balanced-fleet` | 500,000 / 1,000,000 / 62,500 | 3/3 | 31,612–31,646 | 16.279–17.671 | 6.028–6.786 | 2.480 |
| `fleet-routes` | 1,000,000 / 1,000,000 / 1,000,000 | 3/3 | 1,000,000–1,000,000 | 67.521–87.608 | 19.557–23.541 | 6.359 |
| `single-route` | 500,000 / 1,000,000 / 1 | 3/3 | 1–1 | 17.869–23.890 | 7.325–8.432 | 2.745 |
| `single-route-day` | 500,000 / 1,000,000 / 1 | 0/3 | 1–1 | 7.843–9.110 | 2.860–3.017 | 1.697 |

## Every rung

Cells show completed seeds / three, then median external solve-process seconds. The day control reports partial coverage explicitly.

| Rung | Balanced fleet | Equal fleet/routes | One long route | One route, 12 hours |
|---:|---:|---:|---:|---:|
| 10 | 3/3; 0.003 s | 3/3; 0.002 s | 3/3; 0.003 s | 3/3; 0.002 s |
| 100 | 3/3; 0.004 s | 3/3; 0.004 s | 3/3; 0.005 s | 3/3; 0.005 s |
| 1,000 | 3/3; 0.021 s | 3/3; 0.022 s | 3/3; 0.146 s | 3/3; 0.149 s |
| 10,000 | 3/3; 0.222 s | 3/3; 0.245 s | 3/3; 0.079 s | 0/3; 0.049 s |
| 25,000 | 3/3; 0.811 s | 3/3; 0.675 s | 3/3; 0.234 s | 0/3; 0.127 s |
| 50,000 | 3/3; 2.487 s | 3/3; 2.357 s | 3/3; 0.609 s | 0/3; 0.342 s |
| 100,000 | 3/3; 7.114 s | 3/3; 3.719 s | 3/3; 1.293 s | 0/3; 0.621 s |
| 250,000 | 3/3; 3.866 s | 3/3; 10.548 s | 3/3; 4.065 s | 0/3; 1.810 s |
| 500,000 | 3/3; 7.817 s | 3/3; 24.672 s | 3/3; 8.390 s | 0/3; 4.516 s |
| 1,000,000 | 3/3; 16.801 s | 3/3; 80.970 s | 3/3; 19.963 s | 0/3; 8.509 s |

## Correctness and cleanup

- Final local gate at source `58ab46a`: 387 engine tests pass with the kernel unset and 387 pass with kernel 1; 20 saved-ingestion, 14 business, 7 provider and 3 benchmark tests pass. Formatting, release all-target Clippy with `-D warnings` for all three crates and Python byte compilation pass.
- Boundary regressions cover insertion beyond 65,535 stops, required work opening an empty eligible vehicle after exposure misses, reachable refuelling hidden by unreachable candidates, cargo carry/detour replay, reordered driver IDs, compact-oracle location restoration, eligibility storage without capacity leakage and rejection of a tampered CLI summary.
- A pre-fix full run hit an existing 100 ms functional-test allowance under load. Only that cargo-repair fixture allowance changed to 1 second; its exact coverage, cargo and cost assertions remain. Production search budgets were not changed by that test edit.
- Cleanup reviewed all task-owned source, tests, CI and benchmark hunks against `619010d`, including committed work. No additional actionable slop was found after the partition and fuel-candidate corrections. Final correctness checks above passed; no application deployment or billable Google execution was performed.
- Retained final check log SHA256: `c36f9db20c088a268647ed05d3c5525516fb2e30bf69a725d7fa87d1a27e2210`. The source diff secret scan covered seven task commits and 74,637 bytes with no findings; the final documentation diff is scanned again before PR publication.

## Meaning and limits

- `balanced-fleet` uses paired pickups/deliveries and a mixed fleet. `fleet-routes` uses one initial-load delivery/passenger drop per vehicle and a one-stop limit; full coverage therefore requires exactly N occupied routes.
- `single-route` keeps paired work, positive 30-second service, hybrid kg/pallet/seat capacity, cargo incompatibility/fridge, male/female nonmixing, exposure/ride limits, fuel/refuelling, driving breaks and a driver calendar. Jobs are shuffled on a fixed synthetic grid; seeds vary shuffle and load, not geography.
- Its horizon is 120N + 86,400 seconds. At one million stops service alone takes 30,000,000 seconds, about 347 days. This is a hypothetical long-horizon scale case, not a realistic day or statutory duty-compliance claim.
- `single-route-day` retains the 43,200-second horizon. At 10,000 stops and above, positive service alone exceeds it. A replayed, nondispatchable partial plan is the correct diagnostic outcome and is never complete throughput.
- Cold requests contain no supplied execution witness. All jobs are required. The timed traffic/weather observations are synthetic. The matrix does not exercise live provider calls, event refreshes at million scale, onboard accident recovery, business profit selection, multi-trip reloads or synchronized transfers.
- No claim that every feasible rich request is found, that these routes minimize cost, or that every requested capability works simultaneously at one million. Earlier tight transfer/exposure input remains an incomplete cohort; new shapes do not supersede its failure.

## Protocol and identities

- Rungs: 10, 100, 1,000, 10,000, 25,000, 50,000, 100,000, 250,000, 500,000 and 1,000,000, in that order; profiles run serially at each rung, seeds 1/2/3.
- Intel Core Ultra 9 285HX, WSL2 Ubuntu/Linux, 24 logical CPUs, 31,799 MiB WSL memory and 8 GiB swap; native processes pinned to CPUs 2–17 with 16-worker allowance. No other native benchmark/build/test ran alongside this matrix.
- `ROUTEFORGE_KERNEL=1`, `max_iterations=0`: construction plus bounded coverage repair. Search allowances are 1/1/10/10/15/20/30/60/120/240 seconds by rung. Process timeout is max(60, 2*allowance+60) seconds. Native address-space cap is 18,432 MiB; this is not an RSS measurement.
- 0/120 solve-process wall times exceed nominal search allowances. Cooperative search budgets exclude some setup/publication work; no hard deadline guarantee follows.
- Solve wall includes native JSON decoding, validation, construction, publication and output writing. Generation, input serialization/hash and fresh replay are separately recorded. `pipeline_wall_s` excludes fixture generation, final integrity rehash and receipt writing. Python peak RSS is cumulative per three-seed supervisor, not native RSS and not simultaneous total RSS.
- `validate-summary` performs full independent replay before returning counts. Input bytes are rehashed after each arm. [results.csv](results.csv) retains coverage, timing, occupancy and input/output/replay SHA256. [manifests.json](manifests.json) pins source, binary, runner hashes, budgets and environment.

- All 120 input SHA256 values match the preceding `6bec0a1` matrix, including every million-stop single-route seed. The fuel correction was measured on unchanged requests and budgets; its coverage gain was not obtained by weakening the workload.

Raw receipts remain outside Git on the benchmark host (`~/rf/million-20261029/matrix-58ab-all`); recorded paths name a placeholder user and work directory. Reproduce with [matrix.py](../../../benchmarks/operations/README.md).

## Retained failures and fixes

- The preceding `af67dbe` matrix completed all profiles through 100k and the two fleet profiles at 250k. A host/session interruption left the next case without a result; its partial files were preserved and it was resumed on the identical binary.
- The resumed 250k single-route seed 1 timed out at 180.163 seconds. Seed 2 was cancelled for diagnosis; later cases were not run. A diagnostic run showed complete route construction and successful replay, followed by redundant partition processing. Those observations remain under `matrix-af67-all` and `diagnose-single250k.log` in the retained raw root.
- The correction excludes one-vehicle spatial partitioning and skips redundant second/global search after complete construction-only partition results. Identical actual eligibility lists share immutable storage; quantities and custody still determine membership before sharing.
- The next `6bec0a1` matrix replayed all 120 outputs but left the one-million-stop long route incomplete on every seed: 86,000 served activities and 457,000 unassigned jobs. Diagnostics reported fuel exhaustion. A small reproduction confirmed that six unreachable low-detour candidates could exclude a nearby reachable station. The fleet kernel now checks incoming travel/fuel reachability before applying the unchanged candidate-count limit.
- A small frozen reproduction leaves one required visit unassigned on the old binary and serves it on the corrected binary. Both the old and corrected independent validators accept the corrected route; its original fuel reserve, service, windows and candidate count remain unchanged. This is a coverage correction, not a relaxed physical rule.
- Earlier 60-second million-activity attempts on other frozen inputs returned partial, nondispatchable plans, including 556,580 served activities in the unique-coordinate fleet attempt. Inputs and source differ; they are not matched speed comparisons with this matrix. [Selected prior observations](prior-observations.json) preserve their actual receipts, including the timeout with unknown coverage.

Correctness checks and cleanup receipts are recorded in the change PR. Existing [operational constraints and gaps](../../OPERATIONAL-CONSTRAINTS.md) remain binding.
