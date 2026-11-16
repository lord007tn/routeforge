# Symmetric route recourse: registered seed 21 development screen

Declared before execution, 2026-10-18. This is a new development ablation after
paired seed 19/20 confirmation produced two wins and two losses. It does not
replace those outcomes or extend a general consistency claim.

## One change and mathematical contract

The old paired model forms three deterministic insertion partitions for each
of five worlds, then searches shared dispatch toggles and opposite-assignment
exchanges. It has no independent fixed-assignment route descent. On the same
candidate request sets, final HGS routing reduces retained current-cover cost
by roughly 18–29% of that model cost. Some native improvements also return to the identical
dispatch set. These observations motivate improving conditional route recourse;
they do not prove that this mismatch caused either complete-day loss.

For the same checked due-neighbor set D and four public samples, let R_w cover
the assigned request set in world w. The new phase keeps D and every world's
coverage fixed and accepts only exact route improvements:

```text
R_w <- bounded feasible relocation / directed 2-opt descent(R_w)
F(R) = 4*C(R_0) + sum_{w=1}^4 C(R_w).
```

Run at most two deterministic sweeps, each applying the same rules in all five
worlds. Within each world, each existing route receives one best feasible
2-opt reversal, then customers in ascending local-ID order receive one best
feasible cross-route relocation. Relocation checks all gaps in at most the
existing 16 nominated route owners and a fresh singleton. Directed 2-opt
includes every reversed internal arc, not just the boundary arcs. Every
accepted candidate is fully replayed for service, waiting, windows, return
to depot and capacity. Nonmetric deletion is independently checked.

Stage all five worlds for one sweep. Commit only if all five complete with
unchanged exact coverage and nonincreasing per-world cost. Discard an interrupted
sweep; retain the previous complete joint incumbent. Report attempted work,
discarded accepts, completed sweeps and before/after costs separately. After
the polishing phase, run the original paired toggle/swap descent with its
unchanged order, partner count, two-pass bound and strict objective rule.
There is no per-assignment touched-row polishing in this experiment.

The native output wraps the original strict paired decision and a separate
polish receipt. The old core's initial covers are the polished due-set floor.
Independent Python admission replays the five original before covers plus
the ten core initial/final covers. Routing-only accepts never count as
assignment transactions. A native floor without accepted assignment changes
and a different final set does not satisfy the exercised-policy gate.

## Fixed work, inputs and deadlines

Only public observations and the announced catalogue enter the four samples.
The sampler, next-clock normalization, independent attribute distribution and
solver-seed/epoch forecast RNG are unchanged. The policy receives no world
seed, future realization, recorded action or hindsight instance. The one-step
future model and its forced next-epoch coverage remain unchanged; this ablation
does not fix or claim to remove that horizon approximation.

Keep CPU 16, one worker, solver seed 1 and strict 3 s from observed exchange
through complete action flush. All preparation, sampling, serialization,
native parsing/anchors/polish/assignment work, persistence, independent replay
and hashes share the same observed 300 ms planning cap. Keep the existing
8 ms native finalization and 40 ms Python response reserves inside that cap.
Additional polishing competes with assignment work under that same deadline.
There is no extra critic subprocess or uncharged work.

The same unchanged HGS binary refines only the selected real request set,
using the existing collection deadline at observation start + 2.65 s, 150 ms
native reserve and 200 ms submission reserve. Terminal/all-mandatory epochs
bypass forecasting. Before a complete floor, exhaustion produces an explicitly
labelled checked due-neighbor fallback; late planning is discarded. Malformed
complete output is an error, not an admissible fallback improvement.

## All six outcomes registered before any arm

World seed is fixed at 21. Both cases must execute, including after a completed
losing or invalid first case. Unknown terminal owned work stops further launch.
Use fresh, non-overwriting roots. The old paired policy is a diagnostic arm;
its default native search/output contract and assignment order are unchanged.

| Original case | Arm order |
| --- | --- |
| ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt | polished, old paired, due-neighbor HGS |
| ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt | due-neighbor HGS, old paired, polished |

CLI `lookahead` selects polished; diagnostic `paired` is recorded separately
and invokes the old paired planner. All three use the same original arrivals,
HGS binary, epoch budget, CPU affinity and process supervision. Solver seed
remains 1 independent of world seed 21. Freeze copied original inputs,
all Python/reference sources, recursive Rust/Cargo sources, protocols and both
native binaries before execution. Capture exact hashes and run identity
postflight even after failures. The confirmation hashes remain in their
unchanged original archives; the new binary includes both opt-in code paths.

Run only after root QA and source freeze:

```text
benchmarks/.venv/bin/python -B engines/dispatch-search/polished_screen.py --name polished-development-v1-21
```

Retain sibling `-258` and `-458` case archives plus the six-outcome aggregate.
Retain original observations, actions, full-process wall/CPU/reported max RSS,
all strict submission latencies, exact `polished.request.json`, stdout/stderr,
before/after five-world covers and timing/work/cost counters. Independently
replay each original world, all request coverage, violations, driving costs
and identical newly revealed streams across all three arms. Model F and its
routing/assignment gains are distinct from realized complete-day cost.

## Gate and stopping rule

All six outcomes, original-world checks and identities must be valid. Require
both polished episodes to strictly beat fresh due-neighbor HGS, and require
an actual native accepted assignment change with a different final dispatch
set in both episodes. Report polished versus old paired costs separately; a
diagnostic advantage cannot override a lost due-neighbor comparison. A passing
gate is `review_only_no_automatic_confirmation`, not automatic expansion.
Retain every completed loss and failure. Do not tune to seed 21 and rerun it as
fresh evidence. Any seed 22/23 confirmation requires a later manual review and
a separately frozen complete protocol; neither is authorized by this run.

This is unlimited fresh-depot directed CVRPTW, at most 1500 jobs per native
world. It does not demonstrate moving/onboard/committed repair, rich passenger
or cargo policies, fuel, changing traffic/weather, 5k–10k stops or 10k vehicles.
Execution and quality remain unverified until the registered screen completes.
