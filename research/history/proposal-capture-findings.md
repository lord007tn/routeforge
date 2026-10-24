# Actual parent proposals: activation and owner restrictions

2026-10-18, base `176b1d7a`. The
registered protocol (`../../engines/tour-search/verification/proposal-capture-protocol.md`)
and complete saved evidence (`../../results/competition-round5/tour-search/proposal-capture-ghent2-01/summary.json`)
retain the first 16 checked reconstruction commits at each size, before local
education. This is a fixed-state availability diagnostic, not a cold solver
benchmark, a repeated speed comparison or a new FILO2 win.

All 32 captures and 96 component arms independently admit. Each real input also
has a sentinel-only parent continuation: all 16 attempts, RNG, terminal rows,
best/basin/queue/cursors/route versions and 130 nonclock statistics match.
The full and sentinel parent trajectories finish before any alternative probe.
Independent checks certify every top32 neighbor row (15,002 rows total), exact
changed-customer activation and 181 original-model replay entries. The retained
supervisor proves terminal exit 0 and absence of its original owned process
group. Production executable `53e5f325491e749d` is unchanged.

| Size | Captures | Active two-for-one states | Accepted exchanges | Summed diagnostic gain | Roots probed masked/open | Roots with strictly better outside-mask choice |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
|5000|16|4|5|71|191|0|
|10000|16|2|2|33|239|1|

The summed gains are over separate captured states, not one route trajectory.
All three two-for-one implementations produce identical selected moves,
ties, rows, costs and exhaustion results. Their one-off timings are retained
as descriptive data only. The complete process uses 0.71s wall, 0.50s user,
0.01s system and 39,036KiB peak RSS, on CPU4 with one worker; these numbers
include collection and analysis and are not solver throughput measurements.

The single scope exclusion occurs at 10k capture index 14 / attempt 15, root 1128.
The masked probe has no improvement; the unrestricted probe nominates a
feasible delta-2 move involving outside owner 15. Costs replay exactly. Across
all root probes, masked/open improving-choice counts are 39/39 at 5k and 40/41
at 10k. These are per-root choices, potentially overlapping, not jointly
executable moves or independent observations.

This weakens the hypothesis that the frozen owner mask is the main cause of
the measured FILO2 gap. It does not establish its global causal contribution:
the sample is only the first 16 successful proposals per input, with at most
64 changed roots and width8, not complete mid/late-search neighborhoods.
The prospective unrestricted-owner design (`../../engines/tour-search/verification/open-owner-protocol.md`)
requires strict exclusions at both sizes before implementation. That condition
is unmet, so no `routes-open` mode or cold quality comparison is introduced.

The earlier constructor-only experiment missed active two-for-one states;
these actual post-reconstruction states find seven exchanges. That supports
examining operator ordering and activation in the actual trajectory. It does
not establish that the compact cache amortizes its setup, that running this
operator earlier improves the final basin, or that it beats FILO2. The next
controller experiment needs a distinct hypothesis and complete equal-budget
quality evidence rather than another unchanged constructor-only cache run.

QA: 156 regular Rust tests (140 library, 12 CLI, 4 integration), formatting,
strict Clippy and optimized library-test build pass. Thirteen Python
capture/neighbor evidence fixtures pass. Source peers check observer order,
nearest ties, scoped move shapes and independent admission. A peer also notes
that disabled experimental flags could be asserted more redundantly in the
pure checkpoint checker; the pinned `routes-local` source fixes those flags,
and no saved-record mismatch was found. The final source review found no
actionable cleanup issue; production algorithm and default behavior are unchanged.
All 72 archived files also match their exact staged Git blobs in the
byte audit (`../../engines/tour-search/verification/proposal-capture-staged-archive-attempt01.log`).
