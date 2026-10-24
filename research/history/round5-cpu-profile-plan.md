# Frozen4409 sampled CPU diagnostic proposal

This is a source-only plan, prepared before any sampled CPU run. It does not
authorize tool installation, download, profiler/optimizer execution, building,
testing, syntax checks or performance measurement. The owning folder is
`results/competition-round5/cpu-profile/`. Existing candidates, source pins,
fixtures, checkers and ongoing measurements remain unchanged. Root must first
review actual profiler availability/access and freeze an approved tool plan,
then separately release a quiet measurement window. There is one optimizer
run, no controls or quality ranking, and no automatic repeat or tool fallback.

## Why profile first

The read-only inventory found no retained instruction-pointer/stack sampled or
function-level CPU profile in the searched research/tools/benchmarks/results
documentation and profile-artifact names, nor common profile artifacts in
`.cache`. This search excluded saved-source/pin trees and is not a claim about
every file on the computer. Existing `final-profile-summary.json` records
configuration/outcome timing. The cached-search report's "sampled CPU" comes
from `benchmarks/run.py` polling process-tree `/proc/PID/stat` totals every50ms;
it contains no instruction addresses or call stacks. It cannot identify a hot
function. The previous sparse/current-arc cache trial matched fixed work but
was slower; no new cache implementation is inferred from these timings.

At the read-only inventory, WSL had no `perf`, Valgrind or Callgrind executable
in PATH or the inspected standard tool locations. `gprof` existed, but would
require suitable instrumentation and is not a substitute for profiling this
unchanged image. Kernel6.18.33.2-microsoft-standard-WSL2 exposed software and
tracepoint event devices, with no hardware `cpu` PMU listed;
`perf_event_paranoid=2`, sample-rate ceiling100000. Actual profiling access was
not tested. A provisioned compatible tool may use user-space software CPU-clock
samples if capability/access evidence supports that mode; hardware cycle
sampling and Callgrind compatibility are not assumed. Tool, event, callgraph,
sampling frequency, exact record/analysis commands and extraction adapter stay
UNSELECTED until root freezes their evidence before the first sample.

## One immutable application and input

Use published4409 only:
`baselines/baseline-release-4409/bin/routeforge`, SHA256
`440950f1032723325614a5b8b1c503cd8f81910efff7400e547b12f6f4c65c9d`,
source commit `17640b36a20797a5cadbb672962245d170d47208`. The published Cargo
dependency file, candidate/source manifest, baseline manifest and prior rebuild
receipt are bound. Resolve each published core source entry against the saved
baseline tree and preserve it; do not substitute the live library or rebuild.
The ELF is not stripped, has `.symtab` and `.eh_frame`, BuildID
`e088801a54e83f8f4275c3751878c931c3cc72e9`, and no `.debug_info`/`.debug_line`
sections observed. Symbol/stack attribution may be available, but release LTO
and inlining limit source-line and inlined-function attribution. Readelf symbol,
section and note outputs plus their tool identities must be retained.

Use original `holdout-ghent2-prefix-10000`, seed42. Canonical source SHA256 is
`ac040b432063859748080080c3acefb76f14cb85e7db5faaee88cff5d0178683`;
raw Ghent2 SHA256 is
`a9945fdfe24c8e55b232d30b76f1aa409213eb9a6fcd7ec7bc077f525f131f8f`;
geometry SHA256 is
`c92b7266f49d210ae89d80908d015883e62dc572d668b8a198674584a54285d1`.
Preserve the exact source bytes. The canonical source already has30000ms,
parallelism1, seed42, and max_iterations1000000. A separate prepared JSON changes
ONLY `/config/max_iterations` to32768, serializes using the existing common
indent2/allow_nan=False/newline convention, and records both hashes. All model,
coordinates, rounding, fleet, capacities, windows, jobs, objective and all other
configuration values must remain structurally identical. No integer-profile
conversion, coordinate replacement, input subset or competitor plan is allowed.

The exact application CLI is `routeforge solve PREPARED_INPUT SOLUTION`; it has
no additional budget/width/temperature flags. Frozen `main.rs:80` deserializes
`Problem` and calls `solve`. Frozen `solver.rs:2087` selects the supported
localized kernel and hardcodes neighbors12, temperature_factor3.0, strings=true,
repartition=true, stronger_strings=false, cycles=true. These are not environment
tuning fields. Clear inherited algorithm environment variables and set only
the frozen logging switch `ROUTEFORGE_DIAGNOSTICS=1` plus native thread counts1.
Logging adds observation overhead and belongs to this diagnostic, not a claim
of unobserved execution. The actual diagnostic event must prove this branch
ran exactly32768 outer iterations with seed42, and solution.workers must be1.

## Timing scopes and resources

Frozen `solve_seeded` validates the problem and refuses the tiny exact backend
before starting its monotonic solve timer (`solver.rs:2296–2304`). Its30000ms
deadline is shared across eligibility, decomposition refusal, constructor,
repair and the selected kernel. Worker construction initially reserves300ms
for polish, but the localized call receives the ORIGINAL final deadline.
The kernel's KD neighbors, arrays and initial intra-route polishing consume
that shared deadline. Its cooling clock starts only AFTER this setup and
initial polishing (`localized_cvrp.rs:1095`), with total equal to the remaining
time then. Outer iterations stop at either the inherited deadline or32768.
The profile keeps real wall-clock cooling; it does not use the tiny-temperature
fixed-work test profile and does not invoke the instrumented test binary.

After the kernel loop, canonical route publication may add work. The worker
returns before `search_elapsed_ms` is recorded; final solution construction,
canonical verification and `elapsed_ms` follow. Main parsing and final JSON
serialization/atomic file publication are outside the solver's internal timer.
Whole target GNUtime CPU/wall/maxRSS includes the native process from exec
through exit, including parsing, construction, search, all publication and
output. The run must show localized_iterations32768 and
search_elapsed_ms<30000 before treating the kernel deadline as nonbinding.
This does not prove every constructor sub-budget was nonbinding. A binding or
incomplete run is retained and not silently replaced or shortened.

Target CPU is4, outer Python and profiler collector CPU21. Target descendants
inherit CPU4; the approved recording mode must capture them. The wrapper must
append the supplied target command and wait for it, without changing the target
argv/environment. It must support collection from an independently pinned
descendant. If this mode is unsupported, stop before the optimizer and obtain
a different explicitly reviewed tool plan. There is no automatic backend
fallback. Suggested frequency is about199Hz if supported, frozen after access
evidence rather than hardcoded in the generic runner.

Root's later tool-only probes found a provisioned local recorder could fail on
DrvFS output while recording in `/tmp` ext4 succeeded. A separate WSL lifecycle
lost one temporary probe before it was copied. Therefore the runner creates a
unique ext4 directory and keeps the SAME Python parent alive through collection
and immediate durable copy/hash of ALL raw files, including failure/timeout
artifacts, before postprocessing or return. It never relies on a second WSL
invocation to recover the only recording. Exact tool/header compatibility and
runtime mode remain pending root's probe review. User-local collector library
overrides are explicit tool-plan fields, cleared from the target's environment;
they cannot silently alter the frozen application's dynamic loader state.

Target and collector inherit per-process RLIMIT_CPU40s and RLIMIT_AS8GiB.
External40s wall timeout covers the recording process group; timeout kills and
reaps that group and retains all artifacts. These are per-process CPU/address
limits, not an asserted aggregate memory/CPU cap across the collector and
target. GNUtime reports target CPU/wall/RSS separately. Reaped recorder-tree
rusage, collector/target affinity observations and outer observer CPU are
reported separately. Profiler overhead cannot be credited as native search
speed. Full process-tree metadata is polled outside CPU4 and is not itself
function-level profiling. No other builds, tests, timers or native optimizers
may run during the diagnostic.

## Required retained evidence and interpretation

Preparation binds original/prepared/raw/geometry/catalog bytes, published
binary/build-id/symbols and full saved source closure, exact CLI/Settings,
source timing references, environment, Python interpreter and independent
checkers. The later approved tool plan binds executable/support inputs/version,
access probe receipt, selected event/frequency/callgraph/inheritance behavior,
record command, every analysis command and extraction adapter. All watched
identities are checked before and after the run; source and input outputs are
kept separate. No live-hash label may stand in for a saved-source identity.

Retain raw recording, stdout/stderr, process/target receipts, GNUtime resources,
sample header/event metadata, raw decoded sample/stack and lost-event evidence,
symbol/address reports, build-id maps, tool errors and all analysis outputs.
Application scope means samples in the native target PID after exec, INCLUDING
its allocator/standard-library DSOs, not just addresses in the main ELF. A
main-ELF-only subset must be separately labeled. Bind all mapped DSO/build IDs
needed for symbol interpretation. Do not accidentally count pre-exec wrappers
as native application work or discard library work from its denominator.
The selected adapter must produce `SAMPLE-SUMMARY.json` with source-artifact
hashes, sampled PID/DSO/build-id scope, actual sample counts, lost-record AND
lost-sample counts, mapped/unknown counts, usable-callchain counts, frequency
interpretation, and self/inclusive rows with explicit denominators. Unknown
loss counts remain null, never invented zero. Tool-specific extraction is
reviewed only after selecting the tool; the current template is deliberately
unrunnable. As a diagnostic adequacy gate, require at least500 application
samples, known loss counters with lost-sample fraction<=1%, and at least90%
application samples mapped to known symbols. Report callgraph usable fraction;
if it is below90%, inclusive callgraph interpretation is incomplete. Preserve
every incomplete result; a repeat needs a new root decision.

Independently replay the complete solution with unchanged `rich_check` and
`rich_replay`; require10000 served jobs, zero unassigned and no hard violations,
and independently recomputed finite objective matching the published objective
within the unchanged checker tolerance. Also run the unchanged frozen CLI's
`validate` AFTER collection, outside sampled/measured target resource scope.
Record all routes, cost, distance, vehicles, status, dispatchability, counters
and validation hashes. These are diagnostic outputs, not ranking results.

Report top self/inclusive symbols and callpaths first for all application
samples, then the localized-search descendants only when symbol/stack evidence
supports that projection. Construction, allocator, parser and output samples
stay visible. Inlined edge arithmetic may reside in `insertion` or another
parent; absence of an `edge` symbol is not evidence of zero distance work.
Potential buckets include insertion, refresh/route recomputation, local move
evaluation, Split and cycle selection, but none is declared the bottleneck
before samples. One run supports this run's CPU attribution only: no speedup,
causal optimization benefit, native quality ranking, cross-size generalization
or promotion claim. One-CPU analysis remains the priority; no parallel optimizer
is proposed or credited under these gates.
