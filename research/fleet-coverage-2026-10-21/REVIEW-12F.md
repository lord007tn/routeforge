# Independent source audit of candidate 12f

Date: 21 October 2026. Scope: new `src/pickup_matching.rs`, its two production
hooks in `coverage_backbone.rs`, restored 12b solver/backbone behavior, expiry
guards, and the optional formatting entry in `work/build-fleet-coverage.sh`.
This follows the [constraint contract](CONSTRAINT-CONTRACT.md). Review was
source-only: no solver source changes, tests, builds, optimizers, Git commands or
large benchmark-result parsing were performed by this reviewer.

## Result

No material accounting, constraint, indexing, cache or deadline-transaction
defect was found in the inspected changes. This is not a positive benchmark
result, a full-coverage claim or proof of physical feasibility. Fresh native
replay and root-owned matched-resource measurements remain necessary.

| Concern | Source evidence and conclusion |
| --- | --- |
| Original versus appended block indices | `make_blocks` builds its original singleton order and location buckets before `select` appends anything. `select` sizes `used`, nomination edges and continuation summaries from the original count and iterates only original vertices. Returned selected IDs refer to appended blocks; the unchanged fallback loops and bitmap accesses still use only the original indices. Appending can reallocate the vector but leaves no live borrowed element across the append. |
| Disjoint pairing and complete children | The symmetric mate array represents disjoint original vertices. The returned pair list emits each match once (`a < b`); joined blocks record exactly the original singleton child IDs. Matched vertices are marked used only when the joined block is appended. They cannot also enter greedy fallback. Every unmatched or unsupported original vertex stays available to greedy fallback or explicit unassigned accounting. |
| Alternating-path correctness | Components are colored before augmentation. Only bipartite components enter the BFS matcher; an entire odd component remains unmatched. BFS records the predecessor left vertex for each discovered right vertex and commits a complete alternating path only after reaching an unmatched right vertex. The symmetric updates finish the path without deadline interruption. Before discovery, expiry changes no mate entries. This preserves prior completed augmentations and avoids recursive depth proportional to component size. |
| Bounded nomination and claims | Each vertex scans at most 1,024 nominal mates and nominates at most 32 proposals. Incoming nominations can make an undirected adjacency larger than 32; the code does not promise a maximum degree of 32. Matching optimizes cardinality only on the proposed bipartite subgraphs when its clock permits completion. Continuation and distance rankings are heuristics, not a minimum-cost matching, blossom algorithm or global coverage proof. |
| Cargo, passenger and owner rules | `join` uses the existing pairability test, common eligible owners, incompatible-cargo graph, per-vehicle nonmixed-cargo and passenger rules. The common block constructor checks multidimensional peak capacity, balanced loads and applicable stop limits. Equipment, temperature, skills, carry custody and allow/forbid restrictions remain represented in the existing eligibility lists. No new allowlist, fixed future owner or omitted job definition is introduced. |
| Time-window screen | `windows_reachable` considers the union of each place's windows and service in the proposed fixed order. It deliberately uses base travel as a nomination screen, not as a universal lower bound or rich feasibility certificate. Conditions may speed travel up, so a screened-out pair can be feasible; the fallback or explicit missing record retains that work. Neither passing nor failing this screen bypasses rich scheduling. |
| Dynamic anchors and schedule cache | The restored backbone retains the actual last emitted activity location and traveled prefix distance. Assignment scheduling still appends to immutable retained routes. Cache keys remain construction-local `(path ID, vehicle)` with append-only path IDs, unchanged problem/network and fixed initial routes; new pickup pairs do not change a cached path in place. |
| Required activities and custody | Construction still excludes frozen/onboard and positive-initial-load work from future singleton blocks, completes frozen missing work through the existing operational construction, and begins assignments from retained routes. Whole joined jobs include both pickups and drops. Every committed route passes `coverage_candidate` and the unchanged full scheduler, which enforces complete jobs, precedence, accepted prefixes and all accepted rich physical constraints. Unsupported or unconstructed work is not removed from the initial unassigned list. |
| Deadline and partial accounting | Nomination, coloring, augmentation discovery and pair materialization check the shared deadline. Complete alternating-path updates are atomic; they can finish just after an expiry but do not extend the deadline. Added fitting/path-extraction guards can abandon further proposals, while final missing accounting still starts from the original unassigned records and removes only jobs actually emitted in scheduled routes. No partial path is accepted merely because the clock expired. |
| Coupled world | `solver.rs` is byte-identical to immutable candidate 12b and continues to dispatch transfer requests through the existing coordinator. The full scheduler remains the route admission authority; the coordinator verifies the final coupled result against the original world. No transfer normalization or replay rule changed. |

Production `backbone_repair.rs` and its module/call are absent. Candidate 12d/12e
repair experiments remain historical frozen snapshots and are not part of this
candidate. Their earlier audit does not substitute for this review.

The new source regressions cover a scarce-mate matching counterexample,
reassignment of an already matched pair, odd-component fallback, an expired
clock, disjoint matching with an isolated vertex, and compatible cargo retaining
equipment owners while refusing incompatibility, nonmixing and insufficient
capacity. These are meaningful assertions by source inspection. Their actual
execution, plus public dynamic/cargo/driver/transfer tests, is reported by the
root agent separately.

## Source identities

Current production files matched their immutable `candidate-12f-source` copies
at inspection. SHA256 values bind this receipt to those bytes; subsequent source
or relevant caller/contract changes require another review of the affected part.

| File under `engines/routeforge-v3/src` | Candidate 12f SHA256 |
| --- | --- |
| `pickup_matching.rs` | `0521b3709ab8105c700c0734046641de8326760ae3e856d7054108859810cc4c` |
| `coverage_backbone.rs` | `5bc0e742ae3caacaf7c3bb76c3a2060f9c632bd5b00b3f60075cf4de56f1c812` |
| `solver.rs` | `d67e06b83945d00d3ff5d9a70530d0a3d8e7e2c90c9a30d7fe973cb1cc0865b0` |

Relative to immutable 12b, `solver.rs` has no differences. The backbone diff is
limited to the new child module, the matching-selection hook replacing initial
empty selection state, and the added expiry guards. Build helper SHA256 is
`f8950bab6288a751adcace71a486c8f1cfaa3404611b2963ba31f0fcd62a9e1b`;
its additional change only adds the optional new module to scoped formatting.
The separate integration-test retention checks audited in
[REVIEW-12E.md](REVIEW-12E.md) remain present.

## Cleanup and verification limits

Found: no actionable slop in this scoped source review. Changed: none. Checked:
source diff, normal caller/admission/fallback paths and hashes only. The matching
join deliberately repeats the unchanged greedy fallback's physical nomination
checks; preserving that fallback while testing a new selection strategy is a
concrete reason to retain the duplication in this experiment.

No measured result is asserted here. Full 5k–10k coverage, original-world replay,
exact residual-model equality, configured/measured budget compliance and the
broader constraint-contract gaps remain independently reported. In particular,
this source audit does not establish scaled fuel search, business-policy quality,
live provider truth or unsupported thermal/driver/transfer capabilities.
