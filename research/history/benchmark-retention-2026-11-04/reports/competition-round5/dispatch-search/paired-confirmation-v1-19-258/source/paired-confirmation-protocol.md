# Paired dispatch confirmation — fixed seeds 19 and 20

Preregistered before confirmation execution, 2026-10-18. The paired development
screen at world seed 18 qualifies for this limited confirmation after all four
outcomes validate, both candidate episodes strictly win and both exercise an
accepted native assignment change. This protocol freezes the algorithm,
estimator, HGS and original instances; only evaluation harness and protocol
changes listed below are allowed relative to development.

## Complete declared schedule

Register all eight outcomes before either cohort starts. Execute world seeds
19 **and** 20, including seed 20 if completed seed 19 loses. Both cases run
after a completed losing/invalid first case. Existing owned-child cleanup and
completeness rules still stop launch if terminal work cannot be proved.

| Cohort seed | Official case | Candidate/control order |
| ---: | --- | --- |
| 19 | ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt | paired, due-neighbor HGS |
| 19 | ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt | due-neighbor HGS, paired |
| 20 | ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt | paired, due-neighbor HGS |
| 20 | ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt | due-neighbor HGS, paired |

The aggregate driver accepts paired seeds 18, 19 and 20 only, defaulting to 18;
marginal retains seed 17. Seeds 19/20 emit `paired-confirmation-v1`. Each driver
run declares its four outcomes and records both registered confirmation seeds
and eight-outcome suite scope. Its existing four-outcome gate remains unchanged:
one cohort alone cannot establish confirmation consistency.

Run fresh, non-overwriting roots, sequentially:

```
python -B engines/dispatch-search/marginal_screen.py --planning-mode paired --seed 19 --name paired-confirmation-v1-19
python -B engines/dispatch-search/marginal_screen.py --planning-mode paired --seed 20 --name paired-confirmation-v1-20
```

Do not choose replacement world seeds, retune parameters or change solver seed.
The frozen solver seed remains 1, independent from the world seed. Forecasts
receive only the public catalogue and currently revealed observations, never
the confirmation world seed or unrevealed requests.

## Pin the actual development implementation before any episode

The case benchmark checks these exact saved development summaries and SHA-256
digests before spawning an arm:

| Case | Development summary | SHA-256 |
| --- | --- | --- |
| 258 | `results/competition-round5/dispatch-search/paired-development-v1-18-258/summary.json` | `d1b620d5a5dc9b4231b11c68b53548a139b843d56c35932347f516b2f110caf3` |
| 458 | `results/competition-round5/dispatch-search/paired-development-v1-18-458/summary.json` | `9788ac17f4c78011c73b98f5578ae14fd2b7ca7f1dd4af94a0b9ec246c7352a4` |

Require exact equality with each pinned receipt for HGS and estimator binary
hashes, every recursively captured estimator Rust/Cargo source, the complete
official-source map, original-instance hash and every immutable entry of
`source_sha256`. Added/deleted immutable source keys are drift as well as changed
hashes. The only allowed differences from development are these evaluation
sources: `benchmark.py`, `marginal_screen.py`, `test_marginal_screen.py`,
`paired-protocol.md` and `paired-confirmation-protocol.md`. None contains the
planning algorithm. Record each allowed evaluation change explicitly.

The frozen HGS digest is
`7ace54f0a2dd5f7211963fa955361e0f83256bb8ebdb4e24129518f3cb3f9361`;
the estimator digest is
`ee7d934dfb576a4f3da5dfda61539c4f97a8de6ef48a02909af3e489612dc9ab`.
Input digests are
`2c87aea0e274a856f3a8c5e8513dcd95cce84a94afa878a02e98f69171839b73`
for case 258 and
`89319f68542834c454974f275b9478d90f4e4f33aca71969a880974b676aa3aa`
for case 458. Complete pinned maps remain in the immutable development receipts.

Persist the checked development path, expected/observed summary digest, exact
comparison booleans, immutable differences and evaluation changes in the fresh
case report. A failed preflight writes `failed_confirmation_preflight_no_work`,
zero executed arms and empty outcomes, then rejects before any episode starts.
It does not fabricate completed arm or cleanup evidence. The aggregate's
existing incomplete-case gate remains failed. The checked development receipt
also joins identity postflight; changing it during execution fails the case.

Freeze the complete confirmation evaluation closure before both cohorts and
keep it identical across all four cases. The permitted evaluation differences
are relative to development, not permission to edit between confirmation runs.
Capture originals/copied executables, nested Rust sources, Python/reference
sources, this protocol, inputs and their exact hashes. Postflight identities
even on failed arms, and preserve all available failures and missing outcomes.

## Unchanged work and timing contract

Keep the paired development policy and all parameters unchanged: four sampled
future covers, the checked due-neighbor joint floor, strict improving toggles
and paired exchanges, directed/time-window/capacity replay and the same bounded
candidate/insertion rules. Require native accepted transactions and a final
dispatch set different from the checked due-neighbor set; completing only the
native floor does not count as exercising the policy.

Every arm uses CPU 16 and one worker. The observed planning cap is 0.30s,
including sampling, encoding, process startup, waiting, independent model replay,
output and hashing, with the existing 40ms Python and 8ms native reserves.
Current dispatch is routed once by unchanged HGS with its existing remaining
allocation and collection deadline at observation start + 2.65s. Preserve
150ms native and 200ms submission reserves. Every complete action must flush
within strict 3s; official grace is excluded. Do not substitute a fixed 1s HGS
allocation or add critics, memory caps or extra optimization work.

Retain full episode CPU/wall/RSS, every strict submission latency, initial/final
joint model receipts, selected IDs, native change/acceptance counters, fallbacks,
complete actions and artifact hashes. Independently replay each complete day in
the original official world and verify the two arms receive identical revealed
arrival streams for their registered case and seed.

## Decision over the whole eight-outcome suite

Require all eight outcomes valid, all four candidate episodes strict realized
whole-day cost wins, and native changed-policy execution in every candidate
episode. Require passed pin preflight, executed-dependency consistency, source/
binary/input postflight, original-world replay and revealed-stream verification
for every case. One invalid or missing outcome, tied/lost candidate episode,
unused native policy or identity drift prevents a consistency claim. Retain
both registered cohorts even when completed results are adverse; diagnostic
model improvement cannot replace realized cost or override the gate.

Passing all conditions supports consistent superiority **on this limited
two-case, two-world-seed suite** only. This remains unlimited fresh-depot
dispatch with road times, windows and capacity, bounded to the existing native
model size. It does not establish general dynamic superiority, moving/onboard
or locked-prefix repair, passenger/cargo policy performance, 5k–10k stops or
10k vehicles. Execution is pending.
