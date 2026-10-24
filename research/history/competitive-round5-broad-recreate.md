# Round 5 separate recreate reach

Source-led hypothesis: recipient-route reach during recreate is too closely coupled to the original small local/ruin neighborhood. The pinned FILO2 source separately stores a broad customer-neighbor list for recreate and a sparse graph for local moves. This experiment is written from our original Rust localized kernel; no competitor implementation is copied or linked.

The sole search-policy change is the fixed 256-neighbor/eight-route-target recreate expansion specified in `results/competition-round5/broad-recreate/PROTOCOL.md`. All original first-48 route candidates are mandatory, including when they exceed the target. Original 64-neighbor local/ruin lists and move formulas are retained. Wider gap scans change blink RNG consumption and can change subsequent trajectories. The experiment includes its additional preprocessing and verified-entry floor cost within the process clock.

The isolated source, example and tests are `engines/routeforge-v3/{src,examples,tests}/broad_recreate.rs`. Production files and defaults remain unchanged. The example can select the unchanged original kernel with `LOCAL_BROAD_REFERENCE=1`, providing a same-CLI computational comparison when explicitly configured.

The release build and all 11 focused tests pass, with Clippy warnings denied. Tests include 384 fixed prefixes whose original neighborhood already reaches every recipient; they retain identical original search counters and route orders. A separate canonical scheduler oracle proves a broader recipient wins when a feasible worse original route exists. Other tests retain all 48 original distinct routes despite the target of eight, check singleton/empty-slot costs, interrupt a partial recreate then roll back, preserve complete coverage and the canonical floor for 48 expanded-search iterations, and refuse malformed/unverified/expired/zero-work inputs without mutation. Inherited delta/transaction/split/string/cycle tests remain intact. The first compile attempt's sum-type inference error and subsequent repaired receipts are preserved.

Frozen binary SHA-256: `9b481dfce579a2c57b3c12d5126df3ef9cc6881c674a18f101396af3a08c9c36`. Its actual 27-file Cargo local dependency closure is pinned with exact sources, dependency file, manifest and executable under `results/competition-round5/broad-recreate/candidates/<sha>/`. This is an observed source closure, not an independent clean-rebuild proof. `HANDOFF.json` records all source/test/log/protocol/environment hashes and the complete consumed `LOCAL_*` configuration. `capture_handoff.py` reproduces metadata validation without building or running a solver.

The original stochastic blink remains enabled for reach-only isolation. `recreate_gaps` counts evaluated nonempty-route gaps, while `recreate_blink_skips` records omitted gap evaluations; empty fleet slots are counted as feasible recipient routes. The exact-gap oracle uses strings disabled, so blinking cannot hide an oracle gap. Additional neighbors and entry floor verification consume the same continuous process budget. Final publication retains the original nominal-clock behavior, including canonical replay after search; no hard whole-CLI solver-deadline claim is introduced.

Builds were held until the parent cue, used isolated `.cache/round5-broad-target` on CPUs 5–7, and stopped before the parent-owned screen. The worker did not launch optimization timings. No production integration occurred.

## Completed parent-owned screen: negative

`results/competition-round5/broad-recreate/broad01-reach42/` retains the frozen plan, commands, raw-result references, comparison and report. All six outcomes have complete required coverage and pass both independent feasibility checks. The same frozen binary and two-knob environment cover both sizes. Actual CPU4, nominal 30 s search, hard 40 s wall/CPU caps, one worker and 8 GiB; backend order was candidate→release→FILO2 at 5k and FILO2→release→candidate at 10k. Other agent builds/timers were held; physical host isolation is not claimed.

| Stops | Broad recreate | Fresh release | Fresh FILO2 | vs release | vs FILO2 |
|---|---:|---:|---:|---:|---:|
| 5,000 | 134,869 | 134,436 | 133,957 | +0.3221% | +0.6808% |
| 10,000 | 244,280 | 243,618 | 242,676 | +0.2717% | +0.6610% |

Both cases lost to both controls. The two-row aggregate is +0.2896% versus release and +0.6680% versus FILO2. These are original-model, matched-budget development observations, rather than a completed eight-row cohort or confirmation result.

| Candidate measurement | 5,000 stops | 10,000 stops |
|---|---:|---:|
| Whole-process wall s | 30.1099 | 30.1931 |
| Sampled process-tree CPU s | 29.58 | 29.69 |
| Peak process-tree RSS KiB | 49,700 | 92,596 |
| ILS iterations | 112,928 | 131,947 |
| Recreate calls | 2,844,330 | 3,215,916 |
| Original recipient routes per call | 5.7966 | 6.0030 |
| Additional recipient routes per call | 2.1839 | 2.0258 |
| Capacity-compatible route visits | 17,267,720 | 9,751,289 |
| Evaluated nonempty recreate gaps | 734,044,269 | 728,674,774 |
| Original stochastic blink skips | 14,928,104 | 14,811,780 |
| Whole-fleet fallback calls | 153,555 | 172,724 |
| Recreate expiry / repair rollback | 1 / 1 | 1 / 1 |

The expansion was exercised: it added roughly two recipient routes per recreate call while preserving all original candidates. Recreate gap evaluations account for 74.60% and 77.04% of the combined candidate counter. These are work counts, not phase CPU or wall-time attribution; preprocessing, canonical input verification, recreate and local search were not timed separately. Wider scans consume additional original blink draws, so different trajectories and work mixes are expected. The one interrupted final recreate per run rolled back; final coverage and feasibility remained complete.

The tested global 256/eight-target expansion does not provide evidence for promotion. It does not prove that every broader recipient policy fails, nor isolate which additional scans or trajectory changes caused the adverse scores. No parameter or per-case choice was selected from these outcomes, and no confirmation seed was consumed. All negative outputs remain retained. The pin, environment, driver and predeclared plan are unchanged. `capture_handoff.py` validates those identities and reproducibly updates `HANDOFF.json` with exact costs, counters, result hashes and the negative decision from the retained screen.
