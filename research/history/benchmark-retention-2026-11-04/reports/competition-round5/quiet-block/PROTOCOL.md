# Quiet blocked development comparison

Declared before this block's solver outcomes. Earlier single-seed prototypes
and control variability remain retained; this block does not replace adverse
observations. It evaluates one frozen common large-CVRP candidate across the
eight development rows in the main round5 protocol. No new confirmation seed
is consumed. Candidate selection is based on earlier development screens.

Each row freshly runs candidate, release0.3.3 and FILO2 on actualCPU4,
one native thread, original model/geometry/coverage and rounding,30s nominal
search,40s outer wall and CPU ceilings and8GiB. The shared benchmark/checker
sources remain unchanged. All cases must be complete and independently valid
before objective ranking. Every adverse or failed outcome stays in the table.

Our other agents finish current work, then refrain from compilation or timed
experiments throughout this block. Read-only small analyses are permitted.
This avoids our own concurrent benchmark/build load; it is not a claim of
physical host isolation or identical consumed CPU. The outer driver usesCPU21;
the unchanged shared benchmark harness/monitor and native children useCPU4.
Independent checks run after each native timer, on that same shared-harness
CPU. No unrelated user process is stopped or reconfigured. Per-row guest load snapshots and
our coordination acknowledgments are retained.

Rows, fixed before execution:

1. Ghent5k,seed42: candidate,release,FILO2.
2. Ghent10k,seed42: FILO2,candidate,release.
3. Ghent5k,seed43: release,FILO2,candidate.
4. Ghent10k,seed43: candidate,release,FILO2.
5. Ghent5k,seed44: FILO2,candidate,release.
6. Ghent10k,seed44: release,FILO2,candidate.
7. Antwerp5k,seed42: candidate,release,FILO2.
8. Brussels10k,seed42: FILO2,candidate,release.

This rotation reduces a fixed first/last-backend ordering bias. It is a
predeclared blocked order, not randomized trial evidence. One executable and
identical algorithm environment apply to every case. No best-per-seed settings
or binary selection is allowed. Complete same-CPU comparison must pass the
strict full-eight-row reporter. Any later candidate change needs a distinct
block and preserved earlier results. The fresh45/46/47/layout45 confirmation
cohort is reserved until a candidate survives development.

The first launch was rejected before any timed solver: pinning the shared
harness toCPU21 made its preflight correctly rejectCPU4 as unavailable in its
inherited affinity set. Its failed plan, driver, protocol and log are retained.
The retry explicitly starts the unchanged shared harness onCPU4, alongside
its native children. It preserves the same selected algorithm and resources.
