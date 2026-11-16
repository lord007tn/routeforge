# Matrix-derived geometry: retained negative experiment

The seven-day CPU20 screen costs 2380517 versus 2379921 for the frozen06 control: **+0.025%**, a regression of596. The experiment wins3 days and loses4. It is not promoted.

All three backends used CPU20, one-second static routing allocations and the unchanged three-second native controller policy. This diagnostic CPU differs from published comparisons onCPU16; results are not substituted into that scorecard.

| Context / day | Fresh HGS onCPU20 | Frozen06 onCPU20 | Geometry +06 onCPU20 |
|---|---:|---:|---:|
|458/17|430252|432322|433362|
|258/13|283502|284204|285960|
|258/31|283420|284754|282824|
|327/23|394349|396991|396779|
|327/43|376809|379271|379467|
|313/11|322436|324438|323522|
|313/53|276925|277941|278603|

All 36 nonempty epoch calls preserve complete native coverage and zero hard violations. Geometric construction takes 1–8ms within its25ms target; 144 of144 attempted seeds pass canonical replay. Cheap initial geometric seeds do not consistently improve the final search basin.

Immutable executable: `c3bf0d4602af4395904927f41926d9a3f6c0af9183cccb504548813fc90bf8c8`.

Four Rust correctness/guard tests and targeted Clippy with warnings denied pass. The cosine-law chart exactly recovers pair distances up to scale for the Euclidean oracle, but road-derived symmetrized travel is not guaranteed Euclidean. All actual objective and feasibility checks continue using the original directed matrix.

See [the mathematical derivation](../../../research/competitive-round4-geometry.md), the full [same-input audit](AUDIT/REPORT.md), `landmark01-PLAN.json`, `landmark01-RECEIPT.json` and retained native worlds. The source is isolated and is not exported from the production library.
