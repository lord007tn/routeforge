# Regional01 native decision: stop this branch

The unchanged native56953ca4 pair screen completed with exit0 in session89421.
All other worker builds/tests/native measurements were held. The final process
inventory was clear before releasing later correctness builds. All six plans
have full required coverage and pass unchanged independent hard-feasibility
checks, with51 vehicles at5k and101 at10k for the Rust plans.

|Stops|Candidate|Fresh release4409|Fresh FILO2|vs FILO2|
|---:|---:|---:|---:|---:|
|5000|134751|134884|133979|+0.5762%|
|10000|244075|243284|242527|+0.6383%|

Aggregate candidate gap is+0.616192% to FILO2 and+0.173997% to release.
The candidate wins one of two comparisons with release and neither with
FILO2. It fails the predeclared strict-both-controls-at-both-sizes advance
criterion. Do not advance this pin to the eight-row cohort or confirmation,
select another variant by size, or hide the10k release loss.

The source hypothesis was region-specific disturbance size. The successful
fixed-work diagnostic establishes that the feedback is active and bounded;
the native results show that this single policy does not deliver the intended
quality gain under the common30s budget. They do not isolate whether feedback
sign, sampling, local-search reach, annealing trajectory or timed work explains
the loss. More operator counters alone would not establish that causal claim.

`r5-regional01/PLAN.json`, `RECEIPT.json`, `COMPARISON.json` and `REPORT.md`
retain the exact two-row orders, fixed config, source/binary identities and
every process resource/model/checker result. Raw native outcomes and actual
measured CPU/wall/RSS remain in `../benchmark-lab/r5-regional01-5000` and
`../benchmark-lab/r5-regional01-10000`. No production/default change is made.
