# Coupled dispatch assignment descent

The opt-in `paired` policy makes a shared dispatch assignment reversible. It
starts from the checked due-neighbor decision, forms complete routes for the
current set and four public-sampled futures, then accepts only strictly
improving complete toggle/exchange transactions. Actual routing still uses
the unchanged HGS executable. The first
seed 18 development screen (`../../engines/dispatch-search/verification/PAIRED_RESULTS.md`)
wins both declared cases by 4663 driving seconds in total (0.658435%), with all
four outcomes valid. The separately registered seed 19/20 confirmation now
has eight valid outcomes but only two wins in four matched comparisons, so
its four-strict-win requirement fails. General superiority remains unestablished.

This note describes the executed source in the
frozen child module (`../../results/competition-round5/dispatch-search/paired-development-v1-18-258/source/native/src/marginal/paired.rs`),
Python boundary (`../../results/competition-round5/dispatch-search/paired-development-v1-18-258/source/paired.py`)
and pre-run protocol (`../../results/competition-round5/dispatch-search/paired-development-v1-18-258/source/paired-protocol.md`).
The sources and measured results should be read separately: exact cost and
coverage guards establish a legal model transaction, not its value in the
unrevealed real world.

## Mathematical state

Let M be mandatory currently observed requests and O be optional observed
requests. Let D include M and the optionals selected for current dispatch.
Each independent public-catalogue sample s supplies new requests A_s. A joint
state is

```text
R0 covers exactly D
Rs covers exactly A_s union (O without D), for each s in {1,2,3,4}
F(R) = 4*C(R0) + sum_s C(Rs).
```

Every future covers the same deferred observed set. Its synthetic identities
remain scenario-local; no synthetic request can be dispatched now. Current
mandatory requests cannot be toggled or exchanged. Repeated physical locations
retain distinct request identities.

Initial D is the existing due-neighbor rule on the candidate's own public
observation. Its individually verified singleton routes provide an execution
fallback before forecasting. For the joint native floor, current D and each
future complement are separately partitioned using the same three deterministic
insertion orders, choosing the cheapest complete partition in each world.
Neither a partial later world nor a singleton-only incomplete batch can become
the incumbent. The native planner retains a complete joint state before search.

## Exact directed route edits

Inserting request j between a and b changes driving cost by

```text
Delta_insert = d(a,j) + d(j,b) - d(a,b).
```

This is signed; a directed nonmetric insertion can reduce cost. Exact load and
time checks use the existing earliest-prefix departures and latest-suffix
starts, including waiting, service and depot return. Every edited route then
receives full directed replay.

Deleting a request is independently replayed before any insertion. Replacing
two arcs with their shortcut can violate time windows in a nonmetric matrix;
that proposal is rejected without damaging the incumbent. Removing the last
customer erases the route, rather than publishing an empty customer route.
For each insertion the search checks every gap of at most 16 route owners
nominated through nearest customers in either directed sense, plus a legal
fresh singleton. The insertion is exact within that disclosed candidate set;
the whole routing subproblem is not solved optimally.

An assignment toggle moves one optional j between now and all four futures.
An opposite-assignment exchange uses j currently dispatched and k currently
deferred:

```text
current: remove j, insert k
each future: remove k, insert j
Delta_F = 4*Delta_current + sum_s Delta_future_s.
```

Removing before inserting can free binding route capacity. All five world
edits are staged against the same unchanged incumbent. Commit occurs only if
all edited routes are feasible and Delta_F is strictly negative. A failure or
deadline while evaluating any world leaves every world unmodified. Transaction
cost, final coverage and complete route cost are independently checked again.
Mandatory assignment is invariant.

Search makes at most two passes. A pass first evaluates optional toggles in
request-ID order, then opposite-class exchanges with at most 16 partners per
currently dispatched optional, ranked by the smaller directed connecting arc.
After each commit, subsequent offers use the changed route caches and loads;
there is no stale initial-regret decision. A paired commit ends that request's
partner scan. Completed passes and trials are reported. The bounded candidate
set and pass limit do not certify an unrestricted assignment local optimum.

## Why an exchange is more than a sequence of accepted toggles

Consider unit demands, capacity 2 and a depot at 0 on a line. Current mandatory
M is at +10; optionals A and B are at -10 and +11. Each hypothetical future has
new request N at -11. Suppose the initial assignment dispatches M,A and defers B.
Use wide feasible windows and the correct next-clock shift for known optionals.
All four future worlds are identical in this private test.

| Implemented fixed-other-memberships proposal | Current rows / cost | Each future rows / cost | Current +mean future | F |
| --- | --- | --- | ---: | ---: |
| Initial | [M,A] /40 | [N,B] /44 | 84 | 336 |
| Toggle A to future | [M] /20 | [N,B],[A] /64 | 84 | 336 |
| Toggle B to current | [M,A],[B] /62 | [N] /22 | 84 | 336 |
| Exchange A,B | [M,B] /22 | [N,A] /22 | 44 | 176 |

The implemented toggles cannot strictly improve that incumbent; the exchange
does. This is a barrier for these fixed-membership remove/insert proposals,
not for globally rerouting after one assignment change. After the A toggle,
a full reroute could use current [M] and future [N,A],[B], costing 20+22+22=64.
The example does not claim the old greedy planner or HGS cannot solve it, and
it does not prove the measured full-day benefit comes from this mechanism.
The native regression checks both implemented toggles and the paired result;
Python admission checks the initial/final full covers and request mapping.

## Information, deadlines and publication

Only current public observations and independently sampled public-catalogue
data enter the request. Location, time-window, demand and service are drawn
independently under the announced arrival distribution. Four worlds use the
existing solver-seed/epoch RNG, independent of the environment's world seed.
Known optional clocks move exactly 3600 s forward; native validation checks their
IDs, unchanged demands/services and original directed observed arcs. The
planner receives no hidden arrival realization, world seed, recorded action
or optimized historical route. Post-run arrival hashes are audit outputs.

All planning shares the observed 300 ms cap: checked fallback preparation,
sampling, encoding, one stdio native call, persistence, independent admission
and executable hashing. Large matrices are encoded before assigning the child
work budget. Native search reserves 8 ms for finalization, and Python reserves
40 ms for the response path inside the same cap. These reserves are allocation
rules, not a proof against arbitrary OS or I/O delays.

Before a complete joint floor exists, exhaustion produces an explicit checked
due-neighbor fallback. After it exists, cooperative search exhaustion returns
the last complete native incumbent, which may be the unchanged floor. A partial
transaction is never emitted. Both the initial and final five-cover partitions
are retained and independently replayed in Python. Late complete planning is
discarded for the explicit floor; malformed complete output is a hard error.

The selected real current set receives one unchanged HGS execution under the
existing observed start + 2.65 s collection deadline. The initial feasible current
partition remains an execution floor. Native and submission reserves remain
150 ms and 200 ms; the complete action must flush inside strict 3 s. No forecast HGS
critic or extra uncharged optimizer is used. Terminal/all-mandatory epochs
bypass sampling and route all observed requests.

The receipt distinguishes `native_paired`, `explicit_due_neighbor_fallback`
and `terminal`. Native completion alone is not evidence that the new assignment
search changed anything. The exercised condition requires accepted transactions
and a final dispatch set different from the initial due-neighbor assignment.
Trials, accepts, pass counts, initial/final F, selected sets and actual HGS cost
are distinct measurements.

## What the evidence does and does not establish

Seed 18 has ten complete native planning epochs, nine changed dispatch sets,
no fallbacks and two valid full-day wins versus fresh controls with identical
revealed streams. The full result receipt (`../../engines/dispatch-search/verification/PAIRED_RESULTS.md`)
records per-epoch model changes, observed timing and full-process resources.
The earlier seed 17 marginal losses (`../../engines/dispatch-search/verification/MARGINAL_RESULTS.md`)
remain valid; changed seeds and policies prevent a causal cross-screen claim.
The HGS dependency is identical in all four frozen case archives across those
two screens. The actual route search is still HGS.

F never increasing is a property of the sampled insertion model. It neither
bounds full-day realized driving cost nor proves a multistage optimum. The
model forces all deferred known and sampled new requests into the next epoch,
even though actual later decisions may defer again. Limited samples, route
estimation error, sparse memberships and short search remain material limits.
The separate seed 19/20 confirmation receipts (`../../engines/dispatch-search/verification/PAIRED_RESULTS.md#registered-confirmation-all-eight-outcomes-retained`)
retain both losses as well as both wins. The unchanged frozen policy totals
1382991 versus 1386058 driving seconds, lower by 3067 (0.221275%), but loses
at 458/19 and 258/20. Both cohorts record
`stop_no_both_case_algorithm_quality_win`; the registered full-suite requirement
of four strict wins fails. All four candidate episodes exercise a changed
native assignment. The complete source closure, HGS and Rust executable are
identical across the four confirmation cases and match their pinned development
algorithm, so the losses cannot be omitted as unused-policy or identity failures.
This evidence preserves the development win while rejecting a consistency claim.

This is unlimited fresh-depot directed CVRPTW dispatch with at most 1500 jobs
per native world. It does not establish a moving physical fleet, onboard or
locked-prefix repair, fuel, passenger policies, traffic/weather response or
5k–10k dynamic capacity. Extending to rich jobs must preserve coupled pickup/
drop activities, onboard resource state and execution commitments, then fully
reschedule and verify each proposed route. Those requirements are not supplied
by this scalar-demand development benchmark.
