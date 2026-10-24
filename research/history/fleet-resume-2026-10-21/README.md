# Fleet investigation continuation — 21 October 2026

This continuation uses the existing routing-engine-lab checkout and preserves its
uncommitted experiments. The original Codex session was recovered read-only. Its
last recorded run ended with `server_overloaded`, not completed fleet acceptance.
The current T3 conversation cannot attach to that Codex session ID through its
thread API; implementation continues against the same project and evidence here.

The governing scope remains the [fleet objective](../../fleet-business-2026-10-19/GOAL.md)
and complete [constraint contract](../../fleet-coverage-2026-10-21/CONSTRAINT-CONTRACT.md).
Passenger policies, cargo compatibility and refrigeration, time/distance exposure,
pickup/delivery precedence, service times, driver calendars and handovers, live
travel/stop/capacity updates, transfer custody and fleet-wide business objectives
must not disappear when selecting a benchmark. Unsupported capabilities remain
explicit gaps. Complete coverage is required only for inputs established feasible;
bounded search failure is not an infeasibility certificate.

## Recovered measured baseline

The existing 13h receipts (`../../../results/fleet-coverage-2026-10-21/published/metrics-pilot13h.json`)
were read on 21 October. These are earlier diagnostic measurements, not new runs
of this continuation:

| Residual activity stops | Vehicles | Required jobs served | Inclusive pipeline | Replay violations |
| ---: | ---: | ---: | ---: | ---: |
| 5,000 | 150 | 2,428 / 2,428 | 21.342 s | 0 |
| 10,000 | 300 | 4,849 / 4,853 | 21.640 s | 0 |

Both use free eligible future owners, no previous-plan hint in the cold request,
one pinned CPU and a configured 20-second optimizer allocation. The qualification
limit is 30 seconds inclusive. The 10k output remains partial and nondispatchable.
These road cases repeat activity locations over 1,001 real distance-matrix nodes;
orders, durations, traffic, weather and observations are synthetic. The large
cases omit fuel and the separate economic-policy layer.

## Work resumed

1. Finish and validate the retained receiver-fitness/reconstruction prototype;
   recover missing work only after restoring all displaced obligations and
   independently replaying the original coupled world. Preserve the matched
   frozen inputs, CPU/time budgets, custody and accepted prefixes.
2. Add a reproducible scale ladder of 1k, 5k, 10k, 25k, 50k, 100k, 250k, 500k
   and 1m activity stops. Report jobs, activities, vehicles, distinct locations
   and events separately. Generation, parsing, replay and optimization are
   separate measurements. A corpus with millions of records is not evidence
   of solving a million-stop problem.
3. Retain mathematics, source/input/executable identities, failures, external
   resources and exact validation scope. Apply the scoped cleanup review before
   handing off code. No competitor, production or million-stop acceptance claim
   is established by this continuation note.

Native builds, tests and timed optimizer arms are coordinated serially. Existing
raw evidence and original inputs are preserved; new results get new paths.

The [current results](RESULTS.md) retain every validation, failure and matched
pilot. The best untraced resume16 cold10k pilot serves4,850/4,853 required jobs;
full coverage remains unfinished. A later diagnostic COW witness completed the
original1m-activity command with byte-identical output to its censored baseline.
It invoked no optimizer and establishes no million-scale optimization capacity.
The active engine remains resume15 while isolated candidates pass their gates.
