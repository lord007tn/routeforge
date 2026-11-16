# Exact tiny warm execution ledger

2026-10-17, source-only. No Python, helper, formatter, generator, compiler,
test, profiler or solver has been executed for this directory. The measured
campaign is undisturbed. This is an independent correctness instrument, not an
engine integration, benchmark result, telemetry system or production service.

`oracle.py` uses only the Python standard library and exact `Fraction` arithmetic.
It imports no native solver, compiler, `rich_replay`, checker or adapter. Its
small frozen definitions use stable location/resource/job/activity/vehicle IDs;
place indices always refer to the original immutable activity definition.
The source fixtures in `test_oracle.py` are fixed before execution. Proposed
event and record hashes are computed by the implementation when it is eventually
run; no uncomputed hash is presented as a verified receipt.

The implemented profile starts from an attested depot seed, then derives actual
movement, load and completion facts by replaying accepted actions. A caller
cannot supply an odometer, location, fuel, owner or pickup clock as a new fact.
`check_observation` compares a supplied complete snapshot with the ledger's own
snapshot. Positive depot cargo needs a separate definition-bound loading
attestation while the vehicle is still undispatched at its original depot.
Pickup cargo is created only by actual pickup completion. Owners remain pinned
after any activity, including an activity leaving zero load. Cancellation cannot
erase an active, onboard, required or committed obligation.

All plans are bound to the world revision, definition/forecast hashes and exact
physical snapshot. Publication checks complete remaining coverage, ownership,
commitments, loading origin and independent future replay before accepting a
plan. A failed or stale publication remains a recorded rejection. A world event
makes the retained plan nondispatchable until a current valid plan is published.
This is single-process compare-and-publish logic, not a distributed transaction.

The drain profile stops issuing new travel/service at a declared release time
T. Travel already begun is completed together with its selected next customer
or refuelling transaction; started customer/refuelling service is completed too.
A vehicle still waiting at the origin for closure clearance, or waiting for a
same-node service to start, holds instead if its actual start is at or after T.
Earlier finishers hold at their actual last node until common boundary B, paying
idle fuel, ride and duration budgets. Forecast events released by B are exposed
in `(release_time, event_id)` order only after draining. Each started transaction
retains its original oracle/definition/plan hash; no update rewrites its facts.
An explicit end action deactivates the route: subsequent depot parking consumes
no engine idle fuel and the vehicle is unavailable. Its original lifetime clock
is retained and parked observations must still fit that budget, matching the
elapsed-time calculation in native `dynamic.rs:577`. Loaded vehicles cannot
end. The inactive engine-off parking rule is a simulator convention, not a new
native fuel law. Holding fuel before T and additional holding fuel in [T,B] are
recorded separately; B-T is the drain delay.

**Clock correction to the earlier research note:** `route_started_at_s` means
the immutable start-visit/activation-ready time, not `Leg.departure_s` after
closure holding. Native `verify.rs` computes route duration as final departure
minus initial start-visit departure (`verify.rs:446`); `travel.rs:200-269`
separately returns origin closure waiting and actual leg departure. Origin
closure waiting belongs inside that route duration. The ledger records both
clocks separately. This explicitly resolves the earlier note's ambiguous phrase
“actual first departure”; it does not silently discard origin holding.

The scalar travel oracle integrates base driving work through all global and
directed traffic/weather condition boundaries. Multipliers multiply; closures
postpone the whole traversal at the origin and restart it, matching the
abstraction in `travel.rs:200-269`. Fuel integrates actual work with the applicable
fuel multiplier plus origin idle waiting. Customer windows constrain service
start and service idle fuel lasts through completion. Ride time starts at pickup
departure and ends at delivery service start (`schedule.rs:669-684`). Refuelling
wait burns idle fuel; service uses `setup + addition/rate`, fills the tank and
burns no service idle fuel (`verify.rs:331-371`). These are declared abstract
semantics, not a claim about real-road physics or a live weather feed.

Supported worlds use directed rational distance/duration matrices, finite
nonnegative quantities and condition multipliers >= 1. Same stable-node travel
is zero. The low-level scalar function explicitly handles distinct zero-time
positive-distance travel, but supported worlds reject that matrix arc because
`Problem::validate` rejects it (`model.rs:439-446`). This distinction prevents a
low-level arithmetic test being misreported as a valid native world case.

Explicit unsupported scope: arbitrary mid-edge interruption/diversion or virtual
residual arcs; partial customer/refuelling service observations; recovery cargo
transfers; pre-seed historical pickups; edits of existing immutable job/vehicle/
activity/place/resource definitions (including future window edits); floating-point tolerances; Euclidean
irrational travel; native JSON import/export and residual array-index encoding;
full independent equivalence with private native `prepare()`; HGS/FILO adapter
integration; real-world telemetry, road physics and closed-loop solve latency.
The restricted idle-CVRP extraction from contract case 14 is intentionally
rejected, rather than returning a fake certificate. The three-job/two-idle
enumeration in the tests independently checks the proposed decomposition on a
tiny fully specified distance-only fixture, but creates no native adapter.

`residual()` is an independent stable-ID projection for tiny review: original
activity/place identities, remaining precedence, owner/load/required obligations,
absolute carried ride windows and fixed starts/lifetime budgets. Native residual
comparison still needs a separately reviewed diagnostic frontend. No 5k/10k
benchmark or full warm-state superiority follows from these sources or tests.

Fixed fixture map (all unexecuted):

| Contract case | Test | Exact expected fact or rejection |
| --- | --- | --- |
| 1, continuity | 01 | No completed customer activity across the two observations; 100 m remains, route activation remains 0, loading remains owned, fuel after explicit holding is 39/4 L. Independent forgeries reject. |
| 2, mid-edge release | 02 | Release at 4 s drains to B at 10 s; 100 m and 1 L travel burn; direct midpoint observation is unsupported. |
| 3, two-vehicle holding | 03 | Actual completions 10/20 s; common B=20 s; earlier loaded vehicle pays 1 L holding. |
| 4, ride/windows/places | 04 | Pickup departure 3; deadline 11; original place 0 is removed, original place 1 retains [5,6] and [10,11]. |
| 5, vector multi-drop | 05 | +[2,5], -[1,2] leaves [1,3] on the same owner; transfer and active cancellation reject. |
| 6, stops/places/refuel | 06 | Two customer activities, one unique customer location; refuel adds 1 L and no stop/place. |
| 7, piecewise conditions | 07 | Base work 10 with multiplier 2 through 10 arrives at 15, not 20; directed weather/global product examples have independently specified rational expectations. |
| 8, closure origin hold | 08 | Depart 10, arrive 20, wait 10; original ready clock remains 0. Release before actual departure holds at origin. |
| 9, forecast freeze | 09 | Started leg's old transaction payload equals the no-update control; future leg uses new hash and arrives at 30. Future unrevealed job stays absent. |
| 10, refuel abstraction | 10 | Fuel 7, wait burn 1, add 4, service 3, finish 5 at fuel 10; truncated station window rejects. |
| 11, depot provenance | 11 | Departed vehicle rejects new depot cargo; actual zero-initial pickup/drop remains valid and pending depot cargo belongs on an idle loaded owner. |
| 12, passenger policy | 12 | Eligibility and simultaneous mixing fail independently; erasing already loaded passenger facts rejects. |
| 13, infeasible update | 13 | Required onboard drop/owner/clock remain; failed publication is retained and old plan cannot dispatch. |
| 14, restricted native family | 14 | Twelve feasible idle assignment/order cases satisfy future cost = fixed active 10 + independently computed idle distance; minimum 18. Native extraction remains unsupported. |
| 15, stale publication | 15 | Revision-stale, physically stale and incomplete publications are preserved rejections; no stale dispatch. |
| Additional boundaries | 16-20 | Accepted owner/order/place prefix, zero-length/time scalar versus valid-world distinction, failure without fabricated feasible snapshot, distinct co-located place IDs and attestation validation before mutation. |

`Loading.source` and the pristine seed statement are fixture attestations, not
authenticated real cargo/telemetry claims. For this small simulation, immutable
definitions and forecast revisions are hashed into every transaction. Record
hashes protect ordering/content against accidental mutation; they do not prove
external authenticity or provide access control against a Python caller changing
private memory. Independent verification of a received snapshot requires this
ledger and its original fixture/event inputs, not merely a self-consistent hash.

Source cleanup handoff: reviewed only the new files in this directory against
the named native source contracts and the original 15-case research contract.
Found and corrected before execution: an attestation encoding check needed to
run before provenance mutation; extra holding fuel needed to exclude [old,T);
and the forecast-freeze fixture's first release needed to be T itself, not an
already missed event before T. Removed opaque nested fixture construction and
kept small concrete dataclasses rather than an extensible event framework.
Kept exact independent arithmetic and explicit unsupported errors intentionally.
Checked by source inspection only; no syntax check, unit test, native replay,
formatter, helper or executable has run. The original 20 test methods are proposed
checks and their listed values are hand-derived expectations, not passing
results. Runtime validation and native compiler projection comparison remain.

Independent root/source review before the first execution found three additional
boundary defects: malformed Route/Commitment items escaped publication rejection,
an invalid exact value could throw again while recording a rejected world event,
and Python boolean equality could admit a boolean attested load. Root added
explicit route/commitment model checks before field access, exact loading-vector
validation, and a safe representation for rejected event payloads. New fixtures
21-23 require retained rejection records, stopped dispatch and unchanged physical
and provenance facts. There are now 23 proposed methods; none has run. The first
combined patch attempt failed a documentation context check atomically and made
no source changes; the corrected patch was applied before any execution.
The follow-up source review also moved committed-prefix tuple validation ahead
of existing-prefix slicing; fixture 21 includes an integer prefix against an
already accepted nonempty lock, in addition to malformed route/commitment items.
It also rejects non-string customer IDs before dictionary access; fixture 21
includes an unhashable job ID to exercise the same publication rejection path.
The final source review corrected that fixture to bind a fresh snapshot after
accepting its lock; the customer-ID adversary must reach the ID guard rather
than stop at an unrelated stale snapshot check. No runtime check preceded it.

Execution is on HOLD until root issues a separate GO after the measured campaign
has terminated and been reaped. Intended focused command after GO only:
`python -B -m unittest discover -s results/competition-round5/warm-ledger-oracle -p test_oracle.py -v`.

Root first-test GO, 2026-10-17: measured session 21764 exited 0 and was reaped;
all35 episodes and all owned helpers are terminal, and the actual matching
process inventory returned no matches. Root reviewed travel/drain/fuel semantics
against native sources; an independent read-only review covered publication,
loading, revision transitions, commitments and failure records. The corrections
and fixed adversarial fixtures above precede the first execution. Authorize
exactly the focused23-method Python suite first, retaining its complete first
log and every failure. No native adapter, warm solver comparison or performance
claim follows. All other executable work stays HOLD until this test is terminal.
