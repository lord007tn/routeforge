# Frozen-world fleet quality comparison

This harness compares engine versions on the **same original request bytes**.
It does not regenerate observations, improve a preceding plan, change the warm
hint, or let an improved first revision change the second revision's world.

The first cohort reuses these eight original requests:

```text
results/fleet-operations-2026-10-19/full-{5000,10000}-attempt02/run/revision-{2,3}/{warm,cold}/request.json
```

Those are paired activity stops at repeated locations of the original1,001-node
Loggi road-distance matrix. Durations, weather, traffic and execution facts in
the fixtures remain explicitly synthetic. The complete snapshots preserve
cargo lifetimes, temperatures, synchronized transfers, driver handovers,
onboard facts, accepted prefixes, capacity changes and required work.

`freeze_requests.py --output INDEX.json REQUESTDIR...` indexes original SHA256s
and checks warm/cold sibling worlds differ only in `previous_solution`. Its
Python canonical JSON digest is labeled separately from Rust's typed canonical
digest; do not compare hashes made with different encodings.

The Rust executable has these commands:

```text
frozen-request-benchmark identity
frozen-request-benchmark run REQUESTDIR OUTPUT
frozen-request-benchmark replay OUTPUT
frozen-request-benchmark compare BASELINE_OUTPUT CANDIDATE_OUTPUT
frozen-request-benchmark witness FIXTURE_DIR OUTPUT.json
```

Every `run` consumes `REQUESTDIR/request.json` untouched and requires exactly
20,000ms backend search, one worker and Linux CPU4. Set
`BENCH_CLK_TCK=$(getconf CLK_TCK)` and pin the process with `taskset -c 4`. The
full pipeline has a30,000ms qualification limit; overrun and partial coverage are
saved failures for the complete-coverage quality comparison. They are not
erased or repaired by changing the input or increasing the budget.

Build the identical harness against the immutable baseline engine and candidate
engine independently. The relative Cargo dependency points four levels up to
`engines/routeforge-v3`. Save each actual executable separately, pin its hash,
and alternate version order across requests. Root owns all builds and execution;
there must be no concurrent optimizer, build or test during timed cases.
Set `BENCH_BUILD_SOURCE_SHA256` at compilation to the SHA256 of the frozen
canonical source-hash map, and optionally `BENCH_BUILD_REVISION` as a human
label. These compile-time values appear in `identity` and measured metrics.
`identity` hashes the actual executable and never calls the optimizer; the
supervisor must match that digest and source-map value before timed execution.

`run` saves exact request bytes, full `ReplanResult`, metrics, actual executable
SHA256, typed canonical request/world hashes, full pipeline wall and Linux CPU
time, process peak RSS, coverage, distance/cost, actual search iterations and
constraint inventories. Native `verify_replan` re-reads the saved pair and
rebuilds the residual model from the observed world before metrics are written.
Failures keep partial artifacts and `failure.json`.

Run `replay` in a fresh process for every arm. `compare` replays both saved arms,
requires the exact same input bytes/world/hint/budgets, and produces distance
improvement only when both are within full budget and completely dispatchable.
The root supervisor's external wall/user/sys/RSS receipts independently bind
timing and binary/source provenance. The harness checks its own artifact
consistency; it cannot authenticate external execution facts or prove a global
optimum.

`witness` is outside timed comparisons. It reads `problem.json` plus the old
compatible `seed-order.json` routes, schedules every rich sequence, independently
verifies the full plan, and writes the actual `Solution`. Scenario generation
can then simulate those emitted visits into frozen requests. A constructed
witness is not a cold search result or evidence of engine superiority.

See [protocol.md](protocol.md) for measurement boundaries and reporting rules.
