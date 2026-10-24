# Joint construction of pickup groups and timed route chains

This is an engineering search design, not a new optimal-routing theorem. Its
acceptance rules are the [complete constraint contract](CONSTRAINT-CONTRACT.md).
Runtime and coverage claims require separately recorded executions.

## Objective and immutable state

Let J be remaining jobs, R the required jobs, V the vehicles, and A_v the
accepted operational route anchor of vehicle v. Let U(S) be explicitly unassigned
jobs in state S. Construction uses the existing lexicographic comparison:

    ( |R intersect U(S)|, sum(priority(j), j in U(S)), |U(S)|, route_cost(S) ).

A cheaper partial plan cannot outrank a plan with better required coverage.
The business wrapper's projected fleet/contract rewards remain separate from
this core comparison. Hard feasibility precedes either objective.

Completed activities, actual custody, per-job onboard quantities, exposure
origins/odometers, current driver and accepted prefixes define operational facts.
They are never reconstructed from a previous future plan. A_v and the unchanged
canonical problem remain inputs to each proposed replacement route. Future
owners are decision variables subject to genuine eligibility.

## Balanced blocks and joint pickups

A block b contains whole future jobs and a precedence-valid activity order.
The first implementation builds blocks for single-place activities with zero
initial onboard load and balanced resource changes. Other jobs remain available
to the existing general search. Restricting a neighborhood does not remove any
input obligation or declare the excluded jobs infeasible.

For a block, construct resource prefixes q_b(k). A candidate owner must have

    min_k q_b(k)[d] >= 0,
    max_k q_b(k)[d] <= capacity_v[d]  for every resource dimension d.

These aggregate checks are only preliminary. Independent per-job conservation,
precedence, eligibility and all operational constraints remain scheduler checks.

Two pickup/drop jobs sharing a pickup location and overlapping pickup windows
can nominate a joint order such as [p_a, p_b, d_a, d_b]. This prevents committing
to [p_a, d_a, p_b, d_b] before considering the shared loading opportunity.
Declared compatible cargo mixtures may share a block; incompatible class pairs
cannot. Owner candidates additionally respect vehicle nonmixing, passenger
policy, equipment, maintained temperature and multidimensional load peaks.
Ordering activities by declared first-window times is a search proposal only:
it neither fixes their actual service times nor discards later windows.

The rejected experimental version 12c nominated both delivery orders for a shared pickup pair. For each
order it propagates an earliest reachable clock through the whole declared
window union, positive service and the FIFO network's time-dependent leg model.
It uses an optimistic common-owner horizon and omits operational deadhead and
driver availability; this is a cheap order screen, not an accepted route.
Failure rejects only that proposal. Both whole-job singletons stay available.
Among screened proposals, a sparse nondepot endpoint/time-continuity lookup
helps rank useful continuations. The ranking does not force a future owner or
make nominal timestamps hard constraints. Version 12c2 restored pickup adjacency
as the primary rank and retained nominal chain labels, but still missed work.
Version 12d returned to 12b's pairing/linking foundation and tested a different
neighborhood rather than adopting either failed pairing revision.

Version 12f instead builds a sparse undirected graph of two-job pickup proposals
at the same location, with consecutive nominal loading starts. Candidate edges
retain common owners, peak resources and cargo/passenger compatibility. A base
travel/window-union screen filters proposals only; it is not an infeasibility
bound, particularly when conditions can speed travel. Scans and nominations are
bounded, so this is not the full feasible-pair graph.

Bipartite components use atomic breadth-first augmenting paths. A matched job
appears in at most one pair, so greedy selection cannot permanently consume the
only mate of another job when an alternating reassignment exists in the proposed
graph. Completed uninterrupted augmentation gives maximum cardinality for that
component, not minimum route cost or full rich feasibility. Odd components,
unmatched jobs and interrupted work retain the original greedy/singleton
fallback. There is no blossom/general-graph optimality claim. Nominal nondepot
continuation and baseline distance rank alternatives; the full scheduler still
admits every emitted route.

## Timed continuity chains

Each block has an entry/exit location, first-window timing summaries and a
baseline internal-distance estimate. Shared nondepot endpoints and increasing
timing summaries nominate short connecting arcs. A common depot is not evidence
that unrelated work belongs together. Window/location links are candidates,
never hard partitions of the problem.

Version 12a used greedy acyclic merging. Version 12b instead gives selected
blocks a strict rank by first-window start, finish and a stable index, and admits
only forward arcs. This also orders zero-duration ties. A sparse bipartite graph
has one left and one right copy of each block; a matched arc chooses one
successor and one predecessor. Layered augmenting paths can replace an earlier
link, rather than permanently consuming the only successor of another block.
The matcher stops cooperatively at the existing construction deadline. If it
finishes, its cardinality is maximum for this **proposed sparse graph**.

Uninterrupted matching on an acyclic graph gives a path cover with n minus the
number of matched edges paths. This statement does not establish the minimum
fleet size or feasible route cover for the rich input: candidate arcs are
bounded, summaries omit timing interactions, and an entire chain may have no
common owner even when every adjacent pair does. The implementation therefore
cuts any resulting chain whose cumulative common-owner, distance or stop screen
fails, then relies on full scheduled admission. Waiting, driver breaks,
exposure, refuelling, capacity and route limits remain binding.

Before building adjacency, a paired block with no proxy-fitting owner exposes
its whole-job children recursively. This preserves the children's opportunity
to participate in different chains. An unsupported singleton remains explicit
unassigned work for the general search; it is never an infeasibility certificate.

Classical DAG path-cover algorithms and bipartite matching provide background
for this search unit, rather than an optimality or complexity claim about the
rich routing problem. See [Caceres et al.](https://arxiv.org/abs/2211.09659) and
[Hopcroft and Karp](https://epubs.siam.org/doi/10.1137/0202019). The rich scheduler's
oracle calls and later cuts are outside the classical graph-only bound.

## Whole-chain assignment and cached admission

For a proposed chain c and candidate vehicle v, define an observed oracle edge

    (c,v) in E_found  iff schedule(problem, v, A_v concatenated with c) succeeds.

An observed edge contains the complete scheduled route, not merely a load or
distance estimate. Cache entries are keyed by immutable chain and vehicle IDs
within one construction attempt. Modified/split chains need new IDs. Anchors
remain fixed during this matching pass; otherwise the cache would need an
anchor-version key as well.

Process scarce chains before flexible ones, and use augmenting reassignment of
already assigned chains. A flexible job must not permanently consume the only
usable vehicle of a more restrictive chain. This implementation uses bounded
depth-first augmentation; it does not implement or claim the complexity bound
of [Hopcroft and Karp](https://epubs.siam.org/doi/10.1137/0202019).

Failure of the bounded scheduler does not prove a true feasibility edge absent.
Neither bounded candidate generation nor an interrupted augmenting search proves
maximum matching, minimum fleet size, global optimality or input infeasibility.
There are at most one cached oracle result per explored (chain,vehicle) pair;
the cost of each full rich scheduling call depends on route length and labels.

Failed chains can split into smaller chains; joint pickup groups can return to
their whole-job children. Residual chains can merge transactionally into an
already assigned vehicle, with a fresh full scheduling call. Splitting cannot
split a physical job's activities across vehicles. Every failed/expired move
retains prior valid routes and explicit unassigned accounting. Original anchors
and assignments outside this neighborhood remain present.

## Bounded reconstruction of existing future work

The rejected 12d/12e experiments tested transactions that can change an existing route's future order,
rather than only appending another job. Let U be the complete incumbent unassigned
set. Nominate up to four missing roots and at most three nearby/time-related
routes per attempt. Lift whole nonfrozen future jobs L, bounded by 64 jobs and
192 activities. Even when a selected suffix cuts through a job, remove all of
that job's activities together; retain every frozen job. Schedule each retained
route against the unchanged problem and abort if any fails.

Choose at most 64 original missing jobs M, including the root, for this bounded
attempt. Retain D = U minus M outside reconstruction. Run the same backbone
constructor on the retained routes with pending set M union L. It creates a
fresh assignment cache for those immutable retained route contexts. Restore
every D record before assessing the result. Accept only if

    U_after is a strict subset of U,
    and State::compare(after, before) improves.

This rejects a move that serves one missing job by dropping any previously
served required **or optional** job. A failed or expired transaction discards
the clone. Rebuilding may move future owners and retime work, but cannot alter
the canonical problem, accepted facts, constraints or actual custody.

The experimental operator received half of the existing capped ejection allocation, then
restores that allocation's deadline for ordinary ejection. It adds no search
time. Route nominations and whole-chain reconstruction are bounded heuristics,
not an exhaustive search or a proof of infeasibility after failure. The existing
outer transfer coordinator and fresh original-world replay remain necessary.
The measured trials committed no such moves; this module was removed from the
active 12f candidate. Its source and tests remain in the immutable experiment
snapshots, preserving the positive small-case behavior without claiming a
large-case gain.

## Budget and verification obligations

### Complete-cover feedback and fragment bridges (12g/12h)

An alternating link matching is decomposed only if every selected vertex is
visited exactly once. Whole-chain proxy cuts can nominate a bounded set of
alternative edge removals; the objective compares complete covers by path count
then estimated closed distance. Neither a removed proposal edge nor a failed
proxy chain is a physical infeasibility certificate. The measured mixed requests
had zero such cuts, so this feedback was inactive there.

For disjoint ordered paths P and Q, the bridge proposal is the concatenation
P followed by Q, including the physical arc between their endpoints. Its owner
set is the original intersection, filtered by cumulative proxy limits. Admission
requires at least one full rich schedule of the operational prefix followed by
the concatenated blocks. Keeping all original candidate owners afterward avoids
turning this scheduling witness into a future ownership constraint. Consuming
both old paths and adding exactly their ordered union preserves every whole job.

This neighborhood only joins present endpoints. It cannot express an alternating
exchange through an internal block or guarantee an injective feasible assignment
of paths to vehicles. Even |paths| <= |vehicles| is insufficient: Hall's condition
requires every path subset S to have at least |S| distinct feasible owners.
Current proxy edges and local scheduling witnesses do not certify that condition
for the whole rich routing problem. These limitations motivate ownership-aware
matching and internal rewiring rather than interpreting a smaller path count as
full fleet feasibility.

### Fixed-cardinality minimum-cost pickup matching (12k)

Local adjacency preferences do not minimize the total cost of a maximum
matching: an alternating augmentation can improve cardinality while replacing
several previously preferred edges. For each completed bipartite component,
12k first keeps the existing maximum-cardinality matching of size K. A separate
residual-flow trial reconstructs exactly K pairs using successive shortest
augmenting paths with reduced-cost potentials. A unit-capacity source connects
left vertices, nominated compatible pairs connect left to right, and right
vertices connect to the sink. Reverse residual arcs permit earlier choices to
move. Odd components retain the established fallback.

For each nominated edge e, let l(e) be buried nominal continuations, t(e) be
one when no terminal continuation is retained, and d(e) be nonnegative distance
rounded to millimetres. Let D be the largest nominated d(e), T=KD+1 and
L=(K+1)T. The scalar edge cost is l(e)L+t(e)T+d(e). At fixed cardinality, T
dominates every possible total-distance difference. L exceeds KT+KD, so one
lost continuation dominates every possible lower-priority difference. Checked
i128 arithmetic rejects an unrepresentable trial and retains the baseline.
This optimizes those additive nomination costs on the sparse graph; it does
not minimize the final rich route cost or prove coverage.

The cost trial shares one eighth of the remaining pairing deadline across all
components. Its partial flows never mutate the original mate array. Exact
cardinality and expiry are checked after extraction/sorting and again before
the complete component replacement. Cost work can still consume time that
ordinary matching would otherwise have used on later components; equal
cardinality per completed replacement is not a runtime coverage guarantee.
12k also requires every committed fragment bridge to strictly decrease the
relaxed owner deficit. Neutral intermediates remain an unsearched neighborhood.

The ownership condition above is the classical distinct-representative
condition of [Hall (1935)](https://londmathsoc.onlinelibrary.wiley.com/doi/10.1112/jlms/s1-10.37.26),
not a new mathematical result. These bounded constructions carry no novelty
claim.

This constructor shares the existing append/construction deadline. It receives
no new solver budget. The transfer coordinator's first/retry slices remain
inside the same configured 20,000ms allocation. Cooperative expiry is not a hard
20-second bound on complete backend wall time; the benchmark additionally checks
the inclusive 30,000ms pipeline limit on one Linux CPU and one worker.

Full scheduling remains authoritative for windows/places, service, per-job and
aggregate loads, fuel, passenger/cargo policy, temperature/equipment compatibility,
ride and FIFO exposure limits, driver calendars/handovers, route limits and
returns. Coupled transfers still pass through the existing coordinator and
independent whole-result verification. A local chain/vehicle edge cannot certify
whole-consignment exposure or cross-route synchronization by itself.

Fresh verify_replan must rebuild the actual residual model from the unchanged
request and observed history, then verify the saved output. Coverage is checked
separately: a physically valid partial output still fails the full-coverage target.
No warm/reference/witness route order is supplied to cold construction.

Primary references are retained in `references.bib`; the previous
routing bibliography (`../fleet-business-2026-10-19/references.bib`) remains context
for the surrounding ALNS and dynamic routing work.

### Soft owner-option loss in pickup bundles (12q experiment)

Let A and B be the original candidate vehicle sets for two whole jobs, and J
the retained common owners of their joint pickup block after its existing load,
cargo and passenger checks. J is a subset of both A and B. Define the additive
proposal loss s(e)=|A|+|B|-2|J|=|A\\J|+|B\\J|, which is nonnegative.
Pairing a flexible refrigerated job with a dedicated-compartment job can lose
ordinary refrigerated owners for the flexible work. This score expresses that
loss without changing any job's genuine eligibility or fixing its future owner.
It is a heuristic for resource flexibility, not a Hall-condition certificate,
an opportunity-cost lower bound or a feasibility proof.

For fixed matching size K, let S=max s(e) and D=max d(e) over nominated edges.
Set T=KD+1, F=(K+1)T and L=(KS+1)F. The composite cost is
l(e)L+s(e)F+t(e)T+d(e). Total distance is at most T-1. Terminal penalties plus
distance are at most F-1, and flexibility penalties plus all lower terms are
at most L-1. These checked integer weights therefore minimize total lost
continuations, total owner-option loss, missing terminal continuations, then
millimetre distance, in that lexicographic order. Arithmetic failure or expiry
retains the completed baseline component matching.

The new ordering also influences the bounded nomination graph. Fixed-cardinality
optimality applies to a completed trial on that graph; it does not guarantee
the same graph or matching size as 12k under the shared deadline. The priority
of continuation retention over flexibility is an empirical design choice.
Rich route scheduling and independent original-world replay remain mandatory.

### Atomic whole-job scarcity repacking (12r experiment)

Represent the accepted plan by a map M from each served job to its vehicle and
its complete ordered activity vector. A proposed repair adds a nonempty subset
A of at most16 missing jobs to one vehicle and changes the owner of at most
two already served, whole future jobs. At most three vehicle routes are affected.
Jobs with actual onboard/carry evidence, accepted activities or the upstream
frozen flag cannot change owner. No job's original activity order is changed;
interleavings between different jobs may change outside the accepted prefix.

Let f describe the explicit proposed owner changes. The replacement plan must
have exactly the map f(M) together with the complete canonical activities for A.
It must preserve each actual vehicle prefix and have missing set U\\A, where U
is the original missing set. These equalities rule out omitted old deliveries,
duplicates, partial jobs, custody changes and unreported new omissions. Every
affected route is separately rich-scheduled before any replacement is published.
The transaction must strictly improve the existing coverage-first state order.
Declared current-world transfers can veto the whole transaction; original-world
coupled replay remains the final acceptance authority.

Source and destination nomination use only request-derived owner sets, positive
load-window overlap, nominal resource headroom and activity-endpoint affinity.
A job with alternate owners outside the pending cohort's owner intersection is
preferred as a removable blocker. These are ranking proxies, never new hard
constraints or certificates of feasibility. At most64 bounded transactions
share one quarter of the caller's remaining existing deadline, with nomination
limited to part of that slice. Every failed/expired move leaves the accepted
plan intact. The transfer checker is cooperatively guarded before and after
its call; these guards cannot preempt an internal checker lacking a deadline.
Source review and synthetic positive cases do not establish full 10k discovery.

### Owner-aware fixed-cardinality DAG cover (12v experiment)

For the unchanged n selected blocks, create an outgoing copy L_i and incoming
copy R_i of every block. A nominated continuation i -> j becomes L_i -> R_j.
Unit capacities allow one successor and one predecessor independently. Strict
rank i < j prevents cycles; a matching of size K therefore describes n-K raw
paths, including isolated blocks. An interior block can have both a predecessor
and successor because its two copies are distinct. Coloring the original block
graph as a pairing problem would incorrectly reject valid DAG triangles.

Every current continuation has exit(i)=entry(j). Each copy graph component is
therefore confined to one endpoint location. Independent fixed-cardinality
solutions with targets K_c preserve total K=sum K_c. A physical block's copies
can belong to different components, so resulting routes still cross locations.
This decomposition is exact for the additive matching problem, while whole-path
vehicle intersections and rich feasibility remain nonlocal.

Let A_i be the owner set of the existing anchored singleton path, and J_ij the
owner set of its anchored two-block path. The soft edge loss is
`|A_i \ J_ij| + |A_j \ J_ij|`. Explicit set differences stay nonnegative even if
a nonmetric travel matrix makes some joined route fit an owner that a singleton
projection did not. A nonnegative minimum projected closed distance over J_ij
breaks ties. The existing checked SSAP primitive minimizes total loss then
millimetre-quantized pair distance at fixed K_c. This additive sum is not final
fleet distance or a new genuine eligibility restriction.

Decode the complete proposed matching with existing cumulative path checks.
Every selected block must occur exactly once and every resulting path must have
proxy owners. Let B and T be baseline and trial covers, and m(C) the complete
maximum matching between cover paths and their proxy owners. Accept only if
`|T| <= |B|` and `|T|-m(T) < |B|-m(B)`, with both counts known and the final
stage clock unexpired. Partial flow, partial decomposition, arithmetic failure
or unknown scoring cannot replace B. This score is a shortage for the
one-path-per-vehicle proxy master; it is not a rich-VRP infeasibility bound,
because rich routes can share/merge fragments and proxy edges omit constraints.

The optional stage uses one eighth of existing remaining construction time and
performs no direct native route schedules. Original rich assignment, coupled
transfer coordination and original-world replay retain their authority. The
vertex-copy reduction and distinct-representative reasoning are established
matching mathematics; these proposal costs and bounded acceptance rules are
engineering choices with no research novelty or universal discovery claim.

## Native-column repair and complete local obligation closure (12x)

Let V be at most eight nominated owners, N every originally assigned whole job
on their routes, and P at most four missing roots. Include a vehicle only if
the complete union N and P fits the 120-job mask. For each owner v retain its
original route and a bounded collection C_v of completed rich-scheduled routes.
Each column c has a whole-job incidence set A_c. The restricted master requires:

```
sum(c in C_v) x_c = 1                      for every v in V
sum(c with j in A_c) x_c = 1                for every j in N
sum(c with j in A_c) x_c <= 1               for every j in P
sum(c) |A_c intersect P| x_c >= 1
x_c in {0,1}
```

One column per owner plus pairwise disjoint masks and full N coverage gives
exactly one copy of every old neighborhood job. All outside routes are retained.
A separate full-fleet activity map checks that each old job has its exact
ordered activity vector and genuine owner, every factual/prefix job retains
its owner, prefixes remain exact and the new missing set is a strict subset.
Thus a shorter mask or unresolved ejection cannot masquerade as coverage.

Columns alone certify local rich schedules, not synchronized cross-route
coupling. Every complete selection must also pass unchanged declared-transfer
verification, existing objective comparison and a final absolute phase clock.
The public original-world dynamic verifier still decides publishable feasibility.
The master retains original columns but cannot publish its unchanged solution,
because at least one missing root must be added. It may decline the neighborhood
without changing the incumbent.

Existing whole-job insertion produces at most two incoming jobs on each removal
base; bases remove at most two whole free jobs. This can close owner cycles
larger than three routes, but does not generate every possible rich route.
The current bounded DFS selects the first admitted complete column cover, with
suffix-union pruning, rather than proving minimum cost or maximum coverage.
Incomplete nomination, bounded native labels, 96 insertion calls, 8,192 native
probes, 192 columns, 100,000 selection nodes or expiry can all miss a feasible
routing solution. No negative result is an infeasibility certificate.

First-incoming trials rotate through owners and removal contexts before direct
original-route contexts. A separate fair second-incoming wave avoids spending
the entire cap on an early successful context. All phases share the existing
`rich_until` and worker clocks; no additional optimizer time or worker is added.
The four-owner regression exercises full generation/master/admission. The
eight-owner pressure regression verifies that every needed native cycle column
exists within the cap and admits/replays its explicitly selected witness; it
does not certify that the bounded DFS discovers that eight-owner witness.
This is established restricted set-partitioning with engineering search limits,
not a claimed new exact VRP theory or a general discovery guarantee.

## Conflict nomination and provenance-preserving probe order

Later column experiments generalize removal bases without changing the master.
Let R(v,j) be a bounded, whole set of old free jobs nominated as possible
simultaneous blockers for incoming j on owner v. Canonical cargo/passenger
conflict rules and old actual loaded intervals nominate mixing sets; nominal
incoming window envelopes and episode peak quantities nominate capacity sets.
These are proxies. Multiple windows, time-dependent travel and changed order
can invalidate the inferred overlap. Only a completed original rich schedule
certifies a generated column's local physical feasibility.

The three-to-eight limit of v3/v4 is a search restriction, not a physical rule.
V5 includes nonempty sets of cardinality one through eight, keeps them whole,
rejects sets touching fixed jobs and deduplicates canonical removal sets.
Every chosen affected owner still contributes all original jobs to N. Allowing
an explicitly extracted free job to return to its old owner at a new future
position releases interjob ordering, while exact old per-job activity vectors,
actual custody and accepted prefixes remain guarded. No admitted request's
precedence or other constraint is weakened by changing this search restriction.

For a removal set R, retain its examined trigger set T(v,R) instead of discarding
the mapping j -> R. For the unchanged incoming list I_v (at most eight jobs),
v6 proposes the stable permutation

```
I(v,R) = [j in I_v with j in T(v,R)] ++ [j in I_v with j not in T(v,R)].
```

This preserves the exact candidate set. It changes which native trials fit
inside a bounded generation budget: a removal base designed for one root need
not exhaust its first trial on an unrelated root. Duplicate observed removal
sets retain the union of examined triggers. The existing four-group early
return still bounds which triggers are examined; unseen roots remain unknown.
The rule gives no completeness or improvement guarantee. A small physical
first-probe counterexample demonstrates a useful ordering distinction, not
proof of recovery on the large mixed fixtures.

V4 also permits up to four incoming jobs through fair depth/owner/context
queues, under the unchanged total call/probe limits. A deeper queue cannot
help when no first incoming column succeeds. Likewise, a larger DFS limit
cannot construct a missing root column absent from its input pool. Failed
generation, a failed restricted master and physical infeasibility are separate
claims; only the first two have been observed in the current mixed cold runs.

## Native whole-job component reconstruction

The component experiment changes route generation rather than the restricted
master. For a selected owner set V, let F be all movable old jobs on those
owners. An owner is included only with its complete inventory; a size cap may
exclude the whole owner, never truncate its obligations. All factual/fixed jobs
stay on their actual owner. Build each base B_v by scheduling its fixed jobs
from the unchanged operational state, not from a manufactured empty depot.

An internal label is L = (r_v for v in V, U), where each r_v is a completed rich
schedule of whole jobs and U is the set of old free jobs still to reconstruct.
The initial label inserts a nominated missing root into an eligible B_v.
For a job j in U and an originally eligible owner v, a transition exists only
when the existing bounded native insertion oracle returns a completed route:

```
r'_v = NativeInsert(original_problem, v, r_v, j, original_phase_deadline)
U'   = U \ {j}
```

Other component routes are retained. Per-job old activity vectors remain
exact; global interjob event order may change through reconstructing jobs in a
different order. Each transition checks original route constraints, while full
cross-route transfers remain a separate final predicate. The bounded queue
retains limited job/receiver discrepancies; it is not exhaustive and its
ordering proxies are neither dominance rules nor physical feasibility proofs.

A publishable label must have U empty. A full-fleet activity map then proves
every old job is present exactly once with its original activity vector,
every fixed owner and accepted prefix is preserved, unselected routes remain
unchanged, and the new missing set is a strict subset of the original one.
Unchanged coupled-transfer verification, objective comparison and the final
absolute phase clock are also mandatory. Thus an inserted root with unresolved
old obligations cannot count as coverage, even if every partial route is
individually schedulable. Intermediate labels are search states only.

The first implementation eagerly chooses up to four owners/32 free old jobs
and shares 96 insertions/8,192 native probes across all attempts. Those are
engineering restrictions, not constraints of the routing problem or the
external CPU/time contract. The 13e pilot admits root insertions but completes
no old-job closure. Source inspection and reported closure exclusions motivate
lazy complete-owner expansion following a live failed old obligation, while
retaining root-attempt progress across improvements. That follow-up has not yet
established a benchmark benefit. No infeasibility or exact-search claim follows
from the current bounded reconstruction failures.
