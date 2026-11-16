# Publication-only01 frozen development result

All 11 declared days ran fresh HGS, original 0.3.3 and frozen publication-only01 on CPU16, with original 3s controller / 1s static wall allocations. Backend order followed the predeclared cyclic rotation exactly.

Candidate **3,776,582** versus HGS **3,774,922** (+0.04397%) and release **3,784,313** (-0.20429%). This is not an HGS win. Known seven lose 0.53127%; previously seen four win 0.77787%. No new confirmation was used and nothing was promoted.

|Context|Day|HGS|Release0.3.3|Publication01|
|---|---:|---:|---:|---:|
|458|17|430,252|431,297|432,148|
|258|13|285,611|284,160|284,160|
|258|31|283,418|284,485|284,630|
|327|23|394,349|398,022|396,991|
|327|43|376,809|379,069|381,438|
|313|11|322,436|324,602|324,632|
|313|53|276,925|278,261|278,391|
|458|71|419,094|420,852|421,410|
|258|79|275,152|276,535|276,321|
|327|83|420,919|418,846|406,005|
|313|89|289,957|288,184|290,456|

The candidate wins 2/11 days versus HGS and 3/11 versus release, tying release on 1 day. The 327/day83 improvement is influential; the aggregate release win is not a consistent per-day win.

All 33 native/controller world episodes had full coverage and zero hard violations. Audit checks matched canonical problem/hint bytes, original policy AST, controller/environment/solver hashes, all revealed-world fingerprints, dispatch sets and executable hashes. Native HGS still receives official coordinates while canonical Rust inputs contain the original directed matrix without geometric metadata.

|Backend|Full controller wall range(s)|Full controller CPU range(s)|
|---|---:|---:|
|HGS|6.2858–7.6402|5.24–6.28|
|Release0.3.3|6.7872–7.9405|5.26–6.27|
|Publication01|6.5373–7.7392|5.14–6.18|

The 56 nonempty candidate CLI calls reported 999–1178ms total wall (median 1000ms). External improve-plus-independent-validation receipts measured 1.0389–1.2659s. The 1s figure is the nominal static allocation; total CLI and controller times include parsing, construction, final replay, validation and process overhead. Per-CLI CPU is not separately instrumented; the GNU-time CPU measurements above include the controller and its children.

The witness recorded 380 incoming record improvements across 56/56 calls, with zero replay rejections. Verified canonical before/after gain versus the constructed floor totals 17,552,809, ranging 83,814–967,035 per call. That total includes the entire legacy optimizer; frozen01 does not record guide-only final cost, so witness-only canonical gain is unavailable. Counts alone are not gain attribution.

The frozen module passed 11 tests and strict Clippy; independent read-only review found no blocking defect. Config/educate and original pre-improve kernels were checked against original 0.3.3. Native backend helpers and verifier are AST-identical; only execution order/output metadata differ in the native wrapper. See QA.md, DECLARATION.json, source-provenance.json, harness-provenance.json and the immutable candidate pin.

Original static-data/profile guards and canonical floor are unchanged. Fixed-prefix tests prove observer isolation for the stated deterministic oracle, not identical work under a wall clock. Two final canonical replays can exceed the original search reserve. Native data remain CC BY-NC4.0 research instances; this is dispatch-wave benchmarking, not already-onboard locked-prefix field validation.
