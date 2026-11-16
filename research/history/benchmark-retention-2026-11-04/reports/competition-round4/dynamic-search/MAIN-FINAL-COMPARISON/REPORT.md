# Actual final-main dynamic comparison

The final **0.3.3 full CLI** remains 0.571% more expensive than fresh HGS on seven known days. Its four predeclared unseen days are only 0.0439% cheaper. Across all eleven declared days it is 0.342% more expensive than HGS and 4.501% cheaper than our 16d release. **This does not establish a general win over HGS.**

| Actual full-CLI cohort | HGS | Final main | Release16d | Final vs HGS | Final wins / losses vs HGS |
|---|---:|---:|---:|---:|---:|
| Seven known days | 2,368,869 | 2,382,396 | 2,507,397 | +0.5710% | 1 / 6 |
| Four predeclared unseen days | 1,406,562 | 1,405,945 | 1,459,497 | -0.0439% | 2 / 2 |
| All 11 declared days | 3,775,431 | 3,788,341 | 3,966,894 | +0.3419% | 3 / 8 |

The win/loss column describes the final engine against HGS. Every declared day is shown below; none is replaced by a better standalone run. All eleven final results serve the complete identical revealed request stream with zero hard violations.

| Cohort / context / day | HGS | Final main | Release16d | Final vs HGS | Served / violations |
|---|---:|---:|---:|---:|---:|
| Known / 458 / 17 | 430,233 | 430,874 | 450,964 | +0.149% | 494 / 0 |
| Known / 258 / 13 | 284,227 | 284,160 | 294,411 | -0.024% | 439 / 0 |
| Known / 258 / 31 | 283,418 | 284,485 | 301,618 | +0.376% | 446 / 0 |
| Known / 327 / 23 | 394,349 | 398,910 | 414,234 | +1.157% | 432 / 0 |
| Known / 327 / 43 | 376,809 | 381,438 | 410,986 | +1.228% | 446 / 0 |
| Known / 313 / 11 | 322,516 | 324,602 | 340,957 | +0.647% | 453 / 0 |
| Known / 313 / 53 | 277,317 | 277,927 | 294,227 | +0.220% | 461 / 0 |
| Unseen / 458 / 71 | 419,114 | 419,352 | 438,275 | +0.057% | 490 / 0 |
| Unseen / 258 / 79 | 275,152 | 277,193 | 288,992 | +0.742% | 423 / 0 |
| Unseen / 327 / 83 | 420,919 | 418,150 | 425,026 | -0.658% | 444 / 0 |
| Unseen / 313 / 89 | 291,377 | 291,250 | 307,204 | -0.044% | 451 / 0 |

## Prototype replication stays separate

The frozen standalone06 prototype has a **+0.520%** aggregate HGS gap over three complete seven-day evaluations (21 day evaluations). Its initial/repeat2/repeat3 totals and adverse runs are retained separately in comparison.json. Its one four-day unseen run was **-0.717%** versus HGS; the actual full CLI repeats only **-0.0439%**. That larger prototype advantage did not robustly repeat.

Final executable: `440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d`. Standalone06: `b25b837e7cc013195bf0860ef0ddee3103ae1a4c9c0618e06a269481ffbbf912`. The selected dynamic source module matches (`8d5009e4628b40749ac61065aa3146dec45352bc0c4d498568c27f97633c6544`), while the executable, entry path, construction and clock context differ. The measured full CLI, rather than a selected prototype score, is the release result.

## Budgets, resources and audit boundaries

Both fresh final-main and HGS runs use CPU16, the unchanged due-neighbor0.35 dispatch policy, three-second controller epochs and one-second static routing allocations. The official HGS wrapper subtracts two seconds and enforces a minimum one-second solve. Post-run arrival fingerprints, actions, complete coverage, native world costs, canonical input/hint bytes, policies, source identities and budgets are rechecked by this generator through the frozen audit code. The 16d costs are reused from explicitly named historical fresh cohorts only after those equality checks; their old process timings support no current comparative speed claim.

| Fresh 11-day process observations | Final main | HGS |
|---|---:|---:|
| Summed controller wall seconds | 76.296 | 71.852 |
| Summed controller CPU seconds | 59.38 | 59.54 |
| Day wall minimum seconds | 6.635 | 6.086 |
| Day wall maximum seconds | 7.688 | 7.595 |
| Maximum day peak RSS MiB | 48.98 | 49.24 |

These are complete multi-epoch controller processes, not per-epoch latency bounds. Across 56 nonempty final-main calls, Rust plus the separately invoked external validation takes median 1.108s, range 1.040–1.278s; Rust-reported elapsed values range 996–1010ms. A one-second search setting is not an end-to-end one-second guarantee.

Costs are directed integer driving-second proxy weights stored in the canonical distance field, not physical metres. This research benchmark dispatches new depot routes with unlimited vehicles; it does not evaluate moving vehicles with onboard riders or locked prefixes. The tiny unseen margin and one complete final evaluation do not establish statistical or universal superiority. Geometry-derived prototype experiments are separate exploratory work and are not included here.

Reproduce the read-only consolidation from the lab root:

```sh
python3 results/competition-round4/dynamic-search/MAIN-FINAL-COMPARISON/generate_final_report.py
```

All audit paths, hashes, per-day fresh resources and exact epoch evidence are retained in comparison.json. No online policy receives retained future observations.
