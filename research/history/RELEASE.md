# RouteForge v3: measured engine release

Built locally on 16 October 2026 in this standalone laboratory. This is a working
Rust optimization engine and reproducible comparison project. It has substantial
measured gains over v2, including live repair, but does **not** beat every mature
solver or solve every rich instance completely.

## Delivered engine

- Two guarded exact backends for small static problems, with independent
  exhaustive reference tests and explicit floating-point qualifications.
- Parallel rich search, whole-job ejection, bounded targeted ruin/repair,
  constructor diversity and granular delivery neighborhoods.
- Independent compatibility-component solving where the actual eligibility
  graph separates, with partitioned warm starts and an incumbent quality floor.
- Multi-window and alternative-place services, multi-pickup/drop jobs,
  precedence, capacity dimensions, fuel/refuelling, skills, passenger eligibility
  and simultaneous passenger mixing policies.
- Observed-state replanning: actual onboard loads and pickup clocks, completed
  history, remaining route limits, vehicle ownership, accepted next activities,
  cancellations, supplied congestion/weather updates and revisioned sessions.
- Rust library plus `solve`, `improve`, `validate`, `replan`, `validate-replan`
  and JSONL `stream` commands. The original validated v2 scheduler/model/travel
  components were extended; this is not a claim that every file was rewritten.

Ten catalogue profiles are supported through the canonical JSON model. The
profile inventory (`engines/routeforge-v3/PROFILES.md`) lists the implemented semantics; EV charging and split delivery are not implemented by renaming a profile.

## Final artifacts and checks

Default executable: `engines/routeforge-v3/bin/routeforge`, package version 0.3.0,
x86-64 Linux/WSL. SHA256:

`8d6c6a96b115da137a446690fd0b937e02f0f664ef53367f86f2d45242bf652f`

Check receipt (`results/release/check-receipt.json`): **89 Rust tests and 12
Python adapter/replay tests passed**, plus all-target Clippy with warnings
denied. This includes exact-oracle comparisons, constraint regressions,
component remapping/independence/warm floors, fractional live JSON clocks,
commitment preservation and stale-world session fences. The runnable
live example (`examples/live/README.md`) also passed both CLI validators. The
actual JSONL demonstration passed initialization, replanning, duplicate
detection, accepted-location substitution rejection and current snapshot checks.

Release identities, compiler/CPU/runtime observations and source hashes are
under `results/release`. Resolved dependency licence texts are
under `engines/routeforge-v3/third-party-licenses`.
No remote repository, SaaS deployment
or driver dispatch was created.

## Final main-executable results

The following are actual timed search-release `240f1b65` runs, not the standalone
decomposition prototype. The packaged `8d6c6a96` adds only the final session
location-identity fence and its tests; static `solve`/`improve` and standalone
`replan` search are unchanged. Saved plans are replayed with the packaged
verifier, while their performance retains the optimizer's actual identity.
Rich scale comparisons use the original canonical inputs, seed 42,
a nominal 30-second search and four CPU cores, with identical limits for v2.
Coverage and hard feasibility precede cost; shorter partial plans are not
declared distance wins over more complete plans.

| Workload | Preserved Rust v2 | Final v3 | Interpretation |
|---|---:|---:|---|
| Synthetic constrained bus, 5,000 requests / 10,000 activities / 160 vehicles | 2,959 served | **4,441 served**, 30.23s | 1,482 additional requests, +50.1%; still 559 omitted. |
| Synthetic constrained delivery, 5,000 stops / 160 vehicles | 4,759 served | **4,946 served**, 30.12s | 187 additional deliveries; still 54 omitted. |
| Synthetic rich bus, 5,000 requests / 10,000 available vehicles | 4,998 served, 1,695 used | **5,000 served, 1,232 used**, 29.22s | Available fleet differs from active/used fleet. |
| Synthetic static delivery, 10,000 stops / 10,000 available vehicles, cold start | 7,355,478.63 distance units | **9,297,897.50**, 30.17s | Both complete, 1,040 vehicles; v3 loses by 26.4%. |
| Same delivery problem, v3 `improve` from retained v2 plan | 7,355,478.63 starting distance | **7,024,624.16** | Both complete, 1,040 vehicles; verified 4.50% improvement from that hint. |
| Original project London, 7 stops / 3 vehicles | Historical heuristic result | **60,076m**, about 0.06s | Full coverage; restricted exact enumeration completed and replayed. |

These are measured samples, not statistical guarantees. The synthetic city
fixtures have independently checked complete feasible witnesses that were never
fed to the solver. Remaining omissions are search weaknesses, not infeasibility
proofs. The cold-start loss remains visible beside the warm-start improvement.

For mature static comparisons, a third-party reference solver, OR-Tools, PyVRP and VROOM were
executed. Shared integer-derived cases retain an explicit rounding contract.
The frozen `c9e06a0e` candidate's one-core static backend is unchanged by the
new component branch, which requires at least two workers. Those historical
measurements retain their own binary identity and are replayed with the final
verifier; they are not relabelled as final-binary performance runs.

- Homberger C1000: c9 distance 47,546,202 versus v2 54,611,926, but PyVRP
  42,482,673 is better under the matched one-core 30-second search contract.
- Loggi1000: c9 3,106,950 versus PyVRP 2,905,460. Loggi400: c9 3,520,510
  versus PyVRP 3,387,160. These remain quality gaps.
- Ghent5k: c9 267,520 versus v2 277,060; direct PyVRP 259,372 is better,
  with 37.07s total wall including native model setup. At Ghent10k c9
  returns 499,015 within its 30-second search; extended PyVRP obtains
  491,568 in 53.98s total wall. The latter is a different deadline outcome.
- The reference solver returns validated results on supported small cases and times out or aborts
  on some others. An external timeout is not an infeasibility proof or a general
  size limit. Unsupported rich competitor adapters are not ranked as losses.

Full matched receipts and selected comparisons are in
`results/FINAL_COMPARISON.md` and
methodology (`benchmarks/README.md`).
Historical pilots, setup failures and superseded candidates are retained and
labelled separately. The first final-London harness attempt selected an
unavailable affinity index; the corrected
verified run (`results/final-240f1b65-original-london-verified/summary.json`)
is authoritative. The engine did not run during that setup failure.

## Live reoptimization and occupied-fleet scale

Final warm/cold replay (`results/live-stress/final-240f1b65/REPORT.md`) regenerated
all 16 plans against archived request bytes. **16/16 passed separate
`validate-replan` invocations**, and all eight warm/cold pairs used identical
residual constraints. Old predecessor hints and initial-solve timings remain
attributed to their original engine. Final process wall maximum was 5.482s
over these 16 samples; that is not a production p95 estimate or hard deadline.

Final all-active replay (`results/live-stress/all-active/final-240f1b65/REPORT.md`)
uses **10,000 actually occupied vehicles**, each with ten initially outstanding
onboard deliveries and a committed next stop:

| Epoch | Remaining work served | Complete process wall | Peak solver RSS |
|---|---:|---:|---:|
| Initial observed state | 100,000 / 100,000 | 4.093s | 855.3 MiB |
| Every vehicle completes one drop; traffic/rain changes; 100 new paired bookings | 90,100 / 90,100 | 7.968s | 939.9 MiB |

Both are dispatchable and pass separate external validation. External replay
additionally took 3.806s / 3.653s and about 1,389 / 1,319 MiB peak RSS. In epoch
two, the 90,000 remaining carried jobs retain their physical owner. These
synthetic stop-boundary tests establish exercised state handling and scale;
they do not represent an arbitrary flexible 100,000-stop assignment, real road
telemetry or superiority over competitors. Earlier 1,000-active-vehicle tests
are retained with their actual `5325afbf` binary identity.

The parser fix preceding this release enables round-trip accurate `f64` JSON
conversion. Earlier c9 rich-live artifacts that failed strict residual-model
comparison remain retained and excluded from validated results. No constraint
tolerance was relaxed. A session also prevents an older revision or observation
from clearing a failed newer world's stale-plan flag. The final session-only
patch freezes the accepted location ID across full-model replacements, including
the event completing that stop; array-index equality alone is insufficient.

## Operating boundaries and reproduction

Read `engines/routeforge-v3/LIVE.md` before publishing a live plan.
Successful process exit may contain partial work; inspect coverage, required
omissions, `dispatchable`, session `plan_current` and revision fences. Accepted
prefixes constrain order/place, and churn is audited; soft churn optimization
is not implemented. JSONL execution is synchronous. The host supplies durable
events, coalescing, cancellation and atomic revision-based publication.

Search budgets are cooperative, with additional validation, transformation and
JSON I/O time. Supplied matrices/traffic/weather are inputs; no road provider,
weather predictor, shared pump/charger queue, transfers, driver duty model or
production acceptance is implied. Dense matrices remain quadratic in memory.

```sh
bash tools/build.sh
bash tools/check.sh
python3 examples/live/demo.py --engine engines/routeforge-v3/bin/routeforge
benchmarks/.venv/bin/python benchmarks/run.py --cases solomon-r101 \
  --engines v3 v2 ortools pyvrp vroom --profile integer-static \
  --seconds 30 --cores 1 --cpu-offset 0 --name a-new-comparison
```

Build and Python dependency setup are in [README.md](README.md). Keep original
data, full generated payloads and immutable binary snapshots by copying this
entire folder. The Git snapshot tracks source, manifests and reviewable
receipts; bulky raw artifacts and disposable environments are excluded.
`ARTIFACTS.json` and `tools/artifact_inventory.py --verify`
support integrity checking after a full-folder copy.
