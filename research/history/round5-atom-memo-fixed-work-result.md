# Scalar memo: first balanced fixed-work measurement

2026-10-17. All four calls complete and check the identical request sequence
and checksum. The memo avoids46.55798% of raw validations. Replay wall time is
5.26–6.60% lower on this one fixture; whole-process CPU is too short and coarse
to establish a reliable engine speedup. No route-quality comparison ran.

| Block / order | Arm | Replay wall ms | Cold initialization ms | GNU whole CPU s | GNU wall s |
| --- | --- | ---: | ---: | ---: | ---: |
|1, first|raw|17.092533|32.106739|0.04|0.10|
|1, second|memo|15.964844|39.098437|0.04|0.18|
|2, first|memo|16.010934|28.20|0.03|0.09|
|2, second|raw|16.900178|32.63|0.04|0.11|

Cold values in block2 above are rounded to0.01ms; exact nanoseconds remain in
the raw results. Whole CPU includes libtest, fixture/capture/reference replay,
all64 replays, assertions, output and shutdown. GNU CPU is rounded to0.01s;
the two observed memo/raw ratios are1.0 and0.75. That resolution and two blocks
do not justify a broad25% speed claim. Physical-host isolation was not established.

Each call replays16255 scalar requests64 times:1040320 probes. Each replay
contains7879 distinct symmetric keys. Raw performs1040320 validations; memo
performs555968 validations,484352 hits and329536 occupied-slot evictions.
The same-arm counts match across both blocks. Every call returns the same
order-sensitive64-bit checksum10410950201259295296. Per-value assertions also
check every captured value; a checksum alone is not the correctness proof.

All calls use the same passed test ELF f5094de8…0829, one CPU5/test thread,
30/31s CPU limits,40s group watchdog and2GiB. The source and64-replay bound
were frozen before costs; no extra warmup, compiler, discovery child, tuning,
discarded call or retry occurred. Each memo replay creates a fresh table,
including its allocation/fill. Both arms construct the same empty wrapper;
raw/reference branches allocate no memo slots. Both include uncached capture
and a reference replay in cold initialization.

External session18108 was observed terminal/reaped exit0 at15:42:57UTC.
The final receipt reports11211 unchanged watched files, unchanged source/
runtime/config/aliases/absence, and all four children reaped with empty groups.
The final `../../results/competition-round5/large-colored-atom-memo-fixed-work01/RECEIPT.json`
SHA is `c56a9576bd29dfac39d286bb7c02d95f99a87700e867e1b6e4c91153b81149d4`;
`../../results/competition-round5/large-colored-atom-memo-fixed-work01/COMPARISON.json`
SHA is `dd7d3982370fc0754efbccc663d7d52894f0bd4764d42cd9f9fe59f83d744947`.

This measures the exact frozen scalar replay harness. It does not isolate
canonical scheduling, whole preparation, pure weight production or the cause
of the ordinary5k/10k throughput deficit. Those need a separately instrumented
ordinary profile. The memo and DP are still separate artifacts; their combined
ordinary build and fresh matched quality remain unfinished. No default is
promoted and no FILO2/HGS/PyVRP superiority claim follows.
