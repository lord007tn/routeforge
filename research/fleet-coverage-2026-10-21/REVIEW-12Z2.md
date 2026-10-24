# Narrow source audit: targeted pending-first recreation

Reviewer: coverage_safety. Read-only source/hash/diff inspection; no native
tests/builds, optimizer execution, Git, heavy result parsing or source edits.

Prototype `work/fleet-coverage/pending_first_targeted/solver.rs`:
`c7692e471b4ccba89b9f9c462a167ca0f048b5b8b454d7177de1ecbbff9a2380`.

Actual snapshot `work/fleet-coverage/candidate-12z2-source`:

- solver: `db09b4946df4e7535adcb833a8d018fff1a4f792e6e518d7921d8fb6e23a7472`
- exact 12q backbone: `4febf7505e3baa5348558e5bd615b56d9692205544f8e45123e19f2be7022dc4`
- exact 12q matcher: `9450b7b0719e72e9925fe3238ee61c606163322c338fee9001fd5c16bbaf5265`
- manifest: `a4150b309a9b68356c9421e06064009c0c17ceb1c2ee700e2af3a81e2c4c2ed3`.

Decision: **narrow source audit passed**. Actual source differs from frozen
12z only in the seven-line targeted-selection block and one diagnostic field
line. Native insertion, whole-job destroy/repair, existing comparisons,
constraints, timers, counters and public coupled/original-world verification
are unchanged. The 12z reasoning and evidence limits remain in
`work/fleet-coverage/PENDING-FIRST-RECREATE-REVIEW.md`.

The original roulette draw and weighted operator selection execute first. On
even iterations with one through eight currently missing jobs, selection is
then set to existing operator 4. Odd iterations retain weighted choice; they
may also choose operator 4. There is no extra roulette draw, new destroy
implementation, larger removal cap or additional phase budget. Actual chosen
`op` still indexes the existing reward update, so reward follows the operator
that really ran rather than the discarded preliminary draw.

`targeted_pending` records that the targeted policy applied, not that the
preliminary roulette necessarily chose a different operator. The emitted actual
operator field resolves whether related ruin ran. `assigned_before_repair`
continues to count intermediate original roots, not restored old work or final
coverage. Failed/expired helper behavior and explicit displaced-job accounting
are unchanged. No forced vehicle owner or hidden witness is introduced.

This changes the adaptive search trajectory and can improve or worsen coverage
under the same budget. It makes related ruin available on eligible alternating
iterations; it does not prove an effective release, a successful recreation or
a specific root cause of the 10k misses. Root-owned focused validation and the
matched pilot/post-model checks were pending/running when this receipt was
written. No measured performance or coverage conclusion follows from source
approval.
