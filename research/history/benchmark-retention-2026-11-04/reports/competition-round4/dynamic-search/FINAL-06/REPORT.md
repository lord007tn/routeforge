# Frozen dynamic candidate06: replication and fresh-day results

The new guarded Rust backend closes most of the HGS gap. It beats HGS on the predeclared unseen four-day aggregate, while remaining slightly worse over the repeated seven-day cohort.

| Complete cohort | HGS cost | Candidate06 cost | Candidate vs HGS | Valid coverage / hard violations |
|---|---:|---:|---:|---|
| Initial seven days | 2369694 | 2376837 | +0.301% | All served / 0 |
| Paired repeat2 | 2366090 | 2381436 | +0.649% | All served / 0 |
| Paired repeat3 | 2367935 | 2382355 | +0.609% | All served / 0 |
| **Seven-day mean over3 evaluations** | **2367906.3** | **2380209.3** | **+0.520%** | **All served / 0** |
| **Four unseen days** | **1405223** | **1395151** | **-0.717%** | **All served / 0** |

Compared with the freshly measured release16d, the repeated seven-day candidate mean improves cost by 5.072%; the unseen four-day improvement is 4.409%.

| Unseen context / day | Fresh HGS | Fresh release16d | Candidate06 | Candidate vs HGS |
|---|---:|---:|---:|---:|
| 458 / 71 | 418610 | 438275 | 420948 | +0.559% |
| 258 / 79 | 275023 | 288992 | 276321 | +0.472% |
| 327 / 83 | 420919 | 425026 | 407102 | -3.283% |
| 313 / 89 | 290671 | 307204 | 290780 | +0.037% |

Frozen standalone identity: `b25b837e7cc013195bf0860ef0ddee3103ae1a4c9c0618e06a269481ffbbf912`.
Selected module identity: `8d5009e4628b40749ac61065aa3146dec45352bc0c4d498568c27f97633c6544`.

All runs retain one CPU16, three-second native controller epochs, one-second static routing allocations, unchanged due-neighbor0.35 and identical observed request streams. Reported costs are directed driving-second proxy weights. These depot-dispatch experiments do not establish quality or latency for moving vehicles with onboard jobs or locked prefixes.

- Three complete seven-day evaluations use the same one frozen candidate. Initial HGS controls are explicitly reused after exact equality audits; two subsequent replications rerun HGS alongside the candidate.
- The release16d comparator is one fresh complete seven-day cohort, explicitly reused for the two later candidate replications. The repeated baseline sum does not mean release16d was rerun three times.
- Four previously unseen day seeds were declared before execution and evaluated only after configuration freeze; all three backends were freshly run.
- The unseen aggregate HGS win is one complete four-day evaluation; it is not a universal or individually consistent HGS win.
- All native world replay, complete coverage, zero-hard-violation and epoch input/hint/policy/budget equality checks pass.
- Published-main integration has a different executable identity and requires its own validation; standalone prototype results are not relabeled as production-main results.

The native HGS gap is primarily an assignment/route-cooperation issue. An independent exact short-route reordering probe found only61 total potential gain across133 eligible06 routes, and none across13203 routes. The current Rust adapter also omits HGS's available coordinate hints; matrix-derived geometric neighborhoods are an opportunity for future controlled experiments.

Source and mechanism details: [round-four dynamic research](../../../../research/competitive-round4-dynamic.md). Machine-readable per-epoch equality evidence is in the four cited AUDIT directories. Five audit tests also reject altered CPU budgets, canonical inputs, arrival worlds and unverified objective claims.
