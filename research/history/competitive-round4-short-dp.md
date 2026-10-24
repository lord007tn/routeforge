# Exact short-route assigned-set DP: negative endgame experiment

This original experiment asks whether the remaining dynamic HGS difference comes from route order after vehicle assignments are fixed. It is isolated in `src/short_route_dp.rs`, its example and tests. It is **not exported or selected by the production engine**.

For one physical vehicle and at most ten distinct atomic delivery/visit jobs, a state `(mask,last)` retains Pareto labels `(distance, earliest_departure)`. A label extends through a directed original arc, waits until the next customer's window starts, serves the customer and tests its latest service start. A label dominates another only when both its exact floating-point distance and departure are no greater. Parent arena indices reconstruct the order. The final step tests the actual directed depot return, shift, distance and duration bounds. No unfinished prefix is discarded because its immediate return would be late or unreachable: nonmetric travel may make a later return feasible.

The profile permits one fixed place and one time window per atomic job, static conditions, distance/fixed-vehicle objective, no fuel, passenger resources, onboard jobs, ride clocks, locks or visit history. Delivery load is monotonically discharged, so capacity and assignment permissions remain invariant under reordering after canonical validation of the incumbent's physical route. Vehicle assignment and job multiset never change. A fixed vehicle start can retain a binding route-duration bound; a flexible start is accepted only when the bound is absent or at least the whole shift span. Earlier departure then weakly dominates later feasibility, because duration and waiting have zero objective weight. Binding flexible-start duration is refused.

The implementation caps a single route at ten jobs, `2^n*n` state cells, and 100,000 arena labels. Cooperative deadline checks abort safely and retain the old route. A complete candidate must reschedule canonically and strictly improve actual incumbent cost before publication. Global slices include model validation, setup and route DPs; the offline example separately validates the source plan before starting its slice. Example-reported helper wall times also include final canonical verification, serialization and output writing. These are diagnostic timings, not full dynamic solver or hard real-time latency claims.

Five tests pass with Clippy warnings denied. The independent brute-force oracle schedules all 120 permutations of five jobs for 24 directed/nonmetric/window/service instances (2,880 permutations), with fractional costs, one physical vehicle and a binding fixed-start duration. Additional tests cover a feasible completion whose nonmetric prefix return is impossible, flexible-start duration refusal, byte-identical deadline/size/live-state refusal, and zero-cost arcs with zero-width time windows. The original input and plans are never modified.

## Read-only saved-plan probes

Only our own saved `cover06-*` and `r4-fresh03-*` optimizer plans were used; no HGS or other competitor plan is fed into the DP. Each prefix covers 36 saved optimizer-call worlds across seven simulated days. This is offline polishing of existing calls, **not a rerun of the dynamic simulator**; the sum of call-level savings is not a realized-day improvement.

| Saved own backend | Global slice | Max jobs | Calls | Exact completed routes | Improved routes | Offline sum gain |
|---|---:|---:|---:|---:|---:|---:|
| 06 | 30 ms | 9 | 36 | 133 | 1 | 61 |
| 06 | 30 ms | 10 | 36 | 161 | 1 | 61 |
| 06 | 10 ms | 10 | 36 | 161 | 1 | 61 |
| 03 | 30 ms | 9 | 36 | 132 | 0 | 0 |

Every attempted route DP completed, with no deadline/label abort or canonical rejection. The repeated 06 probes find the same single improvement: `cover06-327/seed-23/alternate/due_neighbor/tmp/epoch-01`, saving 61 distance units. Repeated overlapping probe gains must not be added together. The 10-ms/max-ten helper median is 3.62 ms and its maximum is 6.99 ms, including final verification and output work; the thirty-ms/max-ten median is 3.86 ms and maximum 7.73 ms. The prototype binary is `a5f0ed3011a22cbc8cddbb3c250ecd534ba45367c1a8c0b0698aa4850e8ddcb2`; CPU affinity was 9. Source and incumbent SHA-256, exact commands, cost checks and per-call outcomes are retained in `results/competition-round4/short-dp/`.

## Decision

Do not reserve part of the one-second dynamic search budget for this endgame. Most eligible routes are already exactly ordered, and the 61-unit offline gain is too small to justify reducing assignment search without a new paired simulator test. The remaining evidence points toward cross-route assignment, route combination and the dispatch trajectory. Exactness of short route order does not prove the global route partition is good or exclude improvements on longer routes. Keep this module and its negative result available for future research rather than activating it by default.
