# RouteForge 0.7.0: plan stability and travel-matrix fleets — 16 November 2026

The same requests, budgets and CPUs for two builds: the build of the
[13 November results](../2026-11-13-search/README.md) (`bc9901c`, "old") and
0.7.0 (`6c0d166`, "new"). Three questions:

1. How many jobs does a replan move to another vehicle, and what does keeping
   them cost?
2. What does 0.7.0 change on travel-matrix requests, generated and real?
3. Did planar search or the time limits change?

All 203 outputs pass replay by their own build. The 154 cold and event
outputs of the old build and of 0.7.0 with default settings also pass the other
build's verifier (not cross-checked: the 35 no-price replans, whose request the
old build does not parse, the 12 second revisions of the road requests and the
two contention runs). Apart from the two frozen road requests, the fleets are
fictional; nothing here measures optimality, another solver or road-network
capacity.

## 1. Plan stability

A replan that starts from a previous plan now pays a search price for every job
it serves on another vehicle than that plan did
([LIVE.md](../../../engines/routeforge-v3/LIVE.md)). By default the price is a
tenth of the previous plan's mean cost per job. "No price" is 0.7.0 with
`reassignment_cost: 0`. Reported costs never include the price.

### Planar event revisions

`balanced-fleet`, 16 workers, serial predeparture revisions as on 13 November
(storm and traffic, a road closure, a reopening with a redirected stop and a new
order, halved capacity on a tenth of the trucks, a tenth of the vehicles lost to
an accident, a tenth of the drivers absent). "Jobs moved" counts jobs whose
vehicle differs from the previous plan.

**100,000 stops (50,000 jobs, 6,250 vehicles), 30 s per revision, one seed:**

| Revision | Jobs moved: old | new | no price | Unserved: old / new / no price | Cost: old | new | Change |
|---|---:|---:|---:|---|---:|---:|---:|
| storm and traffic | 27,374 | 2,290 | 27,066 | 0 / 0 / 0 | 491,789 | 494,019 | +0.5% |
| road closure | 22,845 | 204 | 23,493 | 0 / 0 / 0 | 490,087 | 493,846 | +0.8% |
| reopening, redirected stop, new order | 22,841 | 52 | 22,919 | 0 / 0 / 0 | 488,947 | 493,909 | +1.0% |
| capacity change | 24,408 | 4,007 | 24,933 | 0 / 0 / 0 | 490,696 | 495,496 | +1.0% |
| accident | 24,414 | 8,480 | 25,213 | 0 / 0 / 0 | 500,630 | 502,914 | +0.5% |
| drivers absent | 26,973 | 8,468 | 26,039 | 0 / 0 / 29 | 506,666 | 508,973 | +0.5% |
| all six | 148,855 | 23,501 | 149,663 | 0 / 0 / 29 | 2,968,816 | 2,989,157 | +0.7% |

**10,000 stops (5,000 jobs, 625 vehicles), 10 s per revision, three seeds
(ranges over the seeds):**

| Revision | Jobs moved: old | new | no price | Unserved: old / new / no price | Cost: old | new |
|---|---|---|---|---|---|---|
| storm and traffic | 2,205–2,255 | 355–395 | 2,061–2,153 | 0 / 0 / 0 | 52,136–52,503 | 52,320–52,709 |
| road closure | 1,448–1,593 | 11–14 | 1,381–1,606 | 0 / 0 / 0 | 51,982–52,163 | 52,301–52,698 |
| reopening, redirected stop, new order | 1,296–1,683 | 56–143 | 1,445–1,605 | 0 / 0 / 0 | 51,793–52,020 | 52,241–52,691 |
| capacity change | 1,699–1,997 | 318–450 | 1,704–1,837 | 0 / 0 / 0 | 51,968–52,318 | 52,452–52,832 |
| accident | 1,573–1,917 | 713–766 | 1,827–2,216 | 8 / 8 / 8 | 52,920–53,365 | 53,005–53,654 |
| drivers absent | 2,278–2,758 | 900–1,132 | 2,187–2,632 | 16–23 / 16–20 / 23–28 | 53,522–54,005 | 53,780–54,565 |
| all six, three seeds | 34,168 | 7,842 | 33,709 | 84 / 76 / 98 | 946,124 | 953,714 (+0.8%) |

- With the default price a replan moves 84% fewer jobs at 100,000 stops and
  77% fewer at 10,000, for 0.5–1.0% higher cost. Without the price 0.7.0
  moves as many jobs as the old build and costs the same: the difference is
  the price, not a weaker search.
- The accident takes a tenth of the vehicles and the driver revision a tenth of
  the drivers: about a tenth of the jobs must move in each. At 100,000 stops
  the priced replans move 8,480 and 8,468 of 50,001 jobs there.
- Coverage is unchanged within its spread. At 10,000 stops 8 jobs after the
  accident and 16 after the driver revision cannot be served by any plan
  ([13 November](../2026-11-13-search/README.md)); every arm leaves exactly 8
  and between 16 and 28. At 100,000 stops the bound is zero; one no-price
  replan leaves 29 jobs unserved after the driver revision. Missing required
  work keeps those plans nondispatchable.
- The order of stops on a vehicle is not priced. Stops whose successor changed
  fall with the moved jobs (100,000 stops, road closure: 71,731 old, 2,670
  new) but stay well above them after a storm (77,973 old, 29,823 new).

### The two road requests, second revision

The frozen road requests (section 2) solved once by the old build; that plan is
then the `previous_solution` of a second revision, with nothing else changed
or with 15% slower travel in the middle third of the day. 16 workers, 20 s,
one run each; all twelve plans are complete.

| Request | Event | Jobs moved: old | new | no price | Stops with a new successor: old / new / no price | Cost: old | new | Change |
|---|---|---:|---:|---:|---|---:|---:|---:|
| 2,428 jobs | none | 438 | 89 | 288 | 2,487 / 2,418 / 2,535 | 12,711,971 | 12,749,070 | +0.3% |
| 2,428 jobs | slower travel | 367 | 79 | 357 | 2,541 / 2,456 / 2,627 | 12,735,505 | 12,763,566 | +0.2% |
| 4,853 jobs | none | 1,219 | 412 | 1,300 | 5,887 / 5,221 / 5,858 | 25,518,524 | 25,664,604 | +0.6% |
| 4,853 jobs | slower travel | 903 | 410 | 1,036 | 5,521 / 4,899 / 5,539 | 26,269,340 | 26,265,056 | −0.0% |

These requests run hybrid. Before 0.7.0 a hybrid replan that started from a
complete plan was improved by the scheduler-path searches; with a price it now
continues in the fleet kernel, which is the only search that prices
reassignments. The stop order inside the routes still changes almost as much
as before: on these fleets most of the churn is resequencing, which the price
does not address.

### A generated matrix fleet

25,000 stops on 3,000 shared sites (12,500 jobs, 1,565 vehicles; section 2),
the same six revisions, 20 s each, one seed. The old build ran these replans
hybrid and the new one pure in parts, so the old column differs by more than
the price; "price vs none" compares the two 0.7.0 arms.

| Revision | Jobs moved: old | new | no price | Unserved: old / new / no price | Cost: old | new | no price | Price vs none |
|---|---:|---:|---:|---|---:|---:|---:|---:|
| storm and traffic | 1,581 | 708 | 5,177 | 0 / 0 / 0 | 258,365 | 149,305 | 147,994 | +0.9% |
| road closure | 49 | 46 | 3,750 | 0 / 0 / 0 | 257,126 | 149,243 | 147,294 | +1.3% |
| reopening, redirected stop, new order | 1,011 | 170 | 3,559 | 0 / 0 / 0 | 253,780 | 149,271 | 146,976 | +1.6% |
| capacity change | 1,102 | 628 | 4,467 | 0 / 0 / 0 | 250,177 | 152,001 | 147,107 | +3.3% |
| accident | 1,213 | 1,240 | 1,192 | 4 / 4 / 4 | 254,548 | 166,368 | 161,362 | +3.1% |
| drivers absent | 1,843 | 1,695 | 1,790 | 533 / 8 / 8 | 244,076 | 170,863 | 166,245 | +2.8% |

- On the four revisions that force nothing the price cuts moved jobs from
  16,953 to 1,552. It costs more here than on the planar fleets, 0.9–3.3%, and
  the gap stays in the later revisions: a plan held close to an earlier one
  starts the next revision dearer.
- The price does not hold the stop order: after the storm 14,090 of 25,000
  stops have a new successor with the price (18,518 without it).
- The old build improved these plans with its scheduler-path searches. It
  moved fewer jobs than 0.7.0 without a price, at 43–73% higher cost, and left
  533 jobs unserved after the driver revision where 0.7.0 leaves 8.
- Solver time exceeded the 20 s limit in two of the six priced replans (21.1
  and 21.7 s) and in one old replan (20.1 s); process wall, which includes
  reading the 3,001-location matrix and the previous plan, was 22.5–33.5 s
  for the priced arm.

## 2. Travel-matrix requests

### Generated matrix fleets

`balanced-fleet` with every stop snapped to one of a fixed number of shared
sites and a fictional directed travel matrix between them, cold, 16 workers,
`auto`, three seeds. All 18 plans are complete and pass both verifiers.

| Stops | Sites | Jobs / vehicles | Budget s | Median cost: old | new | Change by seed | Vehicles used: old | new | Peak RSS MiB: old | new |
|---:|---:|---|---:|---:|---:|---|---|---|---:|---:|
| 25,000 | 3,000 | 12,500 / 1,565 | 20 | 230,604 | 133,280 | −44.6% to −38.4% | 818–845 | 792–796 | 1,437 | 667 |
| 50,000 | 4,000 | 25,000 / 3,125 | 30 | 433,391 | 260,132 | −41.5% to −38.5% | 1,718–1,773 | 1,576–1,580 | 1,005 | 1,277 |
| 100,000 | 5,000 | 50,000 / 6,250 | 40 | 972,417 | 521,543 | −46.6% to −46.3% | 3,860–3,971 | 3,140–3,143 | 1,567 | 2,251 |

- The old build ran the smallest of these hybrid (sixteen independent
  searches, the best kept) and the larger two as one pure kernel on one of the
  sixteen workers; every insertion scored the whole fleet.
- 0.7.0 first lets parallel parts construct without searching (0.1–0.2 s in
  diagnostic runs at 25,000 and 50,000 stops). They serve every job, so the
  fleet has slack and the request continues pure, in those parts, with a
  neighbour index over the matrix: related jobs come from the nearest
  locations, and the closest routes are found without scoring every vehicle.
  In development runs at 25,000 stops the index alone was worth 16% (pure)
  to 21% (hybrid) and the parts a further 14%.
- Parts carry their own sub-matrix instead of sharing one global table: peak
  memory is lower at 25,000 stops and up to 44% higher at 100,000.
- Solver time stayed within the limit in all nine new runs (19.3 to 40.0 s for
  20 to 40 s); one old run took 21.4 s for 20.

### The two road requests

Two frozen live requests on a 1,001-location road matrix with 150 and 300
vehicles, driver calendars, cargo rules, one synchronized transfer and
observed state (20 s, `auto`). Three runs per arm; "unserved" lists the runs.

| Jobs / vehicles | Workers | Unserved jobs by run: old | new | Median cost: old | new | Cost range: old | new |
|---|---:|---|---|---:|---:|---|---|
| 2,428 / 150 | 1 | 0, 0, 0 | 0, 0, 0 | 12,810,395 | 12,788,875 | 12,791,329–12,814,434 | 12,787,315–12,817,862 |
| 2,428 / 150 | 16 | 0, 0, 0 | 0, 0, 0 | 12,741,514 | 12,730,402 | 12,735,262–12,741,864 | 12,716,843–12,732,451 |
| 4,853 / 300 | 1 | 2, 1, 2 | 1, 2, 1 | 26,201,694 | 26,122,233 | 26,139,522–26,205,053 | 26,009,907–26,435,764 |
| 4,853 / 300 | 16 | 0, 1, 0 | 0, 1, 1 | 26,514,389 | 26,363,390 | 26,401,288–26,643,812 | 26,149,196–26,451,428 |

These fleets have almost no slack. The probe finds that (in a diagnostic
run, parallel parts constructed plans for 1,469 of 2,428 and 2,848 of 4,853
jobs in under 0.2 s) and the requests run exactly as before: hybrid, on sixteen workers a portfolio of
sixteen searches. Costs and coverage are level within the spread of repeated
runs; 0.7.0 claims no gain here.

## 3. Planar search and time limits

Planar search did not change in 0.7.0; this is a regression check on the
ladder of 13 November (`balanced-fleet`, cold, 16 workers, `auto`, three
seeds). All 42 plans are complete and pass both verifiers.

| Stops | Jobs / vehicles | Budget s | Median cost: old | new | Change by seed | Vehicles used: old | new | Solver s: old | new |
|---:|---|---:|---:|---:|---|---|---|---|---|
| 1,000 | 500 / 65 | 5 | 5,511 | 5,508 | −0.3% to −0.1% | 33 | 33 | 4.9 | 4.9 |
| 10,000 | 5,000 / 625 | 10 | 47,394 | 47,435 | +0.1% to +0.2% | 314–315 | 315–317 | 9.7 | 9.6 |
| 25,000 | 12,500 / 1,565 | 15 | 114,229 | 114,355 | −0.1% to +0.4% | 787–788 | 786–788 | 14.4 | 14.3 |
| 50,000 | 25,000 / 3,125 | 20 | 225,182 | 224,963 | −0.2% to −0.0% | 1,572–1,576 | 1,572–1,578 | 19.0–19.1 | 18.8–18.9 |
| 100,000 | 50,000 / 6,250 | 30 | 444,793 | 445,036 | −0.2% to +0.1% | 3,138–3,139 | 3,137–3,141 | 28.4 | 28.0–28.1 |
| 250,000 | 125,000 / 15,625 | 60 | 1,105,964 | 1,106,929 | −0.1% to +0.4% | 7,828–7,834 | 7,829–7,837 | 57.2–57.9 | 56.4–56.7 |
| 1,000,000 | 500,000 / 62,500 | 180 | 4,376,592 | 4,379,821 | −0.3% to +0.1% | 31,362–31,365 | 31,350–31,358 | 173.3–218.6 | 167.7–168.9 |

- Cost is level at every size (−0.3% to +0.4% by seed, inside the spread of
  repeated runs). Peak RSS at one million stops: 5,657 MiB (new), 5,635 MiB
  (old).
- **Time limits.** Solver time (`statistics.elapsed_ms`) exceeded the limit in
  2 of the old build's 30 cold runs: 218.6 s for 180 s on one of its three
  million-stop runs, and 21.4 s for 20 s on a matrix fleet. 0.7.0 exceeded it
  in none of its 30 (at most 168.9 s for 180 s and 40.0 s for 40 s). It keeps
  back 40 µs per job for publication instead of 32, so at one million stops its
  search ends about 5 s earlier than the old build's two runs that stayed
  inside the limit, at equal cost, and it extends that reserve when its first
  replay of a loaded plan runs slower than on this host.
- In the event stage solver time stayed inside the limit in all 84 planar
  runs of the three arms (12 cold solves, 72 replans); on the matrix fleet it exceeded 20 s in two of
  the six priced replans and in one old replan (section 1).
- **Contention.** With one busy loop pinned to each of the sixteen benchmark
  CPUs, a 250,000-stop solve took 59.2 s (old) and 58.8 s (new) for 60 s: both
  inside the limit, so that run does not separate the builds. The load-aware
  reserve is supported here only by the million-stop runs. Budgets remain
  cooperative, not hard deadlines, and process wall adds reading the request
  and writing the plan.

## What was tried and dropped

Measured on the two road requests and on the generated matrix fleets during
development (one seed each; not in the CSV files):

- **The short list of 24 close routes on a travel matrix**, as on planar
  fleets: 30 to 150 more jobs unserved on the road requests than screening
  every route. A matrix fleet keeps the route counts of the full scan and is
  indexed only above 300 vehicles.
- **The neighbour index on fleets of up to 300 vehicles**: no measurable gain
  on the road requests, and sixteen-worker runs of the tighter one looked
  marginally worse. Removed.
- **Parallel parts forced on the road requests**: 60 and 225 jobs unserved
  where one pure kernel left 70 and 130 and hybrid none to two. Parts are
  formed on a matrix request only after the probe finds slack.
- **Hybrid construction, then parallel parts** on sixteen workers: two jobs
  unserved on the 4,853-job request in three of three runs where the portfolio
  of sixteen searches leaves none or one. Removed.
- **One kernel's construction as the probe**: it needs more than a twentieth of
  the budget from 12,500 matrix jobs. The probe now constructs in parallel
  parts.

## Protocol and limits

- Intel Core Ultra 9 285HX, WSL2 Ubuntu (Linux 6.18), 24 logical CPUs,
  31,799 MiB; native processes pinned to CPUs 2–17, 16 workers unless stated.
  The host ran other light work. Arms ran one at a time, old before new.
- Every arm of a matched pair read identical request bytes. Search results
  are time-bounded: the same seed gives different plans in different runs, and
  repeated runs of one build differ by up to about 0.5% in cost at these sizes.
  Single-seed and single-run rows carry that uncertainty.
- [replans.csv](replans.csv) holds every event revision,
  [search.csv](search.csv) every cold run of the planar ladder and of the
  generated matrix fleets, [road-requests.csv](road-requests.csv) every run on
  the two road requests, [manifests.json](manifests.json) the binary hashes,
  build revisions, budgets and runner hashes. The road requests themselves are
  not redistributed.
- Event revisions are predeparture observations: no vehicle movement,
  telematics or onboard recovery. Work that is onboard, completed or inside an
  accepted prefix cannot move in any build.
- The generated matrix fleets are the planar fleets snapped to shared sites
  with a fictional directed matrix ([roads.py](../../../benchmarks/operations/README.md)).
  They have slack by construction (about half of the fleet's stops unused).
  The two road requests are the only tight matrix fleets measured.
- The scheduler path (`ROUTEFORGE_KERNEL=0`) does not price reassignments.
  The price is per job and vehicle; interchangeable vehicles count as
  different vehicles, and a changed stop order is free.

Raw outputs are not kept. The CSVs record the SHA-256 of every input and output, and the
commit ids are those of the published history (see [the note on commit ids](../README.md)). Reproduce one arm with
[`benchmarks/operations/run.py`](../../../benchmarks/operations/README.md):

```sh
# Event revisions with the default price, then without it
python benchmarks/operations/run.py /path/to/routeforge /tmp/events-100k \
  --profile balanced-fleet --size 100000 --seeds 1 --budget-ms 30000 \
  --parallelism 16 --cpu-set 2-17 --dynamic \
  --binary-source-revision <exact-build-commit>
python benchmarks/operations/run.py /path/to/routeforge /tmp/events-100k-free \
  --profile balanced-fleet --size 100000 --seeds 1 --budget-ms 30000 \
  --parallelism 16 --cpu-set 2-17 --dynamic --reassignment-cost 0 \
  --binary-source-revision <exact-build-commit>

# A generated matrix fleet
python benchmarks/operations/run.py /path/to/routeforge /tmp/matrix-50k \
  --profile balanced-fleet --size 50000 --road-sites 4000 --seeds 1 2 3 \
  --budget-ms 30000 --parallelism 16 --cpu-set 2-17 --summary-replay \
  --binary-source-revision <exact-build-commit>
```
