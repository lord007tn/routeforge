# Directed structural clones: road comparison

2026-10-17. Root session73835 finished and was reaped with exit0. All 12 cold
solves are eligible, complete and independently validated, with no unassigned
jobs or reported hard violations. All 23411 watched files, aliases, implicit
configuration and protected/generated inventories are unchanged. All four row
leaders and private groups are reaped/empty. First failure is null and final
check errors are empty. Decision: **NoAdvance**; no default changes.

| Physical row | Candidate | Release4409 | PyVRP0.14.0 |
| --- | ---: | ---: | ---: |
|400 stops, block1|3384930|3387050|3390800|
|600 stops, block1|1141710|1140650|1136550|
|600 stops, block2|1141930|1140650|1136550|
|400 stops, block2|3384930|3387050|3390800|
|Total|9053500|9055400|9054700|

The candidate wins two of four observations against each control. Aggregate
distance is 1900 units lower than release (-0.020982%) and 1200 lower than
PyVRP (-0.013253%). Both 400-stop runs improve, while both 600-stop runs lose.
This is a narrow aggregate gain, not consistent superiority: it fails the
frozen requirement for four strict wins and a lower aggregate against both
controls. Every scheduled row was completed. No expansion or confirmation ran.

The aggregate sums distance, so the more costly 400-stop case carries more
weight. As a descriptive check, the equal-weight mean of the four reported
paired percentage gaps is +0.145284% against PyVRP and +0.019991% against
release. That is worse on average under this alternative weighting. It is
not a new selection rule; the original NoAdvance decision is unchanged.

The change retains numerically tied individuals unless their complete directed
route structures are exact clones. Source/tests establish that policy; this
comparison does not measure false-clone frequency or establish the mechanism
causing the observed costs. No competitor solution enters our optimizer.

All arms use the original full matrices and source geometry, seed42, CPU8,
one thread, 30 seconds nominal search, 40 seconds external wall/CPU ceilings
and 8GiB address space. Both Rust arms retain diagnostics, dense-cap1800 and
max iterations1000000. Two blocks reverse case and arm order. Actual whole
process GNU CPU ranges are 29.78-29.84s for the candidate, 29.78-29.84s for
release and 30.20-30.72s for PyVRP. Observed outer wall ranges are
30.168-30.376s, 30.123-30.230s and 31.354-32.940s respectively. These include
different setup/search work; equal configured budgets do not establish equal
optimizer-only CPU or a causal speed ratio. Physical host isolation is unknown.

The cases are two already-seen Loggi road-derived CVRP inputs, with 400/600
stops and 23/19 available and used vehicles. Durations are synthesized at
12m/s with redundant clocks. Exact integer distance projection and independent
original-model replay are retained. This does not test live traffic/weather,
moving or onboard replanning, 5k-10k road matrices, unseen keys, additional
seeds, thousands of vehicles or production performance.

| Actual record under road-structural-clone-screen01 | SHA256 |
| --- | --- |
|COMPARISON.json|11c11696985c4f7988cec885b2b33fcf60a4b99ce191f4475d5824b7b54de8c8|
|RECEIPT.json|83b0d9ceff961e207aa0bb502270fb1fbdd97a52e8eb2bedb0cac362bcd30504|
|PLAN.json|d2be41a8bf19756af42063cb84bc4e39a5c0308086b624e527c24526cfa920c5|

Candidate CLI478eff5e866fc6da97b24e3bf7189caba6b361627658074c7a63d006bf80fcda
is the separately bound 24-source ordinary build. Its complete 164-file pin,
whole162 inverse, actual library/source closure, all raw inputs, solutions,
resources, checks and process records remain available. The earlier 19+5
finite pass left 18 other library tests unselected; this benchmark does not
upgrade them to tested. Scoped cleanup and independent review found no further
change. The candidate is retained for research, with its negative cases intact.
