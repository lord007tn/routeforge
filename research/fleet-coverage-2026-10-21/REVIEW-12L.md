# Independent source audit of candidate 12l

Date: 21 October 2026. Source-only comparison of immutable 12l against immutable
12k, following the [constraint contract](CONSTRAINT-CONTRACT.md). Scope:
unanchored sparse spatial nominations, warm-started single matching augmentations
and complete-cover/owner-score acceptance in `chains`. No production edits,
native execution, tests, builds, Git commands or large result parsing were
performed by this reviewer.

No material source-level accounting, constraint, matching, cache or expiry
transaction defect was found.

- This variant has no internal operational seed vertices. Original future
  blocks and actual retained route anchors are unchanged. Spatial nominations
  operate only on a cloned proposal graph; owner intersections cannot grant a
  forbidden owner, and place/window/base-travel checks remain heuristics.
- New edges point to strictly larger sorted ranks, preserving acyclicity.
  Alternating rows are visited at most once. At most four proposals are accepted
  per row after considering at most 64 ranked candidates; the global new-edge
  cap is four times the cover count, clamped to 128–1,024. The underlying scan
  remains bounded by the shared nomination clock.
- Each trial reconstructs the current complete cover's links before searching
  for **one** complete alternating augmentation. Existing `Linking` updates
  complete the alternating path atomically on success. The candidate then passes
  full visited-cover decomposition and a completed relaxed path-owner matching;
  an expired/unknown result never authorizes adoption.
- Trial adoption requires smaller relaxed owner deficiency, or equal deficiency
  and an improved complete proxy cover. The score is not a physical-feasibility
  or final-coverage guarantee. An accepted decomposition retains every selected
  vertex once, including when cumulative owner/distance fitting cuts a nominal
  chain. No failed vertex is deleted to lower the score.
- Rejected trials remove at most one newly used spatial edge from the private
  expanded graph. The rejection test explicitly excludes both a retained cover
  edge and every original graph edge. Therefore the current complete cover
  remains representable after rejection. No canonical activity, job, owner or
  hard constraint is removed. If a rejection cannot identify a new spatial edge,
  the operator stops conservatively rather than modifying the retained cover.
- The loop has at most 32 completed trial augmentations and uses only a fraction
  of the existing remaining deadline. Unknown/expired trials retain the prior
  cover. No cache exists for these alternative covers; assignment caching starts
  after final paths are selected against the unchanged initial route context.
- The strict bridge-deficiency guard (`>=` rejects neutral trials) remains from
  12k. The min-cost pickup matcher and solver are byte-identical to 12k. Every
  emitted route still enters the rich scheduler and the original-world transfer
  coordinator/verifier; the graph expansion is not physical admission.

The new source regression checks a single augmentation where the expanded graph
permits two gains, asserts exactly one extra matched edge, and checks the
complete six-vertex cover. The existing physical bridge regression now builds
singleton paths directly to isolate that operator from the newly preceding
spatial graph search. This is an appropriate boundary change to the test, not
evidence that runtime coverage improved. Test execution remains root-owned.

## Byte identities and cleanup

Current active backbone matched immutable 12l at inspection. Frozen SHA256s:

| File under `engines/routeforge-v3/src` | SHA256 |
| --- | --- |
| `coverage_backbone.rs` | `053434ee2cd59b81d3428011362adde45008549999ca3e4015c025152798d870` |
| `pickup_matching.rs` | `73f8f6101a68cc6c49b7c4ad9927c0a80f61adf38fd0153b4df59fc969181653` |
| `solver.rs` | `d67e06b83945d00d3ff5d9a70530d0a3d8e7e2c90c9a30d7fe973cb1cc0865b0` |

Cleanup result: no actionable slop found in this scoped change; no code changed.
Checks performed: source diff, matching/cover/accounting transitions and hashes
only. Full required coverage, exact model equality, fresh native physical replay
and measured CPU/time/resource compliance remain independently required. Wider
unsupported and unmeasured constraint-contract capabilities remain explicit.
