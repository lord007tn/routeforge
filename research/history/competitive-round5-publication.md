# Publication memory independent of search guidance

The direct entry-capture ablation lost to fresh HGS and0.3.3 despite fixing a
demonstrated lost-candidate path. The original `best` has two responsibilities:
it is the eventual publication candidate and a future ruin/recreate parent.
Updating it sooner changes subsequent search. Capturing more feasible entries
therefore does not imply better final routing within the same wall budget.

This prototype copies the original0.3.3 dynamic module without the aligned,
best-of or exact reassignment experiments. A separate witness stores a new
lowest-cost feasible incoming child's job orders before education. It never
enters selection, ruin guidance, archive, late acceptance, penalty adaptation
or RNG. `educate` itself and original Config remain unchanged. Repair entry is
observed explicitly too; the legacy branch reaches it with an infeasible
clone, so its normal observation is a no-op.

For a fixed prefix of work and identical observations, write the original
transition as `X_(t+1)=T(X_t,R_t)` and publication observation as
`W_(t+1)=min(W_t,incoming_feasible_child_t)`. SinceW is not an argument toT,
the legacy states and RNG sequence remain identical. Added CPU work can still
change how much of that prefix fits in a wall budget; this is a structural
invariance claim, not a claim of identical timed trajectories.

At return, the canonical scheduler and full verifier independently replayW
and the legacy guide. Publication chooses the minimum actual feasible replay
objective together with the unchanged input floor. A cheaper invalid witness
does not suppress the guide. Fleet-indexed empty routes are retained during
replay; filtering occurs only when constructing the complete Solution.

The final source passes11 tests and strict Clippy. Six original tests retain
the independent2,880 directed service/window score cases,576 full-gap exchange
cases and fleet-bounded exact-cover checks. Five new tests cover:

- A two-job incoming local optimum costing3 is published with zero accepted
  moves while the legacy guide remains4; expired education entry is also safe.
- Capacity1 rejects the cheap infeasible incoming child.
- A feasible two-route entry costing5 survives later penalized descent to an
  infeasible one-route state while the legacy guide remains6.
- Missing/duplicate witnesses fall back independently to a valid guide or
  byte-identical original floor; both candidate orderings choose canonical min.
- Eight deterministic32-offspring driver prefixes compare all main/repair
  education entries/exits and offspring boundaries with observation on/off.
  Snapshots include cached labels, owners/positions/stamps, current child,
  RNG, guide, population, penalties, walk/history, initial archive and all
  search counters. Bootstrap is off and education reaches local optimum;
  time-limited cover is disabled in this test-only oracle. Production defaults
  and cover remain unchanged. Directed nonmetric/service/window/depot-return
  replay adversaries retain the verified floor.

Binary080f8a040ddfd4203bffc3b4575bd50859a6d63471a24470a28072fb4ea40d6f
and its Cargo-observed27-file source closure are frozen under
`results/competition-round5/publication-search/candidates`. Original published
`dynamic_memetic.rs` remains SHA8d5009e4628b40749ac61065aa3146dec45352bc0c4d498568c27f97633c6544.
No published CLI, original module or05 pin changed. Native original11 results
are recorded below; no new confirmation days were used.

The final scheduler historically has no hard deadline. Two independent
replays add work after the search reserve, so the native campaign must retain
full CLI resources and report overruns rather than treating nominal1s as
measured total execution time.

## Frozen original 11 development result

The quiet, counterbalanced campaign completed all 33 fresh controller runs.
Publication01 cost **3,776,582**, versus HGS **3,774,922** (+0.04397%) and
release **3,784,313** (−0.20429%). The known seven lose 0.53127% to HGS; the
previously seen four win 0.77787%. Only two of eleven days beat HGS, so the
near-tie aggregate is not a consistent win. The 327/day83 improvement is
influential. No confirmation or promotion follows.

All revealed worlds, canonical model/hint bytes, dispatch sets, binary hashes
and declared backend orders passed the audit. All 33 controller/world episodes
have complete coverage and zero hard violations. There were 380 incoming
record witnesses across all 56 nonempty calls and zero replay rejections.
The frozen counters do not record final guide-only cost. Total canonical gain
of 17,552,809 versus constructed floors includes the entire optimizer and
cannot be attributed solely to publication memory.

Candidate CLI-reported wall time was 999–1178ms, median 1000ms. External
improve-plus-validation receipts were 1.0389–1.2659s. Full candidate controller
wall was 6.5373–7.7392s and CPU 5.14–6.18s. Nominal static allocation remains
1s; it is not the measured whole-CLI duration. Detailed per-day costs,
resource ranges, source and rotation provenance appear in publication-search
`REPORT.md`, `SCORECARD.json` and `DECLARATION.json`.
