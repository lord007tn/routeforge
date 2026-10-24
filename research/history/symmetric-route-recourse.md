# Symmetric route recourse before dispatch assignment

Source and mathematical note, 2026-10-18. This describes the opt-in
`polished` experiment. The completed seed 21 results (`../../engines/dispatch-search/verification/POLISHED_RESULTS.md`)
and execution update below are separate from its mathematical guarantees.
The registered six-outcome protocol (`../../engines/dispatch-search/verification/polished-protocol.md`)
defines the development screen; the earlier
paired confirmation receipts (`../../engines/dispatch-search/verification/PAIRED_RESULTS.md#registered-confirmation-all-eight-outcomes-retained`)
remain separate and unchanged.

## The discrepancy this experiment tests

The original paired planner minimizes a route-state objective, rather than
an independently solved routing value for each dispatch assignment. Its
three-order anchors (`../../engines/dispatch-search/native/src/marginal.rs`) create
initial covers. Its assignment descent (`../../engines/dispatch-search/native/src/marginal/paired.rs`)
then makes only toggles and opposite-assignment exchanges. An exchange can
indirectly repair routes, but there is no independent fixed-assignment route
descent before scoring those decisions.

On the candidate's own observed request sets, the saved insertion cover and
the actual HGS execution differ materially:

| Candidate / epoch | Selected requests | Model cover cost | Actual HGS cost | Reduction / model cost | Model / HGS route count |
| --- | ---: | ---: | ---: | ---: | ---: |
| 19 / 458 / 1 (`../../results/competition-round5/dispatch-search/paired-confirmation-v1-19-458/seed-19/joint/lookahead/tmp/epoch-01/receipt.json`) | 172 | 173944 | 130202 | 25.1472% | 15 / 13 |
| 19 / 458 / 2 (`../../results/competition-round5/dispatch-search/paired-confirmation-v1-19-458/seed-19/joint/lookahead/tmp/epoch-02/receipt.json`) | 103 | 109465 | 84874 | 22.4647% | 9 / 10 |
| 20 / 258 / 2 (`../../results/competition-round5/dispatch-search/paired-confirmation-v1-20-258/seed-20/joint/lookahead/tmp/epoch-02/receipt.json`) | 185 | 136360 | 96587 | 29.1676% | 17 / 13 |
| 20 / 258 / 3 (`../../results/competition-round5/dispatch-search/paired-confirmation-v1-20-258/seed-20/joint/lookahead/tmp/epoch-03/receipt.json`) | 82 | 66147 | 54042 | 18.3001% | 11 / 8 |

The denominator is the model cost. For example, 173944 to 130202 is a
25.1472% reduction from the model cover, not a statement that the model is
25.1472% above HGS. These are actual refinements of the exact same selected
requests on each candidate observation. They do not compare costs across
diverged control states or imply that route count alone explains the gap.
The second row uses more routes after HGS and still has lower driving cost.

There is a narrower common-state comparison before either history diverges.
Both arms dispatch nothing in their first epoch; original-world replay proves
the same arrivals. At the first nonempty epoch the control's dispatched IDs
exactly equal the candidate's initial due-neighbor set. The following current
cost differences therefore concern the same observed state:

| Candidate / first nonempty epoch | Predicted current cost change | Executed current cost change | Mean forecast cost change | Model net change | Executed-current + same forecast change |
| --- | ---: | ---: | ---: | ---: | ---: |
| 19 / 458 / 1 | −16280 | 130202 − 134363 = −4161 | +5249.25 | −11030.75 | +1088.25 |
| 20 / 258 / 2 | −9638 | 96587 − 98973 = −2386 | +2077.75 | −7560.25 | −308.25 |
| 20 / 458 / 1, a winning day | −39518 | 118404 − 123098 = −4694 | +7553.50 | −31964.50 | +2859.50 |

The last column is a retrospective diagnostic hybrid, not an observed future
cost, causal loss attribution or counterfactual full-day total. Actual HGS
execution also has different warm starts and remaining search allocations
under the same total epoch budget. The winning-day row prevents a current-only
correction from being treated as a justified solution: that correction alone
would reject a decision from a winning day. Future cover quality and the
one-step approximation still matter.

An additional same-observation signal does not require a control comparison.
On 20 / 258 epoch 4 (`../../results/competition-round5/dispatch-search/paired-confirmation-v1-20-258/seed-20/joint/lookahead/tmp/epoch-04/receipt.json`),
all 85 initial and final requests are dispatched, yet current model cost falls
78975 to 77828 while all four future costs remain unchanged. At
epoch 5 (`../../results/competition-round5/dispatch-search/paired-confirmation-v1-20-258/seed-20/joint/lookahead/tmp/epoch-05/receipt.json`),
the same 46 requests remain dispatched while current cost falls 52260 to 48756,
again with unchanged future costs. Those gains are route repair, not better
final dispatch membership. They demonstrate that objective improvement can
contain substantial route-state slack.

These facts motivate relaxing recourse in every world. They do not establish
that this mismatch caused the two complete-day confirmation losses.

## Fixed-assignment routing mathematics

Let M be mandatory current requests, O optional current requests and D the
selected current set with M contained in D. Sample s supplies synthetic new
requests A_s. The complete state covers D now and A_s union (O without D) in
each of four futures. Its scaled objective is

```text
F(R,D) = 4*C(R_0) + sum_{s=1}^4 C(R_s).
```

The new native module (`../../engines/dispatch-search/native/src/marginal/paired/polish.rs`)
keeps D fixed while improving each R_w. It applies at most two deterministic
sweeps. Each world first checks one best feasible directed 2-opt per existing
route, then one best feasible cross-route relocation per customer in ascending
local-ID order. Relocation uses the existing bound of 16 nominated destination
route owners, every gap in those owners and a legal fresh singleton. Equal
rules do not mean equal world sizes or equal observed execution times.

For reversing the segment v_l through v_r, let a be its predecessor and b its
successor, with depot 0 at route boundaries. The exact directed cost change is

```text
Delta_2opt = c(a,v_r) + c(v_l,b) - c(a,v_l) - c(v_r,b)
          + sum_{i=l}^{r-1} [c(v_{i+1},v_i) - c(v_i,v_{i+1})].
```

The reversed internal arcs cannot be dropped on asymmetric roads. A prefix
sum of their signed differences supplies the internal term in constant time
per segment. Every promising reversal is fully rescheduled and replayed;
lower driving cost does not itself prove time-window feasibility. Reversing
within a route preserves its total delivery load but can change arrival times,
waiting and depot return.

For moving customer u from between p,q to the gap a,b of a different route,

```text
Delta_relocate = c(p,q) - c(p,u) - c(u,q)
               + c(a,u) + c(u,b) - c(a,b).
```

Both terms are signed. The source is replayed after removal: a nonmetric
shortcut c(p,q) can make an otherwise feasible route late. Such a proposal is
rejected without changing the incumbent. Removing a singleton erases the empty
customer row. Moving to a fresh singleton is legal only in this profile's
unlimited fresh-depot fleet and is accepted only on a strict total cost decrease.

Destination feasibility uses the existing
earliest-prefix/latest-suffix caches (`../../engines/dispatch-search/native/src/lib.rs`).
If D_a is earliest departure from a and L_b the latest service start preserving
the suffix, inserting u requires

```text
A_u = max(D_a + c(a,u), open_u)
A_u <= close_u
A_u + service_u + c(u,b) <= L_b
load_destination + demand_u <= capacity.
```

For a depot successor, L_b is the depot closing time. Ordinary waiting,
service and depot return enter these exact static-clock bounds. Both affected
rows are rebuilt after acceptance, so subsequent probes do not reuse stale
caches. Coverage and original directed costs are independently replayed again.

## Complete-pass incumbent and gain accounting

One sweep stages all five world covers independently from the previous
complete incumbent. It commits only after all five finish, retain their exact
request identities and have nonincreasing individual costs. If time expires
in any world, the entire staged sweep is discarded. A completed first sweep
can remain the incumbent when the second sweep is interrupted; a partly
improved current world cannot be combined with untouched future critics.

After polishing, the original paired toggle/swap descent runs with unchanged
ordering, partner bound and strict transaction rule. There is no additional
per-proposal recourse search in this experiment. The two distinct model gains are

```text
routing_gain    = F_original_due_floor - F_polished_due_floor
assignment_gain = F_polished_due_floor - F_final_paired_state.
```

Both are nonnegative model quantities. Neither is realized driving savings.
Assignment transactions can still indirectly repair routes; their label does
not certify that every part of their gain comes from final set membership.

Native stdout wraps the unchanged paired decision schema and a separate polish
report. The core's initial covers are the polished due-set floor. The report
retains the five original covers, before/after cost vectors, committed-pass
counts, attempted probes, committed route accepts and discarded accepts.
Python admission (`../../engines/dispatch-search/polished.py`) replays those original
five covers plus the core's ten initial/final covers through the existing
strict paired replay (`../../engines/dispatch-search/paired.py`). Mandatory requests,
scenario identities and the shared deferred set remain invariant. Repeated
physical locations retain distinct request IDs.

All preparation, four public samples, native work, persistence, replay and
hashing share the observed 300 ms planning cap. The existing 8 ms native and
40 ms Python reserves remain inside it. Polishing consumes time that could
otherwise serve assignment search; no speed or net benefit is assumed.
Before a complete floor, or after late Python admission, an explicit checked
due-neighbor fallback is used. Malformed complete output is a hard failure.
Actual execution remains one unchanged HGS call to the existing observed
start + 2.65 s collection deadline, with strict 3 s action flush enforcement.

## Fixtures, falsification and remaining limits

The native module contains source fixtures for directed 2-opt internal arcs
and window rejection; negative directed insertion with exact capacity; an
infeasible nonmetric deletion; an expired complete five-world floor; identical
fixed-cover rules in all five worlds; and production mandatory/synthetic ID
coverage. Python fixtures (`../../engines/dispatch-search/test_polished.py`) exercise
all fifteen cover replays, route-only versus assignment counters, malformed
cost/completion receipts, the tiny actual CLI path, explicit fallback,
terminal bypass and partial-output retention. Their recorded execution is
summarized in the update below.

The registered seed 21 screen retains all six outcomes: polished, unchanged
paired and due-neighbor HGS on both catalogues. The
runner (`../../engines/dispatch-search/polished_screen.py`) requires validity,
identities, original-world replay and both strict wins versus due-neighbor,
with actual native assignment changes. Old paired remains a separate diagnostic
for the new phase. A cheaper model with a lost realized comparison fails the
quality gate. A passing development gate only permits later manual review;
it does not automatically run seed 22/23 confirmation or establish superiority.

The horizon mismatch remains explicit. On 19 / 458 epoch 1, all 28 deferred
known requests are modeled in the next epoch, but five actually remain open
after it; at epoch 2, four of fourteen remain open again. On 20 / 258 epoch 2,
six of fifteen wait beyond the next epoch. Similar behavior also appears on
winning days. Sampling the correct public distribution does not make forced
next-epoch service an exact multistage value function. This experiment holds
that approximation fixed so it changes only route recourse quality.

Two bounded sweeps do not certify a routing or assignment local optimum. Sparse
destination owners can omit useful relocations; 2-opt and single-customer
relocation can miss coordinated exchanges. Directed 2-opt scans can be
quadratic in a long route, and feasible candidate replay adds work. Deadlines
and complete-incumbent retention bound publication behavior, not future latency
under arbitrary OS delays. The existing input model is dense and supports at
most 1500 jobs per world; no near-linear large-scale runtime is claimed.

Finally, this is static-road directed CVRPTW dispatch with unlimited fresh depot
vehicles. It does not test moving physical vehicles, locked prefixes, onboard
pickups/drops, dynamic traffic or weather, passenger/cargo policies, fuel,
5k–10k stops or 10k vehicles. Those require richer state and independent
schedule verification beyond the scalar delivery profile used here.

## Execution update after the registered screen

Root QA records 29 passing Rust tests, 100 passing Python tests, Clippy and
release compilation. The first Python run's route-orientation assertion failure
is retained; its test-only repair checks exact coverage, cost 22 and objective
176 rather than one direction of a symmetric tour. Full evidence links are in
`../../engines/dispatch-search/verification/POLISHED_RESULTS.md`.

All six seed 21 outcomes, 36 strict submissions, original-world replays and
source/input/binary postflights pass. Polished totals 697842 driving seconds
versus due-neighbor 700596, satisfying the registered review-only gate. Old
paired totals 693207 and beats polished on both days. All ten native polished
epochs complete both five-world sweeps, so the adverse diagnostic comparison
cannot be dismissed as an unused phase or partial-floor fallback.

Manual engineering review declines promotion and seed 22/23 confirmation for
this variant. The raw `review_only_no_automatic_confirmation` gate remains
unchanged. Better sampled route covers did not establish better realized
dispatch than old paired on these cases; the earlier mixed seed 19/20 paired
confirmation still does not support a consistency claim.
