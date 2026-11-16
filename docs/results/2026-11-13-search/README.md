# Search at scale and event replanning — 13 November 2026

The same requests, budgets and CPUs for two builds: the million-scale release
candidate (`d413c90`, "old") and the indexed kernel (`bc9901c`, "new"). 42/42
ladder outputs are complete and pass replay by their own build and by the
other build's verifier. These are fictional planar fleets; they measure search
progress in a fixed budget, not optimality and not road-network capacity.

## Search ladder

`balanced-fleet` (paired pickups and deliveries, mixed trucks and minibuses, every
job required), seeds 1/2/3, `ROUTEFORGE_KERNEL=1`, 16 workers on CPUs 2–17,
default iteration cap. Cost is the verified objective (vehicle, distance,
duration and fuel prices); lower is better.

| Stops | Jobs / vehicles | Budget s | Complete seeds (old; new) | Median cost, old | Median cost, new | Cost change by seed | Vehicles used, old | Vehicles used, new | Process wall s, old | Process wall s, new |
|---:|---|---:|---|---:|---:|---|---|---|---|---|
| 1,000 | 500 / 65 | 5 | 3/3; 3/3 | 5,531 | 5,551 | -0.5% to +0.4% | 33–33 | 33–33 | 4.9–4.9 | 4.9–4.9 |
| 10,000 | 5,000 / 625 | 10 | 3/3; 3/3 | 53,571 | 47,710 | -11.6% to -8.5% | 314–315 | 317–321 | 9.9–9.9 | 9.7–9.8 |
| 25,000 | 12,500 / 1,565 | 15 | 3/3; 3/3 | 135,704 | 114,977 | -20.2% to -14.4% | 792–793 | 789–792 | 14.9–14.9 | 14.5–14.9 |
| 50,000 | 25,000 / 3,125 | 20 | 3/3; 3/3 | 313,202 | 227,968 | -27.9% to -24.3% | 1,585–1,598 | 1,580–1,581 | 20.0–20.3 | 19.6–20.1 |
| 100,000 | 50,000 / 6,250 | 30 | 3/3; 3/3 | 667,055 | 449,903 | -34.0% to -31.9% | 3,170–3,174 | 3,140–3,145 | 31.0–32.6 | 29.1–32.3 |
| 250,000 | 125,000 / 15,625 | 60 | 3/3; 3/3 | 1,153,831 | 1,119,637 | -3.2% to -2.7% | 7,842–7,852 | 7,836–7,840 | 63.4–65.9 | 59.0–64.8 |
| 1,000,000 | 500,000 / 62,500 | 180 | 3/3; 3/3 | 4,536,000 | 4,412,059 | -3.3% to -1.5% | 31,414–31,448 | 31,375–31,419 | 196.9–225.4 | 185.4–229.6 |

- At 1,000 stops neither change applies (the index starts at 2,000 jobs); the
  ±0.5% spread there is the run-to-run noise of this shared host.
- From 10,000 to 100,000 stops the old build searched the whole request on one
  worker and read the whole fleet in every iteration; the gain grows with size.
  At 250,000 stops and above the old build already split the request across
  workers, so the gain is the per-part search speed only.
- On this workload most of the distance is the drive between the single corner
  depot and routes of at most 16 jobs (by a rough estimate about 2.4 of the
  3.0 km per job at 100,000 stops), which no search removes. The remaining
  headroom is small; other geometries will differ.
- Maximum native RSS: 5.49 GiB (new) and 5.38 GiB (old) at one million stops.

### Construction only

One seed, `max_iterations: 0`, same inputs as the 29 October matrix:

| Stops | Cost, old | Cost, new | Vehicles, old | Vehicles, new | Kernel construction s, old | new |
|---:|---:|---:|---:|---:|---:|---:|
| 10,000 | 77,580 | 61,704 | 318 | 325 | 0.17 | 0.29 |
| 100,000 | 677,756 | 521,986 | 3,168 | 3,241 | 8.5 | 2.1 |
| 250,000 | 1,402,845 | 1,305,160 | 7,936 | 8,047 | partitioned | partitioned |
| 1,000,000 | 5,051,901 | 4,934,244 | 31,612 | 32,066 | partitioned | partitioned |

The indexed construction opens 1–2% more vehicles and costs 2–23% less.
`fleet-routes` and `single-route` at 100,000 and one million keep the same
cost, distance and duration as before (their dedicated constructions do not
use the index). The full three-seed construction matrix of 29 October was not
repeated; these single runs are not in `results.csv`.

## Event replanning

One seed, serial predeparture revisions (storm and traffic, a road closure, a
reopening with a redirected stop and a new order, halved capacity on a tenth of
the trucks, a tenth of the vehicles lost to an accident, a tenth of the drivers
absent). Every output passes `validate-replan`. Budgets: 10 s at 10,000 stops,
30 s at 100,000.

| Revision | 10k: unassigned old / new | 10k: distance km old / new | 10k: jobs moved old / new | 100k: unassigned old / new | 100k: distance km old / new | 100k: jobs moved old / new |
|---|---|---|---|---|---|---|
| cold | 0 / 0 | 18,959 / 16,466 | – | 0 / 0 | 247,379 / 151,496 | – |
| storm and traffic | 0 / 0 | 18,427 / 16,131 | 1,696 / 2,153 | 0 / 0 | 247,278 / 148,975 | 395 / 27,174 |
| road closure | 0 / 0 | 18,088 / 16,012 | 1,555 / 1,710 | 0 / 0 | 247,250 / 147,382 | 270 / 25,898 |
| reopening, redirected stop, new order | 0 / 0 | 17,992 / 15,893 | 1,297 / 1,407 | 0 / 0 | 247,029 / 146,705 | 315 / 17,998 |
| capacity change | 0 / 0 | 18,517 / 15,997 | 1,199 / 1,843 | 0 / 0 | 253,740 / 147,676 | 794 / 17,260 |
| accident | 8 / 8 | 19,608 / 16,359 | 736 / 1,983 | 3,889 / 0 | 243,515 / 150,053 | 1,336 / 25,743 |
| drivers absent | 352 / 16 | 19,143 / 16,605 | 1,102 / 2,472 | 6,977 / 10 | 237,792 / 151,777 | 1,975 / 23,485 |

- The accident removes half of the minibuses allowed to carry one passenger
  group. At 10,000 stops 62 remain for 1,000 jobs at 16 jobs each: 8 jobs cannot
  be served by any plan, and both builds leave exactly 8. After the driver
  revision the bound is 16 and the new build is on it. At 100,000 stops the
  remaining 625 minibuses hold exactly the 10,000 jobs of each group: the new
  build serves all of them after the accident and misses 10 after the driver
  revision; the old build misses 3,889 and 6,977. Missing required work keeps
  those plans nondispatchable.
- **Plan churn is higher.** "Jobs moved" counts jobs whose vehicle differs from
  the previous plan. Nothing has departed in these revisions, so every job is
  free to move, and the stronger search moves 35–54% of 50,001 jobs per
  revision at 100,000 stops where the old build moved under 4%. Interchangeable
  vehicles count as different vehicles in this figure. A caller's previous plan
  already restarts the search cooler (40–60% fewer moves at 10,000 stops than a
  full restart); there is no bound or price on reassignment yet. Work that is
  onboard, completed or inside an accepted prefix cannot move in either build.
- Replan process wall is 29.5–32.6 s for the 30 s budgets (new) and
  30.3–33.3 s (old); it includes decoding the request and its previous plan.

## Time limits

Solver time (`statistics.elapsed_ms`) exceeds `time_limit_ms` in 5 of 21 new
ladder runs and 10 of 21 old ones. The new build keeps back 32 µs per job for
publication and verification; at one million stops it ran 179.9–221.4 s against
180 s (old: 187.9–215.5 s). The largest overruns coincide with other load on
the host. Budgets remain cooperative, not hard deadlines.

## Protocol and limits

- Intel Core Ultra 9 285HX, WSL2 Ubuntu (Linux 6.18), 24 logical CPUs, 31,799 MiB;
  native processes pinned to CPUs 2–17. **The host ran unrelated work during
  these runs.** Arms ran one at a time, old before new at each size; equal-input
  repeats of one build differed by up to about 0.5% in cost at 10,000–50,000
  stops.
- Both arms read identical request bytes (`input_sha256` matches for all 21
  pairs). [results.csv](results.csv) holds every ladder run with cost, coverage,
  vehicles, solver and process time, RSS and input/output hashes;
  [events.csv](events.csv) every revision; [manifests.json](manifests.json)
  the binary hashes, build revisions, budgets and runner hashes.
- Planar synthetic travel only. The index and the lower partition threshold
  apply to coordinate travel; road-matrix requests search as before and were
  not remeasured. One profile and one geometry (a square with a corner depot).
- Event revisions use one seed and are predeparture observations: no vehicle
  movement, telematics or onboard recovery. Live provider acquisition and
  million-scale event replanning remain unmeasured.
- No optimality or cross-solver claim follows from these runs.

Raw outputs are not kept. The CSVs record the SHA-256 of every input and output, and the
commit ids are those of the published history (see [the note on commit ids](../README.md)). Reproduce one arm with
[`benchmarks/operations/run.py`](../../../benchmarks/operations/README.md):

```sh
python benchmarks/operations/run.py /path/to/routeforge /tmp/search-100k \
  --profile balanced-fleet --size 100000 --seeds 1 2 3 --budget-ms 30000 \
  --parallelism 16 --cpu-set 2-17 --kernel 1 --summary-replay \
  --binary-source-revision <exact-build-commit>
```
