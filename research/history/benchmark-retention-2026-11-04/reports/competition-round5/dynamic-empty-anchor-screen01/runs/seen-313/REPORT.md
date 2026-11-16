# Native EURO dispatch experiment

Official controller, observed-day seeds and epoch budget for every policy/backend. Every backend receives max(epoch limit - 2, 1) seconds nominal static search allocation, one core. No future realized requests are used.

| Day seed | Backend | Policy | Total route cost | Full day process s | Native replay valid |
|---:|---|---|---:|---:|---|
| 11 | hgs | due_neighbor | 322436 | 7.645 | True |
| 11 | split | due_neighbor | 321299 | 7.597 | True |
| 11 | alternate | due_neighbor | 322130 | 7.745 | True |

- Official controller and environment are unchanged; solutions are independently replayed through a fresh environment.
- The official static HGS subtracts 2 seconds and enforces a minimum of 1 second per epoch; this is not a full epoch-budget HGS search.
- Threshold0.35 was fixed before these day seeds; no training, future-arrival lookahead or hindsight oracle is used.
- Competition model dispatches new depot routes with unlimited vehicles; it does not model already-onboard moving vehicles or locked prefixes.
- CPU120/121 seconds and address space8GiB are inherited per-process fault ceilings; they are not aggregate world CPU or process-tree RSS budgets.
- Official instances are CC BY-NC4.0 research data; code is MIT.
