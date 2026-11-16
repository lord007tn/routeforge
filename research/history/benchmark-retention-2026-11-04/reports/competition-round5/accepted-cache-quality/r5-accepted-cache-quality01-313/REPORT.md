# Native EURO dispatch experiment

Official controller, observed-day seeds and epoch budget for every policy/backend. Both backends receive max(epoch limit - 2, 1) seconds static search allocation, one core. No future realized requests are used.

| Day seed | Backend | Policy | Total route cost | Full day process s | Native replay valid |
|---:|---|---|---:|---:|---|
| 11 | hgs | due_neighbor | 322436 | 7.494 | True |
| 11 | routeforge | due_neighbor | 324379 | 8.197 | True |
| 11 | split | due_neighbor | 321121 | 7.846 | True |
| 11 | penalized | due_neighbor | 321754 | 7.896 | True |
| 11 | alternate | due_neighbor | 321192 | 7.795 | True |
| 53 | routeforge | due_neighbor | 277939 | 8.625 | True |
| 53 | split | due_neighbor | 279201 | 9.598 | True |
| 53 | penalized | due_neighbor | 276180 | 7.746 | True |
| 53 | alternate | due_neighbor | 277009 | 7.599 | True |
| 53 | hgs | due_neighbor | 277317 | 7.346 | True |

- Official controller and environment are unchanged; solutions are independently replayed through a fresh environment.
- The official static HGS subtracts 2 seconds and enforces a minimum of 1 second per epoch; this is not a full epoch-budget HGS search.
- Threshold0.35 was fixed before these day seeds; no training, future-arrival lookahead or hindsight oracle is used.
- Competition model dispatches new depot routes with unlimited vehicles; it does not model already-onboard moving vehicles or locked prefixes.
- Official instances are CC BY-NC4.0 research data; code is MIT.
