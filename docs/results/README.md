# Results

Measured results by release or date. Each folder states its inputs, budgets,
hardware, what was verified and what the numbers do not show.

| Folder | Contents |
|---|---|
| [2026-12-12-head-to-head](2026-12-12-head-to-head/README.md) | 24 classic cases against PyVRP, VROOM and OR-Tools, with a downloadable replay |
| [2026-12-12-kernel-search](2026-12-12-kernel-search/README.md) | Fleet kernel search and missing roads against `c559cbc` |
| [0.7.0](0.7.0/README.md) | Plan stability in replans, travel-matrix fleets, planar ladder and time limits |
| [2026-11-13-search](2026-11-13-search/README.md) | Indexed search from 1,000 to one million stops, event replanning |
| [2026-10-29-million](2026-10-29-million/README.md) | Cold planning through one million stops, vehicles and routes |
| [0.6.0](0.6.0/README.md) | Operational replanning, weighted priorities, expanded fleet benchmarks |
| [0.5.0](0.5.0/) | Rich city and regional scenarios |
| [2026-10-24](2026-10-24/) | Coverage, scale ladder and kernel constraints before 0.5.0 |

## Commit ids

The repository history was rewritten before publication to remove local file
paths and unpublished third-party material. The commit ids in these folders
(`source_commit` fields, manifests and prose) were replaced with the ids of the
same commits in the published history. The engine sources
(`engines/routeforge-v3/src`) of each published commit are byte-identical to
the ones that were measured; the scrub touched documents, manifests and a
legacy format converter only.

## Raw outputs

Raw plans and logs stay outside Git. For the December comparison, use the
[release replay archive](2026-12-12-head-to-head/README.md#replay-the-results).
For deterministic reruns, compare the recorded input and output SHA-256
digests when available. For timed search, compare coverage and measured scores.
