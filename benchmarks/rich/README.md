# Rich-constraint comparison

The classic benchmarks ([../compare](../compare/README.md)) only exercise what every
solver shares: capacity, time windows and pickup-and-delivery. Real fleets add
cargo rules, passenger rules, fuel, driver hours and traffic. This comparison
asks a dispatcher's question: **how much of the plan can actually be driven?**

## Method

1. [`generate.py`](generate.py) builds a city fleet problem with every
   constraint family RouteForge models (deterministic per size and seed):
   three depots; vans, refrigerated vans and minibuses with kg and seat
   capacities; parcels, chemicals and cold-chain deliveries (fridge, 2–6 °C,
   at most 3 h onboard, never with chemicals); passenger trips with male and
   female groups, minibuses that never mix them and a 45 min ride limit; split
   time windows; fuel with four stations; EU-style driving rules (4.5 h, then a
   45 min break; 9 h a day); and rush-hour traffic.
2. RouteForge solves the full problem (`ROUTEFORGE_KERNEL=auto`, one core).
3. OR-Tools, VROOM and PyVRP each solve the subset they model natively
   ([`compete.py`](compete.py)): depots, shifts, capacities, maximum route
   duration, the fridge skill (PyVRP's open-source edition has none; its adapter
   emulates it with routing profiles), every time window (PyVRP: their hull),
   service times and pickup-and-delivery pairs, on free-flow integer matrices
   rounded up. Every job is optional with a large penalty.
4. [`score_plan`](../../engines/routeforge-v3/examples/score_plan.rs) times every
   route of every plan under the **full** problem with both of RouteForge's
   timers (the exact scheduler with its widest beam and the fleet kernel
   replay), allowing any waiting, and replays it alone through the independent
   verifier. A route counts as executable only if a timing passes. Broken
   routes then drop, greedily and in visiting order, every job that keeps them
   broken; what remains is reported as "after dropping violations".

Budgets are max(30, jobs/20) seconds per solver on one pinned CPU, one seed.

### Regional scenario (0.5.0)

`--scenario regional` exercises the constraint families added in 0.5.0: a 240 km
region with three depots and nine truck parks declared as rest areas; small vans
(600 kg, cheap per kilometre) that may return to their depot twice for more goods
(20 min per reload) and trucks (2.4 t, dearer per kilometre and hour, higher fixed
cost) that make one trip; depot deliveries of 40–250 kg with all-day or three-hour
windows; and EU driving rules with split breaks, extended days left for some
drivers and part of the week's 56 h already driven.

The adapters pass every vehicle's prices (fixed, per kilometre and per hour; arc
based, so waiting is not priced) to OR-Tools, VROOM and PyVRP, and the reloads to
PyVRP, the only one of them that models multi-trip routes: a separate reload
depot at the vehicle's depot whose service duration is the loading time, since
PyVRP charges a depot's service at the start of every trip from it. None of them models the
driving rules or rest areas. Plans that choose their own reload points (PyVRP's and
RouteForge's) are timed at those points.

## Run

```sh
cargo build --release --manifest-path ../../engines/routeforge-v3/Cargo.toml --bins --example score_plan
export ROUTEFORGE_BIN=../../engines/routeforge-v3/target/release/routeforge
export SCORE_BIN=../../engines/routeforge-v3/target/release/examples/score_plan
python run.py out 250 500 --seconds 30 --cpu 2
python run.py out 1000 --seconds 50 --cpu 2
python report.py out-summary out/results.jsonl
python run.py out-regional 250 500 --seconds 30 --cpu 2 --scenario regional
```

## Results

0.5.0: [city](../../docs/results/0.5.0/rich-city/summary.md) and
[regional](../../docs/results/0.5.0/rich-regional/summary.md) (0.4.0:
[docs/results/2026-10-24/rich](../../docs/results/2026-10-24/rich/summary.md)).
RouteForge's plans are executable on every route. In the city fleets the other
solvers put 95–100% of the jobs on routes, but only 30–50% of those jobs sit on
routes that can run once cargo, passenger, fuel, rest and traffic rules apply;
even after dropping the jobs that break them, RouteForge serves 9–28% more jobs
than the best of them. In the regional fleets RouteForge serves every job at
250–1,000 jobs; PyVRP serves as many at 250 and 500 jobs, and RouteForge's plans
cost 4–10% less under the declared prices.

## Fairness notes

* The other solvers are not given constraints they cannot express. Some could be
  approximated by hand (OR-Tools can model ride limits and incompatible cargo
  with extra dimensions and constraints, VROOM and OR-Tools can place breaks);
  these adapters use each solver's direct features only.
* Scoring times each sequence with RouteForge's own timers. Both are bounded
  searches, so a sequence they cannot time is "not found executable", not proven
  infeasible. Both timers schedule every RouteForge route of these runs.
* A broken route could be repaired better than by the greedy drop; the column
  is a lower bound on what each plan could be salvaged to.
