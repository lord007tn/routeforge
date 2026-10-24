# Exact simultaneous assignment cycles inside a guarded CVRP neighborhood

This original experiment was declared while candidate15's quiet development
block ran. The equal-demand implementation now passes15 focused tests and
strict Clippy; its first matched two-size development screen is complete. It
addresses a remaining limitation of pair exchanges and bounded3/4-route
chains without claiming an exact solution of the full routing problem.

Select m nonempty routes, capped at128, and one outgoing job x_r per route.
Every selected job must have exactly the same complete resource-demand vector
q. Retain the original localized kernel's homogeneous Euclidean CVRP guard
and its conservative proof that every permutation satisfies temporal bounds.
No rich policy, live prefix, fuel or unrepresented constraint is discarded.

Let B_r = R_r without x_r, preserving its residual sequence. For incoming job
x_i and recipient r define the exact independent insertion cost

    c[i,r] = min over gaps (a,b) of B_r
             d(a,x_i) + d(x_i,b) - d(a,b).

The common depot supplies route endpoints. An empty residual has its one
depot-to-depot gap. The gap is saved alongside c. Distances retain original
rounding and configured distance weight.

Now solve a minimum-cost perfect matching between the m outgoing jobs and m
recipient routes:

    minimize sum_i c[i,pi(i)] over permutations pi.

Each route loses one job of vector q and receives one of the same vector.
Its load vector and number of jobs are unchanged. Every selected route was
nonempty and remains nonempty, so actual fixed vehicle costs are constant,
including when a residual sequence is empty. Removal costs and all unchanged
arcs are also constants. Thus minimum matching plus independently best gaps
is an exact optimizer over this restricted simultaneous neighborhood.

Identity assignment can return every outgoing job to its original gap.
Consequently its best-gap value is no greater than the original plan; the
optimal matching cannot be worse in exact arithmetic. The permutation can
contain disjoint cycles of arbitrary length up to m, rather than only pairs
or3-cycles. This does not imply global routing optimality, nor that this one
chosen outgoing selection is sufficient for any particular benchmark.

A primal-dual shortest-augmenting-path Hungarian implementation can solve the
finite m-by-m cost matrix. Its row/column potentials enforce reduced costs;
the resulting permutation must cover every row/column exactly once. The
implementation is original and uses exhaustive permutation oracles.
Deadline interruption leaves the caller unchanged.

Compute each donor's distance to each selected residual customer once per row,
plus depot distance. Precompute residual gap-edge costs once per group. Then
gap scans reuse those values. The target bound is O(m*n_selected + m^3) work
and O(n_selected + m^2) auxiliary storage, without a global n-by-n matrix.
The complete new route orders and actual objective must be independently
recomputed before committing. All final plans still use canonical scheduling
and verification; floating-point prediction alone never publishes an incumbent.

Initial policy proposal: preserve the original ILS trajectory for most of the
same30s budget, restore its verified feasible best at a fixed final phase,
then try several outgoing selections and equal-demand classes while time
remains. No new input constraint fixes the fleet; unchanged fleet usage is a
property of this particular neighborhood. The exact phase/configuration must
be frozen across both sizes/layouts before measuring.

Implemented oracles include bounded negative/tied matching matrices versus
all permutations up to7 rows; a5-cycle instance missed by every shorter cycle;
toy insertion tables versus independently enumerated recipient/gap
assignments; complete coverage, fixed costs and multi-resource loads;
identity/tie/coincident-location cases; and deadline/rollback/profile refusals.
The5-cycle cost-matrix adversary is a matching-unit test and must not be
misrepresented as a realizable Euclidean-routing benchmark without construction.

This experiment cannot directly exchange different demand vectors, move two
outgoing jobs from one route, alter residual order, activate vehicles or optimize
the rich live model. These limits are part of the research claim. A future
positive oracle or isolated benchmark will still need complete matched-cohort
and fresh confirmation evidence before any superiority claim.

The mathematical mechanisms have established antecedents: Kuhn's1955
[Hungarian method](https://onlinelibrary.wiley.com/doi/10.1002/nav.3800020109)
solves assignment, and Thompson/Psaraftis1993
[cyclic transfers](https://pubsonline.informs.org/doi/10.1287/opre.41.5.935)
apply cyclic exchanges to multivehicle routing and scheduling. The originality
here concerns this implementation, guarded restricted-neighborhood derivation
and evaluation; it is not a claim to have invented matching or cyclic transfer.
The first source was checked through primary bibliographic metadata; the
second source's abstract was read. No full-paper algorithm or source code
was copied.

The first equal-demand screen loses both Ghent sizes to fresh FILO2:134675
versus134077 at5k and244548 versus243080 at10k. Its own final phase saves56
and29 units; these diagnostic savings are inside the same budget, and are
not a claim that final-phase time beat continued original search. All six
candidate/control outputs pass independent full-coverage hard-feasibility
checks. See the complete two-case
report (`../../results/competition-round5/assignment-cycles/assignment02-equal42/REPORT.md`).

The finite-f64 implementation uses conservative magnitude and intermediate
guards. Exactness is a real-arithmetic statement for the stated neighborhood,
not a promise for every arbitrary finite-f64 matrix. Actual canonical route
and complete objectives must strictly improve before publication.

## Predeclared mixed-demand extension

Equal outgoing demand is sufficient for feasibility but unnecessary. For a
strict depot-loaded delivery model, each job has finite nonnegative demand q
and its sole activity changes every resource by exactly -q. For residual
sequence B_r define S[r,d] as its freshly summed demand for resource d.
Donor i may enter recipient r precisely when

    S[r,d] + q[x_i,d] <= Q[r,d] for every resource d.

Loads decrease along a route, so this feasibility decision is independent of
insertion gap. Each recipient receives exactly one donor and each donor is
used once. Thus these allowed edges remove the remaining inter-route capacity
coupling: minimum-cost perfect matching on this graph optimizes the same
best-gap neighborhood with unequal demands. Identity is feasible in exact
arithmetic, coverage and used fleet are unchanged, but per-route loads can
redistribute. The homogeneous temporal/geometric guards still apply.

The new implementation must use an explicit allowed-edge mask rather than an
arbitrary huge penalty. During augmenting paths, slacks reached through earlier
rows must remain candidates even when the current row's edge is forbidden.
Returned assignments need independent bijection and allowed-edge validation.
Residual loads are recomputed rather than accumulated by repeated subtraction;
committed loads and routes are recomputed and canonically replayed. Deadline,
nonfinite numeric or matching failure leaves the verified floor unchanged.

This extension is a separate candidate and will be screened with the same
95%-search/final-matching phase and limit128 before any additional tuning.
It does not inherit positive benchmark evidence from the equal-demand method,
whose two-case screen lost to FILO2. Candidate source and controls remain
separate. Exhaustive masked-matching and multi-resource routing oracles are
required before compilation/timing approval from the parent coordinator.
