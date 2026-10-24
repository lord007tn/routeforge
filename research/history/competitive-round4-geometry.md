# Matrix-only landmark geometry: controlled negative experiment

Native HGS uses original coordinates for sweep construction and angular route
neighborhoods. The existing EURO-to-Rust adapter retains the exact directed
travel matrix, loads, services and windows but omits these coordinate hints.
This experiment derives a geometric search hint solely from that same observed
matrix. It does not read original coordinates, future requests or competitor
solutions, and does not change the frozen06 production algorithm.

## Derivation and correctness boundary

Let d be the supplied directed distance weight and define the symmetric hint
`s(a,b) = (d(a,b) + d(b,a)) / 2`. Choose P farthest from the depot and Q
farthest from P. Normalize all hint distances by `s(P,Q)` before squaring, so
large finite physical weights need not overflow the coordinate chart.

With normalized distances delta and P=(0,0), Q=(1,0), the cosine law gives

```text
x_i = (delta(P,i)^2 + 1 - delta(Q,i)^2) / 2
R   = argmax_i max(delta(P,i)^2 - x_i^2, 0)
y_R = sqrt(max(delta(P,R)^2 - x_R^2, 0))
y_i = (delta(P,i)^2 + delta(P,R)^2 - delta(R,i)^2 - 2*x_i*x_R)
      / (2*y_R)
```

For exact two-dimensional Euclidean distances, expanding
`delta(R,i)^2 = (x_i-x_R)^2 + (y_i-y_R)^2` proves recovery up to an isometry
and scale. Collinear inputs use y=0. Zero or numerically invalid charts are
refused. For real road matrices, symmetrization need not be Euclidean or even
metric, so these coordinates are only a potentially distorted construction
hint. They never replace actual costs, durations or capacity arithmetic.

Four angular sweeps use different rotations, direction and capacity fill
targets. Within each contiguous capacity group, jobs are inserted using their
actual directed travel, services and single windows; unplaceable jobs receive
actual-matrix insertion repair or feasible singleton routes. The candidate
must fit the physical fleet and pass canonical scheduling plus independent
verification, and must improve the existing feasible seed's objective floor.

All four constructions share a25ms target, including matrix preparation,
embedding, construction and validation. They then hand the chosen complete
feasible seed to **unchanged frozen06** with the original one-second global
deadline. This consumes existing search time rather than extending the budget.
The module only supports the narrow homogeneous static-delivery guard of06,
at most256 jobs and four capacity dimensions, with a common closed depot.
Operational state, richer constraints and multiple windows remain outside
this particular heuristic guard.

## Independent checks

The new isolated files are `src/dynamic_geometry.rs`,
`examples/dynamic_geometry.rs` and `tests/dynamic_geometry.rs` under
`engines/routeforge-v3/`. There is no production `lib.rs` or selector export.

Four Rust tests pass:

- The Euclidean oracle compares every pair of six reconstructed points with
  the original distances up to one common scale.
- A directed, nonmetric, tight-window case verifies actual canonical feasibility,
  complete coverage and the incumbent cost floor.
- Expired deadlines and rich/multiple-window profiles preserve the incumbent.
- A zero-travel chart is refused without fabricating geometric information.

Targeted Clippy with warnings denied also passes. The immutable executable is
`c3bf0d4602af4395904927f41926d9a3f6c0af9183cccb504548813fc90bf8c8`,
with full observed source, standalone example and tests retained under
`results/competition-round4/dynamic-geometry/candidates/`.

## Seven-day diagnostic result

The entire cohort was predeclared before execution. HGS, frozen06 and the new
geometry composition each run on **one CPU20**, with the unchanged due-neighbor
0.35 policy, three-second controller epochs and one-second static allocation.
CPU20 differs from the published CPU16 comparison, so this is an isolated
diagnostic screen and cannot replace those production comparison rows.

| Context/day | HGS onCPU20 | Frozen06 onCPU20 | Geometry +06 onCPU20 |
|---|---:|---:|---:|
|458/17|430252|432322|433362|
|258/13|283502|284204|285960|
|258/31|283420|284754|282824|
|327/23|394349|396991|396779|
|327/43|376809|379271|379467|
|313/11|322436|324438|323522|
|313/53|276925|277941|278603|
|**Total**|**2367693**|**2379921**|**2380517**|

All native world replays and exact canonical problem/hint/policy/dispatch-set/
budget audits pass, with complete coverage and zero hard violations. The
geometry candidate wins three days and loses four; it is596 cost units, or
0.025%, worse than frozen06 overall. This is not a robust improvement, and the
experiment **is not promoted**. The tiny difference should not be interpreted
as a precise ranking beyond this one diagnostic cohort.

Geometric construction is cheap and provides much cheaper initial seeds than
the singleton hints, but it does not consistently lead to better final search
basins. A three-landmark road chart can be distorted, and a better initial
cost need not improve a short memetic run. More sophisticated spectral or
multi-landmark embeddings and route-sector neighborhood selection would need
their own controlled experiment; their benefit has not been established here.

`results/competition-round4/dynamic-geometry/REPORT.md`, `SUMMARY.json` and
`AUDIT/` retain the complete negative result, including constructive timing,
per-day outcomes, matched input hashes and all three native backends.
