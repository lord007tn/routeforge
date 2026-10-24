# Frozen static kernel profiles

Four instrumented runs completed on2026-10-18: the seed73 Rust routes-local
binary and official FILO2 at5000 and10000 stops. All four final plans pass
independent original-model replay. These samples locate work in the frozen
implementations; their instrumented costs and iteration counts are not a new
matched quality or throughput comparison.

The archive (`../../results/competition-round5/tour-search/frozen-static-profile-01/plan.json`)
freezes both executables, original and native inputs, schedule, seed73, CPU4,
one worker,8GiB,27376ms native allowances and profiler/package identities.
`perf` sampled user CPU at99Hz with4096-byte DWARF stack capture. Raw streams,
self/inclusive reports, native outputs and independent admission are retained.
Record/report processes return0 and reports record no lost samples. Terminal
receipts and absence of all five original owned process groups were checked
before subsequent native work.

| Self sample location | Rust5000 | Rust10000 |
| --- | ---: | ---: |
| clock_gettime vDSO |19.10%|19.10%|
| insertion_delta |15.68%|14.83%|
| floor |11.26%|10.81%|
| ejection Overlay::action |10.00%|10.74%|
| ejection Overlay::gaps |8.44%|9.66%|
| ejection Overlay::previous |4.72%|5.05%|
| Queue::reactivate_scoped |4.65%|5.05%|

These are rounded self-sample fractions from these runs, not exact runtime
shares for an uninstrumented process. Inclusive stack percentages overlap and
must not be added to self percentages. Small samples, inlining, symbols and
instrumentation limit attribution. In particular, the floor symbol can also
receive geometric construction work; not every sample is proven to be one
particular distance call. Checked transaction replay is not among these leading
self locations, so a claim that whole-row replay dominates this runtime would
be unsupported.

FILO2's leading named self location is EjectionChain<25>::is_feasible,
32.14%/33.62%, followed by heavily inlined main code at17.54%/14.69%.
Instance::get_cost is2.89%/2.70%; other samples span operator-specific and heap
work. Different compiler inlining prevents interpreting these symbol fractions
as equal operations or assigning a causal percentage of our quality gap.

## Changes justified by these observations

The rounded-distance expression `floor(sqrt(S)+.5) as i64` has an exactly
redundant floor in the validated nonnegative bounded domain. Removing it is
registered separately in the seed74 protocol (`../../engines/tour-search/verification/rounding-protocol.md`),
with an independent integer oracle and a fresh four-outcome matched FILO2
comparison. This profile does not establish that change's speed or quality.
The completed [four-outcome screen](rounding-search-findings.md) loses at both
sizes; the arithmetic correction is not a demonstrated routing-quality win.

Source tracing found no justified wholesale deletion of clock checks. Gap
nomination, later action evaluation and route traversal protect distinct work.
The next arithmetic reuse opportunity preserves those polls and their order:
for successive gaps of one unchanged row, carry the common distance in
`d(prev,x)+d(x,next)-d(prev,next)`. The insertion-row and recreation scans can
reduce three exact distances per gap to two with constant scratch. Ejection
also repeats an unchanged job-removal term across its target gaps. These are
source-derived opportunities, not implemented or measured improvements here.
Overlay links and recreation scratch rows can change without a base version
increment; a cache based only on owner/version would therefore be unsound.

## Collection and correction boundaries

The profiler was extracted into lab/work from official Ubuntu packages. Direct
perf ring-buffer writes to the Windows-mounted output returned EFAULT. A
successful preflight used pipe-format perf output through a private Python
buffer, retaining all files in this lab. This collection workaround is observed
behavior, not a general diagnosis of the host kernel.

The initial producer assumed integer-text FILO2 costs and retained two parse
errors for values such as `133943.000000`. A separate frozen postflight checker
uses Decimal, requires finite nonnegative integral values and independently
replays all four plans. The producer errors, original source and raw bytes
remain intact; no solver outcome was replaced or rerun to correct text parsing.
See independent admission (`../../results/competition-round5/tour-search/frozen-static-profile-01/independent-admission.json`).
