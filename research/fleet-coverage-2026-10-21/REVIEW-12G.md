# Independent source audit of candidate 12g

Date: 21 October 2026. Source-only comparison against immutable candidate 12f,
following the [constraint contract](CONSTRAINT-CONTRACT.md). Scope: complete
link-cover decomposition, up to four feedback matching rounds and their
integration into backbone construction. No solver code edits, tests, builds,
optimizers or Git commands were performed by this reviewer.

## Result

No material accounting, constraint, cache or deadline-transaction defect was
found in the changed source. This finding permits runtime evaluation; it does
not establish full coverage or matched-budget improvement.

- `decompose_links` accepts only a complete cover of the unchanged sorted
  selected-vertex list. It marks every rank once, rejects repeated vertices and
  incomplete traversal, and returns no trial on expiry. A failed cumulative
  path is cut into a retained fitted prefix and a singleton that must itself
  fit; it cannot silently omit the failed vertex. The final visited check also
  rejects an unvisited cycle or other incomplete matching structure.
- `feedback_links` retains a complete initial decomposition and replaces it
  only with a complete trial having fewer resulting paths, or equal count with
  a smaller closed-distance proxy. Each round clones the original proposed
  graph before removing nominated edges. Those removals constrain only that
  search proposal: no job, activity, owner list or canonical constraint changes.
  Late-edge and early-prefix bans are explicitly different heuristics; neither
  is an infeasibility conclusion.
- The initial round and at most three alternatives use the same immutable
  deadline. Expired trial decomposition cannot replace the retained complete
  cover. If the initial decomposition itself cannot finish, construction
  returns no proposed paths while all original jobs remain explicitly
  unassigned. Deadline expiry may reduce search quality but cannot count
  dropped vertices as a better cover.
- The retained baseline floor is a **proxy cover count/distance floor**, not a
  demonstrated final coverage floor. Extra rounds consume the same clock and
  can leave less time for rich scheduling. Only matched runtime measurements
  can establish whether the strategy improves emitted coverage within budget.
- The fitting closure calls the existing whole-path constructor, which
  intersects genuine eligible owners and applies unchanged cumulative
  distance/stop proxy bounds with the actual retained anchors. Its closed
  distance score remains a ranking proxy. Conversion back to actual paths uses
  the same immutable inputs and rank-to-block map, so it does not change the
  fitted cover or cache context. Rich scheduling still admits every emitted
  route, and the original transfer coordinator remains the final coupled-world
  authority.
- Assignment caching starts only after selection of the final path set. IDs
  are local to that construction; no cache entry from an alternative feedback
  cover is reused. Existing complete-job, frozen custody/prefix, full required
  accounting, free future owner and rich scheduler invariants from
  [REVIEW-12F.md](REVIEW-12F.md) remain unchanged.

The added source regressions exercise a concrete whole-owner-intersection
counterexample requiring an earlier-edge alternative, retention of the baseline
when alternate cuts cannot improve it, exact vertex coverage and graph
immutability, and an already-expired clock. Their execution remains root-owned;
this review does not claim those tests ran or that the pre-expired test alone
exercises every possible mid-decomposition expiry.

## Byte identities and unchanged scope

Current files matched immutable `candidate-12g-source` copies when inspected:

| File under `engines/routeforge-v3/src` | SHA256 |
| --- | --- |
| `coverage_backbone.rs` | `42952aeb5852fa6493aa724d8e8e88e2131e18f25db3f9e36cf8da6132f6e446` |
| `pickup_matching.rs` | `0521b3709ab8105c700c0734046641de8326760ae3e856d7054108859810cc4c` |
| `solver.rs` | `d67e06b83945d00d3ff5d9a70530d0a3d8e7e2c90c9a30d7fe973cb1cc0865b0` |

`pickup_matching.rs` and `solver.rs` are byte-identical to 12f. The sole core
change is the feedback/decomposition logic and its scoped tests/diagnostics in
the backbone. Any later source or relevant contract/caller change invalidates
the affected part of this receipt.

Cleanup: no actionable slop found; no code changed. Validation here was source
inspection, diff and hashes only. Original-model equality, fresh physical
replay, full required coverage, CPU/time/resource receipts and the broader
unsupported/unmeasured capability gaps must be reported separately.
