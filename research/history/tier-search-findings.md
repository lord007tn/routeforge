# Fuller block coverage and cycle education: a mixed result

Root execution, 2026-10-18. All six fresh seed78 outcomes independently
validate, but the candidate loses to FILO2 at both sizes. It improves on
Quiet15 at10k and regresses at5k. The registered decision is
`stop_no_both_size_quality_win`; confirmation seeds79/80 are not started.

| Stops | Tier candidate | Quiet15 | FILO2 | Candidate minus Quiet15 | Candidate minus FILO2 |
| ---: | ---: | ---: | ---: | ---: | ---: |
|5000|134372|134235|133971|+137|+401|
|10000|243402|243539|242778|-137|+624|

The complete report (`../../results/competition-round5/tour-search/route-tier-ghent2-78/summary.json`)
retains the fixed forward/reverse arm order and all measured results. Each arm
has the same complete30s wall/CPU caps, pinned CPU4, one worker and8GiB. Native
search, JSON preparation, original-model replay and canonical publication are
charged. Both Rust arms keep the original one-million iteration ceiling and
exact25 Quiet controls. Equal ceilings do not mean identical consumed CPU.
All original process groups, including the detached wrapper, are observed
absent after terminal completion. Physical host isolation is not established.

The saved independent audit (`../../engines/tour-search/verification/tier-saved-audit-attempt01.json`)
passes6/6 outcomes,175 source entries,94 per-arm artifacts and482 SHA checks.
It binds optimized builds and replays complete original plans and native
orders, strict resource receipts and unchanged original/private input models.
These capacity-only Ghent2 models do not exercise passenger or live constraints.
One development seed on related inputs is not consistent superiority.

## What was changed and what actually ran

The [new kernel](tier-search/README.md) starts from frozen Quiet15, not the
failed eight-route/seam variants. Only the cross-route source is substituted.
It tries all extent-fitting short-block families `(2,0),(2,1),(2,2),(3,1),
(3,2),(3,3)`, rotating the first family by iteration, with strict feasible
first improvement. Scheduled compound moves receive ordinary education on
their newly changed endpoint frontier before best-state and annealing decisions.
This is bounded nomination and education, not global neighborhood completeness.

| Actual candidate work |5000|10000|
| --- | ---: | ---: |
|Iterations|1000000|1000000|
|Successful scheduled compounds|51|341|
|Added education calls|51|341|
|Added education root visits|8008|55213|
|Added education moves|3081|21144|
|Added education deadlines|0|0|

Every one of the six block families receives tens of millions of actual
extent-fitting attempts at both sizes. Under the unchanged Quiet profile,
chains and long-CROSS are disabled: all measured compound closures are cycles.
The source implements the three call sites, but this screen establishes actual
activation only for cycle closure. Education moves are private working-state
moves; later rollback can undo them. They are not thousands of separate final
objective improvements.

Thus this screen rejects a simple claim that fuller coverage plus post-cycle
education is sufficient. It does not isolate which change caused the5k loss
or10k gain. The bundle changes traversal, work, RNG use and subsequent basins.
Separating coverage and closure would require new registered ablations; none
were run here. The exact math of the existing symmetric block exchange and
the new3/3 tests is retained in the kernel README.

## Descriptive assignment evidence

A separate saved seed77 route-shape audit (`../../results/competition-round5/route-shape-seed77-01/summary.json`)
reconstructs all eight previous plan costs from original rounded coordinates
and checks complete customer coverage and scalar loads. Every arm uses51/101
routes, matching the demand/capacity lower bound, with common98.27%/99.02%
fleet capacity utilization. The median route is full at capacity170.

| Previous seed77 plan |5k depot/customer arc cost|10k depot/customer arc cost|
| --- | ---: | ---: |
|Quiet15|45372 /89318|109325 /134172|
|FILO2|54906 /79207|131453 /110664|

FILO2 trades more depot travel for substantially shorter customer-to-customer
travel in those saved plans. Excess vehicle count is not the difference on
these instances. This is descriptive final-plan geometry, not a causal search
diagnosis, an independently rerun solver comparison or a new constraint audit.
The new seed78 experiment was registered without using competitor routes as
an initializer or oracle.

## Checks and provenance

The optimized candidate SHA256 is
`743cd603743a2aa845ee7e7b15fb798f7adcdfe7283b12cedf412636587958b0`.
Build provenance (`../../results/competition-round5/tier-build-01/provenance.json`)
binds27 frozen source pins,24 actual Rust dependencies, exactly one substituted
source, research/producer extra-source copies, raw optimized non-test artifact,
compiler dependency target and pre/post identities. No clean rebuild claim.

All15 native tests, strict Clippy, Rust formatting and173 verification tests
pass. Five new native tests include an independently rebuilt3/3 orientation
oracle, real cycle1012-to634 followed by education to632, complete rollback,
failed-frontier order/RNG preservation and cooperative expiry. Ten new saved
auditor fixtures reject invalid source, work, family, budget or quality claims.

The first tiny CLI preflight was invoked without its required CPU4 affinity
and correctly refused before any native child. That failed root is retained.
Fresh preflight02 on CPU4 passes actual candidate CLI, independent replay and
canonical triangle publication. It makes no activation or scale claim. The
experiment remains isolated; production and the current canonical publisher
are unchanged.
