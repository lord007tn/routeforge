# Remaining-day trajectory recourse: registered seed 22 development

Declared before execution, 2026-10-18. The previous symmetric route-polishing
screen beat due-neighbor on both seed 21 cases but lost to old paired on both.
That experiment was not promoted. This is a fresh horizon and conditional
route-estimation policy, not a rerun or replacement of any earlier outcome.
Execution and quality are unverified.

## Public sampled model and mathematical change

One-step recourse forces all deferred optional observed jobs into the next
dispatch wave. Actual requests may remain open across several epochs. The new
model samples each remaining public epoch, with exactly the official 100
independent public-catalogue draws of location, window, demand and service per
epoch, and its same singleton acceptance filter. Four independent sampled
remaining-day worlds share one current observed dispatch decision D:

```text
F(D,R) = 4 * C(R_current) + sum_{s=1}^4 C(R_s).
R_current covers D exactly; every mandatory observed request belongs to D.
Each R_s covers all observed jobs outside D and every sampled request in s.
```

All times are exact integer seconds relative to the current public planning
start. Every request has a discrete release epoch r and official latest legal
dispatch epoch l. A route's departure is e=max(r_j for j on route), and requires
e<=l_j for every request. Driving, waiting, service, windows, load and depot
return are independently replayed at departure e*3600. Static driving cost is
unchanged by departure; the earliest common release dominates later departures
for time-window feasibility, so this canonical departure loses no feasible
departure for the same ordered route and its latest bounds.

The latest bound is derived from direct depot singleton feasibility at each
epoch and independently checked natively. It preserves the official
must-dispatch rule even on nonmetric travel. For example, a job x with direct
depot travel 100 and window end 7250 cannot wait from epoch 1 to epoch 2 because
7200+100>7250. A release 2 customer y with depot->y=1,y->x=1 must not legalize
that deferral, even though the combined route could reach x at 7202.

Observed mandatory jobs occur only in current. Optional observed jobs have
release 0 in current and release 1 in every future, with identical physical
position, demand, service, time window and latest bound. Sampled jobs have
release 1..remaining-horizon, contiguous synthetic IDs following the observed
universe, and can repeat catalogue locations. They can never become real
current dispatch IDs. The model reads only current observations, public
catalogue, public end epoch and an independent solver-seed/epoch RNG. It never
receives the world seed, future realization, recorded action or hindsight
instance. Hypothetical future schedules see their own full sample; they are
optimistic scenario recourse, not a proof of nonanticipative optimal routing.

## Routing and shared assignment search

Build three deterministic insertion covers per world, all sorting descending
release as the primary key. Secondary keys are window end, descending depot
roundtrip, and descending demand, retaining the old secondary tie breaks.
Earlier-release insertions cannot raise an existing row's departure. Keep the
least-cost complete order. Insert into all
gaps of at most 16 nearby route owners plus a fresh singleton. Every gap is
fully replayed; unlike old exhaustive-owner anchor construction, this bounded
constructor shares the assignment editor's 16-owner nomination limit. This
comparison does not isolate horizon alone. It adds no insertion-feasibility
cache. Store the physical catalogue matrix once and reference it by request location, avoiding
five expanded matrices when physical locations repeat through future epochs.

Start from exactly the checked due-neighbor observed assignment. Retain the
same two bounded passes of optional current/future toggles and opposite-set
exchanges, with at most 16 nearby exchange partners. A proposal edits all five
covers, including every release across the remaining day. Removal replays the
changed row independently because nonmetric deletion can invalidate it or
change its max-release departure. Stage all edits and commit only after a
complete feasible strict integer reduction in F. An interrupted transaction is
discarded; the previous complete five-cover incumbent remains. Only current
observed optional membership changes are searched. There is no per-toggle
route polishing or extra model-weight calibration.

An exact fixture has line locations depot 0, mandatory m=-10, optional x=10,
and sampled y=11 released at epoch 2; capacity 2. Mandatory m's end 1000 forces
dispatch now; x has end 10000 and y window[7200,10000]. With D={m,x}, a forced
next-epoch view gives F 160 and deferring x ties at 160. The full sampled future
gives F 248 and deferring x to pool with y improves F to 168. Tests also force
separate departure 1/2 routes when the earlier request is already due at 1.
These are mathematical witnesses, not empirical complete-day quality claims.

## Transport, admission and unchanged resource bounds

Native `--trajectory-stdio` accepts one shared physical matrix, capacity,
depot window/service, remaining horizon, current jobs, four future job arrays,
mandatory bits and initial dispatch. Bounds remain 1500 observed jobs, 1500
requests per future, 1501 physical nodes, four worlds and 1..300 ms native work;
the public horizon is bounded 1..48. Reject oversized complete samples rather
than silently truncating their horizon or dropping accepted draws.

Output retains initial and final current plus four complete future covers,
exact weighted costs, assignment sets and separate toggle/swap counters. Each
route explicitly records its global job IDs and departure epoch. Independent
Python admission replays all ten covers, releases, official latest bounds,
coverage, directed clocks, costs and assignment counters against the submitted
request. A routing-only gain does not count as an assignment transaction.

All preparation, full-horizon sampling, one-matrix serialization, process I/O,
native parsing/construction/descent/publication, persistence, independent
admission and hashes share the existing observed 300 ms planning limit. Keep
8 ms native finalization and 40 ms Python response reserves inside it. Before a
complete floor, timeout produces only an explicitly labelled checked
due-neighbor fallback. Late output is discarded. Malformed complete output is
an error, not an improvement or a fallback success.

CPU 16, one worker, solver seed 1 and strict 3 s observation-through-complete-action
flush are unchanged. The same unchanged HGS binary refines only the selected
real set under its original collection deadline observation start + 2.65 s,
150 ms native reserve and 200 ms submission reserve. Terminal/all-mandatory
epochs bypass forecasts. No additional estimator subprocess or uncharged
algorithm work is introduced.

## Six outcomes frozen before any arm

Fresh world seed 22 only. Never tune and rerun it as new evidence. Retain both
cases after any completed losing or invalid first case; unknown terminal owned
work prevents launching another workload. Use fresh non-overwriting archives.

| Original case | Registered order |
| --- | --- |
| ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt | trajectory, old paired, due-neighbor HGS |
| ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt | due-neighbor HGS, old paired, trajectory |

CLI `lookahead` selects trajectory; diagnostic `paired` invokes the unchanged
old default paired planner. Freeze original inputs, all Python/reference
sources, recursive Rust/Cargo sources, protocols and both binaries before
execution, then verify identities after each complete three-arm case. Old confirmation archives
retain their original source and binary bytes; this new opt-in build is not a
confirmation of those old policies.

Run only after root QA and source freeze:

```text
benchmarks/.venv/bin/python -B engines/dispatch-search/trajectory_screen.py --name trajectory-development-v1-22
```

Retain aggregate and sibling `-258`/`-458` archives: all original observations,
actual actions, whole-process wall/CPU/reported max RSS, strict submission
latencies, full `trajectory.request.json`, stdout/stderr, initial/final ten
covers, sample per-release counts and all timing/work/objective counters.
Independently replay each original world and compare newly revealed streams
across all three policies. Sampled F and realized day cost stay separate.

## Decision and limits

Require all six outcomes, original-world checks, cleanup and captured
identities to be valid. Both trajectory cases must strictly beat fresh
due-neighbor HGS and each must exercise an accepted native assignment change
with a different final dispatch set. Report costs versus old paired separately;
its diagnostic win cannot replace the due-neighbor gate. Passing is
`review_only_no_automatic_confirmation`. Otherwise retain the failure/loss and
stop this policy's expansion. No later seed or automatic confirmation is
authorized by this development screen.

This is unlimited fresh-depot directed CVRPTW. Full sampled future recourse
does not establish moving/onboard/committed fleet repair, rich passenger/cargo
rules, fuel, changing traffic/weather, 5k–10k dynamic jobs or 10k vehicles. No
claim of superiority is justified before the declared runs and independent
checks complete; a two-case development win would still require confirmation.
