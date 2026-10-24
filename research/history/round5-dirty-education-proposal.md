# Next isolated hypothesis: education scheduling around changed jobs

This is a source-based proposal, not an implemented or measured improvement.
The round-five late matching neighborhoods pass correctness checks but their
canonical gains are small and their complete matched comparisons lose. The
original localized kernel's activate() keeps at most256 jobs and suppresses
re-enqueue for the transaction; local() performs at most two passes. A job
processed early can become interesting again after a later move. This source
mechanism motivates an isolated scheduling experiment; it does not establish
the main cause of the competitor gap.

Retain the existing guarded CVRP profile, move algebra, local width, family
policy, perturbation, acceptance and verified feasible-best publication.
Replace the capped active-vector/two-pass scheduler with a generation-stamped
dirty FIFO. Use N-sized needed/processed/queued labels and a pending bitset;
a256-entry FIFO is a staging buffer, with round-robin refill for overflow.
No dirty identity may disappear merely because the FIFO is full. Pop clears
queued status and snapshots the needed generation. Evaluate against current
owners, positions and loads, then mark only that snapshot processed. A change
during evaluation leaves a newer generation pending and permits re-enqueue.
Do not cache stale move costs or feasibility.

The first proposed global policy permits at most512 improve_vertex probes
per local call, matching the former maximum2*256, plus4096 invalidation marks
and the shared deadline. Record pending/truncated work explicitly. A finite
budget or stochastic family sampling prevents a claim of local optimality.
The first implementation may scope backlog to one call, provided discarded
pending work is counted. Avoid O(N) clearing on every ILS iteration by keeping
touched identities/epochs. Across rollback, advance epochs or discard private
bookkeeping safely; never reuse a processed stamp for an earlier physical state.

Invalidation must cover changed adjacencies, sequence/ownership fragments and
their reverse granular neighbors: jobj may depend on changed customerk because
j's static candidate list namesk. Reversal and tail moves affect the entire
changed fragment. Capacity-only changes can enable moves without changing a
candidate edge. Coalesce a resumable route-load event that marks current member
job IDs plus reverse-neighbor job IDs. Restart/coalesce to the newest route
epoch when membership changes during scanning. Pending route events must not
vanish when the FIFO becomes empty. Work budgets include invalidation work.

The independent oracle should exhaustively recompute each small deterministic
granular candidate's cost and feasibility before/after accepted mutations.
Every job whose tested candidate set changes must be dirty or pending in a
route event. When all tasks fully drain without interruption, an independent
full scan should find no remaining improvement in that tested deterministic
neighborhood. This is stronger than a second queue that mirrors the production
implementation. Queue ordering intentionally changes the original trajectory.

Required adversaries include a previously processed job enabled by a later
move; capacity-only enabling; reverse-neighbor dependencies; more than256
dirty jobs; long reversals/tails; rollback epoch reuse; partial invalidation
expiry; and zero-work/deadline floor preservation. Canonically replay accepted
moves and compare complete job multisets, loads, objective and owner/position
maps. Instrument probes, repeated unchanged work, marks, overflow/backlog,
per-family proposals/gains and per-iteration progress. Counts alone do not
attribute CPU time.

Freeze one source/policy across sizes before the same CPU4/30s nominal,
40s external wall/CPU/8GiB development protocol. Preserve all losses and
complete-cohort checks. Confirmation45/46/47/layout45 and dynamic101/103/107/109
remain untouched; no selection, deployment or superiority follows from this
proposal. Donor-affinity selection is a separate later hypothesis.
