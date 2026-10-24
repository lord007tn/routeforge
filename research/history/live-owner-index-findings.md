# Live owner ranking: exact component, no useful scale result yet

Root execution, 2026-10-18. The standalone
[component](live-owner-index/README.md) passes9 native tests, strict Clippy and
formatting. Both predeclared saved-state extractions and both ranking runs pass
their complete30s/CPU4/one-worker/8GiB process contracts. All ten ordered query
identities and selected `(owner,rank)` sequences match the independent full scan.
No production solver or canonical publisher source changes.

The report (`../../results/competition-round5/live-owner-index/component-01/experiment-summary.json`)
records `equivalent_component_only_no_automatic_expansion`. This is a component
equivalence outcome, not a speed, full-replan, HGS or route-quality win. Original
and copied source/input/binary identities pass postflight and all four original
owned process groups are absent. The crate README's unexecuted handoff statement
describes its frozen pre-build source; these subsequent receipts supersede it.

| Saved state label | Original jobs | Residual jobs | Residual activities | Vehicles | Pending queries |
| --- | ---: | ---: | ---: | ---: | ---: |
|bus-5k wave01|2512|2507|5002|10000|5|
|bus-10k wave01|5012|5007|10005|10000|5|

The five queries in each state have eligible-owner counts `[2,2,4,2,2]`.
All five5k selections are empty after the existing coarse filters. Four10k
selections are empty; the remaining query returns just zero-based vehicle index20
at rank0. Only that query performs a tree search. Retaining all actual unassigned
jobs avoids cherry-picking, but these states do not exercise a broad eligible
fleet. A declared10000 vehicles is not evidence of10000 competing owners or
10000 active replanning requests.

| Component batch, one call per pending job |5k label|10k label|
| --- | ---: | ---: |
|Common Network/eligibility setup|2.020900ms|1.831884ms|
|Full scan, all5 queries|0.004711ms|0.008518ms|
|Cold index construction|2.679211ms|3.785261ms|
|Index construction plus all5 queries|2.683414ms|3.833368ms|

Index setup dominates these tiny filtered batches. One batch on two related
states cannot establish a stable timing ratio; it provides no reason to
integrate this index. Whole ranking process wall times0.267/0.319s include JSON
parsing, validation, serialization and supervision; they are not full replan
latencies and must not be substituted for the kernel times above.

## What remains mathematically and operationally separate

The index preserves the existing geometric shortlist expression, rounded ties,
physical-owner identity and forced-empty placement. Its stopping lower bound
uses nonnegative empty-vehicle charges. It still checks every supplied eligible
owner and is not guaranteed sublinear. Actual insertion admission must still
check pickup/drop obligations, onboard groups, windows, fuel, locked owners,
traffic and weather using the original scheduler.

Any next performance experiment needs a separately registered workload with
many genuinely eligible owners and successful pending insertions, changing
memberships and loaded vehicles. Original feasibility must be verified; owner
locks and policies cannot be removed from these archives to manufacture an
advantage. Repeated balanced cold/warm measurements and full-replan validation
would then be needed before a production change. None of those runs occurred
here. Generic cargo conflict graphs remain a mathematical research prototype,
not an implemented production policy.

The optimized component SHA256 is
`a7b7be93704a13c464555abf9b4978915d99c86ed8c070889f9ed86db9a6d118`.
Build provenance (`../../results/competition-round5/live-owner-index/component-01/provenance.json`)
binds24 actual Rust dependencies, core configuration, generated lockfile,
original archived request/result byte pins and optimized non-test artifact.
No clean rebuild identity is claimed. Two admission defects found in source
review were repaired before execution: truncated query output cannot pass, and
the dynamically imported supervisor is explicitly copied and watched.
