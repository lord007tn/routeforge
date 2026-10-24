# Synthetic business scenario streams

This folder is a **research proposal and data generator**, not a new Rust input
format or proof that the solver supports the proposed constraints. Every JSONL
record carries `fleet-business-research-jsonl-v1` and synthetic provenance. No
customer, provider, weather, traffic, GPS or road data is used. The cases are
invented from common business patterns, not empirical operational distributions.

`catalog.json` describes seven cases and a scale ladder. Defaults generate 300
initial jobs, 120 events and 40 vehicles. The million-size option measures stream
generation/ingestion; it does not claim a million-job optimization is feasible,
fast or implemented. Even the small cases have no certified full-route witness.
Some intentionally contain contradictory mandatory requirements.

## Run

Use Python 3.10 or later and the standard library only. These commands have no
provider calls and do not invoke an optimizer:

```sh
python -B -m unittest discover -s research/fleet-business-2026-10-19/scenarios -p 'test_*.py' -v
python -B research/fleet-business-2026-10-19/scenarios/generate.py --jobs 300 --events 120 --vehicles 40 --seed 20261019 > small.jsonl 2> small-receipt.json
python -B research/fleet-business-2026-10-19/scenarios/generate.py --case split-contract --objective profit --jobs 20 --events 26 --vehicles 8 --count-only
```

For a **separately scheduled** stream benchmark under Linux, count and hash every
encoded record without retaining a potentially multi-gigabyte file:

```sh
/usr/bin/time -v -o stream-million.resource python -B research/fleet-business-2026-10-19/scenarios/generate.py --jobs 1000000 --events 1000000 --vehicles 10000 --seed 20261019 --count-only 2> stream-million-receipt.json
```

The receipt reports exact JSONL UTF-8 bytes, SHA-256 and records. Windows stdout
uses explicit UTF-8/LF to match the receipt; shell redirection must preserve the
process bytes (older Windows PowerShell redirection can re-encode native output).
Use WSL for byte-exact file receipts and `/usr/bin/time` measurements. A requested
scale is not a measured result. Keep failed runs and their resource logs.

## Contract and bounded state

The producer emits a manifest, business policy, two synthetic feeds, 20 sites and
20 sparse corridor scopes, drivers, vehicles, contracts, initial jobs, then
time-ordered events. A job contains two pickup/delivery activities and planar
coordinates. It never allocates a matrix, fleet list, job list or event history.
Stateless SplitMix64-derived sampling makes entity attributes reproducible from
the seed/index, without a growing RNG/state cache. The generator retains only
the current bounded-size record, counters and one incremental SHA-256 digest;
memory is independent of entity/event count except logarithmic integer size.
Consumers and solvers have their own separate memory requirements.

`--jobs` means **initial job definitions**. Each `job_requested` event adds one
fresh job inside its payload; the receipt counts these additional requests
separately. Job IDs cannot collide with initial jobs. Definitions are known at
initial planning; event payloads become visible only at `occurred_at_s`. An
offline replay must withhold future records, not load their contents into a
planner and then call that a dynamic result. Cancellation retains any physical
onboard load and creates a return/disposal obligation; it never unloads cargo by
editing metadata.

`stream_revision` is a unique contiguous record sequence. Event clocks are
per `(target.type, target.id, channel)`, starting from zero:
`expected_channel_revision` must match before accepting `channel_revision`.
Different channels do not share an entity version. All targets are defined
earlier in the stream; newly requested jobs are introduced by an event targeting
the scenario itself. Repeated JSONL delivery should be deduplicated by event ID;
the generator does not implement the consumer's transactional replay store.

Event intervals are at most five seconds and shrink to keep up to one million
events inside an eight-hour synthetic disruption interval, with a 1 ms minimum
representation tick. This is a controlled stress design, not an estimated event
arrival process. Event timestamps are seconds from synthetic day start; source
observation time, validity and staleness are separate traffic/weather fields.
GPS has an accuracy radius and explicitly requires map matching or a hold.

## Business intent and canonical boundary

The existing generators in `baselines/routeforge-v2/benchmarks/make_city_scenarios.py`
and `tools/active_stress.py`, and `engines/routeforge-v3/src/model.rs`, were checked
for reuse. This stream reuses their **units and concepts**, not their top-level
schema. Current canonical v1 fields include passenger groups, vehicle whitelist
and nonmix, resource capacities, skills, shift, service time, multiple windows,
paired pickup/delivery ride time, route distance, fuel, and condition multipliers.
The live-state compiler also has explicit onboard state and committed prefixes.
Their presence is not proof of this business stream's end-to-end integration.

The following are separate proposed requirements requiring an adapter, model and
independent route replay before dispatch: cargo incompatibility/compartments,
continuous temperature/exposure, per-job loaded distance, profit selection,
cross-vehicle all-or-nothing contracts, coordinated completion spans, driver
identity/availability/breaks/handover, event transactions and safe recovery.
The current canonical schema rejects unknown fields. **Do not feed this JSONL to
Rust or silently drop unsupported requirements during conversion.**

Objective options are declared lexicographic business policies: profit, time or
cost after hard feasibility. They are not weights wired into an optimizer.
Money uses integer cents. Split-contract parts have zero individual revenue;
the shared contract earns once after complete on-time, coordinated delivery by
at least two vehicles. Partial service still incurs costs. Work/service/driver
handover times must all consume schedule time. A capacity reduction below
onboard load, expired forecast, missing compatibility capability or irreconcilable
requirements must lead to a hold, a conflict or explicit recovery, never fake
feasibility. These distinctions matter more than accepting every request.

The test suite checks byte reproducibility, count, lazy generation, references,
event clocks, causality metadata and independently known small policy witnesses.
It does not call Rust or certify any generated route. Full integration still
needs adversarial event replay, objective accounting, checked vehicle/driver
schedules, plan stability and real provider conformance.
