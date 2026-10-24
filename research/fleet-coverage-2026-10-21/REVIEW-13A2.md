# Narrow actual-source audit: buffered column diagnostics / 13a2

Reviewer: coverage_safety. Source/hash/diff inspection only; no native runs,
builds/tests, Git, heavy result parsing or source edits.

Actual snapshot `work/fleet-coverage/candidate-13a2-source`:

- solver: `d380937b22d525d61698c8c05868d7950fe837ed16f665ec3237dc504609ba48`
- backbone: `22dc125a1ef3ae612e050ec3efc9804c66b7837810f6a7e2fe21e228416b3313`
- matcher: `9450b7b0719e72e9925fe3238ee61c606163322c338fee9001fd5c16bbaf5265`
- oracle: `3f6c711e00a028ec631b020820d16fa64f951257df9317732df9dac76da2c281`
- manifest: `a7620a0ad900f99bef52e2ae8edfc7fb09c6d5687964b347dd32ceea2ea9f6d9`.

The Rust paths are `engines/routeforge-v3/src/*` within that snapshot. The
isolated scratch `work/fleet-coverage/column_cover_v3_buffered/oracle_columns.rs`
has exactly the same oracle hash. Solver/backbone/matcher are exact 13a/12x.

Decision: **narrow source audit passed**. The complete formatted oracle diff
against actual 13a contains only two logging conversions: the lazy diagnostic
helper and final statistics logger now materialize the same JSON `Value` into
an in-memory `String`, then pass that string to `eprintln`. No field, value,
record location, newline policy, native call, trial order, cap, model, state,
deadline or acceptance rule changes. The lazy environment guard remains outside
Value evaluation/string allocation. This avoids piecemeal JSON formatting into
filesystem-backed stderr; it is not a claim about exact OS write counts or
measured speedup.

JSON string creation and stderr output remain inside the same configured
worker/phase wall clock. The existing final post-logging clamped-phase gate is
unchanged; no late candidate can bypass it. `candidate_ready` and pre-log clock
statistics retain their earlier caveat: they describe the state before that
last logging gate, not a separate final dispatch result. Cohort/native/master
and extraction/coupling/accounting reviews in REVIEW-13A remain applicable.

Root reported 13a's large pre-master diagnostics consumed its remaining phase
before any cover node was visited. That motivates this isolated I/O hypothesis;
it does not establish that its completed columns contain an improving cover.
Only the new matched native pilot and post-run replay/model/resource checks can
show whether buffering restores useful master search or changes coverage.
Those outcomes were pending during this source audit. No solver-math, coverage,
optimality or state-of-the-art claim follows from this output-only change.
