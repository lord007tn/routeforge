# Matched native seven-day cohort

All seven day seeds and one configuration are reported together; no per-day winner selection.
Controls were freshly run in r4-fresh03-* under identical declared CPU and time allocations. Subsequent candidate cohorts explicitly reuse those exact controls after input, policy, dispatch-set and revealed-world equality checks.
Historical or separately reused process timings do not establish a simultaneous comparative speedup.
The native competition dispatch model starts new depot routes. It does not model already-onboard moving vehicles or locked live prefixes.
Directed integer driving seconds are proxy objective weights in the canonical distance field; they are not physical metres.

| Context / day | Fresh HGS | Fresh release16d | Candidate | Candidate vs HGS | Coverage / hard violations |
|---|---:|---:|---:|---:|---|
| 458 / 17 | 430233 | 450964 | 431258 | +0.238% | 494 / 0 |
| 258 / 13 | 284426 | 294411 | 286331 | +0.670% | 439 / 0 |
| 258 / 31 | 283418 | 301618 | 284531 | +0.393% | 446 / 0 |
| 327 / 23 | 394349 | 414234 | 402563 | +2.083% | 432 / 0 |
| 327 / 43 | 376809 | 410986 | 378261 | +0.385% | 446 / 0 |
| 313 / 11 | 322783 | 340957 | 323136 | +0.109% | 453 / 0 |
| 313 / 53 | 277676 | 294227 | 277222 | -0.163% | 461 / 0 |
| **Total** | **2369694** | **2507397** | **2383302** | **+0.574%** | **All served / 0** |

Candidate identity: `8046c77182633c064fccfca0e3f16025756d75a44e6381cb6e2e037ead37cad9`.
