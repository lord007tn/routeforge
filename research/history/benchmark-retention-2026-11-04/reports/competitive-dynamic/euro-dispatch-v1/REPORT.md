# Native EURO dispatch experiment

Same official HGS backend, official controller, observed-day seeds and epoch budget for every policy. No future realized requests are used.

| Day seed | Policy | Total route cost | Full day process s | Native replay valid |
|---:|---|---:|---:|---|
| 17 | greedy | 481073 | 7.643 | True |
| 17 | lazy | 583120 | 6.437 | True |
| 17 | due_neighbor | 430233 | 6.539 | True |
| 29 | greedy | 467625 | 7.539 | True |
| 29 | lazy | 571452 | 7.537 | True |
| 29 | due_neighbor | 423026 | 7.391 | True |
| 47 | greedy | 484556 | 7.847 | True |
| 47 | lazy | 589061 | 6.336 | True |
| 47 | due_neighbor | 430424 | 6.439 | True |

- Official controller and environment are unchanged; solutions are independently replayed through a fresh environment.
- The official static HGS subtracts 2 seconds and enforces a minimum of 1 second per epoch; this is not a full epoch-budget HGS search.
- Threshold0.35 was fixed before these day seeds; no training, future-arrival lookahead or hindsight oracle is used.
- Competition model dispatches new depot routes with unlimited vehicles; it does not model already-onboard moving vehicles or locked prefixes.
- Official instances are CC BY-NC4.0 research data; code is MIT.
