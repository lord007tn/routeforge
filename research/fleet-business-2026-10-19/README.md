# Fleet business optimization research

Start with the [revised goal](GOAL.md), [capability ledger](requirements.md) and
[mathematical specification](MATHEMATICS.md). Primary references are preserved in
`references.bib`. Every unsupported requirement remains visible.

Implementation:

- [Canonical Rust engine](../../engines/routeforge-v3/README.md): physical routing,
  passenger/cargo compatibility and independent replay.
- [Business policies](../../integrations/fleet-business/README.md): fleet-level
  projected contract revenue and bounded service/profit/time/cost selection.
- [Saved live observations](../../integrations/live-ingest/README.md): directed
  provider data, source integrity, time coverage and existing session commands.
- [Scenario corpus](scenarios/README.md): streaming synthetic business entities and
  disruptions, including requirements not yet supported by the canonical schema.

The scale example in `integrations/fleet-business/examples/rich_scale.rs` is a
separate executable canonical test. It creates fixed-owner pickup/delivery work
with two windows, service duration, food/hazard restrictions, declared refrigerated
vehicles, passenger policies, fuel and explicit synthetic traffic/weather effects.
It constructs and independently replays a known feasible witness before solving.
Fixed owners make this a feasibility/performance case, not evidence of quality
when the solver must choose among thousands of interchangeable vehicles.

Million-record generation serializes and hashes the exact JSONL stream, then
discards it to avoid retaining gigabytes during throughput measurement. To retain
a real corpus, omit `--count-only` and redirect standard output to a JSONL file.
None of these fictional inputs
establish real road-provider calibration or production fleet acceptance.

See `validation.md` for completed checks and scale measurements once available.
