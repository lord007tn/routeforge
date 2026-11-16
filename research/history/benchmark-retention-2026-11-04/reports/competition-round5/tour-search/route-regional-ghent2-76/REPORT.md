# Seed76: wider linear Split policy rejected

All six cold plans independently validate with complete original-model
coverage. The candidate loses to Quiet15 and FILO2 at both sizes. The
registered decision is `stop_no_both_size_quality_win`; terminal exit1 is
a valid negative quality result, with no promotion or automatic expansion.

| Stops | Arm | Distance | Whole wall s | User+system CPU s |
| --- | --- | ---: | ---: | ---: |
|5000|regional8|134334|27.393|26.79|
|5000|Quiet15|134214|27.334|26.77|
|5000|FILO2|134093|28.818|28.16|
|10000|FILO2|242348|28.890|28.17|
|10000|Quiet15|243752|28.050|27.33|
|10000|regional8|243933|28.036|27.28|

This preserves the fixed execution order. Every arm has the same strict30s
whole-process wall/GNUwall/CPU caps, CPU4, one worker and8GiB address-space
limit. The actual consumed CPU differs; internal timer origins differ.
Seed76/config/model/canonical objectives and publication checks are shared.
No optimized incumbent or competitor routes are supplied.

Actual candidate activation is confirmed at both sizes:557/619 linear calls,
117/74 completed decodes, regions up to8 routes and847/838 jobs. Refusals
number440/545, with zero decoder/private-polish deadline counters. The
combined refusal counter does not identify its exact cause. A complete
decode is not necessarily a later accepted global improvement.

The candidate preserves the recovered Quiet15 compiled source closure,
substituting only the regional kernel and adding the exact Split helper.
Its28-source/25-Rust dependency closure, optimized compiler artifact and
successful final build are independently admitted. The native example's29
tests,137 Python verification tests, strict Clippy, formatting and actual
tiny CLI/canonical cost12 preflight pass. Tiny preflight is not activation
or quality evidence.

The final saved checker independently passes all six outcomes,473 SHA
checks, exact commands/private-model changes, full original replay and
canonical cost, resources and supervision. Every original wrapper/arm group
has no nonterminal members in the saved post-terminal `/proc` observations.
The later saved checker does not repeat that historical OS observation.

See [the fixed protocol](source/engines/tour-search/verification/regional-protocol.md),
[raw summary](summary.json), and [mathematics/findings](../../../../research/linear-split/README.md).
These related development cases establish no statistical or general routing
superiority, rich constraint scalability or dynamic5k/10k quality result.
