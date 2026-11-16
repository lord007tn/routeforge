# Faster equal work, but FILO2 still wins both native cases

The exact frozen candidate passed the predeclared equal-work CPU gate before
this six-run quality screen. No algorithm or setting changed between that gate
and native execution. All three engines used the same original inputs,seed42,
oneCPU4,30s nominal search,40s external CPU/wall and8GiB. The5k order was
candidate/release/FILO2;10k reversed to FILO2/release/candidate. Every outcome
is independently verified for full coverage,hard feasibility and objective.

| Stops | Inline candidate | Fresh release4409 | Fresh FILO2 | Candidate vs FILO2 |
|---|---:|---:|---:|---:|
|5000|134871|134909|134093|+0.5802%|
|10000|243306|243401|242914|+0.1614%|
|Total|378177|378310|377007|+0.310339%|

Candidate improves both fresh release cases,total-0.035156%, but loses both
FILO2 cases. This fails the declared strict-win gate against BOTH controls on
BOTH sizes. Do not expand to the eight-row cohort or consume confirmation
seeds. The speed change is retained as a useful engineering result, not a
champion solver or a new production/default release. All previous losses remain.

All5k plans use51 vehicles; all10k plans use101. Actual sampled whole-tree CPU
is29.66/29.73/29.73s at5k and29.62/29.79/29.79s at10k (respectively FILO2/
release/candidate within each size). Configured equal caps do not imply equal
consumption. Observed wall times range30.12-30.35s, including CLI and wrapper
overhead. Raw per-process measurements and sampled RSS remain available rather
than attributing the fixed-work gain directly to native wall time or quality.

Root session81204 completed exit0/reaped. Other agent builds/tests/helpers and
timers were held and an actual process scan found none before launch; physical
host isolation is not claimed. The default4409 was freshly rehashed unchanged.
The candidate native SHA is
bef866d7728bd5e2973de23ab7d0cb3a549f4aa1d2fbc52b5479bd505b0deed2.

Evidence: native-quality/r5-inline-native01/{PLAN.json,RECEIPT.json,COMPARISON.json,REPORT.md};
the unchanged harness preserves all six original outputs,independent checks,
environment/model/budget identities and raw stdout/resources in
results/competition-round5/benchmark-lab/r5-inline-native01-{5000,10000}/.
CPU-DECISION.md separately describes the16-child matched-work result. This
two-size development screen is not held-out statistical or operational proof.
