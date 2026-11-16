# Native EURO dispatch experiment

Official controller, observed-day seeds and epoch budget for every policy/backend. Both backends receive max(epoch limit - 2, 1) seconds static search allocation, one core. No future realized requests are used.

| Day seed | Backend | Policy | Total route cost | Full day process s | Native replay valid |
|---:|---|---|---:|---:|---|
| 11 | hgs | due_neighbor | 323722 | 8.153 | True |
| 11 | routeforge | due_neighbor | 325332 | 10.348 | True |
| 11 | alternate | due_neighbor | 326061 | 12.309 | True |
| 53 | hgs | due_neighbor | 279722 | 11.961 | True |
| 53 | routeforge | due_neighbor | 283345 | 10.296 | True |
| 53 | alternate | due_neighbor | 280898 | 9.699 | True |
| 89 | hgs | due_neighbor | 293230 | 8.476 | True |
| 89 | routeforge | due_neighbor | 291477 | 8.033 | True |
| 89 | alternate | due_neighbor | 292647 | 7.515 | True |

- Official controller and environment are unchanged; solutions are independently replayed through a fresh environment.
- The official static HGS subtracts 2 seconds and enforces a minimum of 1 second per epoch; this is not a full epoch-budget HGS search.
- Threshold0.35 was fixed before these day seeds; no training, future-arrival lookahead or hindsight oracle is used.
- Competition model dispatches new depot routes with unlimited vehicles; it does not model already-onboard moving vehicles or locked prefixes.
- Official instances are CC BY-NC4.0 research data; code is MIT.
