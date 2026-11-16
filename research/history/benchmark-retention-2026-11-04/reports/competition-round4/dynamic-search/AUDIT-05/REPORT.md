# Matched native seven-day cohort

All seven day seeds and one configuration are reported together; no per-day winner selection.
Controls were freshly run in r4-fresh03-* under identical declared CPU and time allocations. Subsequent candidate cohorts explicitly reuse those exact controls after input, policy, dispatch-set and revealed-world equality checks.
Historical or separately reused process timings do not establish a simultaneous comparative speedup.
The native competition dispatch model starts new depot routes. It does not model already-onboard moving vehicles or locked live prefixes.
Directed integer driving seconds are proxy objective weights in the canonical distance field; they are not physical metres.

| Context / day | Fresh HGS | Fresh release16d | Candidate | Candidate vs HGS | Coverage / hard violations |
|---|---:|---:|---:|---:|---|
| 458 / 17 | 430233 | 450964 | 432859 | +0.610% | 494 / 0 |
| 258 / 13 | 284426 | 294411 | 286093 | +0.586% | 439 / 0 |
| 258 / 31 | 283418 | 301618 | 284370 | +0.336% | 446 / 0 |
| 327 / 23 | 394349 | 414234 | 402544 | +2.078% | 432 / 0 |
| 327 / 43 | 376809 | 410986 | 381981 | +1.373% | 446 / 0 |
| 313 / 11 | 322783 | 340957 | 324212 | +0.443% | 453 / 0 |
| 313 / 53 | 277676 | 294227 | 281452 | +1.360% | 461 / 0 |
| **Total** | **2369694** | **2507397** | **2393511** | **+1.005%** | **All served / 0** |

Candidate identity: `2243049c704515fb9f2516a37df2ea62aa6660ba3870f3e7c0753b85b60babd8`.
