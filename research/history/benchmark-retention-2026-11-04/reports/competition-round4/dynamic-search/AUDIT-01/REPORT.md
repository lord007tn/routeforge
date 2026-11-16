# Matched native seven-day cohort

All seven day seeds and one configuration are reported together; no per-day winner selection.
Controls were freshly run in r4-fresh03-* under identical declared CPU and time allocations. Subsequent candidate cohorts explicitly reuse those exact controls after input, policy, dispatch-set and revealed-world equality checks.
Historical or separately reused process timings do not establish a simultaneous comparative speedup.
The native competition dispatch model starts new depot routes. It does not model already-onboard moving vehicles or locked live prefixes.
Directed integer driving seconds are proxy objective weights in the canonical distance field; they are not physical metres.

| Context / day | Fresh HGS | Fresh release16d | Candidate | Candidate vs HGS | Coverage / hard violations |
|---|---:|---:|---:|---:|---|
| 458 / 17 | 430233 | 450964 | 439512 | +2.157% | 494 / 0 |
| 258 / 13 | 284426 | 294411 | 289476 | +1.776% | 439 / 0 |
| 258 / 31 | 283418 | 301618 | 289304 | +2.077% | 446 / 0 |
| 327 / 23 | 394349 | 414234 | 405318 | +2.782% | 432 / 0 |
| 327 / 43 | 376809 | 410986 | 392148 | +4.071% | 446 / 0 |
| 313 / 11 | 322783 | 340957 | 330708 | +2.455% | 453 / 0 |
| 313 / 53 | 277676 | 294227 | 289910 | +4.406% | 461 / 0 |
| **Total** | **2369694** | **2507397** | **2436376** | **+2.814%** | **All served / 0** |

Candidate identity: `f298bb13b105771a31f563f06747eb452a8d5c918dca694de30e28e201d1ea15`.
