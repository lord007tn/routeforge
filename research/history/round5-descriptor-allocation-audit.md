# Constrained descriptor allocation: source-only rejection of a premise

This audit read the exact immutable fc716d4f native source and prior negative
ledgers. No code, binary, solver, CPU measurement or profiler was run for it.

The proposed pre-rejection Vec<Fragment> optimization has no current target.
Fragment is Copy (three usize indices and one bool). score_fragments,
fragment_bound and attempt already borrow &[Fragment]. Native callers build
fixed stack arrays; best_exchange returns ([Fragment;4],Score) by value.
There are ten native attempt call sites plus one test-only diagnostic site.

| Native family | Maximum left/right descriptors |
|---|---:|
| Same-route relocation | 4/0 |
| Cross-route relocation, including reversed blocks | 2/3 |
| Same-route reversal | 3/0 |
| Block exchange | 3/3 |
| Directed tails | 2/2 |
| SWAP* | 4/4 |
| All-gap relocation | 2/3 |
| Empty-destination repair | 2/1 |

Frozen attempt first increments its evaluation count, calculates the old
penalized cost, applies the original lower bound, then full labels and strict
private improvement. Only after those rejection gates does it materialize job
vectors and rebuild affected route caches. Labels, scores, resource arrays and
cached label reads are copied values. The round4 note already documented that
only accepted moves materialize route vectors. A descriptor replacement would
duplicate an existing property; no CPU gate is warranted for a nonexistent delta.

The adjacent negative results are different algorithms and remain negative:
zero-warp shadow search/whole medians 1.04125034/1.04166667; fused inner-warp
1.0068030013/1.0065176909; separate static4409 predicate cache whole1.0352112676.
Ratios above1 are slower. Semantic passes did not satisfy their original CPU
gates and none advanced to quality. New source wording does not supersede
their final measured decision files.

Real accepted-path heap work remains: route materialization, quadratic forward/
reverse label-cache rebuilding, feasible-best clones, education setup and sparse
stall-cache growth. These need separate hypotheses, exact source review and
measured work attribution. Source allocations are not proof of CPU importance.

Source pointers are immutable
`results/competition-round5/stall-nomination/candidates/post-instrumentation/fc716d4fddc3165349463bab69c1a1374955c4166e93cb91aafc15a766280153/source/engines/routeforge-v3/src/stall_nomination_memetic.rs`,
especially attempt at535, the family calls below it and original educate.
The corresponding SOURCE-PROOF/CPU-DECISION ledgers remain in fused-warp-bound,
predicate-cache and earlier shadow folders. No default/shared source changed.
