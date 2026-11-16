# Native EURO dispatch experiment

Official controller, observed-day seeds and epoch budget for every policy/backend. Both backends receive max(epoch limit - 2, 1) seconds static search allocation, one core. No future realized requests are used.

| Day seed | Backend | Policy | Total route cost | Full day process s | Native replay valid |
|---:|---|---|---:|---:|---|
| 23 | hgs | due_neighbor | 402324 | 11.008 | True |
| 23 | routeforge | due_neighbor | 409232 | 15.360 | True |
| 23 | alternate | due_neighbor | 414532 | 16.318 | True |
| 43 | hgs | due_neighbor | 387306 | 13.834 | True |
| 43 | routeforge | due_neighbor | 383623 | 16.833 | True |
| 43 | alternate | due_neighbor | 385912 | 12.213 | True |
| 83 | hgs | due_neighbor | 426700 | 10.490 | True |
| 83 | routeforge | due_neighbor | 448292 | 10.787 | True |
| 83 | alternate | due_neighbor | 425457 | 10.507 | True |

- Official controller and environment are unchanged; solutions are independently replayed through a fresh environment.
- The official static HGS subtracts 2 seconds and enforces a minimum of 1 second per epoch; this is not a full epoch-budget HGS search.
- Threshold0.35 was fixed before these day seeds; no training, future-arrival lookahead or hindsight oracle is used.
- Competition model dispatches new depot routes with unlimited vehicles; it does not model already-onboard moving vehicles or locked prefixes.
- Official instances are CC BY-NC4.0 research data; code is MIT.
