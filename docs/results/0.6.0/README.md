# RouteForge 0.6.0 operational measurements — 25 October 2026

All **51 of 51** outputs were complete, dispatchable and independently replayed.
The occupied-fleet profile served **10,000 paired jobs / 20,000 mandatory
activities with exactly 5,000 occupied vehicles (3,000 cargo trucks and 2,000
passenger minibuses)**, on all three seeds. Its external
solve-process wall times were 29.997–30.091 seconds (median 30.083); the 30-second
nominal search budget was exceeded by process overhead on two seeds. These are
synthetic feasibility/scale measurements, not real-road or production acceptance.

| Cohort | Runs | Jobs | Max activities | Input vehicles | Used vehicles | Used cargo trucks | Complete + replayed | Process wall s | Max RSS MiB | Wall overruns |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| cold-10000 | 3 | 10000 | 20000 | 5000 | 626–627 | 376–377 | 3/3 | 29.795–30.336 | 122.7 | 1 |
| cold-5000 | 3 | 5000 | 10000 | 2500 | 314 | 188 | 3/3 | 19.749–19.836 | 65.6 | 0 |
| dynamic-100 | 21 | 100–101 | 202 | 50 | 8 | 4 | 21/21 | 1.970–2.538 | 9.1 | 9 |
| dynamic-1000 | 21 | 1000–1001 | 2002 | 1000 | 64 | 38 | 21/21 | 9.850–10.483 | 32.6 | 8 |
| occupied-10000 | 3 | 10000 | 20000 | 5000 | 5000 | 3000 | 3/3 | 29.997–30.091 | 140.7 | 2 |

## Method and interpretation

- Three deterministic seeds (1, 2, 3), serial runs, one Linux CPU pinned with
  `taskset -c 2`, `ROUTEFORGE_KERNEL=auto`, on Windows/WSL2. No competing solver
  benchmark ran concurrently. Budgets were 2 s (`dynamic-100`), 10 s
  (`dynamic-1000`), 20 s (`cold-5000`) and 30 s (both 10k-job cohorts).
- Jobs are atomic pickup/drop pairs, with kg/pallet/seat capacities, passenger
  sex-group and driver permissions, cargo incompatibilities and fridge equipment,
  multiple windows, fuel, driver calendars/break limits, per-vehicle rates,
  traffic and weather. Every job is required. Coordinates, jobs, conditions and
  observations are fictional. There are `2*jobs+1` unique planar location records;
  those are not unique real road nodes. New dynamic work reuses registered nodes.
- The seven dynamic arms are cold planning, storm/traffic update, a closure on
  a previously used directed leg, reopening plus changed/new stops, reduced
  capacity, truck outages, then driver outages. These are predeparture depot
  observations; they do not model actual vehicle movement between revisions.
  The 1k-truck final arm declares 100 unavailable trucks and 100 forbidden drivers.
  Onboard partial-delivery/capacity and closure/driver behavior is covered by
  separate native regressions, not inferred from these depot traces.
- The mixed fleet is three fifths cargo trucks and two fifths passenger minibuses.
  Input vehicles, occupied routes and used cargo trucks are reported separately. The four-stop
  occupied profile forces at least 5,000 routes for 20,000 activities; all 5,000
  are actually used, including 3,000 cargo trucks. The less constrained 5k-vehicle profile uses only 626–627 vehicles.
- Each successful solve/replan was freshly checked by `validate` or
  `validate-replan` against its saved input. **20 of 51** external process times
  exceeded the nominal search budget. All internal validity/coverage results
  remain valid, but this is not a hard latency guarantee. Fresh replay is a
  separate process and its wall time is reported separately in the CSV.
- RSS is Linux GNU `time` maximum resident set (KiB converted to MiB in the table),
  not whole-machine memory. No competitor comparison or cost-optimality claim is
  made. Reloads, handovers, transfers, exposure and business selection have their
  own tests/cohorts; they are not all present in this generator.

## Identity and retained receipts

The exact engine binary SHA256 is
`dad8022117fbb8356c425c6f04fcbb9684b0275bfb0a5e3bdff0f8dd5171802a`.
Manifests pin source revisions `a5f2200`, `88067ab` and `65518b5`; all were clean
when measured. Their engine source is identical; the later commits change
provider guards, a business JSON example or benchmark reporting/profile controls.
Version is 0.6.0. Inputs are independently hashed per arm in [results.csv](results.csv).
The complete environment/source/budget declarations are in [manifests.json](manifests.json).

Raw input/output/replay/stderr files are not published. The CSV's `used_trucks` column for the
first four cohorts was derived from those retained outputs after measurement;
the cargo/passenger split is derived from the retained vehicle capacities and
occupied route IDs for every cohort (and is now recorded by the runner);
the occupied cohort records it directly. No raw customer data is involved.
Reproduce with [the generator and runner](../../../benchmarks/operations/README.md).

## Constraint and integration verification

- `cargo test --locked --release`: **381** engine tests pass with the kernel
  unset, and **381** pass with `ROUTEFORGE_KERNEL=1`.
- Business integration: **14** tests pass; saved live ingestion/Google decoder:
  **20** pass. Provider acquisition: **7** Python tests pass, including HTTP
  redirects, partial responses, departure expiry and API-key non-persistence.
- Formatting, release clippy on all targets of all three crates (`-D warnings`),
  Python byte compilation and a redacted diff secret scan pass. The complete
  local validation script returned exit 0 after the PowerShell stderr wrapper
  was corrected; earlier successful test text is retained separately.
- The executable split-order example produces two truck routes, one USD 50.00
  projected reward, USD 20.01 operating cost and USD 29.99 projected contribution;
  a fresh core replay passes. This is a fictional projected quote, not revenue
  earned or booked in an accounting system.
- Final provider code fetched an actual non-commercial Open-Meteo response and
  converted its hourly conditions. The raw bytes, SHA256 and capture receipt are
  retained locally. This establishes HTTP acquisition/decoding, not forecast
  accuracy, corridor coverage or calibrated safe driving conditions. Google
  request generation/decoding boundaries are tested; no billable Google call
  was made and live Google execution remains unverified.

Current supported semantics and remaining limits are in the
[operational ledger](../../OPERATIONAL-CONSTRAINTS.md). In particular, sparse live
road ingestion beyond 1,000 locations, future capacity schedules, arbitrary
convoys/transfer networks and automatic physical accident recovery are not
established by these results. The application host owns durable authenticated
events and current-revision publication. No hosted service was deployed.
