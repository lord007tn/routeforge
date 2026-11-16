# Observed-coordinate native development cohort

All 33 fresh native runs passed complete revealed-request coverage and original constraints. Candidate total **3,831,659** versus HGS **3,825,732** (**+0.1549%**) and release 0.3.3 **3,850,685** (**-0.4941%**). Candidate wins/losses: **7/4 versus HGS**, **5/6 versus release**.

This is an **explicit additional-information development experiment**: the candidate receives the exact currently observed selected coordinates already given to HGS. It is separate from matrix-only experiments. One fixed executable/configuration was used across all eleven days. This single cohort does not support production promotion, a robust general HGS win, or an isolated causal claim that coordinates explain any change. Fresh confirmation days61/67/73/97 remain unused.

| Context / day | Fresh HGS | Fresh release0.3.3 | Candidate | Candidate vs HGS | Candidate vs release | Served / hard violations |
|---|---:|---:|---:|---:|---:|---:|
| 458/17 | 434,594 | 434,517 | 432,758 | -0.422% | -0.405% | 494 / 0 |
| 458/71 | 423,815 | 423,795 | 421,493 | -0.548% | -0.543% | 490 / 0 |
| 258/13 | 291,405 | 285,474 | 286,581 | -1.655% | +0.388% | 439 / 0 |
| 258/31 | 285,429 | 287,686 | 284,944 | -0.170% | -0.953% | 446 / 0 |
| 258/79 | 277,485 | 277,912 | 280,376 | +1.042% | +0.887% | 423 / 0 |
| 327/23 | 402,324 | 409,232 | 414,532 | +3.034% | +1.295% | 432 / 0 |
| 327/43 | 387,306 | 383,623 | 385,912 | -0.360% | +0.597% | 446 / 0 |
| 327/83 | 426,700 | 448,292 | 425,457 | -0.291% | -5.094% | 444 / 0 |
| 313/11 | 323,722 | 325,332 | 326,061 | +0.723% | +0.224% | 453 / 0 |
| 313/53 | 279,722 | 283,345 | 280,898 | +0.420% | -0.864% | 461 / 0 |
| 313/89 | 293,230 | 291,477 | 292,647 | -0.199% | +0.401% | 451 / 0 |

| Fixed development subset | HGS total | Release total | Candidate total | Candidate vs HGS |
|---|---:|---:|---:|---:|
| Known seven | 2,404,502 | 2,409,209 | 2,411,686 | +0.2988% |
| Previously seen four | 1,421,230 | 1,441,476 | 1,419,973 | -0.0884% |
| **All eleven** | **3,825,732** | **3,850,685** | **3,831,659** | **+0.1549%** |

The full cohort remains authoritative; every loss is retained. Individual outcomes vary, and an aggregate improvement can be concentrated in a few days. Repetition with fresh matched controls and the predeclared fresh days is required before any winning claim.

The release comparison is particularly concentrated: day327/83 contributes 22,835 improvement, exceeding the eleven-day net improvement of 19,026. The other ten observations collectively cost 3,809 more than release. This arithmetic does not remove any day from the main cohort.

| Backend | Total full-day wall s | Total user+system CPU s | Day wall range s | Maximum GNU-time RSS MiB |
|---|---:|---:|---|---:|
| Fresh HGS | 115.912 | 70.680 | 8.153–13.834 | 49.5 |
| Fresh release0.3.3 | 133.395 | 75.070 | 8.033–16.833 | 49.0 |
| Observed-coordinate candidate | 125.675 | 68.860 | 7.515–16.318 | 49.0 |

The 1s allocation is a configured search allocation, not a strict 1s whole-CLI guarantee. Actual epoch timings are retained:

| Rust backend | Recorded solver elapsed range ms | Recorded solver elapsed >1000ms | Backend + external validation wall range s |
|---|---|---:|---|
| Release | 996–1032 | 26/56 | 1.068–1.708 |
| Candidate | 996–1015 | 22/56 | 1.061–1.563 |

Candidate stdout reports complete-CLI elapsed 1000–1133ms, with 54/56 above1000ms; its recorded solver statistics end earlier than its final verification/output. Native HGS uses its original1s search clock within the same3s controller. Full-process CPU/wall values above expose actual consumption; they are not a claim of identical consumed CPU or hard1s CLI deadlines.


All native solver/controller processes ran sequentially on actual CPU 20, with original 3s controller epochs, 1s static allocation, solver seed 1, starts 4 and unchanged due-neighbor 0.35. Full-day process timing includes the native wrapper/controller and child solvers; separate post-run audits are excluded. GNU-time RSS is its recorded maximum process RSS, not a summed concurrent-tree memory claim. Parent analysis/replay was pinned to CPU 9 during the campaign; its adjustment receipt is retained.

Post-run source/world audits verified **56 coordinate sidecars**, exact observed selection order including depot and repeats, original revealed customer-index mapping, retained sidecar runtime hashes, unchanged directed selected matrices, identical canonical problem/hint bytes versus release, identical dispatch sets and revealed worlds, and zero future coordinate rows supplied. Controls received no coordinate sidecar. Expected coordinate fingerprints were computed only after evaluation and never fed to an optimizer.

Candidate SHA256: `18dff01dbce3beeec66cb068864a094eb407bed8e18f32dad0e9f9f1a8e38ab3`; actual Cargo source closure and immutable binary are retained. Release SHA256: `440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d`. Native HGS SHA256: `7ace54f0a2dd5f7211963fa955361e0f83256bb8ebdb4e24129518f3cb3f9361`. The original source/instance hashes, complete declared plan, environment, all outcomes and per-epoch problem/hint/geometry evidence are retained in this folder and the four context folders.

The model dispatches new depot routes with unlimited vehicles; this experiment does not establish already-onboard moving-vehicle or locked-prefix performance. Original directed driving seconds are objective proxies, not physical metres. Original instances retain CC BY-NC4.0 research terms.

Reproduce audits/report from the lab root: `benchmarks/.venv/bin/python results/competition-round5/observed-geometry/generate_report.py observed01`. The complete native execution command is the frozen `run_all.py` command with this candidate SHA/manifest; use a new campaign name for any repeated evaluation.
