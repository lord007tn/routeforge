# Fleet business selection

This Rust library and JSON CLI evaluate **projected fleet contribution** over canonical RouteForge plans and choose among a small job-selection portfolio. Every candidate is independently replayed by the core verifier before its physical metrics are priced. Bundle revenue is evaluated across the fleet, including bundles carried by several vehicles.

The module is an initial business layer. It does not prove global profit optimality, and it has no measured maximum fleet or stop scale. It uses the existing routing engine; it does not replace its local-search score with cross-route revenue terms.

## Run

```sh
cargo run --release --manifest-path integrations/fleet-business/Cargo.toml < request.json > result.json
cargo test --manifest-path integrations/fleet-business/Cargo.toml

# One eight-kg order split across two five-kg trucks; reward counted once.
cargo run --release --manifest-path integrations/fleet-business/Cargo.toml \
  < integrations/fleet-business/examples/split-order.json
```

The CLI reads one JSON `Request` from standard input and emits one JSON `ResultSet`. Invalid input returns a nonzero exit code with an `errors` object on standard error. `problem` is the full [canonical RouteForge problem](../../engines/routeforge-v3/README.md), not a reduced business schema.

The extra request fields are:

```json
{
  "terms": {
    "currency": "USD",
    "policy": "profit_first",
    "costs": {
      "per_km_minor": 150,
      "per_hour_minor": 2500,
      "per_litre_minor": 180,
      "per_vehicle_minor": 500
    },
    "contracts": [{
      "id": "order-42",
      "pieces": [
        {"job_id": "truck-piece-a", "units": 3},
        {"job_id": "truck-piece-b", "units": 2}
      ],
      "revenue_minor": 10000,
      "reward": "all_or_nothing"
    }]
  },
  "time_limit_ms": 5000,
  "max_candidates": 8
}
```

Add `problem` alongside these fields. Every piece must identify an existing canonical job. Each job belongs to at most one contract, piece units are positive integers, and contract IDs are nonempty and unique. A job may have no revenue contract. The currency is one explicit three-letter uppercase code; there is no currency conversion or currency registry validation.

## Business priorities

Policies compare verified candidates lexicographically:

| Policy | First preference | Tie breakers |
| --- | --- | --- |
| `service_first` | Higher served job priority, then more served jobs | Higher contribution, then shorter fleet duration |
| `profit_first` | Higher projected contribution | Higher served priority/count, then shorter fleet duration |
| `time_first` | Shorter summed fleet route duration | Higher contribution, then served priority/count |
| `cost_first` | Lower operating cost | Higher contribution, then served priority/count |
| `weighted` | Higher declared weighted utility | Higher served priority/count, contribution, then shorter duration |

For `weighted`, declare `terms.weights`, for example
`{"profit":3,"cost":1,"time":2500,"service":100}`. These nonnegative integer
weights value each minor currency unit of projected contribution, each minor
unit of operating cost, each fleet hour, and each served priority point,
respectively. At least one must be positive. Other policies reject `weights`
rather than ignoring them. Cost is already subtracted within contribution;
an additional cost weight intentionally gives operating expense extra emphasis.

Utility is `profit*contribution - cost*operating_cost - time*duration_hours
+ service*served_priority`. Duration is rounded upward to a millisecond; the
reported `weighted_score` is utility multiplied by 3,600,000, using exact `i128`
integer arithmetic. Monetary precision and overflow checks below still apply.
Weights are relative values in explicit units, not percentages. Hard constraints,
required work and accepted custody always precede utility. As with the other
policies, optional work can be omitted and portfolio optimality is not proven.
Inside a selected subset, distance/fuel/fixed rates are scaled by `profit+cost`
and time adds `time/3600` per second to guide route search toward the same tradeoff.

Summed fleet duration includes scheduled waiting and service, rather than the fleet's latest finishing time. `time_first`, `cost_first`, and `profit_first` may intentionally choose no optional work. Required jobs and jobs protected by onboard state or locked activity prefixes remain in every selection. Original `allow_partial: false` also remains binding: a candidate omitting optional jobs cannot become dispatchable through this layer.

The routing kernel's fixed coverage preference remains active inside each selected subset. Economic rates guide its routing cost; `time_first` instead guides routing by duration. The final fleet comparison uses the table above and the original complete problem is replayed after subset indices and reporting objective values are restored.

## Exact money and physical rounding

Pricing uses `verify::replay_metrics`, with route distance, fuel and elapsed time
recomputed from the travel oracle and canonical replay clock. Submitted plan totals
are consistency checks only. Editing a reported metric within the physical
verifier's numerical tolerance cannot lower the quoted charge.

For live residual plans, the host must derive remaining contract pieces and
unearned reward from immutable contract definitions and confirmed delivery history.
This crate has no cross-revision settlement ledger. Passing the same reward again
does not create another earned payment. Past costs, taxes, penalties and already
paid amounts are outside the declared future operating-cost calculation.

All revenue and rates use unsigned integer **minor currency units**. For USD, `150` means USD 1.50; the caller is responsible for using a consistent currency scale. Projected contribution is signed revenue minus operating cost. It can be negative. JavaScript and TypeScript clients must use lossless JSON integer parsing and a BigInt-aware or decimal-string application boundary for monetary `u64`/`i128` values beyond the `Number` safe integer range. Ordinary `JSON.parse` followed by conversion to `BigInt` cannot recover digits already rounded by `Number`.

For each nonempty vehicle route, bill distance, duration and fuel separately:

| Component | Physical quantity rounded upward | Charge rounded upward to a minor unit |
| --- | --- | --- |
| Distance | `ceil(distance_m * 1000)` millimetres | `ceil(mm * per_km_minor / 1000000)` |
| Duration | `ceil(duration_s * 1000)` milliseconds | `ceil(ms * per_hour_minor / 3600000)` |
| Fuel | `ceil(fuel_used_l * 1000)` millilitres | `ceil(ml * per_litre_minor / 1000)` |
| Vehicle | One charge per nonempty route | `per_vehicle_minor` |

Charges are added across components and routes. Thus two positive fractional minor-unit components each round up independently. Floating-point values describe physical quantities only; multiplication and charge rounding use checked integer bounds and `u128` intermediates. Invalid physical quantities and unrepresentable quantities, charges, totals or contract-unit sums return errors instead of saturating or wrapping.

An `all_or_nothing` contract receives its revenue **once** if every piece's entire canonical job appears in the verified plan. An incomplete bundle receives zero. A `proportional_pieces` contract receives `floor(revenue_minor * planned_units / total_units)` using integer arithmetic. Units are declared economic allocation weights; they do not override the canonical job's physical load.

`ContractValue.completed_units` and `complete` describe coverage in this **planned solution**. They are not acknowledgments of physical completion. All values are projected; this module does not post earned revenue, invoices, cash, or accounting entries.

## Search budget and result interpretation

`max_candidates` is between 2 and 128. The portfolio is deterministic. Its bundles are the contracts with optional jobs and each optional job without a contract. When every combination of bundles fits `max_candidates`, all are tried. Otherwise it takes, in this order until the limit: protected jobs alone, all jobs, revenue-ordered cumulative selections, each bundle alone, all but one bundle, and pairs of bundles. It does not estimate a contract's marginal cost before routing.

One cooperative wall deadline includes validation, portfolio generation, candidate routing, restoration and replay. Routing receives part of the remaining budget. A candidate finishing after the shared deadline is excluded. There is no operating-system process preemption: an underlying operation can overrun, and `within_budget` reports that fact. This field covers library computation up to result construction, not JSON output, CLI startup or host transport time.

An attempt with `accepted: true` passed replay within the deadline; it need not be the selected winner. A result may retain an earlier verified winner while a later attempt overruns and `within_budget` is false. Hosts requiring a hard response deadline must enforce one outside this cooperative call and define publication/fallback behavior.

`verified_candidate_selected` means a verified portfolio candidate was selected. `no_dispatch_found_not_proven_infeasible` means none was found within this process; it is not an infeasibility proof. `global_optimality_proven` is always false. Physically feasible partial solutions can be a deliberate business decision.

## Current boundaries

This layer accepts one canonical world snapshot. Live event ordering, durable idempotency, confirmed completion, provider snapshot validation and atomic publication belong to the host/live-ingest integration. Revenue for previously completed work must come from a separate authoritative ledger; it must not be counted again by relabeling historical pieces as new jobs.

Multiple-vehicle bundle valuation is supported through separate canonical child jobs. This does not add synchronized arrivals, intervehicle handovers, split quantities within one canonical job, or transfer routing. Certified refrigeration and cargo compatibility must be declared and enforced by the core; this layer does not infer temperature exposure or transform economics into a physical guarantee. Driver calendars, changeover scheduling, uncertain futures and unsupported rich constraints require explicit core support before they can be claimed.

The test suite uses small fictional deterministic schedules, independent physical replay, actual policy optimization and the CLI. It covers split-bundle revenue, omissions, obligations, integer limits and tampered plans. These checks establish contract behavior; they do not establish million-stop optimization, provider acceptance, real accounting correctness or production latency.
