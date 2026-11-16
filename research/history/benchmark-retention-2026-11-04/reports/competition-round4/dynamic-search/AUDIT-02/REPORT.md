# Matched native seven-day cohort

All seven day seeds and one configuration are reported together; no per-day winner selection.
Controls were freshly run in r4-fresh03-* under identical declared CPU and time allocations. Subsequent candidate cohorts explicitly reuse those exact controls after input, policy, dispatch-set and revealed-world equality checks.
Historical or separately reused process timings do not establish a simultaneous comparative speedup.
The native competition dispatch model starts new depot routes. It does not model already-onboard moving vehicles or locked live prefixes.
Directed integer driving seconds are proxy objective weights in the canonical distance field; they are not physical metres.

| Context / day | Fresh HGS | Fresh release16d | Candidate | Candidate vs HGS | Coverage / hard violations |
|---|---:|---:|---:|---:|---|
| 458 / 17 | 430233 | 450964 | 434551 | +1.004% | 494 / 0 |
| 258 / 13 | 284426 | 294411 | 286484 | +0.724% | 439 / 0 |
| 258 / 31 | 283418 | 301618 | 284930 | +0.533% | 446 / 0 |
| 327 / 23 | 394349 | 414234 | 403391 | +2.293% | 432 / 0 |
| 327 / 43 | 376809 | 410986 | 385620 | +2.338% | 446 / 0 |
| 313 / 11 | 322783 | 340957 | 324936 | +0.667% | 453 / 0 |
| 313 / 53 | 277676 | 294227 | 280977 | +1.189% | 461 / 0 |
| **Total** | **2369694** | **2507397** | **2400889** | **+1.316%** | **All served / 0** |

Candidate identity: `6b5689b85979e782770a5666f1cebaec7ba3da826d7cde9dd9c81ad9d5f714b7`.
