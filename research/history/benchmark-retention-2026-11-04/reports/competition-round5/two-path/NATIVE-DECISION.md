# Two-path assignment: stop after the matched native screen

All six declared Ghent seed42 runs completed with independent full coverage,
zero unassigned work, hard feasibility and objective replay. Every 5k plan
uses 51 vehicles; every 10k plan uses 101. Candidate native SHA is
e7ae730bd48e71bbd96ddc73f36751a3d2e8709d54140a68e095b147a7f1c13a.
Its 29-file actual closure and 31-file test/native union preceded the screen.

| Stops | Two-path | Fresh release4409 | Fresh FILO2 | Gap to FILO2 |
|---:|---:|---:|---:|---:|
| 5,000 | 134762 | 134879 | 135102 | -0.251662% |
| 10,000 | 244990 | 243984 | 242545 | +1.008060% |

The candidate wins both 5k comparisons and loses both 10k comparisons.
Aggregate gaps are +0.557399% to FILO2 and +0.234649% to release. The fixed
both-controls/both-sizes gate fails. No tuning, additional native run, full-eight
expansion, confirmation or promotion follows. Selecting this source for 5k
and another source for 10k would not satisfy the declared single-source test.

All runs use CPU4, one thread, 30s nominal search, 40s whole CPU/wall ceilings
and 8GiB; outer driverCPU21. The algorithm environment is empty. Backend
order is candidate/release/FILO2, then reverse. Source, inputs, constructor,
checkers, model and resources remain the original common comparison contract.
All other builds/tests/helpers/profilers/solvers held throughout. Physical
host isolation is not claimed.

The recorded CPU and peak RSS are sampled process-tree measurements, not exact
hardware instruction counts. CPU seconds candidate/release/FILO2 are
29.62/29.23/28.47 at 5k and 29.69/29.72/29.62 at 10k. Corresponding walls are
30.175443/30.230978/30.678555 and 30.271309/30.226762/30.367393 seconds.
Peak sampled KiB are 28268/25840/78408 and 48532/48476/127888.
Equal configured limits are not identical consumed CPU. In particular, the
candidate consumed 1.15s more sampled CPU than FILO2 in its winning 5k row.
No causal explanation of either win or loss follows from these aggregates.

The 22 unique focused tests, exhaustive restricted assignment oracle and
atomic abort checks establish correctness within their scope. Native Stats
does not separately attribute accepted DP moves versus old repartitions, so
this screen cannot attribute final cost to a particular accepted move or
distinguish overhead from changed search trajectory. No throughput, general
optimality, warm operational, state-of-art or production claim is made.

The initial launcher stopped before creating a plan or invoking a solver
because the results parent directory was missing; see NATIVE-LAUNCH-01.md.
Only that missing parent was created. The six actual optimizer observations
were each run once and remain intact. Root session67408 is terminal/reaped,
exit0; the subsequent actual process census found no matching process.

See [comparison](native-quality/r5-two-path01/COMPARISON.json),
[resource receipts](native-quality/r5-two-path01/RECEIPT.json),
[the unchanged common report](native-quality/r5-two-path01/REPORT.md), and
ROOT_POSTFLIGHT.json for the frozen-input and release checks.
