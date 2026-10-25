# RouteForge 0.5.0 results, 24 October 2026

One machine (Intel Core Ultra 9 285HX, WSL2), one pinned CPU per run unless
stated, single runs unless stated. Binary: RouteForge 0.5.0, sha256
`7b7e3945c19c500b10703420a0c044de4e0db04736fc367c84eec429a2e226f2`.

| Result | What it measures |
|---|---|
| [classic/](classic/README.md) | 184 Solomon, Gehring–Homberger and Li–Lim instances against PyVRP, OR-Tools and VROOM, budget customers/10 s |
| [rich-city/](rich-city/README.md) | Generated city fleets with every constraint family: how much of each solver's plan can run |
| [rich-regional/](rich-regional/README.md) | Generated regional fleets: multi-trip vans, per-vehicle prices, EU driving rules, rest areas |
| [local-search-decisions.csv](local-search-decisions.csv) | The decision runs behind the kernel's local-search defaults (24 VRPTW instances, 2 seeds, 7 arms) |
| [fleet-serial.csv](fleet-serial.csv) | Live fleet requests (5k–100k stops, full constraint mix, road matrices), 20 s on one core, 0.4.0 against 0.5.0 |
| [scale-partitions.csv](scale-partitions.csv) | 250k–1M-stop synthetic requests, 16 workers, 60 s, 0.4.0 against 0.5.0 |

How each was produced is in the linked READMEs and in
[research/fleet-kernel-2026-10-24](../../../research/fleet-kernel-2026-10-24/README.md#local-search-per-vehicle-costs-reloads-and-rest-areas-fourth-round-050).
