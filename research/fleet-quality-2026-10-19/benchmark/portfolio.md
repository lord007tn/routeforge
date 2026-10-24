# Coverage construction portfolio

Marginal operating cost remains the first constructor. Cheap ownership can
concentrate appointments on a vehicle whose early availability is indispensable
to later work. When that constructor returns incomplete before its existing
deadline, a second constructor restarts from the **same operational state** and
ranks owners by absolute baseline completion time, choosing the first fully
scheduled feasible sequence. It retains the bounded shared-pickup candidates.
This deliberately explores a different temporal assignment; it is not a new
constraint model, an imported routing witness or a guarantee of feasibility.

Both attempts share the original append deadline, half of the remaining worker
allocation. The marginal attempt keeps that entire original allocation. If it
uses all of it, no alternate attempt runs. The existing full insertion,
transactional ejection and improvement reserves remain unchanged. No solver or
full-pipeline budget is increased. Coverage, required priority and unassigned
count precede configured cost when choosing the better constructed state, using
the unchanged `State::compare` ordering.

Actual onboard jobs and accepted prefixes are copied from the same initial
state. Each candidate passes the ordinary rich scheduler; the final independent
verifier still checks the original constraints. No failure becomes a proof of
infeasibility. Diagnostics report both missing-job counts and whether the
alternate state was retained. Full-coverage marginal construction skips the
alternate, preserving its quality benefit on broad road cases.

The deterministic regression `rich_coverage_portfolio.rs` uses three overlapping
food appointments and an urgent incompatible cargo trip. Cheap construction
packs the appointments on the only vehicle with early access to the urgent
pickup. Absolute completion ranks three warehouse-start vehicles ahead of that
vehicle, producing complete, replayed service at3600m with zero ALNS iterations.
This known synthetic outcome demonstrates a search trap and its bounded
recovery; it is not evidence of performance or quality on the large road cohort.
