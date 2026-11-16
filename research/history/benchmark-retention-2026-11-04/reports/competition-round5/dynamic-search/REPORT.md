# Dynamic assignment experiment scorecard

Every completed eleven-day campaign is retained, including rejected variants and adverse repeats.
All use the same original one-second static wall allocation, three-second controller setting and CPU16 affinity.
All frozen pins and their observed local source closures are rehashed by this collector.
Repeated development days are correlated observations, not independent unseen datasets.
Timing is shared-host full-controller observation; reused-control timings do not establish contemporaneous speed gains.
The original native HGS format includes source coordinates; the canonical Rust matrix-only input omits geometric metadata.
This collector does not establish a universal or state-of-the-art solver ranking.

| Candidate/cohort | Candidate | Fresh HGS | vs HGS | vs0.3.3 | HGS day wins |0.3.3 controls|
|---|---:|---:|---:|---:|---:|---|
|r5-exact01|3,802,935|3,784,874|+0.4772%|-0.0149%|1/11|fresh|
|r5-exact02|3,807,712|3,790,779|+0.4467%|+0.1107%|2/11|reused, audited|
|r5-exact03|3,817,682|3,817,605|+0.0020%|+0.3729%|4/11|reused, audited|
|r5-exact03-repeat|3,863,799|3,815,744|+1.2594%|+1.2380%|3/11|fresh|
|r5-exact04|3,781,128|3,796,399|-0.4022%|-0.9281%|8/11|reused, audited|
|r5-exact04-confirmation|3,752,062|3,740,925|+0.2977%|+0.0052%|5/11|fresh|
|r5-exact04-repeat|3,808,993|3,815,915|-0.1814%|-0.1785%|7/11|fresh|
|r5-exact05|3,770,399|3,777,185|-0.1797%|-1.1900%|8/11|reused, audited|

Native research instances retain their original CC BY-NC4.0 terms. Source code is original MIT work.
