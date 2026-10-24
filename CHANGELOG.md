# Changelog

All notable changes to the RouteForge engine (`engines/routeforge-v3`). Dates are
UTC. Measured results live in [docs/results](docs/results/).

## 0.4.0 — 2026-10-24

### Search

- **Fleet kernel ruin and recreate now uses string removals (SISR).** Each move cuts
  strings of consecutive jobs from the routes nearest a seed (split strings
  included), reinserts them in random, demand, far or close order with insertion
  blinks, and anneals from 1.0 to 0.01 times the mean cost per job. Over 184
  classic VRPTW and PDPTW instances (one core, 10–100 s) the mean gap to the
  best-known solutions fell from 3.25% to 0.41%; on Li and Lim instances with
  400–1,000 customers it is 0.08%. Every fleet request in the 20 s benchmark
  improved its coverage, for example log25k (pure kernel) from 1,578 to 569
  missing jobs.
- **Faster kernel lookups.** The kernel keeps a flat copy of travel matrices up to
  2,048 locations, with its transpose for lookups towards an inserted job, and
  caches route-edge distances and times. Insertion screens one empty vehicle per
  class of interchangeable vehicles and sorts only the most promising candidates.
  Iterations per second rose by 1.4–3x on 1,000-customer instances.
- Fleet kernel: native refuelling (one station stop per leg), alternative places as
  search decisions, ejection repair of up to three jobs, and parallel spatial
  partitions for 250k–1M stops.

### Constraints

- **Statutory driving and rest rules** (`rest` on vehicles and drivers): maximum
  continuous driving before a break, optional daily driving limit and daily rest,
  waiting that counts as a break, and driving already done at the start of a shift
  or replan. The scheduler and the fleet kernel insert `rest` visits; the verifier
  replays both clocks. See [DRIVERS.md](engines/routeforge-v3/DRIVERS.md#driving-and-rest-rules).
- Passenger-to-driver group matching: drivers may declare the passenger groups
  they may carry, including across handovers.

### Benchmarks and documentation

- A matched comparison with PyVRP, OR-Tools and VROOM on Solomon, Gehring and
  Homberger, and Li and Lim instances ([benchmarks/compare](benchmarks/compare/README.md)).
- A capability comparison ([docs/CAPABILITIES.md](docs/CAPABILITIES.md)) and a
  survey of the state of the art ([research/STATE-OF-THE-ART.md](research/STATE-OF-THE-ART.md)).
- Contributor guide, code of conduct, security policy, citation file and CI.

## 0.3.3 — 2026-10-23

Search kernels for large routes and dynamic days, the beam scheduler with
path-cover construction and ALNS, live replanning with accepted prefixes and the
transactional session. Release notes: [research/history/RELEASE_ROUND4.md](research/history/RELEASE_ROUND4.md).
