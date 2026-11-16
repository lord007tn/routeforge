# Parent recreation captures: activation and owner-scope diagnostic

Preregistered before execution, 2026-10-18, from base `176b1d7a`.
The preceding two-for-one component had no accepted move at any nominated
constructor frontier. This experiment observes actual parent proposals before
education. It does not retune that component's failed gates or claim a speed
winner from a new set of states.

## Fixed inputs and captures

Use the fresh archive
`results/competition-round5/tour-search/proposal-capture-ghent2-01`.
Copy the original canonical Ghent2 5k/10k problems, exact compact inputs and
actual constructor rows from `two-one-ghent2-01`. Bind them to the original
hashes, supplied 110 physical owners, constructor costs 150501/265303 and
pure-CVRP certificates. Recheck original business identities and feasibility.
No competitor output, selected improved plan or optimized candidate solution
is an initializer. The later captured parent states are diagnostic inputs,
not warm starts for a cold solver comparison.

The manifest is `proposal-capture-v1`, with fixtures in 5000/10000 order,
`seed=70`, `successful_commits=16`, `max_attempts=256`, `root_cap=64`,
`edge_cap=512`, `neighbor_width=8`, `probe_width=8`, `accept_limit=32` and
`parent_guard_seconds=300`.
Start the unchanged `routes-local` parent from each constructor, including
its existing initial education. Retain the first 16 successful checked
recreation commits, regardless of cost, later basin acceptance, eventual
rollback or whether a diagnostic neighborhood is active. Count every retry
and preserve its RNG transition. Do not substitute later favorable commits.

Capture immediately after the checked recreation commit and protected-best
observation, before ordinary local education or any recent-vertex consumption.
Continue the existing parent education, periodic wide phase, chain batch,
basin acceptance/rollback, queue and RNG between captures. The observer has no
RNG draw, probe, move admission or algorithmic decision. It derives changed
jobs from old/new physical rows; it does not enable the parent's optional
recent-vertex tracker. That tracker remains `None` before and after capture.

There are exactly 32 declared captured states over two datasets. At most 256
attempts and a nonbinding 300 s guard are allowed for each parent collection.
An expiry, observer error, missing capture or unknown terminal state is a
retained failure, not permission to change seeds, increase bounds or retry in
the same archive. A successful stop must explicitly identify reaching the
registered capture count; an elapsed guard is not a successful stop.

## Parent noninterference and immutable capture evidence

Retain attempt ordinals, committed/retry status, capture indices, and RNG
before/after each attempt. For every snapshot retain its attempt link,
retries since the prior snapshot, completed-basin count before the proposal,
pre/post cost and best cost, RNG transition, original committed owner mask,
exact changed owners, full pre/post-commit physical rows and exact changed-job records.
Each changed record contains old/new owner, predecessor and successor,
including depot `0` at route boundaries.

Independently replay both complete physical states and require all changed
owners to belong to the committed region. Check coverage, physical owners,
capacity, original rounded metric and both costs; recompute the complete
changed-job set. A moved job can be changed by ownership alone even if its
adjacent customer IDs are unchanged. Derive the best update from the exact
protected-best rule, rather than assuming every proposal improves the floor.

After both full collections, rerun each same real input in sentinel-only mode
to the same 16-success/256-attempt cutoff, without intermediate route clones
or serialization. Retain two `PROPOSAL_NONINTERFERENCE` records comparing the
terminal working, protected-best, accepted-basin, queue/cursor, RNG, deterministic
statistics and entire attempt sequence. Require no guard expiration and exact
agreement; elapsed times are excluded. This is a sentinel-only control, not an
uninstrumented production run. A regular depth-2 versus depth-4 capture
fixture must additionally preserve the earlier captured prefix, attempt
links and RNG transitions. Test-only RAII/TLS scope must clear observation
state on return or error. No stale callback or capture limit may affect a
later run. This is a noninterference check for the observed bounded parent
trajectory, not a claim of identical elapsed time or production throughput.

Emit and retain both parent capture records before any diagnostic probe.
Complete both sentinel-only controls before alternative kernels. Serialize
shared geometry and perform analysis only after parent collection ends.
Diagnostic results must never feed back into the parent.

The retained stream has two `PROPOSAL_CAPTURE` records, then two
`PROPOSAL_NONINTERFERENCE` records, then two `PROPOSAL_GEOMETRY` records and
32 `PROPOSAL_DIAGNOSTIC` records grouped by dataset. The second geometry record
precedes its dataset's 16 diagnostics. Captures use `observation=all_commits`,
`successful_commits=16`, 1-based attempt ordinals and 0-based capture indices.
Only `successful_commit_cutoff` is successful. Each snapshot includes full
working pre/post rows and the checkpoint of best/basin rows, dirty-owner
state, queue, cursor, route versions and every nonclock `RouteStatistics`
field. Derive that field set from captured `src/route_descent.rs`, excluding
exactly `geometry_ms`, `constructor_ms` and `search_ms`.

## Source-bound neighbor graph and deterministic activation

Retain one complete `Candidates.neighbors` array per dataset, including depot
query row `0`, all customer rows and up to 32 nearest customers per row.
Preserve the production ordering by exact rounded integer distance, then
customer ID. Exclude the depot as a candidate and exclude a customer's own
ID. Reverse incoming rows are source-ID ascending over **all 32** candidate
entries, matching `Queue::new`; they are not reverse edges of only the first
eight entries.

An independent nearest certificate is mandatory. Its schema is
`proposal-nearest-certificate-v1`, with `complete=true`, `width=32`,
`checked_rows=N+1`, `tie_policy=rounded-integer-distance-then-job-id`, exact
problem/neighbor file SHA256, verifier source SHA256, a nonempty method and
empty errors and `dense_distance_matrix_allocated=false`. Bind the verifier
source to the preflight copy. Record its Python/NumPy versions. A source hash
alone is not a nearest-ranking proof.
The root's independent reference checks all rows with integer distances and
complete rounded-distance ties using bounded row memory; no dense matrix is
required. This work is outside diagnostic arm timing.

For each capture, sort the exact changed customer IDs and retain the first
64 as roots. Record the total recent count and whether roots were truncated.
Visit offsets 0 through 7; for each offset visit roots in ascending order,
then that root's outgoing neighbor and incoming neighbor at that offset.
Canonicalize each customer pair, deduplicate by first occurrence, and stop
at 512 edges. Preserve the actual retained forward/reverse lists, cap state,
ordered edges, shared edge costs, endpoints and two directional slots.
These real registries contain customer endpoints only. Do not add terminal
owner descriptors, extra synthetic jobs or data-dependent widening.

An empty changed set or a drained registry remains an ordinary retained
observation. Caps and missing reverse entries are explicit; do not describe
the resulting graph as exhaustive over all customer pairs.

## Two separate postcapture questions

First, run one `full`/`direct`/`compact` two-for-one triple on a fresh copy of
each captured state and its identical registry. Use the already declared
fixed-order operator, current-capacity admission, stable slot ties, checked
transactions, a 32-accept cap and nonbinding 300 s arm guards. Retain all 32
triples and every selected prefix, including zero-accept results. Independently
check the best feasible nominated move, slot/delta, affected owners, exact
rows, cost and exhaustion/cap status, then replay against the original
canonical problem. Charge each arm's cold state/cache/index setup, selection,
updates, apply, trace and final replay. Record common capture/geometry/
activation setup provenance outside arm comparisons and retain whole-process
resource measurement. Capture and arm clocks are retained; geometry and
activation do not have separately measured stage clocks.

Use the existing cyclic arm order indexed by the 0-based capture index:
`full,direct,compact`, then `direct,compact,full`, then `compact,full,direct`.
Sixteen captures do not exactly balance three orders; this is an availability
study without a speed comparison gate.

There are no repetitions here. Arm timings are descriptive availability
measurements; this stage has no repeatability or speed-promotion gate. It
does not replace the old constructor comparison or authorize cherry-picking
active captures for a favorable pooled result.

Second, probe the existing parent `Search::probe_scoped` on exactly the same
first-64 roots, at width 8, separately under the captured recreation-owner
mask and under `None`. Each comparison uses identical captured routes and
fresh state/caches, with the same existing operator families and spare-owner
rules. No probe is applied and no diagnostic changes the capture. Require
explicit completion without deadline expiration; a deadline-induced `None`
must not be counted as a drained neighborhood.

Retain each root's selected delta, operator kind, physical owners, replacement
rows and predicted whole-state cost, or an explicit no-improvement result.
Independently check coverage, capacity, strict signed improvement, original
metric and owner-mask membership. Report masked/unmasked choices and actual
outside-mask owners, distinguishing a strictly better excluded move from a
cost tie. This measures the bounded parent probe's owner restriction, not
global optimality, the full two-for-one neighborhood or the eventual quality
of committing a different search trajectory.

## Provenance, retention and decisions

Production CLI, native algorithm and production executable remain unchanged;
all observation and component access is `cfg(test)` only. Capture the exact
release test executable, successful optimized build metadata, Rust/Cargo,
protocol, pure validators, tests, preparation/launch/finalization and geometry
reference sources, original inputs, constructors, manifest and certificates.
Verify original/copied bytes before work and after completion. Preserve the
production executable identity and all failed QA/preflight attempts.

Root alone executes serialized on CPU4, one worker, through durable detached
supervision. Bind the exact command, manifest, test binary, environment,
process identities and GNU wall/user/system/RSS receipts. Require terminal
state and absence of the original owned process group before finalization
writes or another workload. Retain complete stdout/stderr even if capture,
analysis or independent replay fails. Never overwrite an interrupted root.
Require exact complete archived files against staged Git blobs separately.

Any missing capture, incomplete probe, noninterference mismatch, equivalence,
resource, identity or original-model replay failure blocks inference and
integration. A complete diagnostic reports activation/active/drained counts,
capture retries and parent-scope exclusions across **all** 32 states. No
observed result automatically promotes a controller or changes a prior gate.

The pure evidence module validates complete capture/attempt sequences, exact
changed-job and neighbor-derived registries, independent nearest-certificate
bindings and selected parent probe family shapes, masks and physical costs.
The original two-one checker independently enumerates the nominated best
feasible slot, stable tie and every committed prefix for each component arm.
Selected parent probe admission does not establish global neighborhood
optimality or a better final route trajectory.

Only a separately reviewed hypothesis could justify an opt-in controller.
Before its evaluation, register a fresh matched 30 s, CPU4, one-worker,
8 GiB six-outcome cold screen on both sizes against the unchanged Rust parent
and fresh FILO2 controls, preserving constructors and all failures. That is
not implemented or preregistered by this capture protocol.
This capture study establishes no FILO2 win, rich passenger/cargo feasibility,
road or dynamic performance, or 10k-vehicle result.
