# Accepted-route cache: first fixed-work CPU decision

On 2026-10-17, the single authorized `cpu-01` campaign passed the unchanged
ROOT_CPU_PROTOCOL. Session79262 exited0 and was reaped; a subsequent actual
process scan found no matching compiler, test, profiler or solver process.
All eight cohorts completed, all15481 watched files remained unchanged, and
every one of the68 units retained its strict semantic reference in both
warmups and all three measured pairs. All67 raw Stats fields, terminal cache,
routes, float words and RNG remained exact. No run or adverse unit was removed.

| Pair | Order | Search CPU new/old | Whole CPU new/old | Slower units of68 |
|---|---|---:|---:|---:|
|1|old/new|0.800674|0.798832|19|
|2|new/old|0.735787|0.726348|7|
|3|old/new|0.875865|0.869874|10|

Median search CPU ratio0.8006738875762555 and whole-child CPU
ratio0.7988319273199221 meet the predeclared<=0.95 thresholds: reductions of
19.93% and20.12%, respectively. The three old search sums were15.058441137,
19.052089080 and12.393351476seconds, all above the2second resolution floor.
Individual units can be slower; this is not a per-unit or universal speed claim.

Each job-count bin also passed its independent no-slowdown threshold:
2..64(28units) median ratio0.7481824554460944;
65..128(18units)0.7400408865272755;
129..256(22units)0.8320120719257454. Whole-child CPU covers all68 units,
not separate per-bin process measurements. Measured old/new peak RSS remained
59216..59444KiB; this small profile does not bound large-route cache memory.

The search span includes Data construction and the fixed36-offspring search;
whole-child additionally includes input preparation, waited clock sidecar,
canonical replay, serialization and shutdown. Coordinator source/runtime file
inventories are excluded from both. The inherited nonbinding60second diagnostic
clock is not native20ms education or a production workload. CPU16/outer21,
one thread, per-process600s CPU/8GiB address-space and600s private-group wall
watchdog were unchanged; no aggregate cgroup limit is claimed.

This advances the isolated5c52ec3d candidate only to preparation of a separately
reviewed native dynamic quality campaign with the original seven worlds,
five fresh backends, time/CPU profile and strict eligibility/quality gate.
There is no native quality authorization or default promotion in this decision.
The published default still hashes440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d.

The original file-only preflight failures and first taskset spelling error
remain visible. Correct launch syntax is `taskset -c 21`; the historical QA
snippet spelling `-c21` is an erratum, not the measured command. No optimizer
was invoked by the erroneous shell launch.

Raw evidence is retained in cpu-01. SHA256 identities:

- DECLARATION.json:7fa926b3b5449084e1847ff8e2b8e64a2eafe12865c22f38034837fb8773d3cb
- REPORT.json:1de57d5c983cee5c424c1e7288423db835f4c3c5f71f72178fa0c43a8aad1cc2
- RECEIPT.json:2500dae90d0b6bdbfd7c021f7600614ee55c46bf43e4e528c43f659d6d32d230

Cleanup reviewed the task-owned cache/attempt/oracle changes and CPU runner,
including committed changes since03af900c. Found pre-cost source-schema and
Cargo-path assumptions plus a misleading command spelling; the schema/path
defects were fixed before cost and the spelling is corrected here without
rewriting frozen evidence. No further native cleanup was needed. Checked:
33 focused Rust tests, strict release Clippy/build,36 synthetic runner tests,
the complete68x36 semantic gate and this one complete CPU campaign passed.
These checks do not establish native quality, warm operational performance,
consistent HGS/FILO2 wins or production readiness.
