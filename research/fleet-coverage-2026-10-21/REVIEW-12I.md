# Independent source audit of corrected candidate 12i2

Date: 21 October 2026. Source-only comparison of immutable 12i2 against immutable
12h, following the [constraint contract](CONSTRAINT-CONTRACT.md). The failed
initial 12i compile is a separate retained experiment; this receipt applies to
the corrected, explicitly typed matching vectors in **12i2**. No production
edits, native execution, tests, builds, Git commands or large result parses were
performed by this reviewer.

No material source-level accounting, physical-constraint, matching or
deadline-transaction defect was found.

- `proxy_owner_matching` performs successive complete augmenting-path searches
  on the current path-to-owner bipartite graph. Each new root has not previously
  been introduced; alternating BFS visits occupied paths through their matched
  owners and commits only after discovering a free owner. Path and owner maps
  update atomically over the entire discovered path. A completed pass gives
  maximum cardinality on this proposed graph. Early saturation of every vehicle
  reaches its absolute upper bound even if paths remain.
- Expiry or an invalid owner index returns `None`, not an incomplete count
  mislabeled as a shortage. All index validation precedes graph traversal.
  Neither candidate path lists nor canonical owner lists are changed by the
  matching query. This is a relaxed proposal graph, not an infeasibility
  certificate for the full routing problem.
- Bridge selection operates while the known matching is smaller than the path
  count, so restricted owner pools can trigger repair even below the total
  fleet count. Each candidate still needs the existing rich-scheduled whole
  route witness. It is formed in a cloned path list; an unknown matching never
  authorizes commitment. Only a complete trial with nonincreasing
  `path_count - matched_count` can replace the incumbent list.
- The deficiency guard is mathematically nonincreasing but is not strict:
  removing one path and losing one matched owner leaves the deficiency equal
  and is accepted. Such a neutral merge may preserve a shortage while reducing
  flexibility. Strict deficiency reduction is a possible quality policy, not a
  correctness repair; it may also block a neutral first step needed before an
  improving second merge. Runtime comparisons or bounded lookahead must decide
  that tradeoff.
- Unknown matching leaves original paths and their known accounting intact.
  The bridge uses/restores the same existing temporary deadline as 12h. No
  witness owner is made a canonical lock, no original activity is removed, and
  final assignment still runs the full scheduler and outer transfer validation.

Inspected new source regressions cover a Hall shortage despite spare fleet
count, reassignment for scarce owners, expiry returning unknown, empty eligible
lists and unchanged input owner vectors. Their actual execution is root-owned.
This review does not attest runtime coverage or time/resource qualification.

## Source identities

The immutable corrected 12i2 files reviewed have SHA256:

| File under `engines/routeforge-v3/src` | SHA256 |
| --- | --- |
| `coverage_backbone.rs` | `6781d2dd04c060d1a770810c167aad370b5cd2e54fc1f7ea0ccb819eb7f68c6f` |
| `pickup_matching.rs` | `0521b3709ab8105c700c0734046641de8326760ae3e856d7054108859810cc4c` |
| `solver.rs` | `d67e06b83945d00d3ff5d9a70530d0a3d8e7e2c90c9a30d7fe973cb1cc0865b0` |

Matcher and solver are unchanged from 12h. Cleanup: no actionable slop found;
no code changed. Validation here was source diff, caller/accounting reasoning
and hashes only. Final coverage, fresh physical replay, exact model equality
and CPU/time budgets remain separately measured requirements.
