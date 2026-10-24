# Research

Method notes, the constraint contract, experiment write-ups and the research
record behind RouteForge.

| Path | Contents |
|---|---|
| [STATE-OF-THE-ART.md](STATE-OF-THE-ART.md) | Survey of methods and open-source solvers, and where RouteForge fits |
| [MATHEMATICS.md](MATHEMATICS.md) | The implemented model and its mathematics, mapped to the code |
| [fleet-coverage-2026-10-21/CONSTRAINT-CONTRACT.md](fleet-coverage-2026-10-21/CONSTRAINT-CONTRACT.md) | Every constraint the engine models, its exact semantics, evidence and open gaps |
| [fleet-kernel-2026-10-24](fleet-kernel-2026-10-24/README.md) | The coverage-first fleet kernel: design, measurements, scale ladder, partitions |
| [fleet-business-2026-10-19](fleet-business-2026-10-19/README.md) | Fleet goal, capability ledger and business mathematics (profit, time and cost policies) |
| [fleet-operations-2026-10-19](fleet-operations-2026-10-19/README.md) | Drivers, cargo exposure and transfers: implementation and experiments |
| [fleet-quality-2026-10-19](fleet-quality-2026-10-19/README.md) | Mixed fleet scenario generator, frozen-request runner and checks |
| [fleet-coverage-2026-10-21](fleet-coverage-2026-10-21/README.md) | The cold-coverage investigation that led to the kernel |
| [fleet-scale-2026-10-21](fleet-scale-2026-10-21/PLAN.md) | Scale plan and mathematics toward 1M stops |
| [constraint-search-map.md](constraint-search-map.md), [rich-constraint-search-map.md](rich-constraint-search-map.md) | Source maps of constraint semantics in the search and replay code |
| [history](history/README.md) | Earlier rounds: competition harnesses, release reports, audits and findings |

Paths in code spans (for example `results/...` or `work/...`) name raw run
outputs and scratch sources in the development workspace. They are recorded for
traceability and are not part of this repository; the generators, runners and
summaries that matter are.
