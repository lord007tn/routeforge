# Selective wider probes improve release, but fail the two-size FILO2 gate

One fixed threshold8 policy was frozen before timing, with no parameter sweep.
All19 focused tests,strict release Clippy,native build and source/pin checks
passed. The50-job oracle shows an actual farther-neighbor gain after eight
failed narrow probes. That correctness example does not establish benchmark
superiority; the fresh native screen supplies the following separate evidence.

| Original case,seed42 | Adaptive | Fresh release4409 | Fresh FILO2 | Adaptive vs FILO2 |
|---|---:|---:|---:|---:|
|Ghent5k|134339|134835|134414|-0.0558%|
|Ghent10k|244786|245455|243116|+0.6869%|
|Total|379125|380290|377530|+0.422483%|

All six plans pass independent full coverage,hard feasibility and objective
replay. Every5k solution uses51 vehicles; every10k solution uses101. Adaptive
wins both fresh release cases,total-0.306345%, but wins only one FILO2 case.
The declared strict-win-on-both-sizes gate fails. No eight-row development or
confirmation run follows for this source. No threshold/width change replaces
this result; the default release remains unchanged.

Budget/model contracts match: CPU4,outer21,one thread,original inputs/seed,
30s nominal,40s external CPU/wall,8GiB. Order is adaptive/release/FILO2 at5k,
reversed at10k. Actual sampled CPU differs despite identical caps: at5k,
adaptive29.70s,release29.67s,FILO229.30s; at10k,29.72s,29.44s,29.34s. Whole wall
times are30.13-31.87s including CLI/wrapper overhead. The narrow5k win therefore
needs repeat evidence and must not be upgraded to a general claim. Every slow
or adverse observation remains; no retry replaces the controls.

Root session68508 exited0/reaped. Other agent builds/tests/helpers/timers were
held and an actual process scan found none before launch. Physical host
isolation is not claimed. The frozen native SHA is
afbc026e90c515416da1b052a7fa4c1074fbb2ae67b93948fd6385ca5c603f82,
with29 observed actual Cargo source entries and a31-file test/native union.
This provenance is not an independent clean rebuild.

Evidence: native-quality/r5-adaptive01/{PLAN.json,RECEIPT.json,COMPARISON.json,REPORT.md}
and unchanged-harness snapshots/raw outputs/checkers/resources under
results/competition-round5/benchmark-lab/r5-adaptive01-{5000,10000}/.
A separately declared combination with the inline attribute is a new source
experiment and must face this unchanged adaptive binary as a fresh control;
it does not advance or rewrite this failed gate.
