# Round5 road 600 neighborhood audit

Source-only audit, 2026-10-17. The only new artifact is this note. No project
imports, parsers/helpers, tests, compiler, native solver, timer or Git ran. The
screen comparison was read while root owned its final postflight; this note does
not independently establish that scope's final reaping/postflight status.

One controlled experiment is justified by a concrete selection gap: **give a
new feasible incumbent one additional existing SWAP* pass and granular descent
before accepting it as best**. Rust already implements the relevant move
families. Its current one-pass SWAP* schedule does not establish a SWAP* local
optimum after the following descent changes the routes. Whether a useful move
remains in either retained 600-job solution is unknown. The costs below do not
identify the cause of the gap to PyVRP.

## Retained observations

The immutable comparison is
COMPARISON.json (`results/competition-round5/road-structural-clone-screen01/COMPARISON.json:1`),
SHA256 `11c11696985c4f7988cec885b2b33fcf60a4b99ce191f4475d5824b7b54de8c8`.
It records the following original-model objective costs, with all 12 outcomes
eligible and complete:

| Seen case | Candidate observations | Release4409 | Installed PyVRP 0.14 |
| --- | --- | --- | --- |
| cvrp-loggi-400 | 3384930 / 3384930 | 3387050 / 3387050 | 3390800 / 3390800 |
| holdout-loggi-600 | 1141710 / 1141930 | 1140650 / 1140650 | 1136550 / 1136550 |

Candidate aggregate 9053500 is below release 9055400 (-0.02098196%) and
PyVRP 9054700 (-0.01325279%), but only 2/4 candidate observations beat each
control. The predeclared strict 4/4 gate therefore gives **NoAdvance**. Keep both
600 losses. Two seen cases, one seed 42 and reverse order repetitions do not
establish unseen performance, causal mechanism or optimizer throughput.

The candidate is CLI
`478eff5e866fc6da97b24e3bf7189caba6b361627658074c7a63d006bf80fcda`,
bound by the actual ordinary build, not a component test executable. Cases are
the original 400/23-vehicle and 600/19-vehicle models. Catalog lines 345-372 and
the 600 input's provenance identify symmetrized roadway distances, original 10m
units converted to metres, synthetic 12m/s durations and nonbinding clocks. Neither
live traffic nor moving-route behavior is represented. Input SHA256s are
`bbf7015206d5181921d433d36e8412924410d61bb6a576b86d6c424e7204c621`
and `fead91085a11a0a8660fbe522707ef6d9ff82371140b4d82a7f6ae844f70c03c`.

The 600 summaries retain generic solver counts and PyVRP phase timings. The
candidate raw stderr line 2 also records actual `road_memetic_completed`:
supported/clock_certified true, initial 1417430 in both, offspring 3697/3271,
improvements 60/57 and zero rejected replays. These establish that the road
kernel ran and improved its incumbent. They provide no count of missed SWAP*
moves or comparable optimizer-only work; no phase cost or causal speed effect
is inferred. The two raw stderr identities are listed below.

## What the exact Rust candidate already searches

All line references in this section are to the pinned candidate
road_memetic.rs (`results/competition-round5/road-structural-clone-package01/src/road_memetic.rs:386`).
solver.rs2129-2155 (`results/competition-round5/road-structural-clone-package01/src/solver.rs:2129`)
calls `Config::default()`: 32 neighbors, population 8, SWAP* and crossover enabled,
penalty scale 1 and late acceptance disabled (Config lines 40-48). There is no
PyVRP-style population implied by the name of this Rust kernel.

| Move | Actual production coverage and limitation |
| --- | --- |
| Relocate/Or-opt | Consecutive forward blocks of 1..3; gaps immediately before/after granular neighbor `v` (472-503). First idle route separately receives blocks 1..3 (431-450). |
| Swap(1,1) | Cross-route exchange at granular `u,v`, with exact load penalty (505-520). |
| Small CROSS/block exchange | Cross-route forward blocks `(1,2)`, `(2,1)`, `(2,2)` (521-543). This is existing bounded CROSS coverage, not arbitrary-length or reversed CROSS. |
| Intra-route 2-opt | Reverses the full interval between granular endpoints; reversal cache accounts for directed internal arcs (462-471). |
| Inter-route 2-opt*/tail exchange | Exchanges complete forward tails before granular customer endpoints, preserving internal order and using prefix loads (544-556). This is not enumeration of every depot/end cut; an empty receiving route has no customer `v`. |
| Full insertion-gap SWAP* | Every unordered pair of nonempty physical routes, every cross-route node pair, with best insertion after removal (639-691). It is independent of the 32-neighbor filter. |

SWAP* chooses insertion gaps independently after each removal. The top-three
insertion candidates plus the newly formed removal bridge (607-637) are checked
against an all-gap oracle in lines 1118-1130. Production
`star_descent` considers all node pairs and chooses the best negative penalized
delta for each route pair. Directed move/oracle tests also cover block/tail
formulas and empty-route cases (1025-1273); formula tests do not make the
production granular enumeration exhaustive. Adding a nominal SWAP*, CROSS or
2-opt* operator without identifying different coverage would duplicate code.

The recent clone change is narrower than a population/diversity redesign.
Pool insertion sorts by penalized score, then adjacent weak cost/excess matches
are removed only if `road_exact_structural_clone` also matches (931-934).
road_structural_clone.rs1-38 (`results/competition-round5/road-structural-clone-package01/src/road_structural_clone.rs:1`)
uses fleet and directed successor topology with complete unique coverage; it
does not rank nonclones or supply PyVRP's search policy. Pool 8, random/best
selection, occasional route-inheritance crossover and destroy/repair remain
the Rust mechanisms (724-828, 931-972).

## Actual installed PyVRP, and the separate source checkout

The comparator is the installed 0.14.0 wheel, as the retained identity and
installed METADATA say. Its installed primary Python sources establish:

- solve.py161-186 (`benchmarks/.venv/lib/python3.14/site-packages/pyvrp/solve.py:161`)
  builds ILS/local search, registers supported default operators and performs
  an exhaustive search of a random initial solution. The adapter supplies no
  competitor incumbent or custom SolveParams.
- search/__init__.py35-55 (`benchmarks/.venv/lib/python3.14/site-packages/pyvrp/search/__init__.py:35`)
  defaults include Relocate1/2, Swap11/21/22 and SwapTails. Relocate3 and
  Swap31/32/33 are exported but absent from that default list. No default
  SWAP* is established by this installed list. Rich optional/shipment/depot
  operators are not evidence of additional useful CVRP moves on these cases.
- LocalSearch.py94-121 (`benchmarks/.venv/lib/python3.14/site-packages/pyvrp/search/LocalSearch.py:94`)
  shuffles its native search order on every invocation and passes an explicit
  `exhaustive` argument. This is ordered operator application after shuffling,
  not a fixed alphabetical order or a global solution-space guarantee.
- IteratedLocalSearch.py88-90,224-283 (`benchmarks/.venv/lib/python3.14/site-packages/pyvrp/IteratedLocalSearch.py:224`)
  uses history 300, restart after 150000 nonimproving iterations and
  `exhaustive_on_best=True`. Normal iterations call nonexhaustive search; a
  newly improved best triggers an extra exhaustive search and a feasibility
  check. Late acceptance uses current/initial/history solution costs.
- PenaltyManager.py83-89 (`benchmarks/.venv/lib/python3.14/site-packages/pyvrp/PenaltyManager.py:83`)
  defaults to 500 registrations/update, increase 1.50, decrease 0.90,
  target feasible 0.65 and tolerance 0.05. Rust instead updates every 8 offspring
  with 0.8/1.25 and bounded distance-scale penalties (925-928). Rust's dormant
  history 64/stagnation 200 branch is not the actual default; none of these
  different constants is selected for tuning by this note.

Installed `_search.pyi` lines 276-284 declare 50 granular neighbors and symmetric
proximity by default. Rust's static 32-neighbor list uses minimum incoming/
outgoing distance (142-156). These are distinct selection mechanisms; no claim
that either necessarily includes a particular useful 600-job move follows.

No installed native C++ headers were found in the enumerated wheel package.
The readable native study sources below come from the **separate** local
checkout identified by SOURCES_ROUND5.json6-21 as commit
`abe53138ca43bce75ed95c99e37c7452f14e53d2`. They are not asserted to be byte
identical to the installed extensions:

- LocalSearch.cpp19-105 (`third_party/pyvrp/pyvrp/cpp/search/LocalSearch.cpp:19`)
  marks all activities promising for exhaustive mode, retains granular
  neighbors, repeats until no update, and applies the first accepted operator
  for a pair (192-229); shuffle136-143 includes operator order. Thus even this
  source's exhaustive mode is not all-pairs/global optimization.
- Swap.h13-25 (`third_party/pyvrp/pyvrp/cpp/search/Swap.h:13`)
  describes consecutive `(N,M)` block swaps;
  SwapTails.h10-19 (`third_party/pyvrp/pyvrp/cpp/search/SwapTails.h:10`)
  explicitly calls tail exchange 2-OPT*. These names do not establish that the
  compiled wheel has an extra full arbitrary CROSS or SWAP* operator.

The actual adapter
competitor.py75-102 (`benchmarks/competitor.py:75`)
builds the entire original matrix and full vehicle groups, then calls
`m.solve(MaxRuntime(seconds), seed=seed)` with its installed defaults.
Round4's equivalence certificate/replay remains authoritative: exact integral
distance, redundant adapter clocks and independent original-clock validation.
Equal nominal 30s is not equal optimizer-only CPU; model construction, extraction
and the surrounding native pipeline differ.

## Single recommended experiment

The gap is **a missing incumbent-polishing stage**, not a missing SWAP*
implementation. Rust's outer order is `descent -> one star_descent -> descent`
(888-893). A star pass visits each route pair once and commits at most one
move for that pair (649-689). A later pair commit, or the final descent, can
change routes already examined. Rust then records a feasible best (912-922)
and proceeds toward pool selection/crossover/shake; it does not explicitly
recheck full SWAP* on that newly changed best before diversification. The
200-pass granular descent limit also precludes claiming complete closure.

For one isolated future candidate only, when a feasible current state would
strictly improve best, retain that state and polish a private clone with
**exactly one additional existing `star_descent`, followed by existing
`descent`** under the same penalty and absolute deadline. Keep the polished
clone only if it is complete, feasible and strictly cheaper; otherwise retain
the original improving state. No loop until convergence, widened neighbor
count, extra operator, penalty/population change, new public knob, fresh budget
or incumbent/witness reuse from a comparator. This reuses existing directed
cost/load/cache/commit code and avoids another scoring implementation. It
intentionally changes selection and RNG consumption; identical trajectories
or throughput are not promised.

Before a matched experiment, require a deterministic tiny interacting-route-
pair fixture showing why a second pass can find a move after the first pass,
plus independent all-gap/delta/load/complete-multiset and canonical replay
checks. Do not call the 600 loss an occurrence witness for that fixture.
Publication976-995 must remain the original full `schedule(..., None)` replay
and strict incumbent-cost floor; preserve all model admission and validation.

Then use one predeclared comparison scope with the same two already-seen cases,
seed 42, four reverse-balanced rows/12 cold calls, controls, original matrix/
geometry, diagnostics, CPU8, 30s nominal/40s external/8GiB and strict 4/4-both
advance rule. Retain every loss and stop at that scope; no selective rerun,
parameter sweep, extra seed, profiler or promotion. This audit implements
nothing and authorizes no executable work. A quality gain and the value of
spending scarce deadline time on this pass are both unknown.

## Exact source identities read

Paths below are relative to the absolute workspace
the development workspace; links above identify source
line evidence. SHA256s are actual source reads in this audit.

| Path | SHA256 |
| --- | --- |
| results/competition-round5/road-structural-clone-package01/src/road_memetic.rs | e8efc5fda60576f63f29a4ec4df0056d1349bde41e5b9a5fb3ce0fe68a88929a |
| results/competition-round5/road-structural-clone-package01/src/road_structural_clone.rs | a013af1ac94bf8f91d2836af489d9bd0268bf2da47215fc817e497057a888b93 |
| results/competition-round5/road-structural-clone-package01/src/solver.rs | 0916578c990fa50e2f1e0b8563886a91c52843cbbf7a95ff8cb779cf4e78624e |
| benchmarks/.venv/lib/python3.14/site-packages/pyvrp/solve.py | a179ebdac214422a8861a8da972fe3b6bf1a5e48ac8e29c8840c15d87a1daeb3 |
| benchmarks/.venv/lib/python3.14/site-packages/pyvrp/IteratedLocalSearch.py | f7ad6008fb6b7e8df8373a2053fdc955103e7ea72dcf6d9ffed6391e81bc52bb |
| benchmarks/.venv/lib/python3.14/site-packages/pyvrp/search/LocalSearch.py | e91818fe863aedcfed1cb9cd6fe064f5dc072bfc80a0f314b74399af54bd87d6 |
| benchmarks/.venv/lib/python3.14/site-packages/pyvrp/search/__init__.py | 9ac30406f943b0db581df56603d752e11bfd87f210af043836d0e3fbab1825af |
| benchmarks/.venv/lib/python3.14/site-packages/pyvrp/search/_search.pyi | 65796258fd420512800b5c087603eb351f5750d01021fda6eb84ad29950fe965 |
| benchmarks/.venv/lib/python3.14/site-packages/pyvrp/PenaltyManager.py | 2f691640bb5a785920df1077653d2bf406bc0350594913f9fe8378c127a3e6d1 |
| benchmarks/.venv/lib/python3.14/site-packages/pyvrp/_pyvrp.cpython-314-x86_64-linux-gnu.so | b5a87ed15ef8869dc6e1a1dbf4eabe8deb04bc97d9285ef09b77b636fd18ae8d |
| benchmarks/.venv/lib/python3.14/site-packages/pyvrp/search/_search.cpython-314-x86_64-linux-gnu.so | 86d7671972bc79c6b1131a1e38a15b796f1d1873ab8dbc2a0260c68b58c6c12e |
| third_party/pyvrp/pyvrp/cpp/search/LocalSearch.cpp | 5e3d28c6cc33b4a47c197513c7e60aa8e91c49d704b8d598eac1c10ebfb77a46 |
| third_party/pyvrp/pyvrp/cpp/search/LocalSearch.h | 1669e65cf531a158199987c76049fc49105083fa0f1f69a2057c34dbb67042f2 |
| third_party/pyvrp/pyvrp/cpp/search/Swap.h | 559edb176ab54d751e760a7a35620135c3279128c934ca7384103f4cc14305c4 |
| third_party/pyvrp/pyvrp/cpp/search/SwapTails.h | 52aeb4ca675a52680ae763c7b90a4008b44f842303208bbb4b5a5b037f302b3d |
| third_party/pyvrp/pyvrp/cpp/search/SwapTails.cpp | 6bf249437d663b48486712a33193f31e4f10348aea809ac982a713d568d8eff1 |
| benchmarks/competitor.py | 914577b3380937aa4168f0e7589d89e04ed7a86cb572114c8629aa0de00291a7 |
| research/SOURCES_ROUND5.json | 28603275a82172dec9030ddb21c6659c7a1b94b419122e679ca6a30a52f56fbb |
| results/competition-round5/benchmark-lab/road-structural-clone-screen01-b01-r02/holdout-loggi-600--candidate--seed42/stderr.txt | e5f986b9e9c52ba6d93772b7be174c42ee2a4f0b6411f42ea2305671b59c6157 |
| results/competition-round5/benchmark-lab/road-structural-clone-screen01-b02-r01/holdout-loggi-600--candidate--seed42/stderr.txt | 3a05e36640230b8aa0f7df3aac7f40e4349cb1acfd266666514a33cceb585b25 |

Manual scoped cleanup checked the single note for duplicated operator claims,
source/version confusion, unsupported causality and extra proposals. All
existing sources, packages, results and other authors' files remain untouched.
