# Matched native seven-day cohort

All seven day seeds and one configuration are reported together; no per-day winner selection.
Controls were freshly run in r4-fresh03-* under identical declared CPU and time allocations. Subsequent candidate cohorts explicitly reuse those exact controls after input, policy, dispatch-set and revealed-world equality checks.
Historical or separately reused process timings do not establish a simultaneous comparative speedup.
The native competition dispatch model starts new depot routes. It does not model already-onboard moving vehicles or locked live prefixes.
Directed integer driving seconds are proxy objective weights in the canonical distance field; they are not physical metres.

| Context / day | Fresh HGS | Fresh release16d | Candidate | Candidate vs HGS | Coverage / hard violations |
|---|---:|---:|---:|---:|---|
| 458 / 17 | 430233 | 450964 | 434152 | +0.911% | 494 / 0 |
| 258 / 13 | 284426 | 294411 | 285050 | +0.219% | 439 / 0 |
| 258 / 31 | 283418 | 301618 | 285374 | +0.690% | 446 / 0 |
| 327 / 23 | 394349 | 414234 | 408004 | +3.463% | 432 / 0 |
| 327 / 43 | 376809 | 410986 | 375564 | -0.330% | 446 / 0 |
| 313 / 11 | 322783 | 340957 | 323984 | +0.372% | 453 / 0 |
| 313 / 53 | 277676 | 294227 | 280786 | +1.120% | 461 / 0 |
| **Total** | **2369694** | **2507397** | **2392914** | **+0.980%** | **All served / 0** |

Candidate identity: `7d4f34d1fbc02e89bf6c87a97e43f500230b1606865a5890625145c310123927`.
