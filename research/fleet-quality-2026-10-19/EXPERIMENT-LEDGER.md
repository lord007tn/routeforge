# Experiment limitations and retained failures

Snapshot: 20 October 2026, after the completed 10b fourteen-request comparison
and rejected variant 11 trial. The selected source and results remain 10b.
Historical failures remain retained. The registered contract remains one Linux
CPU4, one worker, a configured 20,000ms optimization allocation and a 30,000ms
limit on measured inclusive pipeline wall time, with exact matched request bytes and fresh
native replay. The configured allocation is not a hard backend completion deadline.
Original and updated full-world witnesses, actual residual proofs, and timed
cold/warm outputs are separate evidence; see [SCENARIO-COVERAGE.md](SCENARIO-COVERAGE.md).

## Final 10b comparison and remaining coverage failures

The [final report](RESULTS-2026-10-20.md),
summary log (`../../results/fleet-quality-2026-10-19/checks/summarize-final10b.log`),
render receipt (`../../results/fleet-quality-2026-10-19/checks/render-final10b.log`)
and published aggregate (`../../results/fleet-quality-2026-10-19/published/metrics-final10b.json`)
record fourteen matched requests and all 28 source-bound arms. All eight
original-road pairs have complete coverage and qualify for distance comparison:
cold distance is 69.8417–75.4019% lower and warm distance 4.0246–8.9065% lower.
Their cold/warm distance ratios move from 2.183–2.684 to 0.682–0.725. These are
within-engine comparisons on the frozen requests, not cross-solver rankings.

| Final 10b mixed case | Baseline assigned / required | Candidate assigned / required | Distance qualification |
|---|---:|---:|---|
| 200 cold and warm | 94 / 94 in both | 94 / 94 in both | Qualified; equal 953,700m in each arm. |
| 5k cold | 956 / 2,428 | 1,755 / 2,428 | Unqualified: both partial; gain null. |
| 5k warm | 2,424 / 2,428 | 2,428 / 2,428 | Unqualified: baseline partial; gain null. |
| 10k cold | 1,380 / 4,853 | 3,568 / 4,853 | Unqualified: both partial; gain null. |
| 10k warm | 4,849 / 4,853 | 4,853 / 4,853 | Unqualified: baseline partial; gain null. |

Both larger cold residual inputs have successful separate feasibility witnesses
(proof06b and proof09 below), so the remaining omissions are search failures on
known model-feasible inputs. The final 5k cold count improves on 06b's 1,696 but
remains below 05b's 1,860. The final 10k cold count exceeds both 06b's 2,074 and
05b's 3,008. The earlier 07/08/09 regressions remain below. Baseline counts also
vary between historical timed runs; these observations are not controlled
ablations or a repeat-run variability study. The combined 10b source is now
measured, but no individual mechanism's causal contribution is established.

The final current-source Rust check (`../../results/fleet-quality-2026-10-19/checks/core-10b.log`)
passes 516 test executions across the library and 56 current integration targets.
The scope manifest (`../../results/fleet-quality-2026-10-19/checks/test-scope-10b.json`)
lists those targets and 18 excluded historical source adapters. The unrestricted
core-10 attempt (`../../results/fleet-quality-2026-10-19/checks/core-10.log`)
failed compilation: archived `baseline-release-4409` source initializes the newer
`Problem` without `cargo_policy`, `driver_policy` and `transfers`. The same failure
was reproduced on the baseline (`../../results/fleet-quality-2026-10-19/checks/baseline-historical-compile10.log`),
with equal archived model-source hashes checked by root. This is a retained
historical-adapter compatibility failure; the unrestricted suite is not green.
Separately, 3 harness Rust tests (`../../results/fleet-quality-2026-10-19/checks/harness-10b.log`),
9 scenario Python tests (`../../results/fleet-quality-2026-10-19/checks/scenarios-10b.log`),
15 proof/evidence Python tests (`../../results/fleet-quality-2026-10-19/checks/python-harness-10b.log`),
core Clippy (`../../results/fleet-quality-2026-10-19/checks/clippy-core-10b.log`)
and harness Clippy (`../../results/fleet-quality-2026-10-19/checks/clippy-harness-10b.log`)
pass. Those checks do not substitute for timed coverage or establish full-suite
success.

## Separate final negative probes

The completed 10b negative-probe log (`../../results/fleet-quality-2026-10-19/checks/negative-probes10b-supervisor.log`)
retains two requests outside the fourteen positive comparisons. For the
unservable-deadline request, both engines exit and freshly replay with code 0,
serving 94/95 jobs; the impossible immediate-pickup job remains unassigned as
expected. For the malformed missing-odometer request, both engines exit with
code 1 and the observed-odometer validation error, producing no metrics.
Replay and physical-validation metrics are therefore unknown for that rejected
request, not zero. These probes test partial-result and rejection behavior;
they do not add distance wins or positive-workload coverage losses.

## Historical pilot coverage under the fixed budget

The counts below are saved pilot observations. They do not transfer to later
source snapshots or establish general scalability. Rows with partial coverage
have no qualifying distance gain.

| Saved pilot | Exact case | Baseline assigned / required | Candidate assigned / required | Interpretation |
|---|---|---:|---:|---|
| 04c summary (`../../results/fleet-quality-2026-10-19/checks/summarize-04c.log`) | Original road 5k, revision 2 cold | 2,525 / 2,525 | 1,819 / 2,525 | Coverage regression under the unchanged budget; candidate full wall about 21.47s. Its shorter partial-route distance is not a win. |
| Same 04c summary | Mixed 200 cold | 94 / 94 | 94 / 94 | Both complete; saved distance is equal. This does not establish larger-case coverage. |
| Same 04c summary | Mixed 5k cold | 957 / 2,428 | 1,785 / 2,428 | Both partial; gain remains null. |
| Same 04c summary | Mixed 10k cold | 1,380 / 4,853 | 3,009 / 4,853 | Both partial; gain remains null. |
| 05b pilot (`../../results/fleet-quality-2026-10-19/checks/coverage-pilot05b-supervisor.log`), raw metrics (`../../results/fleet-quality-2026-10-19/runs/coverage-pilot05b`) | Original road 5k, revision 2 cold | 2,525 / 2,525 | 2,525 / 2,525 | This pilot restored complete coverage; both execution and fresh replay exit codes are zero. It does not erase the 04c regression. |
| Same 05b pilot | Mixed 200 cold | 94 / 94 | 94 / 94 | Both complete with equal saved distance. |
| Same 05b pilot | Mixed 5k cold | 951 / 2,428 | 1,860 / 2,428 | Both partial; no distance quality comparison. |
| Same 05b pilot | Mixed 10k cold | 1,380 / 4,853 | 3,008 / 4,853 | Both partial; no distance quality comparison. |
| 05b road 10k pilot (`../../results/fleet-quality-2026-10-19/checks/road10k-pilot05b-supervisor.log`) | Original road 10k, revision 2 cold | Complete | Complete | Both execution and fresh replay exit codes are zero; this is one historical request, not the complete revision/warm/cold matrix. |

The budget regression concerns coverage attained within a fixed search
allocation, not an observed 30s full-pipeline overrun. Planning general pair gaps
for every owner was a source-level cost concern; the guarded depot neighborhood
and later owner nomination limit that work. The pilots are not a controlled
ablation isolating each change. General mixed construction remains bounded and
can miss feasible assignments, as described in [ROOT-CAUSE.md](ROOT-CAUSE.md) and
[MATHEMATICS.md](MATHEMATICS.md).

## Residual feasibility is a separate check

- The 200 residual witness (`../../results/fleet-quality-2026-10-19/checks/residual-proof-200-attempt01.log`)
  was saved and replayed for all 200 remaining activity stops. It is constructed
  post-run evidence, not a cold optimizer result.
- The 05b beam-128 attempt (`../../results/fleet-quality-2026-10-19/checks/residual-proof05b.stderr.log`)
  failed at `vehicle-17`, `mixed-000257:drop`, with `ride_time: no retained schedule`.
- The 06b beam-128 attempt (`../../results/fleet-quality-2026-10-19/checks/residual-proof06b.stderr.log`)
  retains that failure. Its receipt (`../../results/fleet-quality-2026-10-19/checks/residual-proof06b.receipt.json`)
  records exit code 1, no outer timeout and an absent owned process group; its
  manifest (`../../datasets/fleet-quality-2026-10-19/residual-5000-proof06b/manifest.json`)
  records witness-only beam 128 and that the cold optimizer did not consume it.
- A later solved residual proof06b (`../../results/fleet-quality-2026-10-19/checks/residual-solved-proof06b.stdout.log`)
  **proves actual 5k residual feasibility**, superseding the earlier unknown
  status. The root checked exact equality of the 06b cold and warm residual
  problems, combined the untouched cold problem with the independent complete
  warm result's stops, and used the pinned 06b native witness command to schedule
  and independently replay all 5,000 residual activity stops for all 2,428 jobs.
  Its receipt (`../../results/fleet-quality-2026-10-19/checks/residual-solved-proof06b.receipt.json`)
  records exit code 0, no outer timeout and no remaining owned process group; the
  manifest (`../../datasets/fleet-quality-2026-10-19/residual-5000-solved-proof06b/manifest.json`)
  pins both source results and states that the cold optimizer did not consume it.
- The later solved residual proof09 (`../../results/fleet-quality-2026-10-19/checks/residual-solved-proof09.stdout.log`)
  **proves actual 10k residual feasibility**, superseding its earlier unknown
  status. It uses a separately solved identical residual order under the untouched
  cold problem, with all 10,000 remaining activity stops scheduled and replayed
  by the pinned native 09 runner. Its
  manifest (`../../datasets/fleet-quality-2026-10-19/residual-10000-solved-proof09/manifest.json`)
  records exact residual equality and no cold consumption; its
  receipt (`../../results/fleet-quality-2026-10-19/checks/residual-solved-proof09.receipt.json`)
  records exit code 0, no outer timeout and no remaining owned process group.

The observed 180s boundary changes departure alignment with driver breaks relative
to the time-zero full-world witness. These old-order bounded scheduling failures
do not prove the order or whole residual input infeasible. No failed proof is
repaired by dropping jobs, relaxing operational facts or feeding a reference order
to a cold optimizer. Feature-use counts remain attributable to their exact saved
visits; original witness inventories cannot be copied onto partial cold outputs.
Successful independent 5k and 10k witnesses do not retroactively complete any
partial timed cold output. Earlier warm omissions of `mixed-000257` remain saved
search failures, superseded for feasibility by the later complete 09 warm result
and its exact cold-residual proof. Incomplete cold coverage is a search failure
on known model-feasible inputs, not evidence that those inputs are infeasible.

## Test fixture failures, distinct from benchmark regressions

These saved failures concern test inputs or expectations; they are not measured
fleet coverage or evidence that invalid inputs should be admitted.

| Saved check | Failure retained | Scope of the correction |
|---|---|---|
| core-04b (`../../results/fleet-quality-2026-10-19/checks/core-04b.log`) | The delivery-window fixture locked job `far` without declaring it required. | Validation correctly rejected the fixture; required/locked consistency must be repaired in the test input. |
| core-05 (`../../results/fleet-quality-2026-10-19/checks/core-05.log`) | The accepted-prefix fixture locked `job-0` without declaring it required. | Another invalid test input, separate from the 04c fixed-budget coverage regression. |
| core-06 (`../../results/fleet-quality-2026-10-19/checks/core-06.log`) | A positive-diagonal fixture called `unwrap()` after validation returned `matrix diagonals must be zero`. | Positive or missing matrix diagonals are invalid. The 06b negative test asserts rejection; solver behavior is not broadened to accept them. |

The earlier core-04 owner-expectation failure (`../../results/fleet-quality-2026-10-19/checks/core-04.log`)
and transaction diagnostic-code mismatch (`../../results/fleet-quality-2026-10-19/checks/core-attempt04.log`)
also remain saved. Neither is silently relabeled as a successful run.

## Completed 06b comparison

The root's completed source checks are recorded separately in
core tests (`../../results/fleet-quality-2026-10-19/checks/core-06b.log`),
core Clippy (`../../results/fleet-quality-2026-10-19/checks/clippy-core-06b.log`),
harness tests (`../../results/fleet-quality-2026-10-19/checks/harness-06b.log`),
harness Clippy (`../../results/fleet-quality-2026-10-19/checks/clippy-harness-06b.log`),
scenario Python checks (`../../results/fleet-quality-2026-10-19/checks/scenarios-06b.log`)
and evidence/harness Python checks (`../../results/fleet-quality-2026-10-19/checks/python-harness-06b.log`).
Those passes do not establish timed workload coverage.

The completed 06b comparison covers fourteen frozen requests: eight original-road
requests across 5k/10k, revisions 2/3 and warm/cold, plus six mixed requests across
200/5k/10k and warm/cold. The
supervisor log (`../../results/fleet-quality-2026-10-19/checks/matched06b-all14-supervisor.log`)
is retained with the qualified summary (`../../results/fleet-quality-2026-10-19/checks/summarize-matched06b.log`)
and full aggregate (`../../results/fleet-quality-2026-10-19/metrics-matched06b-all14.json`).
These results belong to the 06b source/binary and frozen requests; they do not
measure the later 07/08 changes.

| 06b case | Baseline assigned / required | Candidate assigned / required | Matched distance comparison |
|---|---:|---:|---|
| Original road cold, four cases | Complete in all four | Complete in all four | Qualified; 70.43–75.40% less distance on these exact cases. |
| Original road warm, four cases | Complete in all four | Complete in all four | Qualified; 4.02–8.91% less distance on these exact cases. |
| Mixed 200 cold and warm | 94 / 94 in both | 94 / 94 in both | Qualified; equal saved distance. |
| Mixed 5k cold | 914 / 2,428 | 1,696 / 2,428 | Unqualified: both partial. |
| Mixed 5k warm | 2,424 / 2,428 | 2,428 / 2,428 | Unqualified: baseline partial despite complete candidate coverage. |
| Mixed 10k cold | 1,372 / 4,853 | 2,074 / 4,853 | Unqualified: both partial. |
| Mixed 10k warm | 4,849 / 4,853 | 4,852 / 4,853 | Unqualified: both partial. |

Mixed-cold candidate coverage regressed from the retained 05b pilots: 5k fell
from 1,860 to 1,696 assigned jobs, and 10k from 3,008 to 2,074. These are historical
runs on the frozen requests, not a controlled ablation proving one source change
caused each loss. The regression remains explicit even though the original-road
cohort improved against its matched baseline. Partial mixed distances cannot be
used to claim quality gains.

## Retained 07 mixed-pilot regressions

The completed 07 pilot log (`../../results/fleet-quality-2026-10-19/checks/mixed-pilot07-supervisor.log`)
and saved metrics (`../../results/fleet-quality-2026-10-19/runs/mixed-pilot07`) retain
three matched cases. All execution and fresh replay exit codes are zero, but all
comparisons are unqualified for distance because coverage is partial.

| 07 case | Baseline assigned / required | Candidate assigned / required | Candidate history on the frozen request |
|---|---:|---:|---|
| Mixed 5k cold | 946 / 2,428 | 1,273 / 2,428 | Below 06b's 1,696 and 05b's 1,860. |
| Mixed 10k cold | 1,380 / 4,853 | 1,517 / 4,853 | Below 06b's 2,074 and 05b's 3,008. |
| Mixed 10k warm | 4,849 / 4,853 | 4,852 / 4,853 | Still partial; the same candidate count as 06b. |

The allocation proposal did not establish an actual coverage improvement in
these pilots. These regressions remain explicit rather than being replaced by
the later 08 proposal. They are not a controlled causal ablation or proof that
the workload is infeasible.

## Retained 08/09 mixed pilots

The 08 summary (`../../results/fleet-quality-2026-10-19/checks/summarize-mixed-pilot08.log`)
and 09 summary (`../../results/fleet-quality-2026-10-19/checks/summarize-mixed-pilot09.log`)
retain these further observations on the frozen requests:

| Pilot and case | Baseline assigned / required | Candidate assigned / required | Interpretation |
|---|---:|---:|---|
| 08 mixed 5k cold | 923 / 2,428 | 1,284 / 2,428 | Partial; below 06b's 1,696 and 05b's 1,860. |
| 08 mixed 10k cold | 1,380 / 4,853 | 1,459 / 4,853 | Partial; below 06b's 2,074 and 05b's 3,008. |
| 08 mixed 10k warm | 4,849 / 4,853 | 4,852 / 4,853 | Still partial. |
| 09 mixed 5k cold | 950 / 2,428 | 1,284 / 2,428 | Still partial; the successful residual proof does not complete this timed output. |
| 09 mixed 10k warm | 4,849 / 4,853 | 4,853 / 4,853 | Candidate complete in 21.815s with fresh replay exit code 0; baseline partial. |

Every pair above is unqualified for distance comparison because at least one arm
is partial. The complete 09 warm result and separate exact cold-residual proof
establish a feasible assignment, while the retained cold results still fail to
find full coverage. Neither the regressions nor the earlier proof failures are
removed from the record.

## Rejected variant 11 temporal-sweep trial

The [trial manifest](experiments/variant11/manifest.json),
[retained patch](experiments/variant11/solver.patch) and
[trial test target](experiments/variant11/rich_temporal_sweep.rs) preserve a
candidate that was **not selected for release**. The
summary (`../../results/fleet-quality-2026-10-19/checks/summarize-mixed-pilot11.log`)
and published metrics (`../../results/fleet-quality-2026-10-19/published/metrics-pilot11.json`)
retain all four matched pilot cases:

| Variant 11 case | Baseline assigned / required | Trial assigned / required | Selected 10b candidate count |
|---|---:|---:|---:|
| Mixed 5k cold | 959 / 2,428 | 1,784 / 2,428 | 1,755 / 2,428 |
| Mixed 5k warm | 2,424 / 2,428 | 2,428 / 2,428 | 2,428 / 2,428 |
| Mixed 10k cold | 1,373 / 4,853 | 3,599 / 4,853 | 3,568 / 4,853 |
| Mixed 10k warm | 4,849 / 4,853 | 4,853 / 4,853 | 4,853 / 4,853 |

Every trial pair remains unqualified for distance comparison because its baseline
is partial; both cold candidates are also partial. The cold changes of 29 and 31
jobs over the selected 10b observations do not close the coverage gap, and 5k
still remains below 05b's 1,860. These small changes from one timed run per case
are not compelling evidence for replacing the fully measured 10b candidate.
They are neither a controlled ablation nor a repeat-run variability result.

The trial caches detailed pair indexes and tries up to four temporally ranked
owners, accepting the first candidate admitted by the full scheduler. It can
defer a large remaining generic backlog within the existing deadline. Pretrial
guard review corrected mixed broad/generic eligibility: the sweep requires all
eligible owners to be outside the broad-depot branch, preserving the existing
fallback when eligibility contains a broad-depot owner. This is an engineering
search experiment, not a completeness or novelty claim.

The trial passed 518 Rust test executions across the library and 57 current
integration targets, with its added temporal-sweep target. The
trial scope (`../../results/fleet-quality-2026-10-19/checks/test-scope-11.json`),
Rust log (`../../results/fleet-quality-2026-10-19/checks/core-11.log`),
3 harness Rust tests (`../../results/fleet-quality-2026-10-19/checks/harness-11.log`),
9 scenario Python tests (`../../results/fleet-quality-2026-10-19/checks/scenarios-11.log`),
15 proof/evidence Python tests (`../../results/fleet-quality-2026-10-19/checks/python-harness-11.log`)
and extra-target Clippy (`../../results/fleet-quality-2026-10-19/checks/clippy-temporal-11.log`)
are retained alongside the passing
core (`../../results/fleet-quality-2026-10-19/checks/clippy-core-11.log`) and
harness (`../../results/fleet-quality-2026-10-19/checks/clippy-harness-11.log`) Clippy logs.
These are trial checks, not additions to the selected 10b validation totals.

Root restored the compiled 10b source and test-target set, then verified its
captured source map and recorded test scope. The selected candidate source-map
digest remains `6d89bf3ab2375b534f96ea63cdf054498a9f6eec9a927d465fd5b93cacff1c10`.
The selected validation scope remains 516 executions, 56 current integration
targets and 18 historical adapter exclusions. Trial artifacts and failures remain
retained separately; no solver change from variant 11 is promoted.

## Allocation source measured together in final 10b

The 07 source reserves half the append allocation for temporal construction only
when at least 10% of jobs have an activity for which each place's summed window
length is below half the shortest eligible shift span. The minimum span must
be positive and finite. Broad-window fleets retain the full marginal append
allocation. Incomplete rich general repair receives at most two thirds of the
then-remaining construction time, leaving one third for ejection under the same
deadline. Focused repair keeps its active neighborhood and frozen custody work;
required future jobs outside it are deferred unchanged and remain unassigned.

The 08 source adds `CoverageOutcome` to distinguish clean partial completion from
timeout. A timed-out marginal pass continues its current partial state under
earliest-finish ordering; a clean partial pass preserves the independent restart
from the same operational initial state used by the small temporal-trap fixture.
No allocation grants a fresh backend budget or changes request bytes, constraints
or required-job accounting. Detailed formulas and limits are in
[MATHEMATICS.md](MATHEMATICS.md#search-and-deadline-contract).

The 08 source also extends the existing one-label expiry reservation to active
FIFO cargo batches:
the minimum `loaded_at + max_time` across positively loaded batches participates
with active ride expiries, preserving best-score and fuel priorities within the
same beam size. Pickup-floor suggestions are computed once per activity place
and reused across labels; per-label operational admission remains unchanged.
These source mechanisms are not causal ablation results.

The 09 source adds a bounded two-whole-job ejection attempt after single-blocker
passes fail. At depth two it uses at most six nonfrozen blockers and fifteen
pairs per candidate vehicle. The target and both displaced jobs must be
successfully restored before committing; failed or expired transactions roll
back, and custody/prefix-frozen work is excluded. It stays within the existing
ejection and construction deadlines. This is an engineering neighborhood and
transaction policy, with no novelty or exact-search claim.

The final 10b source selects coarse versus detailed generic pair search using
unresolved work: earlier failures plus the current and untried jobs. Detailed
mode applies only at or below the configured
`max(candidate_vehicles,1) * max(regret_batch,1)` threshold. Above it, two gap
choices per activity give at most four pair plans and generic failure rescue
tries at most four extra untried owners. Below it, per-window gap diversity and
the full untried generic-owner fallback remain available under the same deadline.
The guarded broad-depot neighborhood and its detailed failure rescue are unchanged.
The completed comparison above measures this policy together with the retained
07/08/09 changes. It establishes the final coverage outcomes, including the 5k
cold regression against 05b, without isolating this policy's effect. No global
optimality, solver superiority, production readiness or 10k-unique-road-node claim
follows from this ledger.
