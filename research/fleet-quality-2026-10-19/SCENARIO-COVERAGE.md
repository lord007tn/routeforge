# Mixed scenario coverage, 19 October 2026

Evidence scope clarified 20 October 2026; the original inventory counts below
are retained.

The [final 10b comparison](RESULTS-2026-10-20.md) covers all 94 jobs in both 200
arms and all 2,428/4,853 jobs in the larger warm arms. Its larger cold arms remain
partial at 1,755/2,428 and 3,568/4,853, versus baseline 956/2,428 and 1,380/4,853.
Both large actual residual inputs have separate successful feasibility proofs
below. These cold omissions are search failures, not input infeasibility. Final
5k cold coverage remains below the historical 05b count of 1,860, while final
10k exceeds 05b's 3,008; see the [retained ledger](EXPERIMENT-LEDGER.md).

The exercised-feature inventory below describes **original constructed
full-world witnesses**, not cold optimization results or competitor wins. The root
executed native scheduling and independent replay for all three original
witnesses and their updated full-world witnesses. Those schedules start at time
zero. The inventory table uses only the original witnesses' saved emitted visits;
it does not establish actual residual feasibility or feature use in later cold
outputs. The separate residual proof outcomes are recorded below.

Source distances are the original Loggi-n1001-k31 symmetrized road matrix from
metropolitan Rio de Janeiro, converted from 10m units. Speed, congestion, rain,
closures, people, consignments, driver availability and execution observations
are synthetic. There are 1,001 road nodes: 10,000 activities repeat orders there,
and do not represent 10,000 unique road locations.

| Original constructed witness | 200 activities | 5,000 activities | 10,000 activities |
|---|---:|---:|---:|
| Vehicles / atomic jobs | 18 / 93 | 150 / 2,427 | 300 / 4,852 |
| Used road nodes, including depot | 108 | 1,001 | 1,001 |
| Served four-activity jobs | 7 | 73 | 148 |
| Served exposure-limited cargo jobs | 39 | 1,161 | 2,337 |
| Served passenger jobs | 54 | 1,266 | 2,515 |
| Jobs offering multiple windows | 93 | 2,427 | 4,852 |
| Compatible mixed-cargo onboard prefixes | 1 | 69 | 144 |
| Routes serving both passenger groups in separate onboard periods | 3 | 25 | 50 |
| Incompatible cargo / mixed-passenger prefixes | 0 / 0 | 0 / 0 | 0 / 0 |
| Capacity-saturating seat / pallet visits | 18 / 6 | 400 / 175 | 800 / 350 |
| Refuels / fuel added | 3 / 56.7L | 0 / 0L | 0 / 0L |
| Driver handovers, each lasting 60s | 1 | 1 | 1 |
| Parked-wait overlap with forbidden driver intervals | 1,200s | 7,800s | 15,000s |
| Emitted road-closure waiting | 250s | 250s | 250s |
| Transfer endpoint visits, one synchronized physical handoff | 2 | 2 | 2 |
| Unassigned jobs | 0 | 0 | 0 |

Evidence: 200 inventory (`../../datasets/fleet-quality-2026-10-19/mixed-200-attempt01/inventory.json`),
5k inventory (`../../datasets/fleet-quality-2026-10-19/mixed-5000-attempt01/inventory.json`),
10k inventory (`../../datasets/fleet-quality-2026-10-19/mixed-10000-attempt01/inventory.json`).
The corresponding directories retain `problem.json`, `seed-order.json`,
`calibration.json`, `witness.json` and source hashes in `manifest.json`.

The declared constraints and what this evidence establishes are:

| Constraint | Declared model and observed witness coverage | Limit of the evidence |
|---|---|---|
| Heterogeneous free assignments | Six repeated capability roles; 3/25/50 vehicles per role. Job/place owner allowlists are absent. Capacities distinguish kg, seats and pallets. | The witness uses a supplied reference-based route order. This is not evidence that cold search finds those assignments. Kg capacity did not saturate in these witnesses; seat and pallet capacity did. |
| Passenger eligibility and nonmixing | Male-only, female-only and nonmixed buses; the alternating-group route counts above show valid sequential reuse rather than a permanently separate fleet for each group. | Zero mixed prefixes concerns the emitted witness; it does not prove every possible arrangement is feasible. |
| Cargo identity, compatibility and refrigeration | Chemical/food and chemical/parcel incompatibilities coexist with permitted food/parcel mixtures. Dedicated cold-compartment orders restrict eligibility; declared maintained 3–6°C satisfies acceptable 2–8°C. | These are declared capabilities, not temperature measurements or refrigeration-failure telemetry. |
| Cargo lifetime, distance and ride limits | FIFO cargo bounds use constructed onboard travel plus loading, waiting and unloading, with 25% plus 60s/100m slack. Passenger ride limits use pickup departure to drop service start. Native replay checks the limits, including the original cargo lifetime through the transfer. | The inventory counts constrained jobs; it does not report measured utilization distributions or prove every bound is tight. Cargo and passenger clock conventions differ deliberately. |
| Multiple windows, service and partial quantities | Every original activity has positive service. Regular jobs offer a 600s interval and a later alternative; four-activity cargo jobs have two pickups and partial deliveries. | Offering two windows does not establish that both alternatives were selected or explored by an optimizer. |
| Drivers and synchronized custody | Saved handover visits run from 0s to 60s. Selected calendars forbid 600s work periods. One 30s direct transfer requires distinct vehicles at the same facility and handling interval. | Calendar overlap is temporal overlap, not attribution of all waiting to a calendar. This is not statutory rest compliance, driver repositioning or arbitrary split/merge transshipment. |
| Roads, fuel and live conditions | All travel uses the retained road matrix. Baseline congestion/rain multipliers and a directed closure affect emitted timing. Fuel is exercised by the 200 smoke's dedicated refrigerated role. | Durations and conditions are synthetic. Large cases omit fuel; no live Google/GPS/weather integration or road-provider accuracy is established here. |

The generator enforces 8–16h shifts and rejects a constructed route exceeding
14h rather than extending the horizon. See the pinned
[scenario construction](scenarios/README.md) for calibration and capability rules.

The live update observes the actual emitted handover and two depot pickup
activities, parks that vehicle until `now_s=180`, and retains driver, quantity,
pickup-clock and odometer evidence. Exactly two original jobs acquire
custody/prefix restrictions; the original future-assignment-free fractions are:

| Update manifest | Free fraction | Capacity change on vehicle-2 | Unobserved parcel redirect |
|---|---:|---|---|
| 200 (`../../datasets/fleet-quality-2026-10-19/requests-200-attempt01/manifest.json`) | 97.84946% | `[18kg,0 seats,3 pallets]` → `[14kg,0 seats,2 pallets]` | Road node 117 → 572 |
| 5k (`../../datasets/fleet-quality-2026-10-19/requests-5000-attempt01/manifest.json`) | 99.91759% | Same | Road node 719 → 146 |
| 10k (`../../datasets/fleet-quality-2026-10-19/requests-10000-attempt01/manifest.json`) | 99.95878% | Same | Road node 719 → 146 |

The observed load is 12kg and two pallets, so the capacity reduction preserves
existing physical load while narrowing future choices. Each update adds one
required parcel job and bounded 180s congestion/rain changes plus a 45s directed
closure. Matched warm/cold requests contain the same physical world and differ
only in the previous-plan hint.

The updated **full-world** witnesses cover 202/5,002/10,002 activities and
94/2,428/4,853 jobs with zero unassigned work. Their scheduling/replay receipts are
separate from the original inventory table:
200 (`../../results/fleet-quality-2026-10-19/checks/witness-updated-200-attempt01.log`),
5k (`../../results/fleet-quality-2026-10-19/checks/witness-updated-5000-attempt01.log`),
10k (`../../results/fleet-quality-2026-10-19/checks/witness-updated-10000-attempt01.log`).
These time-zero schedules alone do **not** establish feasibility from the
observed 180s boundary, where other vehicles remain parked and departure timing
against driver breaks changes. A separate post-run check filters the supplied
order to remaining activity IDs, schedules it against the actual prepared
residual model, and must independently replay any saved result under that
untouched model. Neither the full-world order nor a post-run residual witness is
supplied to a cold optimizer.

| Actual residual check | Saved outcome | What it establishes |
|---|---|---|
| 200 case | Proof saved and replayed (`../../results/fleet-quality-2026-10-19/checks/residual-proof-200-attempt01.log`), with source/result pins (`../../datasets/fleet-quality-2026-10-19/residual-proof-200-attempt01/manifest.json`), for all 200 remaining activity stops. | A separate constructed residual-feasibility witness for that exact prepared model. This is not a cold optimization result. |
| 5k proof05b | Untimed beam-128 manifest (`../../datasets/fleet-quality-2026-10-19/residual-5000-proof05b/manifest.json`); failure log (`../../results/fleet-quality-2026-10-19/checks/residual-proof05b.stderr.log`) reports `vehicle-17`, `mixed-000257:drop`, `ride_time: no retained schedule`. | This reuse of the old order did not produce a residual-feasibility witness. It is a bounded scheduling failure under the observed 180s timing and changed driver-break alignment, not a proof that the order or whole input is infeasible. |
| 5k solved proof06b | The exact-residual manifest (`../../datasets/fleet-quality-2026-10-19/residual-5000-solved-proof06b/manifest.json`) pins the cold problem and an independently obtained complete warm order. The pinned 06b runner saved and replayed all 5,000 residual activity stops (`../../results/fleet-quality-2026-10-19/checks/residual-solved-proof06b.stdout.log`); its receipt (`../../results/fleet-quality-2026-10-19/checks/residual-solved-proof06b.receipt.json`) records exit code 0. | Actual 5k residual feasibility is now proven for the exact observed model, superseding the earlier unknown status. The cold optimizer did not consume this post-run witness. |
| 10k solved proof09 | The exact-residual manifest (`../../datasets/fleet-quality-2026-10-19/residual-10000-solved-proof09/manifest.json`) pins the cold problem and a separately solved identical residual order. The pinned 09 runner saved and replayed all 10,000 remaining activity stops (`../../results/fleet-quality-2026-10-19/checks/residual-solved-proof09.stdout.log`); its receipt (`../../results/fleet-quality-2026-10-19/checks/residual-solved-proof09.receipt.json`) records exit code 0. | Actual 10k residual feasibility is now proven for the exact observed model, superseding the earlier unknown status. The cold optimizer did not consume the post-run witness. |

For the successful 5k proof, the root checked that the 06b cold and warm results'
prepared `residual_problem` values were exactly equal. The proof uses that
untouched cold residual problem with stops from the separate complete warm result,
then schedules and independently replays them through the pinned native witness
command. This proves that all 2,428 jobs can be served in that residual model; it
does not turn the partial timed cold result into complete coverage. The failed
old-order attempts remain retained and still do not prove that old order infeasible.

The historical 09 warm 10k result independently covers all 4,853 jobs in 21.815s
with fresh replay exit code 0, versus 4,849/4,853 for its matched baseline; see the
saved pilot (`../../results/fleet-quality-2026-10-19/checks/summarize-mixed-pilot09.log`).
The separate solved proof09 then establishes feasibility under the exact cold
residual problem using that full order, rather than a time-zero reconstruction.
Both 5k and 10k actual residual models therefore have successful feasibility
witnesses. Earlier 10k warm omissions of `mixed-000257` remain historical search
failures; partial cold outputs are also search failures, not evidence that the
inputs are infeasible. A complete warm candidate against a partial baseline
still does not qualify for a distance-win comparison.

The proof attempts retain the observed clock and operational facts. Increasing an
untimed witness beam does not increase a timed optimizer's budget. The scheduler
can still prune a useful later-loading label, and another valid assignment or
timing may exist after a failed attempt. See the
[scheduling limits](MATHEMATICS.md#pickup-waiting-branches-and-scheduling-limits).

Actual cold saved request/result pairs, metrics and fresh replay receipts remain
separate evidence under the run directories (`../../results/fleet-quality-2026-10-19/runs`).
The final aggregate (`../../results/fleet-quality-2026-10-19/published/metrics-final10b.json`)
retains the final matched outcomes and receipts.
Their own coverage and replay determine which jobs and visits were emitted.
Original witness feature counts must not be copied onto those outputs; any cold
feature-use claim requires an inventory of that exact saved result. A partial
output cannot support a distance-win claim against a complete solution.

Immediate-deadline and missing-odometer requests are separate negative probes.
They must not be counted as losses in the positive all-required-coverage workload.
The completed 10b probes (`../../results/fleet-quality-2026-10-19/checks/negative-probes10b-supervisor.log`)
retain 94/95 jobs and successful fresh replay in both engines for the unservable
deadline, and exit code 1 without metrics in both engines for the malformed
missing-odometer input. The rejected request has unknown replay/physical metrics.
This document makes no dynamic throughput, optimality, cold-start quality or
million-stop scalability claim.
