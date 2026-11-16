# Short-route exact DP decision

**Do not promote this endgame.** Exact assigned-set reordering found one 61-unit improvement across 36 saved backend-06 optimizer worlds (161 eligible routes at max ten jobs), and zero across 36 backend-03 worlds (132 eligible routes at max nine). All attempted DPs completed; all results validated. The gain is an offline call-level diagnostic, not a resimulated dynamic-day improvement.

The same single gain occurs at both 10-ms and 30-ms global slices. This does not justify taking 20 ms away from the one-second assignment search. The remaining HGS gap appears to require cross-route assignment or trajectory improvements, rather than short fixed-route order.

The original Rust subset/last Pareto DP keeps distance and earliest departure, handles directed nonmetric travel and time windows, retains the incumbent on abort, and reschedules before publishing any improvement. It refuses rich/live constraints and binding flexible-start route duration. The module remains unexported and is never selected by production.

Five mathematical/guard tests and Clippy with warnings denied pass (`checks.txt`), including 2,880 independently scheduled permutations, an impossible nonmetric prefix return with a feasible completion, zero-width windows/zero-cost arcs, and deadline/state refusal. The fuller derivation and exact supported profile are in `research/competitive-round4-short-dp.md`.

The immutable measured prototype is `a5f0ed3011a22cbc8cddbb3c250ecd534ba45367c1a8c0b0698aa4850e8ddcb2`. `probe.py` and each probe's `summary.json` retain the original own-plan input/solution checksums, exact commands, CPU-9 affinity, costs and helper timings. Repeated probes overlap and must not be summed as independent gains.
