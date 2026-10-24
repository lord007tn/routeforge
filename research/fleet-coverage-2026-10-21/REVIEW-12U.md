# Independent nomination and corrected 12u2 source audit

21 October 2026. Read-only review of scarcity nomination v5 and actual immutable
`candidate-12u-source` / corrected `candidate-12u2-source`, compared with 12t.
Active solver, matcher and backbone matched the corrected snapshot at review
time. No native execution, tests, builds, Git commands or large result parsing
were performed by this reviewer. No production source was edited.

No material source-level conservation, owner, candidate-bound, deduplication or
expiry defect was found in the final production change. One incorrect test-only
distance expectation was found before execution completed and reported to root.
Root's native run independently failed that assertion; the failed snapshot/log
were retained. The corrected snapshot changes only the two expected test costs,
not the production algorithm.

## Exact integration and new nominations

The source change from 12t consists only of a destination-pair helper, bounded
proposal ordering/deduplication and the seventh physical regression. The entire
fixed-job, global expected-map, insertion, transaction and transfer-check region
is byte-identical to 12t. The outer repair wrapper is also byte-identical, as are
the solver and 12q matcher. The retained-global-order filter, nested deadline
restoration, all-exit scheduling delta, strict missing subset and final clock
guards are unchanged. No event-beam code, new owner restriction or model edit is
introduced.

The helper uses at most eight genuine destinations from each blocker list and
enumerates unique actual owner pairs, beginning with rank pairs `(0,0)`, `(0,1)`,
`(1,0)`, `(1,1)` before later diagonals. Empty lists are safe in the helper; its
caller checks both lists nonempty before indexing the resulting pair vector.
Same-recipient pairs remain eligible nominations: individual compatibility
cannot establish their joint capacity/cargo/time feasibility, which remains a
mandatory rich transaction check. It would be incorrect to exclude all such
pairs because a larger recipient may validly carry both jobs.

For a cohort lane with at least two blockers and two destinations each, the
first three double-move rounds expose `(0,0)`, `(0,1)` and `(1,0)`. With at most
eight lanes, these three configurations per lane fit before the 32-configuration
/64-trial cap, unless the inherited clock expires. Each emitted configuration
gets adjacent `urgent=false,true` entries; the cap is checked for two free slots
first, so truncation cannot emit just one ordering variant.

Canonical move maps are sorted by job ID for per-generation deduplication,
alongside the target owner and pending job vector. Moved job identities remain
distinct and explicit; this is not deduplication by owner count alone. Dedup
resets after a committed improvement because nominations are rebuilt against the
new actual state. No stale across-state rejection or hidden owner lock is added.
For generated maps, each recipient receives at most two moved jobs; the existing
insertion helper already considers their incoming order and reverse.

This remains a bounded neighborhood. Different ordered destination lists can
make a rank-cross pair use the same actual vehicle, and later useful pairs or
other blocker combinations may remain outside the cap. Both variants being
emitted does not guarantee both are tried before expiry or a prior improvement.
No complete assignment, infeasibility or coverage guarantee follows from this
nomination ordering.

## Physical regression and corrected costs

The seventh regression uses a valid original fleet with observed custody and
accepted prefix retained. Two missing jobs require the sole remaining dedicated
vehicle. Its two movable jobs can use general recipients that already carry
one early pallet each. At capacity two, moving both to the same best recipient
must fail without altering the original fleet; splitting the destinations in
either direction produces complete independently verified coverage. At capacity
three, the same best recipient can validly carry both. Both urgency modes and
adjacent two-entry proposal chunks are asserted, and Search schedule deltas and
unchanged model bytes are checked.

The original assertion incorrectly required 22 metres in both split directions.
The source geometry gives 20 metres for `(job2 -> owner1, job3 -> owner2)`:
8 metres on the source, 2 on recipient1 and 10 on recipient2. The reverse split
gives 8 + 4 + 10 = 22 metres. Corrected 12u2 uses these direction-specific
expectations. The only source difference between frozen 12u and 12u2 is this
test loop/expected distance. No passing native test or benchmark is claimed by
this review; execution and coverage qualification remain root-owned.

| Reviewed artifact | SHA256 |
| --- | --- |
| Frozen v5 prototype, including original test assertion | `df87105086d1a0936dd123b8947478ea822415d170b3c62e1dcefae6cae9bc7f` |
| Initial 12u backbone, retained failed fixture | `35bdcadad5006b94472198786ae897fa835bb193cf2fc6b34646d8edd1459356` |
| Corrected 12u2 `SOURCE-MANIFEST.json` | `c4e722a0f9c21569830337730f7d1fde0645f5776197e0d5ee9d7e4388059c3f` |
| Corrected 12u2 `src/coverage_backbone.rs` | `a93e3ad7235ee004529f4461beb90b023d2fce7d12d7b8e239773f7e0d808ad5` |
| Unchanged solver | `35ef0c6330f164082006cb6019678f3734dea1e5762a6f9fa42fe94c481cbeac` |
| Unchanged 12q matcher | `9450b7b0719e72e9925fe3238ee61c606163322c338fee9001fd5c16bbaf5265` |

Cleanup: no actionable slop found in the corrected production diff. No code
changed. Native tests, Clippy, source/build guards, exact original model
identity, complete required coverage, dispatchability, fresh original-world
replay and matched CPU/time qualification remain independent requirements under
the [constraint contract](CONSTRAINT-CONTRACT.md).
