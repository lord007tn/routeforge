# Affected-route road index: completed development screen

2026-10-17. Do not advance this candidate. All twelve planned solves completed
with full coverage and zero reported hard violations. The index-only change
won one of four observations against PyVRP and none against release4409.

| Seen road input, seed42 | Candidate | Release4409 | PyVRP |
| --- | ---: | ---: | ---: |
| Loggi400, block1 |3387050|3385850|3387030|
| Loggi600, block1 |1140650|1140650|1136490|
| Loggi600, block2 |1140650|1140650|1136490|
| Loggi400, block2 |3387050|3387050|3390800|
| Total |9055400|9054200|9050810|

Candidate cost is **0.05071% higher than PyVRP** and **0.01325% higher than
release4409** over these repetitions. Against PyVRP it has one win and three
losses; against release it has three ties and one loss. All400-stop solutions
use23 vehicles and all600-stop solutions use19. These sums are development
observations, not one operational fleet or an optimality gap. Both inputs were
already seen, including the file named holdout-loggi-600.

Every arm received CPU8, one worker,30s nominal search,40s external CPU/wall
guards and8GiB. The reversed second block retained seed42 and completed every
row despite the first cost loss. Native full-process GNU user+system totals
span29.73–29.87s; PyVRP totals span30.12–30.46s. Native outer walls span
30.16–30.64s and PyVRP32.34–33.48s. PyVRP adapter setup alone spans1.69–2.41s;
its recorded solve call spans30.07–30.21s. Different construction/setup and
search-clock boundaries prevent a claim of equal optimizer-only CPU. The
physical host was not isolated.

The candidate's actual ordinary ELF is
`eef0951308fc57d350b6d6fc7f4fe6cf894e6b665bb86476610cb2ba26805b02`.
Its23 production Rust sources were bound in the preceding ordinary build.
The change refreshes only affected-route indices after accepted road moves;
initial index construction and SWAP* remain unchanged. Its eleven Rust and
five Python checks establish the tested index invariants. Neither that pass
nor these ordinary iteration counters establishes phase-specific execution,
full descent equivalence or a causal speed improvement.

The final comparison (`../../results/competition-round5/road-affected-index-screen02/COMPARISON.json`)
has SHA256 `b41418bd440a0d3d6200426be69c42f1ab7491ed190579e2af666b280b5fed4e`.
The final receipt (`../../results/competition-round5/road-affected-index-screen02/RECEIPT.json`)
has SHA256 `a30015c18c31204ecdcadd9092b8c74d7561535e910cdf9e5612480f0cac2c9a`.
It reports twelve eligible outcomes,23176 unchanged watched files, unchanged
runtime aliases and generated inventories, no postflight errors and all four
row groups reaped. The outer Codex session71332 was observed terminal/reaped
with exit0 at16:43:06UTC; the final receipt was written at16:41:22UTC.

An earlier attempt failed before creating its output or dispatching any row
because staging omitted the Python and rustdoc aliases required by the actual
build declaration. Its exact log, staging and first-failure record remain
preserved. A fresh v2 scope added the already-bound actual aliases, changed the
fresh output/suite names and completed this screen. No failed solve was erased
or retried. Full runtime hashes were checked initially and finally; critical
source, comparator and accumulated output hashes were checked between rows.

The next road proposal preserves structurally distinct individuals that share
the old approximate numeric fitness. Its rationale is a source-level search
representation gap, not a demonstrated explanation of this loss. The installed
PyVRP0.14.0 uses iterated local search; no claim that its current implementation
uses our population mechanism is made. The proposal still needs compilation,
correctness checks and a fresh matched screen.

No default is promoted. These symmetrized road-derived distances use synthetic
12m/s durations and nonbinding windows. They establish no result for live
traffic/weather, moving/onboard/locked replanning, rich constraints, unseen
confirmation or thousands of vehicles.
