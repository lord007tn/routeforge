# Directed time-window delivery assignment cycles

For selected physical routes r, remove one complete mutable delivery job j_r
from each route and retain the residual sequence B_r. Define

`c[i,r] = min cost(B_r with j_i inserted at gap g)`

over all gaps for which the FULL resulting physical route is feasible. A
perfect allowed-edge matching minimizes the sum of these route costs. Each
recipient receives one job and the donor jobs are permuted, so feasibility
and objective separate by recipient under the guarded static-delivery model.
This can cross an assignment barrier requiring a cycle longer than three,
without exponential enumeration of all joint customer subsets.

The existing `exchanged_fragments` and `score_fragments` compose at most four
cached segments per gap, including actual directed edges, service-start
windows, depot return and up to four capacity resources. Existing
`best_exchange` instead minimizes penalized cost; using only that winner and
then rejecting it would miss a feasible higher-cost gap. The new oracle must
explicitly minimize cost over feasible scores.

Residual feasibility cannot be required. In a directed nonmetric matrix,
removing a customer can create an unreachable or too-long shortcut, while
putting that same customer back is feasible. Full prefix/incoming/suffix
composition preserves the identity insertion without `infinity - infinity`
delta arithmetic or an invalid direct-return pruning rule.

For m selected routes with original lengths L_r, there are m times sum(L_r)
gap evaluations and O(m^3) matching work. With m at most 32 and at most 200
observed requests this is at most 6,400 gap scores and a cubic matching scale
of 32,768. These are operation bounds, not measured latency promises.
Canonical scheduling, full verification, selection and cache restoration also
consume the same final budget. One final reserved phase avoids the repeated
exponential throughput tax observed in variants01–03, but can still lose
useful search time and must earn its allocation in complete cohort results.

This is exact only for the fixed selected one-out/one-in neighborhood under
the implementation's floating-point/tolerance semantics. It cannot open an
idle vehicle, move multiple selected jobs into one recipient, or reorder the
fixed background. Repeated overlapping batches can extend changes across a
larger component; they do not prove global optimality.

Generalizing the mathematical matching to rich routes is valid only if each
edge oracle solves the actual physical recipient insertion under one frozen
observed context, preserves locked prefixes/onboard ownership and includes
all constraints. Existing Data assumes the guarded homogeneous static profile
and cannot price multi-window, dynamic travel/fuel, pickup-delivery, gender
or heterogeneous-vehicle rules by ignoring them. Shared station resources,
endogenous congestion, synchronization or other cross-route constraints break
the independent-edge decomposition. The original 0.3.3 rich fallback remains
outside this isolated experiment.

The frozen implementation reserves the final 5% of the initial remaining
deadline, replacing the old 4ms publication reserve. Data initialization and
bootstrap are bounded by the earlier 95% phase deadline too. This is a module
phase-clock change; the CLI driver still passes the same original overall
deadline. Original Config, education and crossover/ruin/archive/penalty policy
remain unchanged before the finish phase. Matrix-only, passenger-free and exact
delivery-load cancellation checks explicitly narrow the inherited profile.

All 11 focused tests and strict Clippy passed. Independent read-only review
found no blocking defect. The immutable binary is
88852be9e899f14e96e492c1c507009a82b256c397356793e47fd85f09153d6b.
Canonical costs before and after the matching phase are recorded separately,
so any accepted finish-phase gain can be attributed directly, unlike the
publication-only01 count-only witness instrumentation. The stronger late-abort
after-a-prior-gain execution oracle remains an explicit test-coverage limit.
No native routing result is claimed before the full declared cohort.

## Frozen full-cohort outcome

All 11 original days and 33 fresh backend/controller runs completed with
identical model/hint inputs, dispatch sets, revealed worlds and declared
backend rotation, complete coverage and zero hard violations. Candidate cost
was **3,787,534**, versus fresh HGS **3,776,205** (+0.30001%) and fresh release
**3,779,294** (+0.21803%). Known seven lose 0.42478% to HGS and differ from
release by a retained five-unit loss; seen four lose 0.08946% to HGS and
0.58900% to release. This variant is negative; no confirmation or promotion.

The canonical phase attribution shows why this neighborhood has limited value
here: 198,172 batches priced 84,272,610 gaps but accepted just 17 improvements
in four of 56 calls, totaling **1,446** objective units. There were 18
cross-route customer moves; the largest actual accepted cycle was three.
No accepted longer cycle was realized by these routing cases. The five-cycle
test remains explicitly a matching-only oracle. Gains were 605 at day13/e1,
21 at day11/e3, 791 at day89/e1 and a reorder-only 29 at day83/e1.
These observed marginal gains do not establish that the 5% reserve earns its
end-to-end allocation. Exact causality of the control gap is not identifiable
from independently timed stochastic trajectories alone.

All four gaining calls also recorded a later deadline abort and retained their
verified gain. This is runtime evidence for retained prior improvements, while
the exact abort location is not instrumented and the deterministic mid-stage
after-gain abort unit scenario remains a limit. Actual CLI-reported totals
were 1003–1016ms (median 1004ms); external improve-plus-validation was
1.0549–1.1161s. Full candidate controller CPU was 5.18–6.32s. The nominal static
allocation remains 1s and is not a whole-CLI hard deadline.
