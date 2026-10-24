# Incidence updates preserve the search, but setup loses to the grouped evaluator

The registered fixed-work diagnostic (`../../engines/tour-search/verification/incidence-cache-protocol.md`)
completes on 2026-10-18. All 180 triple records, covering 540 arm executions,
have identical selected moves, affected rows, physical owner states and final
costs. The incidence prototype is **not integrated**: it is slower than the
actual grouped evaluator in every paired repetition at every frontier.

The raw summary (`../../results/competition-round5/tour-search/incidence-cache-ghent2-01/summary.json`)
records `stop_component_not_repeatably_faster_than_actual_grouped`. The gate
required at least 24/30 strict paired wins and a median paired total-time ratio
below 1 at each of six frontiers. Every frontier records 0/30 wins.

These are six fixed frontiers over two reused Ghent2 constructor inputs, not
six independent datasets, 180 independent routing problems or a cold solver
quality comparison. The production executable remains unchanged. No FILO2
rerun or new route-quality result follows from this component experiment.

## All declared measurements

Each frontier uses 64 roots, 512 fixed nearest/reverse-neighbor edges, 22,528
short-block primitives and 512 conservative SWAP* slots. Fresh state and caches
are built for every arm. Thirty repetitions use the three registered cyclic
orders equally. All methods stop at 32 accepts or identical exhaustion.

| Stops / frontier seed | Accepts per repetition | Final cost | Full median ms | Incidence median ms | Actual grouped median ms | Median paired incidence/grouped ratio | Incidence wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5000 / 17 | 3 | 150465 | 1.899504 | 5.481981 | 0.397863 | 13.67 | 0/30 |
| 5000 / 31 | 0 | 150501 | 0.628346 | 4.692954 | 0.298726 | 16.07 | 0/30 |
| 5000 / 47 | 0 | 150501 | 0.588931 | 4.706408 | 0.281894 | 16.75 | 0/30 |
| 10000 / 17 | 2 | 265272 | 1.450899 | 5.466073 | 0.507989 | 10.81 | 0/30 |
| 10000 / 31 | 0 | 265303 | 0.752364 | 4.993964 | 0.458892 | 10.86 | 0/30 |
| 10000 / 47 | 0 | 265303 | 0.814573 | 4.933920 | 0.452310 | 10.83 | 0/30 |

Ratios are medians of the 30 paired ratios, rather than ratios of the two
reported medians. The three-move 5k and two-move 10k paths recur in all 30
repetitions; repetition does not create new search trajectories.

The arm total includes State/cache/index setup, selection, checked application,
affected-row trace materialization, incidence updates and final original-metric
replay. Common input/geometry/registry preparation, one registry serialization
per frontier and cross-arm comparison are separately reported. They are also
included in whole-process resource measurement.

## The measured cost is concentrated in setup

These values are calculated from the retained
component records (`../../results/competition-round5/tour-search/incidence-cache-ghent2-01/component-results.jsonl`).
Each phase column is its own median. The share column is the median of each
repetition's setup/total ratio, so the phase medians need not add exactly to
the median total.

| Stops / seed | Incidence setup ms | Selection ms | Update ms | Final replay ms | Setup share of total |
| --- | ---: | ---: | ---: | ---: | ---: |
| 5000 / 17 | 4.843309 | 0.308828 | 0.258167 | 0.075185 | 88.08% |
| 5000 / 31 | 4.432232 | 0.187383 | 0 | 0.075848 | 94.49% |
| 5000 / 47 | 4.473933 | 0.161877 | 0 | 0.073100 | 95.00% |
| 10000 / 17 | 4.774362 | 0.264581 | 0.228086 | 0.148359 | 87.79% |
| 10000 / 31 | 4.593473 | 0.236169 | 0 | 0.148408 | 92.37% |
| 10000 / 47 | 4.544788 | 0.222923 | 0 | 0.146056 | 92.52% |

Setup (`../../engines/tour-search/src/route_descent/incidence.rs#L343`) includes
State construction, removal-cache and adjacency-tracker allocation, dependency
index allocation and every initial block refresh. It does not separately time
the cost calculations, per-entry watch construction or link allocations.
The stage dominance is measured; attributing an exact share to any of those
internal operations would require additional instrumentation.

The first repetition's deterministic counters expose the scale of the work:

| Stops / seed | Initial block refreshes | Dirty refreshes | Cost computations | Structural absences | Stored watch links | Selected block resolutions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5000 / 17 | 22528 | 1056 | 6286 | 17298 | 155267 | 30 |
| 5000 / 31 | 22528 | 0 | 5096 | 17432 | 148550 | 10 |
| 5000 / 47 | 22528 | 0 | 4904 | 17624 | 148571 | 6 |
| 10000 / 17 | 22528 | 1132 | 5162 | 18408 | 153593 | 16 |
| 10000 / 31 | 22528 | 0 | 4990 | 17538 | 147089 | 30 |
| 10000 / 47 | 22528 | 0 | 5962 | 16566 | 147382 | 17 |

Initial refreshes include structurally absent entries; they are not 22,528
distance evaluations. Cost computations and absences include later dirty
refreshes. The active 10k frontier reuses 90 unchanged cost stamps. None of the
six real frontiers exercises a blocked load wakeup; that behavior is covered
by the adversarial tests instead.

The prototype removes the previous experiment's full primitive rescan after
every accepted move: only 1,056 and 1,132 dirty entries are refreshed on the
two active frontiers. That saving does not repay the eager initial index in
these short searches. Even the four frontiers with no edits pay roughly
4.69–4.99 ms total, while the grouped evaluator finishes in roughly
0.28–0.46 ms. Counter ratios are not runtime estimates.

## Correctness and retained scope

The [mathematical contract](incidence-search-mathematics.md) separates local
cost dependencies from current structure and load feasibility. The test-only
implementation (`../../engines/tour-search/src/route_descent/incidence.rs#L66`)
watches available partial strings before a descriptor becomes valid, retains
nonimproving entries for invalidation, and wakes blocked negative entries after
relevant load changes before heap selection. A selected block is rematerialized
with current positions and route versions. SWAP* uses the same conservative
whole-route cache and sweep work in all three arms.

Six new regular tests pass. They cover partial-string revival, a positive-demand
remote load change with unchanged cost atoms, index shifts, owner changes,
same-owner exclusions, reversal, depot/tie behavior, expiry and finite bounds.
Two distinct long traces are required:

- The 128-job, 64-owner SWAP* control accepts at least 32 moves with exact
  three-arm prefix equality. It does not by itself exercise block selection.
- The 224-job, 64-owner block fixture repeats 32 capacity barriers. Every
  selected move is a compound block exchange with delta -180; capacity is 8,
  and total cost changes from 12,800 to 7,040. This explicitly exercises the
  new block heap over a long accepted trace.

Root QA passes all 143 regular Rust tests. After the iterator-only Clippy
repair, all six incidence tests, strict Clippy and the release test build pass.
The final timed test executable is `cbd83af78e1b94d4`; the production executable
stays `53e5f325491e749d`. Earlier formatting and Clippy failures remain in the
verification logs. They are not successful timing runs.

All 23 captured source/protocol files, seven input/manifest files and the test
binary pass postflight identity checks. Independent original canonical replay
passes 11 frontier/prefix entries, covering seven distinct physical states over
the two datasets. Those entries bind to 330 repetition-level triple-prefix
occurrences; they are not 330 result records. Coverage, capacity, original
clocks, cost, business identities and physical owners are replayed outside
component timing.

The pinned CPU4, one-worker native test process reports 1.79 s wall, 1.31 s
user CPU, 0.04 s system CPU and 24,024 KiB peak RSS. Durable supervision records
exit 0 and 1.8130275 s wall; the retained owned-process check finds no remaining
member of its original group. Short component timers and repeated use of these
two inputs do not establish production speed ratios or general scaling.

## The next hypothesis should change the unit of search

The source-backed FILO2 distinction remains larger than using a heap. Its
operator call (`../../third_party/filo2/localsearch/AbstractOperator.hpp#L70`)
initializes descriptors for one operator, computes endpoint partial caches,
and updates that operator's affected incident moves after acceptance. Its
fixed-shape delta (`../../third_party/filo2/localsearch/OneOneExchange.hpp#L112`)
reuses endpoint removal terms and the nominated edge cost. It does not first
expand every edge into our 44 generic block shapes and construct a variable
watch list for each. FILO2 still pays initialization for every operator call;
this is not a claim of a free cache persistent across outer iterations.

A falsifiable next experiment is a **single fixed-shape operator phase**, such
as the two-for-one exchange used by the block witness: compact edge descriptors,
operator-specific endpoint partial costs and affected-role updates, with one
phase-local improving structure. Initialize only that operator's active edges,
retain current feasibility checks and exact original-metric admission, and
preserve unavailable/infeasible candidates' revival. This tests a different
work organization from tuning the current generic watch index.

Compare it with a full oracle and an inexpensive direct/grouped scan of the
same fixed-shape neighborhood, including cold setup, drained frontiers and
long traces. Require exact selected moves and every prefix before using timer
results. A narrower neighborhood being faster than the existing 44-shape
family would not establish a solver improvement: any later operator-tier
controller changes move order and needs a separately registered, matched cold
quality/resource comparison. The present failed gate authorizes no production
integration.
