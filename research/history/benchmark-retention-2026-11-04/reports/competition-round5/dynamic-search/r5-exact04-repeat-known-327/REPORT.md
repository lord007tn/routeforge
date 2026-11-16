# Native EURO dispatch experiment

Official controller, observed-day seeds and epoch budget for every policy/backend. Both backends receive max(epoch limit - 2, 1) seconds static search allocation, one core. No future realized requests are used.

| Day seed | Backend | Policy | Total route cost | Full day process s | Native replay valid |
|---:|---|---|---:|---:|---|
| 23 | hgs | due_neighbor | 402182 | 10.903 | True |
| 23 | routeforge | due_neighbor | 403741 | 10.739 | True |
| 23 | alternate | due_neighbor | 404064 | 10.537 | True |
| 43 | hgs | due_neighbor | 387306 | 8.537 | True |
| 43 | routeforge | due_neighbor | 387447 | 9.918 | True |
| 43 | alternate | due_neighbor | 387022 | 9.995 | True |

- Official controller and environment are unchanged; solutions are independently replayed through a fresh environment.
- The official static HGS subtracts 2 seconds and enforces a minimum of 1 second per epoch; this is not a full epoch-budget HGS search.
- Threshold0.35 was fixed before these day seeds; no training, future-arrival lookahead or hindsight oracle is used.
- Competition model dispatches new depot routes with unlimited vehicles; it does not model already-onboard moving vehicles or locked prefixes.
- Official instances are CC BY-NC4.0 research data; code is MIT.
