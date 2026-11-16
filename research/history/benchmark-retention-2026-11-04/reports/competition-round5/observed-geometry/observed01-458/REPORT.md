# Native EURO dispatch experiment

Official controller, observed-day seeds and epoch budget for every policy/backend. Both backends receive max(epoch limit - 2, 1) seconds static search allocation, one core. No future realized requests are used.

| Day seed | Backend | Policy | Total route cost | Full day process s | Native replay valid |
|---:|---|---|---:|---:|---|
| 17 | hgs | due_neighbor | 434594 | 10.577 | True |
| 17 | routeforge | due_neighbor | 434517 | 12.493 | True |
| 17 | alternate | due_neighbor | 432758 | 11.897 | True |
| 71 | hgs | due_neighbor | 423815 | 9.334 | True |
| 71 | routeforge | due_neighbor | 423795 | 9.353 | True |
| 71 | alternate | due_neighbor | 421493 | 9.145 | True |

- Official controller and environment are unchanged; solutions are independently replayed through a fresh environment.
- The official static HGS subtracts 2 seconds and enforces a minimum of 1 second per epoch; this is not a full epoch-budget HGS search.
- Threshold0.35 was fixed before these day seeds; no training, future-arrival lookahead or hindsight oracle is used.
- Competition model dispatches new depot routes with unlimited vehicles; it does not model already-onboard moving vehicles or locked prefixes.
- Official instances are CC BY-NC4.0 research data; code is MIT.
