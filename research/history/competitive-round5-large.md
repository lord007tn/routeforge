# Round5: cross-route assignment research

This is an experimental module, separate from release0.3.3. None of the trials
below currently establishes a consistent win over FILO2. The source is original
MIT work derived from our own `localized_cvrp.rs`; no GPL implementation was
copied or linked. Source/configuration pins and complete adverse outcomes remain
under `results/competition-round5/large-search`.

## Source observations and mathematical changes

The local FILO2 research checkout is pinned by `research/SOURCES_ROUND5.json`.
Inspection of `opt/RuinAndRecreate.hpp`, `main.cpp`, and
`localsearch/LocalSearch.hpp` shows customer-specific perturbation strength,
adaptive candidate breadth, localized route changes, and many block/exchange
operators. Its source is an external competitor. These observations motivated
new mechanisms rather than translation of its implementation.

Ordinary2-opt was almost exhausted in the preceding release. Its three-route
cycle replaced customers at their outgoing positions and ranked outgoing
customers by deletion savings. Round5 expands this assignment neighborhood:

* **Independent-position ejection cycles:** replace an outgoing customer`x` by
  incoming`y` at its independently best insertion gap, traversing at most5
  distinct routes. A bounded beam retains alternative outgoing customers/routes.
* **Open ejection chains:** remove the initial customer from its home route,
  replace customers along distinct intermediate routes, and insert the final
  outgoing customer in a previously unused capacity-feasible route. Unlike a
  closed cycle, route customer counts may change. Empty-route activation and
  singleton-route removal include exact fixed vehicle costs.
* **Long CROSS:** exchange contiguous fragments of up to24 customers, with
  independently chosen fragment reversal. Prefix fragment loads make each
  candidate's capacity test constant in fragment length.
* **Route-regret ordering and deeper local convergence:** explicit experimental
  settings rather than undeclared per-case selection. A source pin without a
  timed trial is not a measured improvement.
* **Adaptive working capacity penalties:** permit temporary overload in the
  working search, retaining a separately feasible physical best. Exact
  weighted relocate, singleton exchange, and block deltas account for every
  resource. Penalties adapt using the observed feasible-candidate fraction.
* **Complete route-pair SWAP\*:** test every customer pair in two neighboring
  routes, independently choosing both reinsertion positions. A cross-distance
  table and the top-three-gap exclusion rule reduce each subsequent exchange
  test to constant-time arithmetic. Deadline checks and a route-product cap
  bound a scan. A cached result is reused only when both route versions match;
  rollback restores the old versions while the version counter keeps advancing,
  so abandoned states cannot collide with later accepted states.
* **Feasible-best final search:** keep one continuous search clock, then restore
  the separately saved feasible physical best for a final pair-exchange phase.
  This avoids spending the final budget on a worse drifting accepted state.
  Candidate15 specializes feasible and penalized kernels at compile time to
  remove inactive overload branches from the selected feasible kernel.

For a route fragment`a,x,b`, deletion contributes

    -d(a,x)-d(x,b)+d(a,b).

Insertion of`y` in a remaining gap`u,v` contributes

    d(u,y)+d(y,v)-d(u,v).

Deleting one customer invalidates only its two adjacent original insertion
gaps. Thus the best surviving original gap is among the top3; compare it with
the newly merged gap. This yields an exact replacement cost in constant time
per outgoing customer after a route scan. Independent routes make a cycle's
total delta additive. The virtual path is fully evaluated before any mutation;
the transaction snapshots every changed route, preserving exact rollback.

For symmetric fragment exchange, internal arc costs cancel in the combined
two-route objective, including when either fragment is reversed. Boundary
costs plus any fixed vehicle change give the exact physical delta. This does
not apply to directed travel; this module retains the conservative geometric
homogeneous-CVRP profile guard and all-order temporal-feasibility certificate.

The penalized working objective is

    F = C + lambda * sum_{route r, resource d} max(0, (load[r,d]-Q[d])/Q[d]).

`C` remains the physical objective. Every lambda update immediately changes
how the current physical cost and overload labels are combined; historical
weighted scores are not reused after a weight change. New load labels are
necessary only if a physical candidate passes the exact lower bound

    delta F >= delta C - lambda*(old_excess[r]+old_excess[s]).

The independent feasible-best memory is updated only after checking all actual
resource loads against capacity, and its final publication is canonically
scheduled. Physical-only local operators are retained only when their changed
routes finish strictly feasible, or reduce load at their source and finish
feasible at the destination; their overload cannot increase. Therefore a
negative physical delta for those operators is also a negative weighted delta.

## Verification and resource contract

Dedicated test oracles cover every small independent-position replacement
against exhaustive removed-route insertion, randomized open/closed chain
transactions, long unequal/multidimensional fragment exchanges, and capacity
penalty moves starting in deliberately overloaded states. The latter compare
distance, fixed vehicle costs, normalized overload, coverage, owner/position
maps and rollback with an independently recomputed full objective. Release
profile refusals, zero-iteration/deadline floors and canonical publication
remain covered. The complete-pair oracle independently enumerates all customer
and reinsertion-position combinations in207 route-pair cases, with canonical
schedules providing the reference cost. Candidate15 passes15 focused tests and
Clippy with warnings denied. This is prototype correctness evidence, not a
production integration or an independent clean-rebuild proof.

All own trials below use actual CPU0,30 seconds total solver budget including
parsing/construction,40second full-process wall/CPU ceilings,8GiB address space,
one worker and original source models. Exact environment settings and input,
output, binary and Cargo dependency-source hashes are captured before timed
execution. Both the unchanged Python checker and frozen16d native validator
must accept complete coverage before a result is considered valid.

`run_cross.py` snapshots a prior immutable Cargo dependency closure captured by
`tools/pin_experiment.py`. A source capture alone does not establish an
independent clean rebuild. Future live edits cannot replace a pinned binary's
source/configuration identity.

## Complete exploratory ledger

All complete entries below have zero reported hard violations and full required
coverage. The shared frozen configuration uses width12, temperature3, ordinary
strings, four-route Split and the preceding feasible3-cycle unless named
otherwise. Each row lists one frozen configuration across both sizes, seed42.

| Trial | Ghent2 5k | Ghent2 10k | Assessment |
|---|---:|---:|---|
|01 closed chains depth4 every32 |134790|245650|Negative; too much greedy chain work|
|02 long CROSS16, chains off |134783|243747|Mixed against release, no consistent win|
|03 open/closed chains4 every128 plus CROSS16 |134869|245397|Negative|
|05 unchanged release24s then pure intensification6s |135295|246044|Negative overall; intensification itself gains161/787 over its own warm floor|
|05 unchanged release29s then pure intensification1s |134890|247488|Negative; retained|
|06 adaptive overload, singleton weighted moves |139041|249140|Negative; overload barriers crossed but throughput/quality insufficient|
|07 weighted blocks and physical lower bound |136361|250420|Negative|
|08 working-energy progress controls |136966|266163|Negative;10k retained103 vehicles|
|09 high feasibility target and elite restarts |135656|249366|Negative|
|10 capacity-flow repair and initial-fleet lock |135049|248354|Negative|
|11 complete pair every128 iterations |135086|244354|Negative against FILO2|
|11 complete pair every16 iterations |135045|246027|Negative; scanning too often costs search throughput|
|12 complete pair starting at70% |135054|247215|Negative|
|13 feasible-best pair-only final4% |134716|242925|Mixed:5k+0.061%,10k−0.172% versus fresh FILO2|
|14 final4% also enables CROSS16 and chains4 |134777|243327|Mixed:5k+0.106%,10k−0.0066% versus fresh FILO2|

Candidate04 was source/binary-pinned for regret ordering and pass controls but
was not separately timed. All15 frozen configurations, including the negative
penalty and phase variants, remain in `large-search/INDEX.json`; its30 cold
outputs all have full coverage and both validators accept them. No best seed is
selected, and no competitor solution was supplied to our optimizer.

Separate one-second diagnostics started from our own already optimized plans.
Pair-only continuation gained196/807 cost units on the release control plans;
adding long CROSS gained227/874. Continuing candidate11 gained267/1011. These
six outputs consume extra budget and are explicitly excluded from cold ranking.
An independent read-only two-opt scan found just3/4 units of disjoint remaining
gain in candidate11's5k/10k plans, supporting assignment search as the remaining
weakness. Those diagnostic observations do not establish a cold-start win.

Fresh same-CPU0 controls for seed42 are retained under
`benchmark-lab/large-controls42-cpu0-retry`: release134738/244228 and
FILO2 134634/243343. These are fresh matched resource observations, not the
older CPU4 controls. The first controls attempt stopped after a valid baseline
5k result because the shared source catalog was missing; no FILO2 process ran.
Its raw evidence remains preserved and excluded from ranking. The shared
harness now verifies prerequisites before starting a timed process.

The prior and current CPU/core observations differ noticeably. Do not substitute
a convenient historical competitor run, choose different binaries/configs per
seed, or treat prototype evidence as an integrated production release. The
predeclared three development seeds, other layouts and confirmation cohort
remain necessary before a claim of consistent superiority.

## Frozen candidate15 handoff

Candidate15 binary SHA256 is
`415cbacb46595f1074987f509b0b62433303cf777515673c1eb440a30e8c874e`.
Its manifest records27 local Cargo source dependencies, including the actual
example and kernel. The selected common configuration retains candidate13's
pair-only final4% policy: width12, temperature3, strings/Split/legacy cycles on,
chains and long CROSS off, pair interval1, pair-start fraction1, finish fraction
0.96. Penalized search and the separate phased warm-start wrapper are off.
All25 explicit environment values are recorded in the parent-owned
`quiet-block/large15-environment.json` and have been checked against this
selection. `large-search/HANDOFF.json` records the same configuration and pin.

This policy was selected from development42 evidence using its lower worst-case
gap across the two sizes; candidate15 itself has not been timed by this worker.
Do not assign candidate13's measured scores to the new binary. The parent will
run a quiet CPU4 block with this one frozen candidate, fresh release4409 and
fresh FILO2, rotating a predeclared backend order across all eight development
rows: Ghent2 sizes5k/10k with seeds42/43/44, Antwerp5k and Brussels10k with seed42.
Other workers pause builds and timings during that block. Confirmation seeds
45/46/47 and layout45 remain untouched. The results must be evaluated as a
cohort before any production selector change or superiority claim.
