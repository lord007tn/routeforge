# Actual main native validation with explicitly reused controls

Only the actual main backend was rerun. Immutable HGS/CD714/prototype08 controls are explicitly reused after exact input/hint/policy/budget/world equality checks. Their historical wall timings are not new measurements or a simultaneous speed comparison.

| Context/day | HGS | CD714 | Prototype08 | Actual main | Main vs CD | Valid/full coverage |
|---|---:|---:|---:|---:|---:|---|
| ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt/17 | 430252 | 458973 | 452275 | 449310 | -2.105% | Yes |
| ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt/13 | 284227 | 306615 | 296972 | 295105 | -3.754% | Yes |
| ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt/31 | 281929 | 298724 | 295722 | 298323 | -0.134% | Yes |
| ORTEC-VRPTW-ASYM-02182cf8-d1-n327-k20.txt/23 | 394349 | 438132 | 418956 | 409839 | -6.458% | Yes |
| ORTEC-VRPTW-ASYM-02182cf8-d1-n327-k20.txt/43 | 376809 | 429081 | 403229 | 406747 | -5.205% | Yes |
| ORTEC-VRPTW-ASYM-0797afaf-d1-n313-k20.txt/11 | 323275 | 347608 | 333485 | 337472 | -2.916% | Yes |
| ORTEC-VRPTW-ASYM-0797afaf-d1-n313-k20.txt/53 | 276810 | 303285 | 288320 | 293560 | -3.207% | Yes |
| TOTAL | 2367651 | 2582418 | 2488959 | 2490356 | -3.565% | Yes |
