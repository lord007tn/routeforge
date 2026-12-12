# Fleet kernel search, 12 December 2026

Commit `c559cbc` against the search changes listed under Unreleased in the
[changelog](../../../CHANGELOG.md). Same compiler (Rust 1.99.0) and release
profile, one worker on one pinned CPU, one run at a time, order of the two
builds alternating. Every plan passed `validate` of the older build. The host
is a shared virtual machine whose speed drifts, so iteration counts of single
runs vary.

Only lr202 and R2_10_1 are published instances; the rest are synthetic and
were also used to choose the constants. These figures are not a held-out test.

## Equal time

Mean cost. For lr202 and R2_10_1 the gap to the best known distance, for the
others the change against the older build.

| Request | Seconds x seeds | Before | After |
|---|---|---:|---:|
| lr202 (50 pairs) | 3 x 6 | 2.54% | 0.00% |
| R2_10_1 (1,000 deliveries) | 12 x 3 | 6.50% | 2.30% |
| R2_10_1 | 100 x 2 | 2.29% | 0.88% |
| pairs, 50 to 300 jobs, 5 requests | 3 to 5 x 4 | | -0.01% to -1.13% |
| deliveries, 200 to 1,000 jobs, 5 requests | 4 to 8 x 3 or 4 | | +0.02% to -2.62% |
| mixed fleets, 300 to 900 jobs, 6 requests | 5 to 8 x 3 or 4 | | -1.56% to -4.21% |
| road-300, pairs on a directed matrix | 5 x 12 | | +0.56% |

The 19 requests of the 3 to 12 second runs cost 1.65% less on average.
Coverage was equal or better on each: 11.2 to 10.0 missed jobs on the one
request with more work than its fleet can do, 3.0 and 3.0 on a tight one, none
elsewhere. On R2_10_1 the lower distance uses more vehicles (34 against 30.5);
its objective has no price on vehicles.

3,000 pairs on 500 sites, four workers, 10 s, 2 seeds: 3.3% less.

## Stopped by `max_iterations`

2,000 iterations, the default, 13 requests, 6 to 8 seeds: 2.4% less on
average, from 5.9% less to 0.9% more (within the spread of that request).

## Missing roads

- 300 requests of seven visits on random one-way networks, against an
  enumeration of every sequence: no job missed and no dearer plan, with the
  default path and with `ROUTEFORGE_KERNEL=1`. On the first 40 of the 150 whose
  matrix is not closed under reachability, the older build missed 69 jobs on
  22 requests. The scheduler path (`0`) is unchanged: 93 of the 150 short.
- 100 to 400 jobs with 25% to 60% of the roads missing, or districts reachable
  one way only, 2,000 and 20,000 iterations: 0.4% to 5.8% less, nothing missed.
- 3,000 pairs with 30% missing, four workers, 10 s, 5 seeds: 2.5% less on
  average, less on each seed.

## Tried without gain

Regret recreate, whole-job moves of pairs after the annealing, sampled starting
temperatures with reheats, closing and splitting routes, chains in every
iteration (0.08% less in equal iterations for 30% more time), more recreate
orders, skipping the local search after poor recreates (0.2% to 0.8% more), and
an exact price of waiting in the insertion screen (no difference beyond noise).

## What was measured when

The runs on complete matrices used the build before the last change, which
affects only requests with missing roads. Four of them were repeated with the
final build on other seeds: lr202 1.93% to 0.00%, R2_10_1 (12 s) 5.76% to
2.58%, fleet-300 1.56% less, pr2-200 0.20% less.
