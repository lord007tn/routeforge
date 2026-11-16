# Descriptive native-control variability

All included observations passed original world/input/policy/native-identity equality checks and full coverage. Reused control directories count once. CPU16 repeats and CPU20 observations remain separate; no cross-CPU result is treated as a repeat or ranked against another CPU. These few observations do not support p-values, confidence intervals or a claimed significance threshold.

| Campaign | CPU | HGS total | Release total | Candidate total | Candidate vs HGS |
|---|---:|---:|---:|---:|---:|
| dynamic03 | 16 | 3,817,605 | 3,803,500 | 3,817,682 | +0.0020% |
| dynamic03-repeat | 16 | 3,815,744 | 3,816,550 | 3,863,799 | +1.2594% |
| dynamic04 | 16 | 3,796,399 | 3,816,550 | 3,781,128 | -0.4022% |
| dynamic04-repeat | 16 | 3,815,915 | 3,815,806 | 3,808,993 | -0.1814% |
| observed01 | 20 | 3,825,732 | 3,850,685 | 3,831,659 | +0.1549% |

Release controls are reused by dynamic03 from exact01 and by dynamic04 from dynamic03-repeat. Those reuse links remain in the machine-readable source-directory ledger; they are not additional release experiments. HGS controls are fresh per listed campaign.

| Resource group / control | Unique day receipts | Median per-day range % of observed minimum | Largest per-day range % |
|---|---:|---:|---:|
| CPU16 / hgs | 44 | 0.7942% | 2.4112% |
| CPU16 / release_033 | 33 | 1.0630% | 1.9883% |
| CPU20 / hgs | 11 | 0.0000% | 0.0000% |
| CPU20 / release_033 | 11 | 0.0000% | 0.0000% |

A zero observed range on CPU20 means one observation per day, so repeat variability is unavailable. It is not evidence of deterministic results. CPU16 has only a few independent repeats; the displayed ranges are descriptive and are not error bounds on future runs.

CPU16 hgs: 4 distinct complete control cohorts, total-cost range 3,796,399–3,817,605, span 0.5586% of its minimum. This does not pool individual day ranges or claim statistical significance.
CPU16 release_033: 3 distinct complete control cohorts, total-cost range 3,803,500–3,816,550, span 0.3431% of its minimum. This does not pool individual day ranges or claim statistical significance.

The same dynamic03 executable changed from 3,817,682 to 3,863,799 on its complete repeated eleven-day cohort: +1.2080%. Its paired HGS gap changed from +0.0020% to +1.2594%. The first near-tie did not robustly repeat. This directly demonstrates why a small selected mean is insufficient here.

Interpretation: current small mean advantages cannot be separated convincingly from observed run-to-run variation with this evidence. That is an evidence limitation, not a proof that the algorithms have equal expected quality. Freeze a candidate/configuration, repeat complete matched cohorts, report every result, and then evaluate the predeclared fresh days.

Pending groups at capture: none. Reproduce: `benchmarks/.venv/bin/python results/competition-round5/observed-geometry/control_variability.py`.
