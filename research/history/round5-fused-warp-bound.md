# Fused inner-warp experiment

Correctness and isolated release builds are complete; computational cost and native route quality remain unmeasured. See the isolated pre-cost protocol (`../../results/competition-round5/fused-warp-bound/PROTOCOL.md`) and correctness receipt (`../../results/competition-round5/fused-warp-bound/QA.md`).

The earlier zero-warp shadow duplicated a geometry/load fragment traversal before full scoring. This trial instead folds the original full inner label once, shares the exact anchored geometry/load/penalty terms, and uses its accumulated warp as a bound before evaluating temporal depot anchoring. This is a cost optimization with a stronger bound, preserving every old relocation candidate and decision.

Read-only inspection of frozen fc716 found LLVM already removes unused final label fields. Consequently the proposed saving is limited to the remaining live temporal anchoring, plus avoiding the previous extra shadow traversal. Fusing fields may also lose existing SIMD packing; there is no speed claim from source reasoning. Both full-state semantic equality and the predeclared matched CPU gate are required before any native quality experiment.

The proposed <=0.95 median search and whole-process CPU gates cover exactly the old frozen68-unit/36-offspring workload, with every per-unit loss retained. The separate enabled reference includes explicit identical-scope cfg(test) traces and fixed-work entrypoints. Every old phase/work counter is compared; only two added work diagnostics are removed.
