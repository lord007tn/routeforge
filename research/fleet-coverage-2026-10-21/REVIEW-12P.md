# Independent source audit of event-order candidate 12p

21 October 2026. Read-only comparison with immutable 12k, following the
[constraint contract](CONSTRAINT-CONTRACT.md). Scope: per-job event queues,
candidate nominations, complete-job/prefix preservation and the call immediately
after `Assignment::run` in construction. No production edits, native execution,
tests, builds, Git commands or large result parsing were performed by this
reviewer.

## Result

No material source-level accounting, constraint, custody, ownership or expiry
transaction defect was found in the reviewed experiment. It remains a bounded
sequence proposal; only runtime coverage and original-world replay can establish
an improvement.

- `preserves_event_jobs` compares the complete ordered `StopRef` vector for
  every old job, not merely a set or job count. The exact globally accepted
  prefix stays at the front. Each newly proposed job must be absent from the old
  route, genuinely eligible for that vehicle, and represented by its complete
  canonical block. Equality with the proposed/emitted per-job vectors prevents
  missing, extra, duplicated or reordered old activities.
- Queue construction copies the actual old suffix into separate per-job queues
  after copying the accepted prefix. A job spanning that boundary retains its
  prefix activities followed by its original remaining activity order. New jobs
  enter as whole canonical queues. Reordering across jobs is a search choice;
  within-job order and the accepted global prefix remain unchanged.
- The proposal starts at the actual last accepted activity departure/location,
  or the residual vehicle start/availability if no prefix exists. Initial loads
  are retained and prefix changes are applied to the capacity proxy. It does
  not construct an empty-depot substitute or reset observed cargo loading clocks,
  odometers, driver history or completed work.
- Candidate place/window/load/base-travel handling is a nomination proxy. The
  emitted object contains real activity references, so final rich scheduling
  chooses only legal actual places/windows and enforces every accepted capacity,
  cargo/passenger, service, exposure, driver, fuel, travel and route-limit
  constraint. Proxy failure is not an infeasibility certificate. Proxy omission
  of handover or weather delay cannot admit a violation because a complete rich
  schedule is mandatory afterward.
- Proposals use only pending jobs and existing immutable eligible-owner lists.
  There are at most 16 route lanes, 16 pending jobs per lane and 64 candidate
  trials. Original future allowlists remain unchanged. New work already served
  by an earlier accepted trial is removed from subsequent local proposals;
  every previously emitted old activity must remain in each new route.
- Each candidate is checked for event preservation before scheduling and again
  on the actual scheduled route. Only that vehicle's route changes in a cloned
  state. All other routes remain intact. The complete global missing set must
  strictly shrink and remain a subset of its previous value, and the existing
  full state objective must improve. No served required or optional work is
  evicted to make an insertion appear successful.
- Search uses a quarter of the caller's existing remaining interval, with a
  smaller nomination subinterval. Expiry is checked before rich scheduling and
  again immediately before committing an improvement. All normal exits restore
  the original deadline; an expired early return leaves it unchanged. Sorting
  and individual place/window scans are coarse clock sections, so this does not
  establish a universal hard completion deadline for arbitrary input sizes.
- Rich trial routes are freshly scheduled against the current route, without a
  cross-trial route cache. Accepted states can become the context for subsequent
  trials without stale cache reuse. Coupled transfer validation still belongs
  to the unchanged outer coordinator and original-world verifier; one inner
  route schedule is not a cross-route synchronization certificate.

The three new source regressions cover a genuine cross-job interleave where
both whole-job insertion orders fail, use of the second pickup window, unchanged
canonical problem/free allowlists, independent complete output verification;
capacity and nonmixed-cargo rejection retaining old work; and omitted prefix/old
activity plus already-expired repair rejection. Their driver calendar is present
but its forbidden interval does not bind the successful route. Separate native
driver/exposure/transfer tests remain necessary. Execution of these regressions
is root-owned and is not claimed by this receipt.

## Reviewed identities and invocation boundary

| Artifact | SHA256 |
| --- | --- |
| Scratch `work/fleet-coverage/coverage_backbone_event_order.rs` | `0b57d1a28c8ce548f07dbb54b34d26d02566a83a8469368aa5da991b418ac770` |
| Frozen formatted 12p `src/coverage_backbone.rs` | `40c873ceb0bb43fb30f7b49b687fa5251362e8eb9d31a883c60227d01855a886` |
| Unchanged 12k `src/pickup_matching.rs` | `73f8f6101a68cc6c49b7c4ad9927c0a80f61adf38fd0153b4df59fc969181653` |
| Unchanged `src/solver.rs` | `d67e06b83945d00d3ff5d9a70530d0a3d8e7e2c90c9a30d7fe973cb1cc0865b0` |

The frozen formatted production helper was re-read after reviewing the scratch.
This receipt covers the initial call after assignment inside construction. Moving
or adding a call later in solver repair requires an affected-caller deadline and
state-context review; it cannot inherit an unexamined budget guarantee.

Cleanup: no actionable slop found; no code changed. Checks here were source
diff, queue/index/state transitions, assertions by inspection and hashes only.
Full 5k–10k required coverage, exact model equality, fresh original-world replay
and matched CPU/time measurements remain independent requirements. This operator
does not implement wider unsupported future-capacity, thermal, statutory-rest or
transfer-network capabilities from the constraint contract.
