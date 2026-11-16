# Native EURO dispatch experiment

Official controller, observed-day seeds and epoch budget for every policy/backend. Both backends receive max(epoch limit - 2, 1) seconds static search allocation, one core. No future realized requests are used.

| Day seed | Backend | Policy | Total route cost | Full day process s | Native replay valid |
|---:|---|---|---:|---:|---|
| 13 | hgs | due_neighbor | 288448 | 9.439 | True |
| 13 | routeforge | due_neighbor | 286331 | 9.361 | True |
| 13 | alternate | due_neighbor | 286694 | 8.189 | True |
| 31 | hgs | due_neighbor | 285429 | 7.638 | True |
| 31 | routeforge | due_neighbor | 282600 | 8.661 | True |
| 31 | alternate | due_neighbor | 286246 | 9.311 | True |

- Official controller and environment are unchanged; solutions are independently replayed through a fresh environment.
- The official static HGS subtracts 2 seconds and enforces a minimum of 1 second per epoch; this is not a full epoch-budget HGS search.
- Threshold0.35 was fixed before these day seeds; no training, future-arrival lookahead or hindsight oracle is used.
- Competition model dispatches new depot routes with unlimited vehicles; it does not model already-onboard moving vehicles or locked prefixes.
- Official instances are CC BY-NC4.0 research data; code is MIT.
