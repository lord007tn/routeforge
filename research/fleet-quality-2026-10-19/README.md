# Cold construction and mixed operational routing

Read the [20 October results](RESULTS-2026-10-20.md) and
[retained failure ledger](EXPERIMENT-LEDGER.md) for the completed 10b comparison.
All eight original-road pairs qualify: cold distance is 69.84–75.40% lower and
warm distance 4.02–8.91% lower than the matched baseline. Mixed warm coverage is
complete, but mixed cold covers only 1,755/2,428 and 3,568/4,853 jobs. Both large
cold residual inputs have separate feasibility proofs; these omissions remain
search failures. The final 5k cold count is still below the 05b pilot's 1,860.

This experiment uses one Linux CPU4 and one worker, a configured 20-second
optimization allocation, and a 30-second limit on measured inclusive pipeline wall time.
The configured allocation is not a hard backend completion deadline. The target
is complete, replayed coverage with free future owner assignments and preserved
operational facts.

The implementation replaces absolute finish-time owner ranking with marginal
route cost, supports shared pickups away from the depot, and allows transactional
relocation of future mandatory work. Actual onboard custody and accepted prefixes
remain fixed. All proposed sequences still pass the full rich scheduler.

Read [ROOT-CAUSE.md](ROOT-CAUSE.md) for the saved distance-gap diagnosis,
[MATHEMATICS.md](MATHEMATICS.md) for the implemented formulas and restricted
arguments, and [benchmark/protocol.md](benchmark/protocol.md) for the comparison
contract. [scenarios/README.md](scenarios/README.md) documents the mixed cases and
their independent feasibility witnesses.

The road distances come from the preserved original Loggi matrix. Fleet orders,
durations, observations, traffic and weather are synthetic. Larger cases repeat
activities over the original 1,001 road nodes. Constructed witnesses use a public
reference road order and are identified separately from cold optimization.

The baseline is engine commit `5f1deb082a4efd7c63f67e827b53747fe43c7a72`.
Both versions compile the same new measurement harness. Final binaries carry a
digest of their frozen source map; the serial supervisor checks that identity
before execution, pins exact request bytes, alternates version order, and saves
external process resources and fresh native replay receipts.

Only matched complete, dispatchable outputs within budget qualify for distance
comparisons. Partial results are retained as coverage/search failures. A failed
bounded search does not establish mathematical infeasibility. These experiments
do not establish state-of-the-art superiority or performance on 10,000 unique
road locations or 10,000 vehicles.

Raw inputs, outputs, executables and source snapshots are retained locally under
`results/fleet-quality-2026-10-19/runs` and in verified local archives. Compact
metrics, resource receipts, logs and archive inventories are intended for Git.
The final aggregate (`../../results/fleet-quality-2026-10-19/published/metrics-final10b.json`)
retains all 28 source-bound arms, including partial comparisons.
No provider deployment or live GPS/traffic integration is exercised here.
