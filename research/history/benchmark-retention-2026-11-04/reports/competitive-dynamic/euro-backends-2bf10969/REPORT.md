# Native EURO dispatch experiment

Official controller, observed-day seeds and epoch budget for every policy/backend. Both backends receive max(epoch limit - 2, 1) seconds static search allocation, one core. No future realized requests are used.

| Day seed | Backend | Policy | Total route cost | Full day process s | Native replay valid |
|---:|---|---|---:|---:|---|
| 17 | hgs | greedy | 481125 | 7.689 | True |
| 17 | hgs | lazy | 587931 | 6.587 | True |
| 17 | hgs | due_neighbor | 431863 | 6.287 | True |
| 17 | routeforge | greedy | 491556 | 9.341 | True |
| 17 | routeforge | lazy | 610899 | 6.535 | True |
| 17 | routeforge | due_neighbor | 459239 | 6.939 | True |
| 29 | hgs | greedy | 467625 | 7.087 | True |
| 29 | hgs | lazy | 573387 | 7.139 | True |
| 29 | hgs | due_neighbor | 423026 | 7.185 | True |
| 29 | routeforge | greedy | 477550 | 8.040 | True |
| 29 | routeforge | lazy | 590650 | 7.488 | True |
| 29 | routeforge | due_neighbor | 438353 | 8.038 | True |
| 47 | hgs | greedy | 484556 | 7.438 | True |
| 47 | hgs | lazy | 589163 | 6.386 | True |
| 47 | hgs | due_neighbor | 430567 | 6.404 | True |
| 47 | routeforge | greedy | 496874 | 7.888 | True |
| 47 | routeforge | lazy | 625474 | 6.937 | True |
| 47 | routeforge | due_neighbor | 454702 | 6.735 | True |

- Official controller and environment are unchanged; solutions are independently replayed through a fresh environment.
- The official static HGS subtracts 2 seconds and enforces a minimum of 1 second per epoch; this is not a full epoch-budget HGS search.
- Threshold0.35 was fixed before these day seeds; no training, future-arrival lookahead or hindsight oracle is used.
- Competition model dispatches new depot routes with unlimited vehicles; it does not model already-onboard moving vehicles or locked prefixes.
- Official instances are CC BY-NC4.0 research data; code is MIT.
