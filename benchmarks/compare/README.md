# Classic benchmark comparison

A reproducible, matched comparison of RouteForge with three open-source routing
solvers on the standard academic instances for vehicle routing with time windows
(VRPTW) and pickup and delivery with time windows (PDPTW).

| Solver | Version | Licence | Method (as configured here) |
|---|---|---|---|
| RouteForge | this repository | MIT | Fleet kernel (`ROUTEFORGE_KERNEL=auto`): string-removal ruin and recreate with simulated annealing |
| [PyVRP](https://github.com/PyVRP/PyVRP) | 0.14.1 | MIT | Default `pyvrp.solve`, iterated local search over HGS-style neighbourhoods |
| [Google OR-Tools](https://github.com/google/or-tools) | 9.15.6755 | Apache-2.0 | Routing library: cheapest insertion (PDPTW) or cheapest arc (VRPTW), then guided local search |
| [VROOM](https://github.com/VROOM-Project/vroom) via [pyvroom](https://github.com/VROOM-Project/pyvroom) | pyvroom 1.15.2 | BSD-2-Clause | Exploration level 5 (its maximum), stopped at the time budget |

Results: [docs/results/0.5.0/classic](../../docs/results/0.5.0/classic/README.md)
(`summary.md`, per-instance `instances.csv`, solver versions). Over 184 instances
the mean gap to the best-known solutions is 0.18% for PyVRP, 0.20% for
RouteForge 0.5.0, 2.33% for VROOM and 6.51% for OR-Tools; RouteForge reaches the
best-known solution on the most instances (135) and leads on Solomon VRPTW and
on the 400–1,000-customer pickup-and-delivery sets. The 0.4.0 run is in
[docs/results/2026-10-24/classic](../../docs/results/2026-10-24/classic/README.md).

## Instances and conventions

Instances and best-known solutions (BKS) come from the PyVRP benchmark collection,
[PyVRP/Instances](https://github.com/PyVRP/Instances) (MIT), at the commit recorded
with each result set.

| Set | Source | Instances used |
|---|---|---|
| `vrptw100` | Solomon (1987) | all 56 |
| `vrptw200`–`vrptw1000` | Gehring and Homberger (1999) | per class C1, C2, R1, R2, RC1, RC2: instance 1 (and instance 6 at 200) |
| `pdptw100` | Li and Lim (2001) | all 56 |
| `pdptw200`–`pdptw1000` | Li and Lim (2001) | per class: instance 1 (and instance 6 at 200) |

* **VRPTW** follows the DIMACS 2021 implementation challenge: Euclidean distances
  truncated to one decimal, travel time equal to distance, total distance as the
  objective (not the older hierarchical vehicles-then-distance objective). The
  integer data are tenths, so every solver works on identical integer arcs.
* **PDPTW** follows PyVRP's `exact` rounding: distances, times and service
  durations are scaled by 1,000 and rounded.
* Each instance file states its fleet size; using fewer vehicles is allowed.

`instances.py` reads both families; PyVRP reads the same files itself with the
matching rounding function. `selftest.py` confirms that the shipped reference
solutions are feasible at exactly their stated cost under these conventions.

## Protocol

* **Budget:** `max(10, customers / 10)` seconds per run: 10 s at 100 customers up to
  100 s at 1,000.
* **Hardware:** one pinned CPU per run (`taskset`), all solvers single-threaded
  (`RAYON_NUM_THREADS=1`, OR-Tools and PyVRP are single-threaded, VROOM gets
  `nb_threads=1`). Six lanes run in parallel on separate cores; every solver runs
  each instance on the same core, one after another.
* **Scoring:** solver-reported costs are ignored. `check.py` rescores every route
  set: each customer visited exactly once, capacity (prefix loads for PDPTW),
  service starting inside the window with waiting allowed, return to the depot
  before it closes, pickup before delivery on the same route, and at most the
  stated number of routes. A run that violates anything, or misses a customer,
  counts as unsolved; its cost is not used.
* **Gap** is `100 × (cost − BKS) / BKS` over solved runs. Ties are within 0.005%.
* **Seeds:** one seed per instance unless the summary says otherwise. Run-to-run
  variation is real (the time-based schedules make even a fixed seed
  nondeterministic), so single-instance differences below about half a percent
  are noise.

## Running

```sh
python -m venv .venv && . .venv/bin/activate
pip install ortools==9.15.6755 pyvrp==0.14.1 pyvroom==1.15.2 vrplib numpy
git clone https://github.com/PyVRP/Instances instances
(cd ../../engines/routeforge-v3 && cargo build --release)
export ROUTEFORGE_BIN=$PWD/../../engines/routeforge-v3/target/release/routeforge

python selftest.py instances C101 R201 lc101 lr105          # convention check
python run.py results.jsonl instances vrptw100 pdptw100 \
    vrptw200 pdptw200 vrptw400 pdptw400 --cpus 2,4,6,8,10,12
python report.py out results.jsonl                            # summary.md, instances.csv
python versions.py instances > out/versions.json
```

`run.py` is resumable: runs already in the output file are skipped. A later
results file passed to `report.py` overrides earlier records for the same
instance, solver and seed, so one solver arm can be re-run on its own.

## Reading the results fairly

* These are pure VRPTW/PDPTW instances. PyVRP is purpose-built for them. RouteForge
  carries a general constraint model (drivers, fuel, passengers, cargo, transfers,
  live state) through every move evaluation and pays for that generality here.
* OR-Tools and VROOM run with standard, documented settings, not tuned per
  instance. Other settings can do better.
* The comparison measures solution quality at a fixed, short budget on one core.
  It says nothing about multi-core scaling, memory or problem features outside
  these two classes; see the [capability comparison](../../docs/CAPABILITIES.md)
  for those.
