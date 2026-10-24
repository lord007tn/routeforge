# Native search clocks: source audit and bounded scheduling hypothesis

Status: source-only audit, 2026-10-17. No engine, frozen evidence, benchmark
selection, configuration, test, or Git change is part of this work. No helper,
import, compiler, formatter, profiler, test, or solver was executed. Source reads
and this document are the only work performed while root's native detour
quality campaign is live.

The fixed-work accepted-cache result and the native quality result answer
different questions. The fixed 36-offspring diagnostic retained every observed
cache/state/float/RNG/Stats result and reduced median whole-child CPU by 20.12%.
The fresh native campaign was eligible but failed its selection gate: candidate
cost 2,370,989 directed driving seconds versus Split parent's 2,369,875, a
1,114-second loss. The first fact does not imply that the second must improve.
This audit identifies possible clock-mediated divergence from source; it does
**not** identify the cause of that measured difference.

Evidence: `results/competition-round5/accepted-cache/CPU-DECISION.md:1-38` and
`results/competition-round5/accepted-cache-quality/QUALITY-DECISION.md:1-48`.

## Source identity and actual native call chain

Throughout, **F** means the immutable source directory
`results/competition-round5/stall-nomination/candidates/fc716d4fddc3165349463bab69c1a1374955c4166e93cb91aafc15a766280153/source/engines/routeforge-v3`.
Line anchors to `F/src/stall_nomination_memetic.rs` below refer to the parent
whose native binary SHA256 is
`fc716d4fddc3165349463bab69c1a1374955c4166e93cb91aafc15a766280153`.
The candidate changed accepted-route cache rebuilding, not this native clock
policy. Source observation is separate from independent rebuild evidence.

`F/examples/stall_nomination_memetic.rs:21-104` first calls `solve_seeded` with a
separate construction clone whose iteration limit is zero, then invokes
`improve` on the original problem and a deadline measured from process start.
Its mode defaults to `full`; education and bootstrap default to 20 and 40 ms;
assignment and boundary exchange default to zero. The dynamic loop's default
configuration enables rich cheap moves, stall relocation, diverse construction,
ruin/regret, late acceptance, route archive recombination and best-of aligned/OX
crossover. SWAP* and separate pools are disabled (F:18-70). The wrapper invokes
`improve` with no optional arguments
(`accepted-cache-quality/euro_boundary.py:99-123`); the frozen protocol requires empty algorithm configuration
(`ROOT_QUALITY_PROTOCOL.md:66-76`). Thus this is the actual frozen full profile,
not a profile inferred from optional diagnostic settings.

The guard is narrow: 2..256 delivery jobs, homogeneous compatible vehicles,
one place/window/activity per job, static supported travel and at most four
resources. See `F/src/split_population.rs:11,51-81`,
`F/src/penalized_population.rs:97-102`, and F:1974-1975. This audit makes no
claim that this quadratic-data backend is suitable for 5k/10k jobs or active
warm operational constraints.

The native `improve_seeded` loop is **not a wall-cooled simulated-annealing
loop**. It maintains a 32-slot late-acceptance history by selected ruin offspring
(F:3149-3155) and adjusts capacity/time-warp penalties after 16 observations
(F:3280-3300). Both are logical-event policies. They can nevertheless diverge
after a wall-cut education produces a different child, consumes different RNG,
or changes whether a child is feasible.

## Clock/cancellation inventory

"Safe" below means preserving a valid returned incumbent or a well-defined
transaction boundary. It does not mean a backend-independent search trajectory,
a hard real-time bound, or an identical number of logical events.

| Gate | Active in frozen full mode? | Mutation and cancellation semantics |
| --- | --- | --- |
| CLI process deadline and constructor allocation | Yes | Deadline is process start + input time limit. `solve_seeded` receives a separate constructor clone with `max_iterations=0` and at most 50 ms, then the original problem drives memetic improvement. This is a native caller contract, not the test-only fixed-work fixture. The completed seed is verified before search (example:21-45). |
| Entry, profile/coverage checks and Data setup against the global deadline | Yes | Refusal returns default Stats without altering caller routes. Data creation checks the deadline once per arc row and returns `None`; nodes/neighbor sorting after arc construction have no further clock checks. This is a safe whole-call refusal, with no hard bound on the last row or subsequent setup work (F:3011-3045,236-305). |
| Static bootstrap, `min(global, now+40ms)` | Yes | Operates on a cloned incumbent, then its returned routes seed both population and late-acceptance walk. Its mutations survive its local timeout when they improve the private best; it is a genuine trajectory-changing slice, not setup-only accounting (F:3048-3068). Detailed behavior is below. |
| Outer `while now < deadline-4ms` | Yes | Stops launching another iteration after the preceding body. This alone is a safe top-level stop, but routines inside the last body can return partial search progress or choose a fallback. The body still observes/adds the child and updates penalties after an education timeout. Four ms is a nominal reserve, not a proved bound on canonical replay, allocation or serialization (F:3076-3079,3134-3302). |
| Diverse construction against global `stop` | Yes, first eight offspring and every 32nd | Builds a private incomplete State; each job boundary checks the clock. Timeout returns `None`, dropping incomplete routes, but keeps consumed RNG and incremented construction counters. The caller `continue`s without incrementing offspring. A completed child may be captured even if its final insertion crossed the deadline (F:3086-3094,1922-1971). |
| Ruin/regret against global `stop` | Yes, selected offspring | Removal/reinsertion occurs in a private State. Timeout at a pending-job boundary returns `None`; it never publishes partial coverage. RNG and attempt counters already consumed remain. Inner gap enumeration and cache building do not poll, so one reinsertion decision can exceed the remaining time (F:3095-3107,1487-1584). |
| OX Split and aligned crossover against global `stop` | Yes, best-of branch once population has two members | Split polls per DP start index; aligned crossover polls per pending insertion and every 16 pending alternatives, not every gap. Their incomplete States are dropped on `None`. Best-of evaluates Split then aligned; if one returns `None`, the other complete child is retained. A time-dependent single fallback therefore changes the generated child even before education (F:1181-1214,1273-1418,1429-1450,3108-3114). |
| Ordinary education, `min(stop, now+20ms)` | Yes | Captures the incoming child before its first deadline check. Accepted cheap moves update the private child and feasible best immediately. Timeout retains that prefix; it does not roll back the entire education. The outer body later adds the resulting child and counts its feasibility (F:1028-1105,3134-3165). |
| Stall nomination and gap-complete relocation under the same education deadline | Yes, only after a completed no-move cheap pass | A partial nomination replay is not treated as complete; pruning completion stamps waits for full replay. Each nominated pair scans all donor-job/recipient-gap combinations before choosing a winner. Timeout within a pair discards that pair's uncommitted winner; previously committed pairs/moves and feasible captures survive. There are checks after the last gap and before calling `attempt`. A completed-pair cache fact can already be recorded before the later pre-attempt check, but no unscanned pair is certified (F:877-962,964-1003,1120-1164). |
| Ordinary `attempt` after a cheap/relocation clock poll | Yes | This routine does not read a clock. A successful move completes label scoring, materialization, cache rebuilds and position/stamp updates before returning. It may finish after the preceding poll's deadline. Normal timeout cannot interrupt halfway through its two-route transaction; this says nothing about OOM/panic recovery (F:535-586). |
| Repair education, `min(stop, now+20/2+1ms)` | Yes, infeasible even offspring while time remains | Clones the child and uses tenfold penalties. This is 11 ms in the frozen profile. Accepted steps may update the shared feasible best even if the repair remains infeasible at timeout. Only a feasible repair enters population/archive. A time-dependent feasibility result changes subsequent population contents (F:3166-3195). |
| Archive restricted-cover recombination, `min(stop, now+3ms)` | Yes, every 16 offspring while time remains | Setup aborts return `None`; branch-and-bound retains only complete disjoint covers found so far. It checks every 32 nodes and after recursive children, so a timeout may still return an earlier improving complete cover, not an optimum certificate. That complete State may be captured, archived and inserted; setup extent and explored covers are wall-sensitive (F:1701-1919,3261-3278). |
| Route-crossover finite-fleet fallback, `now+5ms` | No | `best_of_crossovers=true` takes the earlier branch whenever route crossover/population conditions hold, making the later `route_cross` call unreachable in this profile. Even if enabled in another mode, one vehicle per request permits every nonempty route without this over-fleet fallback. Outside this profile, it runs Split with a fresh 5 ms deadline **not clamped to the global deadline**, and falls back to parent A if Split fails (F:1216-1250,3108-3126; wrapper:102-104). Preserve this distinction; it did not explain this campaign. |
| Assignment, its exact-route pricing and partition stages | No, `assignment_ms=0` | Optional local slice only. Timed-out early subset/label stages return `None`; a partition abort can return valid already generated columns with `completed=false`, which `reassign` may add to the archive without caching a completed group or publishing replacement routes. Thus even an aborted optional call can intentionally change search memory. It cannot explain this frozen full run (F:2040-2258,2400-2456,3207-3235). |
| Boundary exchange, route tables and subset partition | No, `exchange_ms=0` | Optional local slice only. Incomplete exact tables/partition return `None`; the completion cache is updated only after successful exact exchange. A feasible strictly improving complete candidate is then eligible for capture. No native activation here (F:2642-2708,2711-2858,3236-3260). |
| Optional SWAP* phase | No, `swap_star=false` | If enabled, it shares the education deadline/cheap pair polling; it is not a separate timed phase. Clock checks outside a move do not interrupt its internal scan (F:1096-1104,1166-1177). |
| Final canonical schedule + independent verify + publication | Yes | After search, schedules the single private best and replaces caller routes only when it passes the canonical checks against the original incumbent floor. There is no final clock poll. Failed replay preserves the original caller routes, rather than trying the second-best private state (F:3303-3329). The example verifies again before writing. This is the feasibility/publication boundary, not a proof of finishing before an external watchdog. |

The bootstrap has its own important substructure in
`F/src/static_search.rs`. Arc setup can discard a partly built dense cache and
use direct Network lookups (107-125); neighbor construction can stop with later
neighbor lists empty (1006-1009). Descent polls per visited job and retains
completed moves (558-565). Perturbation keeps completed commits before timeout
(696-764). Ruin/recreate restores its saved complete State when pending jobs
remain or canonical replay fails (775-938). The outer bootstrap captures a
best after descent, diversifies and checks the same local deadline; final
publication reschedules that best and requires a lower canonical cost
(1115-1155). There is no wall-cooled SA policy in this bootstrap either.

Archive observation, population insertion, late-history updates and penalty
updates do not themselves poll time. Their input State or whether they execute
can depend on earlier clocks. Likewise, route/cache construction, sorting and
some quadratic inner loops are unsliced. Changing only the `20ms` literal
cannot remove all clock-mediated trajectory differences.

## Why fixed-work equivalence does not imply native quality dominance

Let `S` contain routes, population, late history, penalties, archive, pair
certificates, RNG and all other search state. A deterministic fixed-work loop
has transition `S[k+1]=T(S[k])`. A native slice instead applies a variable
number of transitions inside an operator before returning its partially
educated child. The enclosing offspring transition is therefore
`S[k+1]=T_tau(S[k])`, where the stopping point depends on elapsed time. Faster
cache rebuilding can change `tau`, even when each individual label query and
accepted transaction is bit-identical. It can also change which route-cover
nodes finish, whether repair succeeds, and whether aligned crossover survives
the global boundary. This is a source-derived possibility, not attribution of
the measured 1,114-second loss.

More completed descent steps cannot worsen the feasible best **within that
same education path**, since `capture` only accepts a strict private cost
improvement (F:1020-1024). It can alter the child used by later selection,
late acceptance and crossover, and consume additional shuffles/RNG. Therefore
the complete subsequent evolutionary path need not be a prefix extension.
An abstract counterexample is a slow slice ending at State A with elite cost
100, whose next offspring reaches 50, versus a faster slice continuing to
State B with elite cost 90, whose next offspring reaches 70. Both keep their
own elites; the faster run still ends worse. This is a logical state-machine
counterexample, not a constructed VRP fixture or a claim that it occurred.

The existing diagnostic is deliberately different: `#[cfg(test)]` fixed epoch
loops, a distant 60-second safety clock and disabled wall bootstrap/archive
cover (`F:3707-3749`; accepted-cache's analogous fixed-work harness is scoped
in CPU-DECISION). It establishes strict equivalence of the measured logical
work, not an already implemented deterministic native scheduler. Nor does an
aggregate median CPU reduction imply every prefix or individual unit is
faster: the measured CPU decision explicitly retains slower units.

## HGS source inspiration and the deadline tradeoff

The local checkout `third_party/euro-neurips-vrp-2022-quickstart/baselines/
hgs_vrptw/Genetic.cpp:20-45` checks the global time limit at the outer genetic
iteration boundary, then calls local search and an optional tenfold-penalty
repair. `LocalSearch.cpp:311-436` shuffles nodes/routes, runs classical
restricted moves, tests stale modification stamps and optionally intensifies
route pairs until its `searchCompleted` condition holds. No time-limit call
appears in that LocalSearch source. Penalty adaptation in Genetic is by
iteration (56-59). `Params.cpp:515-525` selects wall or CPU elapsed time from
configuration; the checkout alone does not establish the timed binary's
selected clock option.

The useful inspiration is allowing a logical local-search phase to complete,
so a storage optimization does not change its local slice endpoint. It is not
a proof that HGS always respects an external hard deadline: an uninterruptible
late local-search call can overrun it. This is primary-source inspection of
the checkout, not a new source/binary provenance claim, copied implementation,
novel algorithm claim or an explanation for HGS's measured advantage.

## Exact conditions for a common prefix and a monotone published best

A native policy can have a common logical trace across two cache backends if
all of the following hold:

1. The immutable input, canonical starting incumbent, Data, seed, operators,
   neighbor/tie order and all arithmetic decisions match. Storage backends
   answer every logical query identically; backend-specific work does not
   consume RNG or schedule tokens. Hash-based iteration is normalized where
   its order affects decisions, as recombination already does at F:1833-1835.
2. Every local schedule decision is a function of logical state/work only.
   This includes bootstrap, 20/11 ms education/repair, cover effort and any
   enabled assignment/exchange/fallback. Removing only education clocks is
   insufficient. Termination of a generation operation must have one specified
   result; global expiration must not pick a different best-of crossover child
   and then continue search.
3. A global stop ends the whole search at a defined logical checkpoint. It
   either rolls back an unfinished transaction, including future-relevant RNG
   and certificates, or retains its exact event prefix and does no further
   evolution after the stop. A partially scanned pair must never masquerade
   as an exhausted pair. Full-generation rollback is simpler to reason about
   but can throw away valid improvements from a long final generation.
4. Publication maintains a separately canonical-replayed, independently
   validated incumbent and replaces it only under the declared canonical
   objective order. Private label cost alone cannot establish monotonic
   canonical quality. Current `capture`/final replay protect feasibility but
   may discard the best private candidate at final replay without fallback;
   also the current `floor+EPS` publication allowance is not literal
   non-increase for arbitrary floating objectives (F:3303-3324). If an exact
   monotone guarantee is required, specify the canonical comparison and keep
   its last accepted plan. For this integer-second benchmark, do not silently
   reinterpret arbitrary floating production objectives.

Under those conditions, both backends' committed search states lie on one
ordered logical trace; published best cost along that trace is nonincreasing.
For "the faster backend is never worse at the same deadline," two additional
conditions are necessary: its cumulative time to **every** corresponding
publication checkpoint is no larger, and its guaranteed final replay/write
reserve is sufficient. A 20% median CPU improvement does not prove either.
Identical iteration budgets prove identical terminal answers only when both
finish that budget and the safety deadline does not intervene. The claim is
about two implementations of the same algorithm; HGS or FILO2 does not share
this trace and receives no dominance guarantee.

## Bounded hypothesis, not an authorization to retune a failed source

Reject **unbounded full convergence as a drop-in guarantee**. With fixed
weights and a proved strictly decreasing post-commit potential over a finite
set of route assignments/orders, full convergence is conceptually finite.
That condition needs a separate floating-point argument: current `attempt`
compares fragment scores before rebuilding the materialized route, rather than
checking a strict decrease in a recomputed potential afterward (F:562-585).
Do not infer an all-floating-input termination theorem from real arithmetic.
Even when the condition holds, the number of improving States is
combinatorial. One child
can consume the whole one-second native budget, prevent crossover/repair/
penalty adaptation, and miss an external deadline. "Finite" is not a useful
latency bound; a converged restricted neighborhood is not a global optimum.

An actionable, structurally bounded first hypothesis is **one completed cheap
pass per education**, followed, only if that pass accepted no move, by one
completed stall nomination and relocation traversal terminating at its first
accepted relocation or full exhaustion. End the education after that result;
repair uses the same logical phase policy at its tenfold weight vector. This
is a separately declared native algorithm, not equivalence to the current
20/11 ms policy and not a repair to an asserted defect. It chooses a phase
count from the operator structure before costs, not a timing threshold fitted
to an adverse day. It requires no generic scheduler framework or new online
configuration surface.

For `N` jobs, `F` route slots and `K<=32` near neighbors, the cheap pass visits
at most `N` jobs and `NK` neighbor pairs, each with a fixed number of move
descriptors in frozen rich mode. Empty-route lookup adds up to `NF` slot
inspections. The following no-move relocation traversal scans at most
`sum[a!=b] n[a]*(n[b]+1) <= N*N + N*(F-1)` gaps over distinct nominated route
pairs, even if every directed pair is nominated. Each accepted transaction
still pays its cache rebuild; bounded phase count does not make that cost
constant. The proposal deliberately loses repeated descent to full local
optimality, so increased offspring diversity may help or hurt. Neither an HGS
win nor a CPU improvement follows.

This narrow education-only hypothesis would not yet establish the whole-search
common-prefix property. A first source review must either give bootstrap and
archive recombination equally explicit finite work policies, and change global
abort propagation as above, or state that those remaining clocks still permit
divergence. It must not relabel the current cfg(test) fixture as native proof,
disable valuable phases silently, or compose the previously rejected cache
source into a qualified winner. Any cached implementation is a paired
implementation of a newly declared policy, with the original parent and
stronger existing references retained as fresh quality controls.

Before any native quality selection, useful independent checks would include:

- Complete event traces across cache backends for the declared work policy,
  including every accepted move, RNG, penalties, population/archive and pair
  certificate; exercise feasible and infeasible children and both ordinary and
  repair education. Test counters describe logical work, not cache operations.
- Deterministic cancellation before/after a cheap transaction, inside a
  relocation pair, after the final gap, during nomination replay, during cover
  setup/search, and between the two best-of child generators. Compare the
  retained canonical incumbent and ensure no canceled operation can resume
  evolution with a different time-dependent fallback.
- An adverse local-search path long enough to starve a generation, a deadline
  during final canonical replay and a private candidate that canonical replay
  rejects. These test limits, not only a favorable complete-convergence case.
- Paired implementations applying the **same new logical policy** to the
  original cache and the faster cache, with identical finite-work event traces.
  This does not require the new policy to reproduce the original timed
  policy's terminal answer. Retain the unchanged original parent and other
  strong references separately as fresh native quality controls under the
  unchanged cohort/resource gates. No earlier negative day, control or
  parameter may be removed because the schedule hypothesis sounds plausible.

These are proposed checks only. No fixture, implementation, test execution or
benchmark was created by this audit.

## `max_iterations` caller contract and review result

In this experimental `improve_seeded`, `max_iterations` is read only by the
zero guard (F:3013-3014); positive values do not cap `Stats.offspring` in the
outer `while` (3079). The CLI's separate zero-iteration constructor is
intentional (example:25-29). `model::Config` exposes the shared field without
an experimental-offspring definition (`F/src/model.rs:313-340`), while the
general solver's ALNS loop does enforce its iteration cap
(`F/src/solver.rs:2211-2237`). The constructor can still seed, repair coverage
and canonically schedule before that loop (`solver.rs:1920-1982,2294-2331`).

Thus the narrow observation is a contract mismatch risk between a generic
iteration field and this experimental time-budgeted entry point. It is not
evidence that the zero-iteration constructor is broken, that the 100,000 value
was a binding measured cap, or that the completed native campaign is invalid.
If a new native policy caps offspring, define that explicitly, count failed
generation attempts separately to avoid infinite retries, preserve zero as
constructor-only, and treat it as a behavior change requiring its own source
and gates. Do not silently add a cap while claiming unchanged quality controls.

Found: multiple actual active clock-sensitive endpoints and inactive optional
paths that must not be used as explanations; no demonstrated cause for the
measured native loss. Changed: this source audit only. Checked: caller and
callee source paths, current evidence decisions, cancellation/publication
boundaries and the structural work bound by inspection. No executable
validation, production latency bound, current winner or new algorithm result
is claimed.
