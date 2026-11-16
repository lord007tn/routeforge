# Frontier ruin: do not advance after fresh native screen

All six predeclared original Ghent5k/10kseed42 native solves completed with
independent full coverage, feasibility and objective replay. The selected
candidate is5f0bed019d0770a83a6ef4ded3d7120588c04627ffcda7804f5fc16a3d0400a2,
with its29-file actual native source closure and31-file test/native union.
The22focused tests, strict Clippy, native build and file-only preflight passed
before any cost. No other experimental policy is composed.

| Original case,seed42 | Frontier | Fresh release4409 | Fresh FILO2 |
|---|---:|---:|---:|
|5,000 stops|134600|135012|133928|
|10,000 stops|243991|243541|243045|

Candidate beats release at5k but loses at10k. Aggregate cost is+0.010038%
versus release and+0.429208%versus FILO2; both FILO2 pairs are losses.
The predeclared strict both-controls/both-sizes advancement gate fails.
No eight-row expansion, confirmation, parameter tuning or promotion follows.
This is a small matched-budget development screen, not a general quality claim.

All six use CPU4, one thread,30snominal,40swholeCPU/wall and8GiB; outer21.
Orders are candidate/release/FILO2 then reverse. The algorithm environment is
empty, constructor/native settings and all common models/checkers are unchanged.
All other compilers/tests/helpers/timers were held during measurements; source
text preparation continued on the separate dynamic branch. Physical host
isolation is not claimed. Root session21698 is terminal/reaped, exit0.

Actual CPU seconds candidate/release/FILO2:5k29.70/29.72/29.59;
10k29.77/29.75/29.63. Walls respectively30.1528/30.1353/30.2779 and
30.2304/30.2478/30.3449. Equal configured caps are not identical consumed CPU.
No solver observation was rerun, replaced or selected from duplicates.

The donor oracle proves the exposed-frontier property and canonical tests
prove its guarded behavior. They do not establish that the timed population
visits better assignments. This screen does not isolate the causal effects of
changed donor selection, repair trajectory or added work. No equal-work
throughput result or unsupported explanation is inferred.

See [the complete comparison](native-quality/r5-frontier01/COMPARISON.json),
[process receipts](native-quality/r5-frontier01/RECEIPT.json) and
[all screened outcomes](native-quality/r5-frontier01/REPORT.md).
