# Consuming route histories: complete library result

2026-10-17. Root session87798 is terminal/reaped, exit0. All131 library tests
and five file groups pass. There are zero failed, ignored or filtered tests
and zero compiler warnings. The actual test artifact contains39 Rust sources
from the178-file package. All11228 watched files and complete source inventories
remain unchanged; seven children are reaped with empty owned groups, no first
failure and no postflight errors. Strict Clippy was not run.

The change moves private visit histories through single-place/single-window
activities without fuel branching. It preserves one common scalar leg-update
body and the original richer branching/return behavior. The seven schedule
edits and two added files reverse byte-for-byte to the complete176-file f5
parent. All119 original test definitions remain unchanged: its100 previously
selected tests and19 previously unexecuted tests now all pass, alongside12 new
tests. No cache, atom memo, subset DP or diagnostic observer is composed.

New coverage includes24 full-Route/Visit comparisons against an independent
directed scalar oracle over1–4 resources, fractional timings/weights/loads,
waiting and fixed fees; capacity/window/shift/distance/return refusals;
multistart ties, multiple places/windows, direct fuel/refuelling and mixed
simple/rich paths. The private leg test checks allocation reuse. Existing
road, savings, solver, route-pool, scheduling and travel-cache tests also pass.

Source accounting reduces existing Visit copies on an admitted one-start,
m-activity route from(m+1)^2 to m+1, retaining the return-leg copy. This is not
a measured allocator count, wall-speed effect or whole rich-scheduler complexity
claim. Near-deadline trajectories can differ. A separate31-source ordinary
CLI build and same-budget comparison remain pending. No default changes.

| Actual record under canonical-owned-label-finite01 | SHA256 |
| --- | --- |
| DECLARATION.json |5daee4c6d577134671efc30daee3509a8c4dfcf9355678a53982f2dd3b63d8ff|
| RECEIPT.json |62b85fd502b56e4489687f257d0692b67cbc41eb8e0493b5747ac1789b1e0de2|
| TEST-COMPLETENESS.json |cd5c7a6b6b3bfacb1a632271572bde429aca9fae07131f4910da3429c87b1bc0|
| BUILD-BINDING.json |9399ac12ca5504f7fdf77e3b1419efae32968b1d81eeb49a830e60ff705029e4|
| APPLIED-PACKAGE.json |145792e1cb9c2a25c48dc8369455c83c227622b89fd62ecb669998d74dfae9a9|

The actual test ELF is1c581446e7c25cb883642d61225a62f3ee8fa503c4782b8766b7355e563d6e16.
Scoped cleanup and independent source review found no additional actionable
simplification. Source/artifact closure and correctness are established only
for this finite scope; no dataset-quality gain is inferred.
