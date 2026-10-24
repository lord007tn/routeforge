# Source audit: actual 12x column-cover composition

Reviewer: coverage_safety. Read-only source/hash inspection; no native work,
tests, builds, Git, heavy result parsing, or production edits.

Actual immutable snapshot: `work/fleet-coverage/candidate-12x-source`.

| File | SHA256 |
| --- | --- |
| `src/coverage_backbone.rs` | `22dc125a1ef3ae612e050ec3efc9804c66b7837810f6a7e2fe21e228416b3313` |
| `src/oracle_columns.rs` | `d7013aea3ed046699e489cfb89bc4993e2dbaa292b60c1d91977e2d1595fed78` |
| `src/pickup_matching.rs` | `9450b7b0719e72e9925fe3238ee61c606163322c338fee9001fd5c16bbaf5265` |
| `src/solver.rs` | `d380937b22d525d61698c8c05868d7950fe837ed16f665ec3237dc504609ba48` |
| `SOURCE-MANIFEST.json` | `a2a72a2a94b35101e521e869f96be1a508167a3da6bb32608100e64104b8120b` |

The four Rust paths above are relative to the snapshot's
`engines/routeforge-v3`. Root's frozen compilation guard remains responsible for
binding all compiled dependencies and tests to the actual executable.

Decision: **actual-source audit passed**. The backbone restores exact 12q after
removing only its new module and export. The matcher is byte-identical to 12q.
Removing only the three-line guarded `repair_columns_until` call restores exact
12q solver source after newline normalization. No later scarcity/beam/exchange
experiment is introduced by this composition.

The formatted oracle module was checked against frozen column-cover v2
`a917d567...710987d`. Source token differences consist of trailing commas,
expression-closure braces introduced by formatting, and test-import ordering;
the critical queues, reservation limits, recomputed-mask/global accounting,
transfer veto and final absolute-clock gates were re-read in the actual source.
Its scoped prototype review is
`work/fleet-coverage/COLUMN-COVER-V2-REVIEW.md`; v1 math and constraint authority
are in `COLUMN-COVER-REVIEW.md`. Those reviews approve source safety, not route
quality or benchmark gains.

The actual caller is inside the existing `jobs > 16`, `max_iterations > 0`,
unexpired branch. It runs only while `current.unassigned` is nonempty, immediately
after the pre-existing `rich_until` calculation and before `rich_improve`.
`rich_until` remains the original absolute phase end clamped to the worker
deadline. The column wrapper clamps to that same end, restores the worker
deadline, and checks the clamped end after diagnostics. No fresh external phase,
additional worker, larger time limit or owner-lock input is created. Downstream
rich/granular/ALNS work sees the same original deadlines and accounting.

All selected old jobs must survive in a complete disjoint native-column cover.
Full global job/activity/owner conservation and strict missing-set improvement
are rechecked before commit, fixed/onboard/carry/accepted-prefix jobs remain
owned, and declared transfers are verified on the full trial fleet. Original
world replay remains the public dynamic boundary's responsibility. Generation
or master caps/deadlines leave the incumbent or completed admissible columns;
no partial cover is published and unknown is not physical infeasibility.

The eight-owner regression specifically establishes native column availability
and a **manually selected** complete cyclic witness admitted and independently
replayed within 96 insertion calls. It does not prove the 100,000-node master
discovers that eight-owner witness. The existing four-owner regression exercises
full run/master selection. The eight-owner co-located hub is a meaningful
physical constraint case, not real-road speed/coverage evidence.

Root reported focused native tests, strict Clippy, source guards and release
build passed, then began the matched serial cold2 pilot on CPU4/one worker with
unchanged inputs and 20s configured/30s inclusive budgets. Those are root-owned
execution statements; this reviewer ran none. Benchmark coverage, replay/model
audit, resource metrics and any final selection remain unknown in this receipt.
No full-coverage or state-of-the-art claim is made.
