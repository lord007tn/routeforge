# Empty-vehicle release diagnosis on the saved 12q cold plan

21 October 2026. This is separate analysis, not a benchmark arm, cold hint or
production solver improvement. The public scheduler from immutable 12q tests
moving one whole free old job to an actually empty eligible vehicle, then
inserting one missing balanced pickup/drop job into its released source route.
All retained old activities keep their global order. Acceptance requires exact
whole-plan conservation and full residual replay, including declared transfers.
The author and independent source reviews are retained under
`work/fleet-coverage/diagnostic-empty-owner/` and
`work/fleet-coverage/empty_owner_independent_review.md`.

The first source did not compile because the report macro exceeded Rust's
default recursion limit. The source and failure log remain. A compile-only
recursion-limit adjustment passed six tests, strict Clippy and release build.
Its run completed analysis but spent excessive time writing tiny unbuffered
JSON fragments through the Windows-mounted filesystem. Root terminated only
the process whose resolved executable matched this diagnostic. Its partial
report is explicitly retained as `diagnostic-empty-owner-12q-10k-incomplete-v2.json`;
it is invalid JSON and supplies no result evidence. The final v3 delta wraps
the exclusive output file in `BufWriter`, propagates serialization/newline
errors and flushes before completion. Six tests, strict Clippy, release build,
source/lock guards and independent delta review passed again.

The completed v3 analysis used 3,411 ms of its separate 30,000 ms analysis cap,
with 320 ms setup, no expiry or unknown scheduled attempts. Only vehicle index
0 was factually empty. The complete inventory contains 1,546 compatible movable
old-job cases: 791 had no compatible supported pending job on the source owner;
618 relocations failed rich scheduling; 137 relocation cases on 18 distinct
source owners exhausted their supported pending insertion positions. The 618
failed relocations leave their downstream gaps unvisited rather than claiming
those gaps physically failed.

There were 72,326 native schedules, including 71,434 pending gap trials. Every
gap trial failed local rich scheduling: 58,075 cargo-mixing failures, 12,652
combined time-window/fuel-classified failures and 707 exposure failures. The
classification name does not establish active fuel constraints; the large input
omits fuel. No candidate reached the full residual replay stage, so there is
no paired recovery or newly verified full-fleet witness. No missing job was
removed and the saved model remained byte-bound and unchanged.

The completed report and a separate binding receipt are under
`results/fleet-coverage-2026-10-21/published/diagnostic-empty-owner-12q-10k-v3.json`
and `diagnostic-empty-owner-binding-v3.json`. The latter independently matches
the retained cold result, compiled source and executable hashes. The diagnostic
itself cannot certify original observation/cold provenance from ReplanResult
alone; its residual replay authority is distinct from original-world replan
verification. The report deliberately exports no warm-seed route vectors.

This negative result concerns only one-job release followed by preserved-order
pair-gap insertion under the bounded scheduler. It supports investigating larger
owner cycles and whole temporal cargo-conflict groups. It does not prove that
every such larger move is necessary or that the routing instance is infeasible.
