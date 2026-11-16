# Native EURO dispatch experiment

Official controller, observed-day seeds and epoch budget for every policy/backend. Both backends receive max(epoch limit - 2, 1) seconds static search allocation, one core. No future realized requests are used.

| Day seed | Backend | Policy | Total route cost | Full day process s | Native replay valid |
|---:|---|---|---:|---:|---|
| 29 | hgs | due_neighbor | 423334 | 7.450 | True |
| 29 | routeforge | due_neighbor | 438029 | 8.002 | True |
| 29 | split | due_neighbor | 448611 | 7.550 | True |
| 47 | hgs | due_neighbor | 430513 | 6.397 | True |
| 47 | routeforge | due_neighbor | 454141 | 6.800 | True |
| 47 | split | due_neighbor | 455507 | 6.595 | True |

- Official controller and environment are unchanged; solutions are independently replayed through a fresh environment.
- The official static HGS subtracts 2 seconds and enforces a minimum of 1 second per epoch; this is not a full epoch-budget HGS search.
- Threshold0.35 was fixed before these day seeds; no training, future-arrival lookahead or hindsight oracle is used.
- Competition model dispatches new depot routes with unlimited vehicles; it does not model already-onboard moving vehicles or locked prefixes.
- Official instances are CC BY-NC4.0 research data; code is MIT.
