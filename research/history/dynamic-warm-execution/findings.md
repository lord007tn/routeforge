# Warm execution qualification: strict deadline failure

The four-world comparison has **not run**. Its readiness pin remains unset,
so the benchmark refuses to launch. The adapter and saved-evidence gate tests
pass27/27 on the frozen qualification sources (`../../../results/competition-round5/dynamic-warm-execution/qualification-qa-01/summary.json`).
These unit checks do not establish runtime readiness or a routing win.

Real-child preflight01 (`../../../results/competition-round5/dynamic-warm-execution/real-child-preflight-01/summary.json`)
failed before any native launch. Cold fixed-validator imports and preparation
exhausted the absolute execution allowance. No private native group existed.

The controller now loads the same fixed validator modules at process startup
for both execution backends, before the first observation. Full process
startup remains measured. Conversion, supplied-floor replay, source/binary
proofs, native optimization and result admission stay inside the same2.65s
absolute execution allowance. This changes no instance-dependent computation
or optimizer budget.

Preflight02 (`../../../results/competition-round5/dynamic-warm-execution/real-child-preflight-02/summary.json`)
still fails that allowance. Actual fd17 Rust receives the supplied directed
two-request route, changes cost31 to15, exits0 before its child cutoff, is
reaped, and leaves no live owned group. The independent canonical replay and
source/input postflight pass, but the `native_routes` receipt reports4.207s,
so the result is explicitly `resource_valid:false`, status `failed`. It is
not a valid timed optimization result. Common validator preload takes0.786s
outside that boundary; whole-process GNU time is11.43s wall,1.33s user and
0.26s system. The separate sleeping-child cutoff fixture is not reached.

The raw failure receipt (`../../../results/competition-round5/dynamic-warm-execution/real-child-preflight-02/warm/native/failure.json`)
retains the actual1168ms native search grant and all lifecycle observations.
The prepared model remains limited to2..256 selected depot-delivery requests;
this is not moving-fleet, passenger, arbitrary cargo or5k/10k evidence.

Repeated fixed-file proof and filesystem work are candidates for profiling,
not measured causal explanations of the elapsed overhead. A production design
can validate an immutable runtime once at startup and retain per-request model
and result verification, but this profile implements no such change. No time
allowance is expanded, no failure is replaced, and no world is started.
