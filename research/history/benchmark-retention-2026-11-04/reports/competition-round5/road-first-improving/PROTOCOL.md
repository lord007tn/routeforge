# Road first improvement: pre-cost policy and gates

Status: source-only experiment. No compilation, tests, profiling, optimizer run,
or objective observation is authorized during the root measurement hold.

Status update, before any benchmark cost: the root subsequently released focused
source/correctness/build work. Those checks and no-optimizer preflight passed;
see QA.md/QA.json. Native benchmark quality/performance still requires separate
root GO. The policy, cohort and budgets below were declared before that work.

## Frozen basis and the single policy change

The basis is the original MIT road kernel from release 0.3.3, published binary
SHA-256 `440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d`.
Its immutable source is
`baselines/baseline-release-4409/source/src/road_memetic.rs`, SHA-256
`b4114f1e61aa9ab9a08c7a93b71ef1518aa3daad257a17682812752dfb6a8909`.
The live original road kernel currently has the same source bytes. No original
module, manifest, published binary, or existing experiment is edited.

For each anchor in the original shuffled anchor order, the new policy chooses
the **first strictly improving descriptor** in the original enumeration order:
empty-route block relocations, then the original ordered proximity list and its
original reversal, relocation, swap, block exchange, and tail operators. It
commits that descriptor and continues with the next anchor. It does not add a
neighbor shuffle or finish a candidate pair before taking an improvement.
The disabled policy evaluates the entire anchor and chooses the original best
descriptor. Native defaults enable the new policy; all preexisting config
defaults retain their release values.

The descriptor application, route refresh, owner/position reindex, tested-anchor
timestamps, capacity penalties, original SWAP* phase/cache, perturbation,
crossover, population/acceptance, constructor, guard, and canonical publication
are retained. No formula, physical constraint, objective, input, or deadline is
weakened. In particular, private soft-capacity states are still allowed and only
a complete canonical feasible incumbent may be published.

Source clarification: the original road kernel applies a selected internal
descriptor directly via `commit`; it has no per-descriptor canonical verifier.
After reviewing this source fact, the root approved retaining the exact original
commit path and instructed that no native admission hook be introduced. There
is therefore no new rejection stage or rejection-continuation claim. Canonical
validation remains at the original publication boundary.

## Provenance and comparator boundaries

The inspiration is a source observation in the pinned PyVRP checkout at
`abe53138ca43bce75ed95c99e37c7452f14e53d2`, specifically
`pyvrp/cpp/search/LocalSearch.cpp`. The implementation transforms our own frozen
Rust source independently; no PyVRP code is copied. This checkout is separately
identified from the timed PyVRP 0.14.0 wheel. The previous identity receipt is
`results/competition-round4/road-search/PYVRP_IDENTITY.json`; actual future
measurement must capture the installed wheel identity again.

The original Loggi 400/600/1,000 road matrices are symmetric, as documented in
the retained round-4 report. Directed oracle tests establish general directed
formulas, not asymmetry of those original fixtures.
The old 400/600 development observations, E's 1,000 seeds 42/43/44, and rejected
late-acceptance/timestamp variants remain visible development history. No claim
of blind holdout or a causal explanation for their losses is made.

## Source and correctness gates, before native cost

1. Save the exact original bytes and reconstruct the isolated module from them
   plus a unified source diff. Record hashes for every new source and template.
2. Compile the exact frozen original source as an independent test reference,
   with an explicitly identified test-only diagnostic append. Compare disabled
   policy fixed-work traces for multiple directed, multidimensional,
   soft-capacity, fixed-charge, and empty-route fixtures and seeds. Compare
   route order, refreshed route/load/reversal/prefix fields, full current/best/
   accepted/population states, penalty/history, RNG, and all legacy counters by
   exact integer/float-bit representation. Avoid clock-based loop termination in
   this oracle; retain nonbinding deadlines in work functions. Assert exactly
   all 24 epochs from each run, and assert watchdogs remain nonbinding before
   and after every epoch and at publication; an available matching prefix is
   insufficient.
3. Retain the frozen kernel's directed delta, all-gap SWAP*, top-three cache,
   block/tail, inheritance/job-conservation, and cache-drift tests. Add independent
   full-order/score recomputation for selected first descriptors, an early
   improvement versus a later better improvement, empty-route priority, and
   unchanged no-improvement work. Test-only instrumentation may record scan
   order and selection; it does not change the native commit transaction.
4. Independently replay enabled public output; preserve every original support
   refusal and canonical incumbent floor. Run focused release tests, strict
   Clippy and release build only after the root releases the current hold.
5. Freeze binary, actual Cargo dependency closure, source reconstruction, full
   config and build/runtime identities before the first objective is observed.

## Intended future matched cohort, subject to root harness approval

The root confirmed the unchanged common `benchmarks/round5.py` contract: all
three original road IDs `cvrp-loggi-400`, `holdout-loggi-600` and
`cvrp-loggi-1000`, seed 42, fresh `pyvrp-matrix-original` and `baseline-4409`
controls, one pinned CPU 8, 30-second nominal search, 40-second external wall
and CPU guards and 8 GiB memory. The outer driver is CPU 21. Suite output stays
inside the existing `results/competition-round5/benchmark-lab` contract root.
Backend orders are fixed before cost: candidate/release/PyVRP for 400,
release/PyVRP/candidate for 600 and PyVRP/candidate/release for 1,000.

The owned driver must have a no-optimizer `--preflight-only` mode. Before the
first cost it must require a binary/dependency-closure pin, passed correctness
gates, full defaults/config, source reconstruction, live and saved source hashes,
all common harness/interpreter/model-input identities and fresh installed PyVRP
0.14.0 relevant Python/native file identities. All nine outcomes, including any
failure or loss, are retained. Ranking must use the unchanged common
`matched_pair`/`rankable` checks with all three cases against both controls,
complete coverage and zero violations for every record. No launch is authorized
until correctness/source/pin prerequisites pass and the root separately says GO.
Do not tune 600 alone or select a different source per case. Report nominal
search, measured process CPU/wall, setup inclusion,
complete coverage and violations separately. A single development cohort may
reject a policy; it cannot establish general superiority. Untuned repeat and
confirmation are separate decisions after the complete cohort.
