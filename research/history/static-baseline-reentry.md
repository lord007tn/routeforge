# Re-enter the stronger static reference before another kernel rewrite

The fresh seed75 comparison confirms that Quiet15 and the published0.3.3
kernel outperform the current experimental kernel on both tested sizes.
FILO2 still wins both cases. This is one development seed on two related
Ghent instances, not a claim of general superiority or statistical confidence.

| Stops | FILO2 | Quiet15 | Published0.3.3 | Current routes-local |
| --- | ---: | ---: | ---: | ---: |
|5000|134001|134765 (+0.5701%)|134959 (+0.7149%)|137099 (+2.3119%)|
|10000|243050|243124 (+0.0304%)|244435 (+0.5698%)|249411 (+2.6172%)|

Lower total distance is better; percentages use the corresponding FILO2 cost.
All eight plans independently validate with complete original-model coverage.
The initial dedicated saved audit passes845 SHA checks and replays native
partitions, business ID mappings and final canonical publication. All eight
measured whole processes fit30s wall/CPU, CPU4, one worker and8GiB; their
actual consumption is retained, not asserted equal. Internal timer origins
differ. The registered decision is `stop_no_both_size_filo_win` with exit1,
a valid negative quality result. Every original owned process group is absent
after terminal completion. See the fixed protocol (`../../engines/tour-search/verification/reentry-protocol.md`)
and immutable results (`../../results/competition-round5/tour-search/route-reentry-ghent2-75/summary.json`).

The fixed round-four report (`../../results/competition-round4/benchmark-lab/REPORT.md`)
uses the original Ghent2 data, nearest-integer distances and complete coverage.
At seeds42/43/44 its5000-customer mean is134726.33 versus FILO2's133914,
and its10000-customer mean is244274.67 versus242462.33: gaps0.607%/0.747%.
The current seed74 experimental kernel returns137444/249686 versus
134006/242144. These are different seeds, builds and harnesses. Round four
allows nominal30s search with40s outer limits; current screens enforce30s
complete wall time and reserve publication/supervision time. CPU4, one worker
and8GiB are shared settings, not evidence that the two timing contracts match.

The checked5000-customer original input hash and the objective agree; the
10000-customer input is identified by the matching dataset path in these reports.
Nevertheless, across-seed
results cannot establish a causal quality ranking or throughput improvement.
The fresh comparison above adds the recovered Quiet15 to those three arms.
Its binary and exact25-control environment were fixed before any timed arm;
all27 compiled source entries and compiler dependency bytes were captured.
It is a recovered executable, not a fresh clean reproducibility claim. A
fresh optimized canonical publisher build separately binds its actual local
source closure. The tiny compatibility preflight retains an initial refused
zero-iteration fixture and a subsequent one-iteration triangle pass; neither
is a quality or scale result.

The frozen large-instance selector (`../../baselines/baseline-release-4409/source/src/solver.rs#L2086`)
uses localized CVRP search (`../../baselines/baseline-release-4409/source/src/localized_cvrp.rs`)
with a bundle absent from the experimental kernel: multiroute contiguous
strings; periodic whole-route removal; several stochastic reconstruction
orders with insertion blinking; angular/neighbor giant-order regional exact
capacity Split; simultaneous feasible three-route rotations; and wider local
search under stagnation. Reference-relative annealing is part of that bundle,
but annealing alone already failed its separate experimental screen.

Current routes-local instead combines small fixed-owner regret reconstruction,
bounded root education, SWAP*, short block/tail variants and bounded ejection
chains. Some current moves are stronger individually. Operator names alone do
not explain how many useful basins are reached within the budget. The bundle
now has a measured advantage over the experimental kernel in these two cases.
Which mechanism causes that advantage remains unidentified: this four-arm
comparison is not an operator ablation.

The subsequent candidate preserves Quiet15's bundle and final pair phase while
replacing the regional decoder in its certified integer capacity domain.
The [linear Split derivation](linear-split/README.md) reduces fixed-order
decoding from a scan over feasible starts to O(k n), permitting an eight-route
region instead of four. Faster exact decoding does not guarantee a better
customer order or a routing win. This is established Split mathematics,
implemented independently; no new mathematical optimality claim follows.
The fresh seed76 six-outcome screen validates all plans but loses to Quiet15
and FILO2 at both sizes; the eight-route policy is not promoted. Its exact
costs, activation and remaining nomination hypothesis are retained with the
linear Split derivation. The published executable remains unchanged.
