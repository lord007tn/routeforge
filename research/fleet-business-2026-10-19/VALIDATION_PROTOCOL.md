# Initial validation protocol

The source tests cover routing feasibility, live-state conservation, cargo
occupancy/temperature, saved-provider ingestion and business choices. The economic
regression also tests a submitted distance change smaller than physical verification
tolerance: money must use independently recomputed metrics, not submitted totals.

## Canonical rich scale runs

Run `integrations/fleet-business/examples/rich_scale.rs` as a release executable
with one solver worker and CPU affinity 4. Run these cases serially:

| Jobs | Activity stops | Available vehicles | Shared business budget |
|---|---|---|---|
| 300 | 600 | 120 | 5,000 ms |
| 1,200 | 2,400 | 120 | 10,000 ms |
| 300 | 600 | 10,000 | 10,000 ms |
| 2,500 | 5,000 | 250 | 15,000 ms |
| 5,000 | 10,000 | 1,000 | 30,000 ms |

The example records witness construction/replay separately from optimization.
GNU time records whole-process wall/CPU/peak RSS, including fixture and witness.
The optional artifact-directory argument preserves the canonical world, witness,
full business request and full result. Whole-process time includes that archive IO.
All jobs are required and have fixed vehicle owners. The small selection portfolio
therefore deduplicates to one candidate; these runs exercise the rich routing path
and do not test global vehicle assignment or profit-selection quality. Twelve
small business tests exercise economic policy choices independently.

The cases include paired pickup/drop, alternative service-start windows, service
duration, capacity, fuel, explicit food/hazard classes, declared refrigeration,
passenger eligibility/nonmixing and fictional traffic/weather multipliers.
Synthetic planar travel is not a road dataset. A verified witness establishes
feasibility of this generated instance, not solver completeness or optimality.

Keep failed runs and original budgets. A late candidate is excluded by the
business wrapper; an earlier verified result can remain available with an explicit
overrun flag. Budgets are cooperative, with no process-preemption SLA. Do not
silently increase budgets or remove constraints to manufacture coverage.

## Million-record corpus

Seed 20261019, one million initial jobs, one million events, 10,000 vehicles.
Count/hash/discard every encoded record, then regenerate to gzip and independently
check the decompressed SHA256. Record these as generation/storage measurements;
no optimizer is invoked. Scenarios containing proposed driver/transfer/exposure
features remain a research contract and must not be relabeled as canonical solves.
