# Staged assignment: independent source review

Final reviewed composition: `coverage_backbone_12m.rs`, SHA-256
`26701272AB806DE4B1A822207920A94AA0E9A76747C6544EBA2990C3219D651C`.
The staged methods/tests were first reviewed in `coverage_backbone_staged.rs`,
SHA-256 `8FA8083868AA6D799AEFA0EB647FC690B3C08488DCFAAADDB25B7A796AEAC1B9`.
Source only: no compilation, test execution, benchmark, or large input parsing.
No cache identity, whole-parent accounting, lost-obligation, or final-composition
correctness blocker found. Native validation and matched-budget coverage remain
pending.

## Final integration boundary verified

The initial staged scratch was based on non-strict 12i2. That integration risk is
resolved in final **12m**, which transplants only the staged Assignment changes
and their tests into immutable frozen **12k** (SHA-256
`4FEBF7505E3BAA5348558E5BD615B56D9692205544F8E45123E19F2BE7022DC4`).

Independent source-span comparisons after newline normalization establish:

- All source before Assignment, and `construct`, exactly equal frozen 12k.
- Assignment fields and original methods before the new share method exactly
  equal frozen 12k.
- New `share`, staged `run`, and the added regression module exactly equal the
  already reviewed staged scratch.
- The selected strict `>=` Hall-deficit guard remains present.
- No source-anchor or spatial-rewiring helper is present.

There are no changes to Block/Anchor facts, canonical model, original owner
eligibility, graph matching, transfer/scheduler/ingestion contracts, or deadlines.
The external pickup matcher is separately controlled and frozen by the root
agent; this audit verifies the backbone composition and makes no new execution
claim about that external module.
## Cache identity and reassignment

A cache key remains `(immutable_path_id, vehicle_index)`. Every successful share
appends a fresh compound Path and stores its complete rich-scheduled route under
that new ID. Existing Path records and operational `initial.routes` never change.
A member's stop sequence, vehicle prefix, problem and travel snapshot therefore
remain fixed for the lifetime of a cached entry. An old parent's cached failure
cannot alias the newly combined sequence.

A successful share replaces one active owner entry with a compound containing
both the former active path and the complete newly shared parent. The former
path ID remains immutable, but is no longer separately active. Later augmenting
reassignment moves the compound whole and schedules against the destination
vehicle's own original operational prefix. It does not copy the source vehicle's
accepted prefix, and does not restrict the compound to its first successful
owner. A failed share changes neither paths, owner entries nor cache records.

Final cache removal is safe under the ordinary matching invariant that an active
path has one owner. Every owner entry is established only after a successful
cached admission or the new share's explicit successful route insertion. If
expiry interrupts a search before commit, the prior active entries remain.

## Whole-parent and required-job accounting

The first stage tries whole original paths. Failed originals are then shared
intact before decomposition; only still-unshared parents enter `split`.
Original selected paths have disjoint job sets, and `share` explicitly rejects
any duplicate job in the union before scheduling. Splitting is called on failed,
unowned paths, so it cannot publish an assigned parent alongside its children.
Individual canonical jobs and within-block activity sequences stay whole.
Sorting blocks may propose a different order, but the full scheduler must admit
that complete order before it becomes active.

The definitive pending set comes from `initial.unassigned`, not the staging
queues. Final accounting subtracts only jobs actually present in emitted routes.
An unsupported split piece, failed child, unvisited parent after expiry, or failed
share therefore remains explicitly unassigned. Previously assigned operational
work is retained in the unchanged initial routes. A short or expired stage cannot
manufacture full coverage by forgetting its remaining queue.

Each share uses `Search::coverage_candidate`, so rich-scheduler calls are counted
and bound by the existing construction deadline. The stage does not extend that
deadline. Physical route admission, original-world replay, cross-route transfer
coordination and required-coverage checks remain distinct and necessary.

## Regression quality and remaining measurement

The new source tests exercise meaningful adverse cases:

1. A directed closure makes the first parent leaf fail when shared alone; the
   complete parent supplies the detour needed before the next tight window.
2. A late middle delivery makes the whole share fail; active owners, path count,
   cache size, explicit missing parents and replayable prior work remain intact.
3. A successful compound moves to another free eligible owner when scarce work
   needs the first vehicle. The destination route omits the first vehicle's
   accepted marker while that marker stays on the actual first vehicle.

They also assert independent verification, original model immutability and free
future owners where relevant. These are inspected test definitions, not passing
native test evidence. The whole-first ordering may spend time differently or
reduce useful early leaf search, so same-budget 5k/10k cold measurements are
required; the accounting proof alone does not establish a coverage gain.