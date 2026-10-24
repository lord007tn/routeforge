# Ordinary aggregate counters from the first seven completed quality rows

2026-10-17,12:16UTC snapshot. Data extraction only; campaign64747 is still
live and its final postflight has not run. The seven root CHECK files report
all21 calls complete, feasible and ranking-eligible. Candidatee016 loses to
release4409 and FILO2 on every one of these development rows. All48 planned
calls remain scheduled; there is no quality-based early stop or promotion.

The immutable data extraction is
`../../results/competition-round5/large-global-order/convergent-quality01/PARTIAL-STATS-b01-r01-r07.json`,
SHA256 `0824dea2e9de514151e59ee0419a8bd3a989abe31b1f0217427102c8396fb52c`.
It retains each Rust arm's six ordinary solver counters and binds every
completed summary and CHECK file by the SHA256 of the bytes read. No optimizer,
observer, parser of executable source, profiler or native test was invoked.

| Development case | Seed | Candidate/release begun iterations | Candidate/release counted evaluations |
| --- | ---: | ---: | ---: |
| Ghent5k |42|0.2930|0.4650|
| Ghent10k |42|0.1030|0.3833|
| Ghent5k |43|0.2821|0.4560|
| Ghent10k |43|0.1043|0.3771|
| Ghent5k |44|0.2780|0.4457|
| Ghent10k |44|0.1097|0.3625|
| Antwerp5k |42|0.1835|0.8842|

All arms use one worker, the same30s nominal search budget and external40s
CPU/wall limits. Their native CPU use is29.74–29.91s in this partial cohort.
These observations identify much lower outer-iteration throughput for the
candidate, particularly at10k. They do not isolate the responsible phase or
prove that restoring iteration count alone improves route quality.

Source interpretation was checked against both actual ordinary source trees.
`solver.rs:2301` starts the shared solve clock after problem validation.
`search_elapsed_ms` is sampled after worker completion at2351; it includes
construction and initialization. `elapsed_ms` is sampled after final
verification at2438. Their difference measures subsequent finalization, not
initialization. CLI parsing and output lie outside those clocks.

The localized loop increments iterations when an outer iteration begins
(release `localized_cvrp.rs:1103`, candidate1123), including repair failures
and global-controller cadence. `candidate_evaluations` counts selected backend
checks; it excludes global decoder queries and other work. Neither counter is
a phase timer, accepted-move count or count of all computations. FILO2 has no
equivalent six-field statistics record. Its separate phase/progress counters
cannot be substituted as comparable Rust evaluations or iterations.

The current ordinary artifact does not expose global attempts, education
time, per-phase acceptance or commits. A separate diagnostic proposal is
needed after the frozen campaign is terminal and reaped. The current binary,
environment and protocol remain unchanged. The cross-route prototype instead
pursues bounded proposal work; no speed or route-quality gain is yet measured.
