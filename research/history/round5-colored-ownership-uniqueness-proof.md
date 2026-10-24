# Selected-job uniqueness already follows from ownership and position

2026-10-17. Source and mathematical observation only; no source edit, test,
execution, profile attribution or measured improvement is claimed here.
References are to the actual176-file f5 colored-policy source package.

In `src/large_colored_transaction.rs`, each selected route index is distinct
before its jobs are examined. The inner loop checks that a job index is in
range, its owner equals the selected route index, and its stored position
equals the enumerated position in that route. It additionally inserts every
job into a temporary `BTreeSet` to check uniqueness.

Let an examined physical position be `(r,i)`, and let `f(r,i)` be its job.
Let `g(j) = (owner[j], pos[j])`. Passing those two existing metadata checks
establishes `g(f(r,i)) = (r,i)`. A function with a left inverse is injective:
if two positions contain the same job, applying `g` forces those positions to
be identical. Positions in one route have distinct enumeration indices;
positions in different selected routes have distinct route indices. Thus no
second occurrence can pass the existing owner/position checks. This argument
also covers malformed private states; it does not assume a correct constructor.

The range test must remain before indexing owner/position. Their vector-size
checks and the distinct-selected-route check must remain. Geometry, demand,
capacity, raw/native arcs, costs, canonical schedules and installation checks
are separate obligations and are not consequences of this argument.

The proposed optimization is only to remove the temporary set declaration,
the `!seen.insert(job)` term and the explicit `drop(seen)`. For a duplicate,
the remaining owner/position condition must return the same
`Inconsistent("native_ownership")` at the same examined occurrence. There is
one existing owner expiry callback before that condition and no callback in
the removed set operation; its count/order can remain unchanged. Set state is
private and discarded on every return. Allocation failure and real-clock
trajectory equality are not promised by this proof.

All original assertions must remain. Focused malformed-state checks should
cover a duplicate within a route, a duplicate across distinct selected routes,
an out-of-range job, a wrong owner and a wrong position, comparing actual
refusal, owner-callback prefix and physical Search/RNG/Stats snapshot. Include
valid selections to retain their exact result and native logical work. A
later source delta needs review and actual correctness testing before an
ordinary measurement; the number or cost of current set operations is not
measured by this note.
