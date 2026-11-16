# Actual main native validation with explicitly reused controls

Only the actual main backend was rerun. Immutable HGS/CD714/prototype08 controls are explicitly reused after exact input/hint/policy/budget/world equality checks. Their historical wall timings are not new measurements or a simultaneous speed comparison.

| Context/day | HGS | CD714 | Prototype08 | Actual main | Main vs CD | Valid/full coverage |
|---|---:|---:|---:|---:|---:|---|
| ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt/17 | 430252 | 458973 | 452275 | 449938 | -1.969% | Yes |
| ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt/13 | 284227 | 306615 | 296972 | 296445 | -3.317% | Yes |
| ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt/31 | 281929 | 298724 | 295722 | 300635 | 0.640% | Yes |
| ORTEC-VRPTW-ASYM-02182cf8-d1-n327-k20.txt/23 | 394349 | 438132 | 418956 | 413731 | -5.569% | Yes |
| ORTEC-VRPTW-ASYM-02182cf8-d1-n327-k20.txt/43 | 376809 | 429081 | 403229 | 410445 | -4.343% | Yes |
| ORTEC-VRPTW-ASYM-0797afaf-d1-n313-k20.txt/11 | 323275 | 347608 | 333485 | 344357 | -0.935% | Yes |
| ORTEC-VRPTW-ASYM-0797afaf-d1-n313-k20.txt/53 | 276810 | 303285 | 288320 | 294638 | -2.851% | Yes |
| TOTAL | 2367651 | 2582418 | 2488959 | 2510189 | -2.797% | Yes |
