# Matched-resource protocol

Before execution, freeze each exact original `request.json` SHA256 and retain its
source path. A warm request keeps the original `previous_solution`; a cold
request keeps `None`. Both retain true onboard ownership and accepted prefixes.
Do not clear operational facts to make a cold arm easier. A version receives
exactly the same request bytes as its matched baseline. Request configuration
must be20,000ms and one worker; the harness refuses to normalize it.

Build one copy of this same harness against the immutable baseline engine source
and another against the candidate source. Root records source and binary hashes
and independently supervises the process. One Linux CPU4, no concurrent native
work, OMP/OPENBLAS/MKL/RAYON thread settings1 throughout. Alternate baseline and
candidate order by arm; do not run warm and cold concurrently. No world or hint
is regenerated based on a candidate result.
Compile each frozen snapshot with `BENCH_BUILD_SOURCE_SHA256` set to its
canonical source-hash-map digest. Before timing, call the non-optimizing
`identity` command and require its actual executable SHA256 and compile-time
source digest to match the supervisor's captured snapshot and binary pins.
The same source digest is recorded in run metrics without moving clock bounds.

The30s full timer begins before reading the original request. It includes exact
byte-copy publication, parsing, typed canonical hashes, whole replan, buffered
result serialization and checked flush, source/copy immutability recheck,
saved request/result re-read and independent `verify_replan`. Timed preparation
does not hide matrix conversion, hint conversion or observations outside the
clock. Executable hashing, CPU-affinity checking and output-directory creation
precede the clock. Metrics construction/hashing/writing and final stdout follow
the measured completion boundary. Filesystem flush is not crash durability.

Report full pipeline elapsed time plus whole-process external resources. Linux
process CPU ticks are converted using the recorded `BENCH_CLK_TCK`. VmHWM is
the process's lifetime peak, including setup and retained readback objects; each
case runs in its own process. These are measured process counters, not per-phase
peak allocations. Only root supervisor receipts establish independent resource
qualification; saved internal elapsed fields alone are not such proof.

Every successful arm stores full raw request/result, input-original SHA256,
canonical full/world hashes (world excludes only `previous_solution`), actual
`/proc/self/exe` SHA256 and a complete constraint inventory. Independently replay
the saved pair in a fresh process, then compare matched outputs. Comparison
refuses different original bytes/world/hints or registered budgets. Preserve
all failures/overruns/partial results. A physically valid partial solution is
diagnostic evidence; distance quality is compared only with full dispatchable
coverage in both versions and both full times<=30s. No budget increases.

Report residual required/assigned/unassigned jobs and activity stops, physical
replay violations, remaining distance/duration/fuel/cost, engine iterations and
candidate evaluations, native phase times, full wall, CPU and peak RSS. Report
passenger/cargo nonmixing, refrigeration, exposure, driver/calendar/handover,
transfer, service/window, fuel and live-condition inventory counts, rather than
claiming a feature was exercised merely because the engine supports its schema.

The road cohort has real published symmetrized distance data, repeated jobs over
the original nodes, synthetic durations and synthetic live events. Mixed
scenario cohorts must preserve those distinctions. A constructed feasibility
witness contributes prior planning information; cold and warm results are
separate evidence. No result proves real GPS truth, legal driver compliance,
global optimality, general10k-unique-road-node performance or superiority over
another solver absent a separate matched experiment.
