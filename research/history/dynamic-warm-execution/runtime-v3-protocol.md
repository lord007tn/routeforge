# Strict execution qualification after the HGS gate defect

Profile `dynamic-warm-runtime-v3-strict` preserves the native Rust fd17 and HGS
algorithms, c8 planner, sealed Runtime v2 and all original input assumptions.
The previous v2 four-world archive is immutable diagnostic evidence: its HGS
gate missed collection overruns past the declared complete execution deadline.
Its passing replay and3s submission records do not qualify that strict profile.

The fresh fixed seed31 schedule is n258 Rust/HGS, then n458 HGS/Rust. Both
backends have CPU16, one worker,300ms maximum planning, complete execution
deadline observation+2.65s and submission-through-flush limit3s. Existing
whole-world180s and outer200s timeouts remain. No cap increases or extra seed
selection follow the earlier failed qualification. All four declared outcomes
are retained unless owned termination becomes unknown.

Rust retains its existing strict complete-adapter check and150ms native plus
40ms admission reserves. HGS receives the original supplied route floor and
unchanged native arguments through `balanced._execute`. Its collection cutoff
is now the original execution deadline minus40ms, paid from its existing
allowance for synchronous termination/reaping, retained-snapshot replay,
selected-set checks and strict receipt publication. That margin is a
preregistered heuristic informed by the retained v2 timings, not a guaranteed
bound. A final actual complete-adapter clock check remains authoritative.

The HGS wrapper records its actual start, original absolute deadline, reduced
collection cutoff, reserve, selected floor/result and publication witness.
It publishes a prepublication record containing the actual returned routes,
complete underlying execution receipt and pending timing, then observes
completion after that write. Its returned epoch metadata contains that actual
completion timestamp.
Any nonfinite/untyped time, negative allocation, missing witness, changed
floor/coverage, late completion or failed underlying execution is a failure.
Failure artifacts may be written afterward but cannot turn a late result into
a valid one. The controller's original3s submission check also remains required.
The strict gate must reject the old v2 HGS receipts lacking this evidence even
when their3s submissions and route replays passed.

Both arms still prepare the same immutable native runtime before requesting
observations and require full final fixed-source hashes. All instance-dependent
conversion, floor checking and output replay stays inside execution. Startup
and final source checking remain measured in whole-process resources. No
future observation or problem proof is prepared at startup.

Before worlds: source-peer review, meaningful negative and legacy gate tests,
fresh actual Rust and HGS two-request readiness within the unchanged2.65s
boundary, full runtime postflight and actual cutoff/reaping evidence are
required. Root pins the exact producer, readiness summary and driver versions.
Unit tests alone cannot qualify a world launch. Source/input/binary/copy hashes
are checked before and after the cohort. Same revealed day, selected requests
and ordered supplied floors are necessary for an isolated backend comparison.

This remains selected depot-wave delivery execution with Rust limited to256
selected requests. It does not establish moving/onboard, generic cargo graph,
traffic/weather or5k/10k dynamic routing capability or performance.
