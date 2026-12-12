# Integrating RouteForge

RouteForge is a standalone routing engine with a JSON boundary. The worker example below shows how a host application can call it. It is an
illustration, not a tested integration with any particular system.

## Request model

Use a structured request model containing vehicles and complete jobs. Keep original IDs and coordinates in the API's location registry; matrices and this solver reference registry indices. Distinguish mandatory activities from alternative meeting points. A job may represent a group, parcel shipment or several linked actions, but the entire job stays on one vehicle.

Use `problem_type` to select the profile, with `GVRPMTW` as the default. Site-dependent requests can supply job allowed/forbidden vehicle IDs, required skills and per-place allowed IDs; these restrictions are also honored in other profiles. `DARPTW` and `DARPMTW` require a `seats` resource, exactly one pickup and delivery per job, matching positive seat quantity, zero initial load and an explicit finite `max_ride_time_s`. Ride time runs from pickup departure to delivery service start, including onboard waits and refuelling. A generic paired job may also supply this bound. Generic multiple-pickup/drop jobs remain supported without it; separate paired jobs are needed for separate ride clocks. See [PROFILES.md](PROFILES.md) and [INPUT.md](INPUT.md) for the full validation rules and the GVRPTW multiwindow alias.

## Worker contract

1. Validate API input and resolve locations. Build a directed baseline road matrix with explicit unreachable arcs and provider metadata. Build traffic/weather profiles in the same time origin.
2. Write immutable `problem.json` into a job-specific directory. Invoke the Rust CLI with argument arrays, a finite external wall timeout and a bounded output buffer. Configure search budget and parallelism for actual worker concurrency; four concurrent jobs with four search workers can use sixteen CPU workers.
3. Require a zero process exit and parse the complete JSON. Inspect `status`, `unassigned`, `dispatchable` and warnings. Run `validate` against the saved input before persistence/dispatch. Set `allow_partial=false` if the business requires every request to be assigned.
4. Persist input/output, version/hash, provider snapshot identity, measured runtime and explicit partial outcome. Keep raw metres separate from weighted cost. Notify partial or failed planning as distinct outcomes in the UI and webhook contract.

Use `execFile`/`spawn` with arguments rather than a shell-built command. A small Node integration has this shape:

```ts
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { readFile } from "node:fs/promises";

const run = promisify(execFile);
await run(solverPath, ["solve", problemPath, solutionPath], {
  timeout: searchBudgetMs + 30_000,
  maxBuffer: 4 * 1024 * 1024,
});
await run(solverPath, ["validate", problemPath, solutionPath], {
  timeout: 30_000,
  maxBuffer: 4 * 1024 * 1024,
});
const solution = JSON.parse(await readFile(solutionPath, "utf8"));
// Persist explicit coverage; dispatch only according to business policy.
if (!solution.dispatchable) {
  // Save the partial plan and omitted job IDs for operator review.
}
```

This illustrates the boundary; it is not a tested patch against any host. The output path holds large route data, keeping subprocess stdout small. Add API schema validation and normal job error handling around these calls. The UI needs to display pickup/drop identity, chosen places, refuelling, unassigned reasons and actual end depot. A later map-rendering request is not evidence that the saved schedule uses the same travel model.

## Traffic and weather data

No providers are called by the engine. Supply reproducible snapshots and record when and where they apply. Google's Routes API documents departure-time-dependent live/historical traffic and routing preferences; see its [traffic model](https://developers.google.com/maps/documentation/routes/traffic-model) and [routing preferences](https://developers.google.com/maps/documentation/routes/reference/rest/v2/RoutingPreference). Choose the baseline/profile contract deliberately to avoid applying congestion twice. Check provider terms, quotas and available matrix sizes before any integration; this task made no paid provider calls.

`tools/import_weather.py` consumes a saved Open-Meteo-format hourly response. It expects UTC, precipitation in millimetres, and wind in km/h or m/s. According to [Open-Meteo's documentation](https://open-meteo.com/en/docs), hourly precipitation is a preceding-hour sum. The adapter applies the value at interval end to that interval. Wind closure uses the maximum of the two hourly endpoints as an explicit operational policy. Missing values, non-finite numbers, unsupported units and missing/out-of-order hours are rejected.

```sh
python3 tools/import_weather.py examples/weather.synthetic-snapshot.json weather-bands.json \
  --origin-epoch-s 1792022400 \
  --rain-slowdown-per-mm 0.1 \
  --wind-limit-mps 15 \
  --fuel-multiplier 1.05
```

These example coefficients and the fixture are synthetic, not weather science or an operational safety rule. Merge the returned `conditions` into the problem and its provenance fields into `provenance`; they are not a complete routing problem. Omit `--arc` for a global band or provide two location indices for a directed arc. A single location forecast is not corridor-wide coverage. The last timestamp has no following interval, so no unsupported final hour is invented. The caller must ensure start-time/spatial coverage and provider rights; `valid_until_s` only enforces the supplied end horizon.

Actual weather effects should use calibrated travel and fuel data by road/vehicle class, or validated provider profiles. Road authority closures should be explicit input rather than inferred solely from rain/wind. Paired ride-time limits are enforced as described above. Locked activity/place prefixes are supported during dynamic replanning; see [LIVE.md](LIVE.md). See [driver rules](DRIVERS.md) for supported breaks and [transfers](TRANSFERS.md) for cargo handovers. Passenger transfers and automatic provider-freshness checks remain outside the core model. The saved-snapshot compiler in [live-ingest](../../integrations/live-ingest/README.md) adds explicit freshness checks at an integration boundary. Live provider calls and the remaining workflows need additional implementation and operational validation.

## Comparing results

Use the [benchmark results](../../docs/results/) and the [classic comparison](../../benchmarks/compare/README.md) for measured comparisons, environment, budgets and independent replay results. Public delivery benchmarks and generated rich-city cases answer different questions. A result on one group does not establish general speed, coverage or route-quality superiority. Another solver's output must satisfy the shared constraints before its cost is comparable; a reported penalized cost must not be treated as raw travel.

The generated city corpus includes scarce-fuel cases and recorded feasible witness plans. A checked witness demonstrates that the corresponding input has a feasible plan; it is not an optimality certificate and does not establish that bounded search will recover that plan within budget. Some large rich-city runs still leave requests unassigned despite known feasible witnesses. Report witness validation and solver coverage separately, and retain these gaps in integration acceptance criteria. Broad-window examples with generous fuel do not cover this harder behavior.

For a route-quality comparison, use the same jobs, fleet, travel data, constraints, objective, CPU allocation and end-to-end budget. Run multiple seeds and report independently verified coverage, operating cost, raw travel, fleet usage and runtime distribution. Reject invalid routes before comparing cost, and distinguish a feasible reference/witness from a proven optimum. No generic optimum claim follows from the small regression cases or generated witnesses.

There is no automatic deployment, live replan integration, database migration or PR CI configuration in this package. Docker image builds are not part of any automated check.
