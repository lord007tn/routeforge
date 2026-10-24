# OLD-route cache: completed development comparison

2026-10-17. Do not advance this candidate. Root session21106 is terminal/reaped,
exit0. All twelve planned solves are complete and valid, with zero unassigned
jobs or reported hard violations. The candidate loses all four observations
against both fresh controls.

| Physical row, seed42 | Cache candidate | Release4409 | FILO2 |
| --- | ---: | ---: | ---: |
|5k, block1|136343|134891|134091|
|10k, block1|250655|243822|242677|
|10k, block2|251235|244492|242974|
|5k, block2|137594|134906|134002|
|Total|775827|758111|753744|

Aggregate cost is2.92977% higher than FILO2 and2.33686% higher than release.
These are repetitions on two seen development inputs, not one operating fleet,
an optimality gap or independent confirmation. Every5k plan uses51 vehicles;
every10k plan uses101. All arms retain CPU4, one worker,30s nominal search,
40s external CPU/wall ceilings,8GiB, original inputs/source geometry and the
same fixed seed. The second block reverses input and engine order. No valid
loss stopped later rows. Hidden45–47 and expansion remain untouched.

Actual full-process GNU user+system spans29.80–29.88s and outer solve walls
30.132–30.360s across all12 calls. The physical host was not isolated. Candidate
iterations are44976/38584/37856/43896 in physical order; release iterations are
157739/171973/152667/156278. The algorithms do different work, so these counters
are not an equal-work speed ratio. No interleaved f5-only control or cache-hit
observer ran; historical f5 comparisons do not establish a causal cache effect.

The cache is present in ordinary production and persists with its controller.
A hit needs the same physical vehicle and complete ordered job sequence; route
changes and a single-entry replacement can cause misses. Changed routes always
receive uncached canonical replay. This source trace establishes its boundary,
not its actual hit rate, OLD/changed time split or explanation for this loss.
The separately tested consuming-history change remains a different candidate.

Actual candidate ELF268c81fcda480bc85f6656d382008416d1f80f33d04756a53fd798bcc9e1ccb9
has the separately bound31-source ordinary closure from the178-file package.
Its116+5 component pass and nine ordinary compiler warnings remain retained.
No memo, subset DP or observer was composed. No default is promoted.

Final comparison SHA25669f413bab16d7d7c782b6079d034a6cc28b141d8ffd1b435b9b12170d668e0a0;
receipt1be159e12128e80e3c86bf87f37d56782fb87f3ea92a24af5f86e94ab2ce55ff;
planeb0ffc9a7f1af8917e213db426fa8fbe62495020e2538c02189e36e2892dffc1.
The receipt reports12491 unchanged watched files, all source/generated/config/
alias inventories unchanged, no direct children or postflight errors, every row
leader/private group reaped, and all12 outcomes eligible. Final receipt time is
18:56:18UTC. Raw solutions, outputs, resources and all adverse results survive.

Independent review rejected the unexecuted v1 config guard's treatment of a
dangling symlink as absence. Fresh v2 changes only its two config expressions
to strict exists-or-symlink resolution. The original source is preserved; no
current configuration drift, failed solve retry or checker change is claimed.
Scoped cleanup and source review found no remaining actionable simplification.
