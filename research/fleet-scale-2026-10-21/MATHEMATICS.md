# Scale, conservation and qualification

This document specifies this harness's accounting. It does not introduce a new
routing model or claim algorithmic novelty. Every physical constraint remains
in the existing [constraint contract](../fleet-coverage-2026-10-21/CONSTRAINT-CONTRACT.md).

## Denominators

Let `J` be canonical jobs, `A_j` job`j`'s activities, `V` declared vehicles and
`L` oracle locations. Let `C` be completed `(job_id, activity_id)` pairs from
explicit history, not a previous solution. Then:

```text
canonical jobs       = |J|
canonical activities = Σ_j |A_j|
residual activities  = Σ_j |{a in A_j : (j,a) not in C}|
residual jobs        = |{j : some a in A_j is not completed}|
residual required    = |residual jobs ∩ required_job_ids|
unique customer locations = |{place.location over every job/activity/place}|
oracle cardinality  = |L|, independently of all the above
```

The fixture target`N` equals its canonical activity count. In the live
materializer, a two-activity new job adds2 and factual completed history removes2:
`N_residual = N + 2 − 2 = N`. Canonical live activity count is`N+2`; live job
count increases by1. An activity visit, a job, a transfer endpoint, a vehicle,
a driver and an event are different units. The harness reports no JSONL event
stream records. Six synthetic update operations and completed observation
records are counted separately, never added to simultaneous activity scale.

The initial-cold world contains exactly`N` activities and no completion history.
Its vehicle states are declared synthetic planning assumptions at the initial
boundary, not inferred observations from a witness. The live warm/cold world
is a different revision with actual simulated emitted history. These worlds
must not be treated as a matched pair.

## Travel storage and construction

The oracle has either`L=64` fictional grid locations or`L=1001` preserved Loggi
locations. Dense distance/duration storage is`O(L²)`; it is **not**`O(N²)`.
Increasing`N` repeats orders at these nodes. Fixed-oracle success does not
establish unique-node ingestion performance, provider freshness or road truth.
No new locations are created from activity IDs or GPS events.

The canonical fleet formula is`V=max(18,ceil(.03N))`. Six repeated roles retain
multiple capable owners without job/place owner allowlists. A construction
order partitions witness work but does not constrain future solver assignment.
Custody/history/accepted prefixes created by the live materializer remain
binding in both live arms. Capacities, fuel, finite shifts, hard windows,
exposure, drivers, transfer coupling and every declared required activity stay
unchanged when a heuristic fails.

Added accounting scans jobs/activities once plus bounded location-set work;
required IDs are precomputed in one set. It therefore needs`O(N+J+V+L)` storage
and work apart from fixed oracle matrices, JSON parsing/serialization and
the reused construction functions. This is a source-level bound, not a measured
runtime assertion. Multiple retained JSON objects may produce large constants.
Native preparation, hashing, scheduling, replay and optimization have their own
complexity; no linearity is asserted for them. A120s/8GiB failure is a useful
bounded result and never evidence that a smaller model was tested instead.

## Warm/cold equality and hashes

For requests`W` and`K`, use the existing Python compact sorted canonical JSON:

```text
world(R) = R with only previous_solution removed
world(W) = world(K)
W.previous_solution = original saved native witness
K.previous_solution = null
```

These Python world hashes are comparable only within that encoding; native
typed canonical hashes have their own encoding. Original-byte SHA256s bind
each exact request separately. Native compiled source-map and executable hashes
must match the captured identity before any timed arm. Fresh native replay
checks raw saved request/result hashes, residual-world equality, physical
feasibility, audit and native summary consistency.

The fixture's cached manifest and file digests precede all native consumers.
Let`H_f` be each original fixture SHA256 captured when generation succeeds.
Every checked consumer boundary requires `SHA256(current_f)=H_f` for all four
declared files and equality of the original manifest digest. A refreshed
on-disk manifest cannot redefine`H_f`. Live request references are admitted only
after those checks; matching job/activity counts alone proves no equivalence.
Exact planned harness source bytes are also copied and checked, since hashes
without recoverable source files are insufficient for reproduction.

## Coverage before time or route quality

An exit-zero native result is insufficient. Let`R` be expected residual jobs,
`Q` expected required residual jobs and`B` expected residual activities. A full
coverage arm must have all of:

```text
dispatchable is true
assigned_jobs + unassigned_jobs = R
unassigned_jobs = missing_required_jobs = 0
required_jobs = Q
assigned_activity_stops = residual_activity_stops = B
native full_coverage agrees with these counts
fresh native replay succeeds on the exact saved pair
```

The native verifier enforces activity identity, conservation and physical
constraints; counts alone cannot detect duplicate/omitted stop substitution.
The harness requires both counts and replay. A verified partial plan is
retained as partial and cannot qualify because it is shorter or faster.

Qualification additionally requires finite present external CPU, wall and peak
RSS counters, bound input/binary/source identities and both native inclusive
pipeline elapsed`≤30000ms` and external full-process elapsed`≤30s`. Configured
search remains`20000ms`, one worker, CPU4. Outer safety kill at45s does not
change the30s acceptance threshold. Missing counters remain unknown and fail
qualification. Failure, timeout and blocked dependency are separate statuses.
Cancellation is terminal, retains its signal and cleanup evidence, and cannot
advance to a later arm or size. Missing cleanup evidence is not successful
cleanup; surviving live descendants stop the ladder.

Let`t_kill` be the monotonic time immediately before the one owned-group kill.
The independent cleanup confirmation deadline is`t_kill + 5s`; nonblocking
leader reaping and group inspections use this same deadline. Confirmation
requires zero live members, a reaped leader and no cleanup error. Zombie
membership remains a separate observation. An unconfirmed group raises a
terminal error after attempting receipt persistence, even if execution earlier raised
an otherwise recoverable error. Cancellation retains terminal precedence.
Publication success is not a prerequisite for classifying unconfirmed cleanup
as terminal. The typed terminal exception carries the original observation
and attempted path through the actual stage/root boundary. A root record and
stderr are best-effort additional channels, not substitutes for the observation
or grounds to continue. Confirmed cleanup plus an ordinary publication failure
retains the existing recoverable I/O behavior. An unavailable/partial receipt
does not establish successful publication or a measured zero.
Measured cleanup elapsed may include scheduler/inspection overhead and is
reported separately from the process wait. This changes neither45s execution
cutoff,20s search allocation nor30s qualification. No later disappearance can
retroactively confirm an earlier failed cleanup receipt.

Generation, request materialization, full native run, fresh replay and feature
inventory each receive separate wall/CPU/peak-RSS receipts. Parse duration is
unknown as a separate metric; it is included in the native inclusive boundary.
Backend-call duration includes engine setup/verification and must not be
presented as pure optimization search. Peak RSS is process lifetime peak,
neither per-phase allocation nor the sum of other process peaks.

This ladder has one pinned engine, so it does not claim solver superiority or
matched version improvement. Native`compare` is suitable only for separately
registered version comparisons using identical request bytes and hints. No
route-quality conclusion is drawn from unmatched worlds, failed coverage,
unreplayed plans, missing measurements or overbudget arms.
