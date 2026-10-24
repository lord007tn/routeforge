# Runtime v2: strict comparison rejected after HGS timing review

All four fixed seed31 worlds pass complete independent replay, original-world
reveal verification, the3s submission limit, native ownership cleanup and full
final source identity checks. Both execution pairs receive exactly the same
observed instance, selected request IDs and ordered supplied initial routes at
every epoch. However, the final source/evidence peer finds that the HGS branch
of the gate did not enforce the registered full2.65s execution deadline.
All11 nonempty HGS collections finish1.95–7.79ms after that cutoff, before
subsequent replay. The strict comparison is therefore **not qualified**.
The following route costs are retained diagnostics, not admitted matched
hard-deadline optimization results. Rust has higher cost in both source cases.

| ORTEC source case | Rust cost | HGS cost | Rust above HGS |
| --- | ---: | ---: | ---: |
| n258 | 277,930 | 277,764 | 166 / 0.060% |
| n458 | 423,914 | 423,144 | 770 / 0.182% |

The original loose gate recorded `stop_no_both_day_routing_quality_win`.
Its raw summary and passing saved replay audits are unchanged; the subsequent
strict timing review supersedes its resource qualification. These are seen
development worlds, not unseen confirmation. No time allowance is increased.

The registered planner has the same 300ms cap. Complete execution is required
to finish by observation + 2.65s, and observation-through-flush submission must
finish within3s. Rust checks its full adapter against the former deadline.
The old HGS path supplied that time to collection, then performed additional
validation without a complete-adapter postcondition. Both
backends use CPU 16 and one worker; the native search grant subtracts planning,
preparation and the unchanged 150ms native / 40ms admission reserves. The existing
whole-world180s timeout and outer200s supervision remain. No new memory or
whole-world CPU cap is claimed. Startup verification is measured as part of
whole-process wall/CPU, before the controller requests its first observation.

Observed maximum submission times are2.5255/2.6605s for Rust/HGS on n258 and
2.5145/2.6631s on n458. Complete GNU process wall times are17.43/17.74s and
20.23/21.18s respectively. These single-run observations are not a repeated
speed study. The3s submission result does not rescue the2.65s HGS violation.

## What the runtime change fixes

The earlier v1 preflights remain failed and unchanged. Runtime v2 explicitly
verifies the fixed source/checker/native closure before observations, copies
the exact fd17 executable bytes into a Linux sealed memfd, and binds each
borrow to its creator PID, open descriptor, seals and loaded checker functions.
Per-epoch instance hashes, supplied-floor validation, mapping, complete output
replay and lifecycle checks stay inside the same absolute deadline. Full fixed
source hashing runs again at world completion for both backends. Pending
per-epoch fixed-source proof is never relabeled as a completed legacy check.

Only the native bytes are kernel-sealed. The proof does not claim an immutable
Python heap or detect a transient external source edit reverted before the
final hash. The [protocol](runtime-v2-protocol.md) specifies those boundaries.

The actual readiness case improves directed cost 31 to 15 in 2.61149s under the
unchanged 2.65s allowance. Its forced sleeping-child cutoff, reaping and full
postflight also pass. That tiny case is readiness evidence, not a scale result.
Current qualification passes 50/50 unit/gate tests: 18 legacy adapter, 12 runtime,
nine legacy benchmark and 11 explicit-runtime benchmark fixtures. The initial
failed QA receipt is preserved, including the corrected legacy mock call shape.

## Where the remaining measured quality gap occurs

The Rust backend actually invokes and completes 11 warm native searches. All
supplied hints are independently verified; the empty first n258 epoch invokes
no native child. There are six epochs per world. The largest actual selected
waves have 166 requests in n258 and 161 in n458. The source-instance labels are
not the number of requests in the generated dynamic day.

On n258, the entire166-unit gap occurs in the166-request wave; the other four
nonempty waves tie HGS. On n458 the161-,66- and 113-request waves account for
131,103 and536 units respectively; the remaining waves tie. Every Rust result
is no worse than its common supplied floor. This localizes the observed loss
to execution quality in these waves; it does not identify a particular move,
population policy, seed effect or runtime phase as its cause.

An independent saved audit repeats all four complete reference-world and
epoch routing proofs, checks 584 retained/current SHA-bound files, confirms
the same selected sets and ordered floors, and observes all 16 original outer,
wrapper and private native groups absent. The first audit attempt failed on
an optional HGS elapsed field that HGS does not publish; its source and error
are retained. Audit02 passes after omitting that field. Audit03 additionally
pins both helper sources before import. The auditors explicitly refuse
optimized Python so assertion stripping cannot manufacture a passing report.

This is depot-wave reoptimization of selected delivery requests. It does not
demonstrate moving/onboard passengers, arbitrary cargo incompatibility,
traffic/weather changes,5k/10k dynamic stops or thousands of busy vehicles.
The native adapter still conservatively accepts at most256 selected requests.
No production search algorithm or constraint support is changed or promoted.

Evidence:

- Four-world qualification and paired result (`../../../results/competition-round5/dynamic-warm-execution/development-runtime-v2-31/summary.json`)
- Saved replay, per-epoch costs and process audit (`../../../results/competition-round5/dynamic-warm-execution/runtime-v2-world-audit-03/summary.json`)
- Superseding strict deadline audit (`../../../results/competition-round5/dynamic-warm-execution/runtime-v2-strict-deadline-audit-02/summary.json`)
- Source-bound50-test qualification (`../../../results/competition-round5/dynamic-warm-execution/runtime-v2-qa-03/summary.json`)
- Actual native readiness (`../../../results/competition-round5/dynamic-warm-execution/real-child-runtime-v2-preflight-01/summary.json`)
- [Earlier failed v1 readiness](findings.md)

The native fd17 SHA is fd17d4fef779272e8d407189e6627e7fb793f96d98e2cb555b9b532d0e1aea57.
The common planner SHA is c8f1e5180da6f501a9e865278a959cd21f8254f2305d8eb329e7fda3a0619255.
The sealed runtime content ID is 0c20bddc0f0365346224689f66b9f5575862354e98821893fd8fb894950d2dc4.
