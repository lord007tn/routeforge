# Search architecture change — 2026-10-17

The user requested a different approach after repeated losing variants. Stop
incremental canonical-cache and colored-move experiments. Their evidence stays
in place; the published default engine remains unchanged.

The static certificate screen was interrupted at the user's request while
copying source, before any optimizer row was dispatched. Its retained receipt
contains no completed rows and no dispatch attempts. The KeyboardInterrupt is
a cancellation, not a quality or performance result.

The next implementation is `engines/route-master`: strong existing search
engines supply candidate routes, and an original vehicle-aware Rust restricted
master combines them. Existing rich scheduling and final replay remain the
admission authority. Existing route-pool modules were limited to small guarded
profiles and interchangeable fleets; they cannot represent this general pool.

First validation is an independently known combination that improves both
donors, explicit physical-vehicle conflicts, rejection of stale/invalid routes,
rich whole-job constraints, and sparse large identity cases. The first native
integration is PyVRP's already-installed warm-start API. It does not require
modifying PyVRP's search implementation. A matched comparison follows only once
the complete composite pipeline fits one budget. Saved-plan mixing does not
count as a competitor win.

The first implementation and native integration are now verified in
the new crate (`../../engines/route-master/verification/README.md`). It improves both
donors in an actual400-stop road-data recombination smoke. Equal-budget5k–10k
and moving/onboard dynamic superiority remain unmeasured for this architecture.
