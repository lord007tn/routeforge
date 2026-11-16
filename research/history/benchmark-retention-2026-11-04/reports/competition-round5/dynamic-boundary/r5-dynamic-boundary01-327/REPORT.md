# Native EURO dispatch experiment

Official controller, observed-day seeds and epoch budget for every policy/backend. Both backends receive max(epoch limit - 2, 1) seconds static search allocation, one core. No future realized requests are used.

| Day seed | Backend | Policy | Total route cost | Full day process s | Native replay valid |
|---:|---|---|---:|---:|---|
| 23 | penalized | due_neighbor | 399098 | 6.685 | True |
| 23 | alternate | due_neighbor | 398650 | 6.538 | True |
| 23 | hgs | due_neighbor | 394349 | 6.691 | True |
| 23 | routeforge | due_neighbor | 398841 | 7.990 | True |
| 23 | split | due_neighbor | 399178 | 6.735 | True |
| 43 | alternate | due_neighbor | 376734 | 6.534 | True |
| 43 | hgs | due_neighbor | 376809 | 6.385 | True |
| 43 | routeforge | due_neighbor | 377379 | 6.886 | True |
| 43 | split | due_neighbor | 376275 | 6.585 | True |
| 43 | penalized | due_neighbor | 376994 | 6.942 | True |

- Official controller and environment are unchanged; solutions are independently replayed through a fresh environment.
- The official static HGS subtracts 2 seconds and enforces a minimum of 1 second per epoch; this is not a full epoch-budget HGS search.
- Threshold0.35 was fixed before these day seeds; no training, future-arrival lookahead or hindsight oracle is used.
- Competition model dispatches new depot routes with unlimited vehicles; it does not model already-onboard moving vehicles or locked prefixes.
- Official instances are CC BY-NC4.0 research data; code is MIT.
