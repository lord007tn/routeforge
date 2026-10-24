# Non-adjacent transfer: valid execution, worse final routes

The seed82 six-outcome screen rejects this isolated candidate. It does not
advance to conditional seeds83/84 or replace the frozen Quiet15 foundation.
All six final solutions validate, and an independent saved-plan audit
reconstructs cost, scalar loads and exact job coverage from the original
rounded coordinates. No competitor-assisted starting solution is used here.

| Stops | New transfer | Quiet15 | FILO2 | Candidate above FILO2 |
| ---: | ---: | ---: | ---: | ---: |
| 5,000 | 134,491 | 134,459 | 133,951 | 540 / 0.403% |
| 10,000 | 243,604 | 242,787 | 241,904 | 1,700 / 0.703% |

Lower cost is better. Every arm has the same complete 30s wall and CPU caps,
CPU 4, one worker and 8 GiB limit, including input preparation, original-model
replay and canonical publication. Observed complete wall times are27.27–28.62s
and GNU user+system times26.58–27.89s. Both Rust variants reach their unchanged
one million iteration ceiling at both sizes. This screen therefore does not
measure an unlimited-until-deadline configuration. All plans use51/101 vehicles,
the scalar capacity lower bounds. It does not test thousands of busy vehicles.

The new operator actually enters541/631 times at5k/10k, examines59,868/77,141
triples and applies257/271 private transfers. It has no observed cancellation.
These counters cannot be read as final objective improvements: the parent
annealing transaction may roll back a transfer, and the changed trajectory
alters later proposals. Native tests establish correctness of the specified
gap enumeration; they do not establish that this neighborhood improves search.

The [source mathematics](README.md) derives the linear joint insertion:
different residual gaps have additive insertion costs; equal gaps require
explicitly checking both orders. Removing separated jobs is distinct from
moving one contiguous block. The source nomination is deliberately bounded
and heuristic, so this is not exhaustive two-for-one local optimality.

This result rules out lack of activation for this experiment. It does not
identify construction, perturbation, operator scheduling or nomination as the
cause of FILO2's advantage. Both variants reaching the iteration ceiling also
prevents attributing the cost difference solely to fewer top-level iterations.
No additional seeds or runtime controls are searched after this negative gate.

The source peer clears the mathematical and transaction boundaries. Root
qualification passes 17 native tests, strict release Clippy, formatting after
one retained failed formatting check, 177 Python verification tests and an
actual CLI/canonical-publication smoke test. The independent saved audit
checks 452 SHA-bound files and observes all seven original wrapper/measured
process groups absent. No tests are presented as a quality win.

Evidence:

- Six-outcome summary (`../../../results/competition-round5/tour-search/route-nonadjacent-ghent2-82/summary.json`)
- Independent cost/load/coverage and terminal audit (`../../../results/competition-round5/nonadjacent-audit-02/summary.json`)
- Optimized source/build identity (`../../../results/competition-round5/nonadjacent-build-01/provenance.json`)
- Actual CLI and publication preflight (`../../../results/competition-round5/tour-search/nonadjacent-component-preflight-01/summary.json`)
- Registered contract (`../../../engines/tour-search/verification/nonadjacent-protocol.md`)

The candidate binary is 5065103150a758127fbebe71f682c1bf2c57cfec1eecfc8cac65fada5b253982;
its copied core source is 38f9ac72bc85313d0fb1437db2059e4ea0128eb18ce7e5e073a94a1474b500c5.
The current engine core is unchanged. These inputs are pure static CVRP.
Passenger eligibility and onboard nonmixing are excluded by the fast-path
guard, so rich checks cannot explain the measured gap. Generic cargo conflict
graphs, moving-fleet locks, traffic, weather and rich5k/10k performance are
outside this experiment; see the [current source map](../filo2-audit-2026-10-18/current-cross-map.md)
and [compatibility algebra](../filo2-audit-2026-10-18/compatibility-algebra.md).

Audit01 used normal Python and remains valid for that invocation. Source
cleanup added an explicit refusal of optimized Python, which strips assertions;
the fresh audit02 repeats the same 452 checks and current group observation.
An actual `python -O` refusal is retained separately, before result creation.

One next source-grounded ablation is per-customer adaptive candidate breadth:
FILO2 retains individual incident-edge activation fractions, whereas frozen
Quiet uses a global12/48 width switch. This differs from the earlier failed
reactive activation-order experiment, which retained fixed widths. Changing
only that allocation rule while retaining move formulas, ruin, repair and
acceptance would test a narrower controller hypothesis. It is not implemented
or measured here. Adaptive ruin, route pooling and global/block assignment
already have experiment history and must not be proposed as absent features.
