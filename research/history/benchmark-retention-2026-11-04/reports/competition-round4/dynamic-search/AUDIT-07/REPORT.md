# Matched native seven-day cohort

All seven day seeds and one configuration are reported together; no per-day winner selection.
Controls were freshly run in r4-fresh03-* under identical declared CPU and time allocations. Subsequent candidate cohorts explicitly reuse those exact controls after input, policy, dispatch-set and revealed-world equality checks.
Historical or separately reused process timings do not establish a simultaneous comparative speedup.
The native competition dispatch model starts new depot routes. It does not model already-onboard moving vehicles or locked live prefixes.
Directed integer driving seconds are proxy objective weights in the canonical distance field; they are not physical metres.

| Context / day | Fresh HGS | Fresh release16d | Candidate | Candidate vs HGS | Coverage / hard violations |
|---|---:|---:|---:|---:|---|
| 458 / 17 | 430233 | 450964 | 432556 | +0.540% | 494 / 0 |
| 258 / 13 | 284426 | 294411 | 282952 | -0.518% | 439 / 0 |
| 258 / 31 | 283418 | 301618 | 282570 | -0.299% | 446 / 0 |
| 327 / 23 | 394349 | 414234 | 399093 | +1.203% | 432 / 0 |
| 327 / 43 | 376809 | 410986 | 380856 | +1.074% | 446 / 0 |
| 313 / 11 | 322783 | 340957 | 323077 | +0.091% | 453 / 0 |
| 313 / 53 | 277676 | 294227 | 277057 | -0.223% | 461 / 0 |
| **Total** | **2369694** | **2507397** | **2378161** | **+0.357%** | **All served / 0** |

Candidate identity: `9aa71d3191b7146e08344762ea102a12ac4b5e0f8fd95bfc19bac71fc70c86d8`.
