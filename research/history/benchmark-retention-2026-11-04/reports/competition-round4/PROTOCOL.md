# Round 4: three independent search challengers

The control is the published RouteForge 0.3.2 executable
`16d56c05c5ae20180feef980d8d06f5020d9110c028adbdcf88924e8b79bd2be`,
with full tracked engine source frozen from Git `47e79e6` in
`baselines/baseline-release-16d`. Prior reports and pinned competitors remain
unchanged. Research checkouts and observed licenses are recorded in
`research/SOURCES_ROUND4.json`; installed benchmark binaries/wheels retain
their own identities instead of assuming they match the research revisions.

## Allocations and comparisons

- Static geometric and road comparisons: one CPU, 30-second search setting,
  40-second full-process wall/CPU limits, 8 GiB address-space bound. Native setup,
  JSON parsing and extraction are included in total process measurements.
- Large geometric worker: timed CPU0, builds0–3. Road worker: timed CPU8,
  builds8–11. Dynamic worker: timed CPU16, builds16–19. Root checks/builds4–7,
  any root timed comparison CPU4. Concurrent algorithms never share their
  assigned CPU; these remain shared-host rather than machine-exclusive trials.
- Native dynamic routing: unchanged `due_neighbor(0.35)` dispatch policy,
  one-second router allocation per nonempty epoch inside the official
  three-second controller allowance. Arrival streams, per-epoch canonical
  Problems, singleton hints, dispatch sets and revealed-world replay must match.
- Coverage and hard violations are compared before cost. No partial-route
  distance is ranked against a full solution. Timeouts and unsupported adapter
  contracts remain explicit outcomes. Every published improvement preserves a
  canonical independently verified incumbent floor.

## Declared workload sets

The geometric primary cases are Ghent2 prefixes5k/10k, seeds42/43/44. All seeds
are reported rather than selecting a best result. Antwerp1-5k and Brussels1-10k
are additional observed layouts, not untouched holdouts after round3.

The road primary is original `cvrp-loggi-1000`, seeds42/43/44. Before candidate
selection the road worker declared `cvrp-loggi-400` and `holdout-loggi-600` as
cross-instance checks. These are existing lab datasets, so no claim of globally
unseen training data is made. The source Loggi matrices are symmetrized roadway
distances; their travel durations are synthetic. A general directed candidate
requires separate directed oracles, not an assertion that Loggi is asymmetric.

The existing dense PyVRP adapter is used on exact integral road objectives only
when source and adapter-rounded clocks are both proven redundant for every
simple route. Fractional objectives/demands, binding clocks or unsupported rich
constraints are rejected. Source geometry supplies hints without replacing arc
costs. Original road matrices and clocks are independently replayed.

The native dynamic set is the same seven context/days: ORTEC458/17,
ORTEC258/13/31, ORTEC327/23/43, ORTEC313/11/53. These are simulated fresh-depot
dispatch waves and are distinct from already-onboard/locked operational replay.
Frozen prior controls may be referenced for exploratory diagnoses only with
strict identity/model/world equality. Any such reuse is labeled; historical
timing is never presented as a fresh simultaneous speed measurement.

## Implementation and selection discipline

Each challenger starts in an isolated Rust module/example. The production
selector is changed only after correctness checks and paired measurements.
New methods are original implementations informed by primary papers and source
mechanisms. FILO2 stays an isolated GPL benchmark, with no copied or linked
implementation in the MIT engine.

Every tried candidate has its actual executable hash, source/config closure,
commands, inputs and outputs retained. Compiler/layout/deadline sensitivity is
reported. A prototype score is not relabeled as a later integrated executable.
Configurations are frozen before evaluation across the declared full set;
adverse seeds, regressions and failed mechanisms are retained.

The current hypothesis is that structural search work matters more than a
larger proposal count: localized ruin/recreate for 5k–10k, exact cached soft
route labels for short dynamic epochs, and directed penalized exchanges plus
route inheritance for road capacity barriers. These are hypotheses pending
measurements, not winning claims.
