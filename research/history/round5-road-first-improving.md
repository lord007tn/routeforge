# Road first-improving anchor experiment

This is an isolated hypothesis, not a measured benchmark improvement. The
pre-cost contract and provenance gates are in
`results/competition-round5/road-first-improving/PROTOCOL.md`.

The release road descent evaluates all descriptors around an anchor before
applying its best negative penalized delta. Taking the first negative descriptor
could reduce evaluations before a useful commit, while changing the sequence of
basins reached by education. It could equally sacrifice valuable moves or cost
more later work. Neither direction follows from the source observation alone.

The proposed kernel retains the original anchor shuffle and ordered neighbor
list. Its only search-policy difference is the early exit after the first
admitted negative descriptor in that existing order. SWAP* remains unchanged.
The implementation is original Rust derived from our frozen release. Focused
release QA now passes against the independently compiled original reference:
16 paired fixture/seed runs with all24 epochs compared (384 paired frames),
complete state/float-bit equality when the new policy is disabled and nonbinding
watchdogs. The two targets repeat this same gate. Directed move and canonical
publication oracles, strict Clippy and the release build passed; detailed
execution-versus-unique counts and initial failures remain in the owned QA.md.

The inspected PyVRP checkout and the installed timed 0.14.0 wheel have separate
identities; an observation in the former is not asserted to describe identical
machine code in the latter. Previous round-4 results and adverse 600-stop
outcomes remain development evidence. The native example now binds the new
kernel to byte-exact frozen solver/decomposition paths and reconstructed frozen
main, preserving the integrated constructor, input seed and shared internal
deadline. The initial uncompiled independent-constructor proposal is retained.
An actual29-source Cargo closure and binary are pinned. The no-optimizer native
preflight passed for all3 original road models and the installed0.14.0 wheel;
native benchmark measurement still requires a separate root GO.
