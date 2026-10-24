# Independent source review: final acceptance checker

Reviewed 21 October 2026. Final hashes read and verified:

- `work/check-fleet-coverage-final.py`:
  `29853F2DD0480D87E57FF2070609D265E6D965B34A2914B1ECA17D93E43DC08C`
- `work/test_check_fleet_coverage_final.py`:
  `AE11F085504727A028EB6ECE3CC827CE2B5836674F303D0A8F9E9F4D82F87042`

## Decision: source review passed

No outstanding material acceptance or row-retention issue found in these final
bytes. This review executed no tests, native tools, optimizers or large result
parsing. The root reported passing the original five tests; the final source has
seven tests and requires the root's final execution. This review is not a claim
that a final 14+2 benchmark or any candidate passed.

## Scope and acceptance traced

- Positive and negative reports enumerate each frozen input index, rather than
  successful metrics files or summary rows. Every enumerable indexed row keeps
  both baseline/candidate arms. Missing/malformed artifacts produce errors and
  unknown metrics/inventories. Existing malformed artifacts retain byte hashes.
- A final positive run needs exactly 14 rows **and** byte identity with registered
  `indexes/all14.json`. The negative run must match registered `negative2.json`
  and contain both expected negative probes exactly once. Registered indexes are
  hashed again after processing; an equal-sized replacement cohort cannot pass.
- Each candidate positive arm needs complete dispatchable required coverage,
  zero missing/unassigned jobs, independent fresh replay zero, unchanged full
  residual models, source/binary identity and registered resources. A physically
  valid partial baseline remains explicit rather than failing candidate full
  coverage or masquerading as a complete route comparison.
- `distance_improvement_percent` stays null. The checker does not calculate a
  win from a candidate versus a partial baseline. Actual visit inventories are
  descriptive; original-world native replay remains authoritative.
- Exact saved request bytes bind to the index; metrics bind request/result/source/
  executable hashes; summary metrics bind raw metrics; plan/index/summary hashes
  bind the run. The reused model checker validates full model equality, coverage
  accounting, native execution/fresh replay receipts and canonical world hashes.
- Source-map entries must stay inside their frozen source root and retain their
  hashes. Frozen executable bytes and non-optimizing source identity are checked.
  Positive/negative cohorts must use the same frozen engines. Checker dependency
  hashes are rechecked, without changing the older frozen helper sources.
- Configuration remains 20,000ms backend, 30,000ms inclusive measured pipeline,
  one worker and CPU4. Elapsed time must be finite, nonnegative, within 30,000ms
  and agree with the budget flag. Whole-process CPU/wall/RSS values are retained;
  their finite/nonnegative validation does not invent an additional CPU allowance.
- The impossible-pickup probe must preserve exactly its required missing job,
  return a physically valid nondispatchable partial plan, replay zero, remain
  within budget, and stay route-quality unqualified. The missing-odometer probe
  must reject with exit1 and the typed diagnostic while producing no solved
  metrics/result/replay. Its physical replay count and solved metrics remain null.
- Output tags cannot escape the fixed new `published` directory. Existing output
  sets are refused and every output file uses exclusive creation. Original runs,
  requests, frozen engines and earlier reports are read-only inputs.

## Findings resolved before final freeze

1. A 14-row count alone did not identify the registered cohort. Exact registered
   index bindings and post-run index rechecks now enforce the intended 14+2 set.
2. `math.isfinite` on an enormous valid JSON integer could raise `OverflowError`
   and abort row retention. `finite_number` now rejects booleans, invalid types,
   nonfinite values and integer conversion overflow for budgets/resources. A tiny
   huge-integer regression covers this path.
3. The unchanged legacy `successful` helper treats `False == 0` as success.
   A local strict receipt predicate now requires an integer zero for raw negative
   success receipts and the source-identity receipt, preserving the frozen helper.
4. The odometer failure diagnostic now requires an actual string; converting an
   arbitrary object to text cannot make it match an expected rejection reason.

The seven test sources meaningfully cover cohort replacement, retained missing/
malformed arms, partial candidate rejection, partial baseline preservation,
unknown rejected metrics, invalid budgets/boolean receipts and huge integers.
They do not substitute for executing the checker over the complete saved cohort.

The report deliberately sets `all_prior_capabilities_certified` false. Missing
large-case fuel, business objectives, unsupported fleet features, real live
provider truth and production readiness cannot be certified by these artifacts.
Lazy rich-scheduler probes have a separate counter; old candidate-evaluation
counts are not presented as all computational work.
