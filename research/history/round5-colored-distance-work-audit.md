# Scalar distance work in the bounded colored policy

2026-10-17. Source observations below explain what to measure next. They do
not establish which operation caused the completed screen's lower throughput.
The [quality decision](round5-colored-policy-quality-decision.md) preserves the
actual losing outcomes and ordinary counters.

The source parent is `results/competition-round5/large-colored-policy-package01`.
Its ordinary ELF is `f5b4099e…390d`. `src/localized_cvrp.rs:158–180` computes a
rounded Euclidean native edge from its cached points. The admitted integer
domain is guarded at1024–1029. Its route-cost vector stores totals, not an
all-pairs distance table.

`src/large_colored_certificate.rs:109–131` is stricter than that native edge:
each successful `colored_arc` reads canonical distance, rounds/checks its
integer weighted value, computes the native edge again and requires exact
agreement. Canonical synthetic travel in `src/travel.rs:126–146` uses hypot
and optional step rounding; a matrix model instead reads its matrix. The
colored policy admits the static synthetic domain only. Network's departure
memo stores temporal state; it is not a base-distance cache and must retain its
existing restoration guarantees.

The retained FILO2 source also calculates Euclidean distances; it does not
materialize an all-pairs distance matrix. Its `MoveGenerators` entries retain
some candidate-pair distances, and solution nodes retain predecessor-arc cost.
Those are specific reuse sites, not proof of a particular CPU advantage.
The ordinary Rust build binds opt-level3, thin LTO, one codegen unit and empty
rustflags. FILO2 metadata records `-O3 -march=native -flto=auto`; resolved CPU
features were not captured. Matching time/CPU allocations does not establish
identical compiler treatment or physical-host isolation.

The isolated `large-colored-atom-memo-v1` proposal retains one authoritative
uncached validator and one shared preparation/route-value body. Successful
weighted scalar atoms use symmetric job/depot identity keys in a4096-slot
direct map, with exact-key hits, explicit zero validity and collision eviction.
Two immutable borrows restrict reuse to one preparation. The memo disappears
before installation. A fresh preparation therefore cannot inherit stale
geometry, weight or problem identity from a previous request. Directed
feasibility edges, insertion witnesses, route state and whole moves are not
cached. Each hit and miss still invokes the real expiry callback first and
once; a miss retains the original validation/refusal sequence.

This scope avoids the dependency stamps a persistent controller cache would
need. It also allocates/fills its bounded table afresh. Its actual first finite
scope now passes110 selected Rust checks and five Python groups, including
ten new checks and all100 retained parent assertions. See the
[first QA](round5-atom-memo-first-qa.md). That correctness scope alone measures
neither speed nor ordinary route quality.

The proposed fixed-work check captures the exact request order and values
through the uncached provider on one bounded five-route fixture. Both arms
must replay the same list, verify every value and checksum, and use a fresh
memo per replay. Report logical requests, unique symmetric keys, raw validator
calls, hits and evictions separately. Initialization and replay wall times
remain separate; external single-core CPU covers the whole test process.
Two balanced arm-order blocks now complete under equal hard caps. The
[actual measurement](round5-atom-memo-fixed-work-result.md) retains identical
values and checksum,46.56% fewer raw validations and5.26–6.60% lower replay wall
on this fixture. Whole-process CPU0.03–0.04s is too short and coarse to establish
a reliable engine speedup. This does not attribute the full solver's throughput
gap. Full preparation, canonical scheduling and the whole producer need their
separate ordinary profile; fresh5k/10k route-quality comparisons remain needed.
