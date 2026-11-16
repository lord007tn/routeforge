# Native EURO dispatch experiment

Official controller, observed-day seeds and epoch budget for every policy/backend. Both backends receive max(epoch limit - 2, 1) seconds static search allocation, one core. No future realized requests are used.

| Day seed | Backend | Policy | Total route cost | Full day process s | Native replay valid |
|---:|---|---|---:|---:|---|
| 13 | hgs | due_neighbor | 283502 | 6.136 | True |
| 13 | routeforge | due_neighbor | 284204 | 6.384 | True |
| 13 | alternate | due_neighbor | 285960 | 6.386 | True |
| 31 | hgs | due_neighbor | 283420 | 6.334 | True |
| 31 | routeforge | due_neighbor | 284754 | 6.790 | True |
| 31 | alternate | due_neighbor | 282824 | 6.450 | True |

- Official controller and environment are unchanged; solutions are independently replayed through a fresh environment.
- The official static HGS subtracts 2 seconds and enforces a minimum of 1 second per epoch; this is not a full epoch-budget HGS search.
- Threshold0.35 was fixed before these day seeds; no training, future-arrival lookahead or hindsight oracle is used.
- Competition model dispatches new depot routes with unlimited vehicles; it does not model already-onboard moving vehicles or locked prefixes.
- Official instances are CC BY-NC4.0 research data; code is MIT.
