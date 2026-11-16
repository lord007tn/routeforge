# Stall-only nomination01: pre-measurement protocol

This new isolated experiment starts from exact frozen6f94 module
75af2bf85193b148155919ffcaae600ca87dc58648123a51b83ecab7a302f780.
It preserves Config/default full behavior (relocate_star on, SWAP off), all
moves, crossover/preselection, guide capture, penalty adaptation, population,
archive, late acceptance, RNG and canonical publication. Frozen6f94 and its
completed44 results are immutable. No new native quality or timing has run.
Current source preparation proceeds under root's reserved05 confirmation hold;
all new builds/tests/timers require its separate release.

## One native change

Do not nominate pairs on productive cheap passes. At a completed no-move
cheap pass replay the existing shuffled order and ALL near vectors with current
owners, nominating both crossing orientations in first-encounter Vec order.
Do not filter by tested, attempt a move/empty repair, mutate tested or consume
RNG during replay. Prune completed cache only after the ENTIRE replay and the
existing deadline check. Abort a partial replay without scanning its partial
nominee set or changing a completed proof/route/best. Use original time budget;
no new knobs, phase allocation or late phase. Sparse storage remains O(fleet+n*k).

At a completed no-move pass no accepted transaction occurred, so owners stayed
constant; this produces the same nominee vector as integrated nomination.
Further, a current cached pair's unchanged route stamps imply all its witness
jobs still traverse their near edges: accepted early break/empty continue would
stamp their route. Eager productive pruning cannot remove that current fact.
Deferred extra entries are stale, so fixed-work pair/hit/gap/scoring work is
expected to stay equal, as well as search state and RNG. Raw stale maps and
nomination/storage diagnostics may differ. This theorem is a hypothesis until
the independent enabled-reference gates pass. Wall trajectories need not match.
Already-stalled entries may lose CPU to the added replay traversal.

## Transparent independent reference and correctness gates

prepare.py derives both modules from exact6f94 bytes. The reference is
INSTRUMENTED: explicitly inserted cfg(test) hooks record completed productive
and stalled passes (order,tested,SWAP,moves), valid cache projection before
prune and after prune, exact stall nominee vectors, ordered pair hit/miss and
score bits, winning descriptors, attempt rejection, both generated crossover
children, and state/guide after EVERY capture path. All route label/reverse
label/score float bits, owner/position/stamps are included. Per-offspring
snapshots also include population, guide, archive columns, weights/observations,
walk/history/position, solved/exchange caches and both RNGs. Do not describe
this as an uninstrumented or byte-identical reference. Its native policy is
otherwise preserved; cfg(test) hooks are absent from native examples.

The independent ENABLED6f94 and new variant both use relocate_star=true.
Fixed-work oracle/bootstrap and wall-limited cover are disabled ONLY in the
test entrypoints, with a nonbinding60s watchdog. Assert no truncations and
expected offspring. Compare full traces or SHA256 digests of complete normalized
trace objects; exclude ONLY deliberate nomination/storage work metrics. Require
legacy/scoring/phase/gap/cache-hit/accept/RNG counters equal. Compare valid
cache projections rather than stale raw maps. Trace mode0 does no trace JSON
allocation; throughput uses a separate typed exact-work return value.

Preserve/adapt all prior17 canonical/soft/deadline/floor tests. Add exact graph
replay ordering, mid-replay/between-orientation and completed-before-prune stops,
canonical prior-gain persistence, valid-versus-stale mutation cases, optional
SWAP/empty destinations, and enabled multi-epoch equivalence. At least one
sparse-near full education trace must actually accept relocation and resume
cheap descent. Prior direct pair coverage alone is insufficient.

## Predeclared throughput gate, before any full new quality cohort

THROUGHPUT-PLAN.json freezes34 real input-selected waves: every original11 day
uses first/lower-middle/last nonempty epoch plus max-job epoch if distinct.
Both original singleton hint and own immutable6f94 saved solution are
canonicalized with the unchanged scheduler/verifier, retaining physical fleet
slots. No competitor plan is used. Total68 fixed units/backend; seed1,36 outer
offspring/unit; native operator defaults including enabled relocation retained.
No per-case selection/calibration. Every problem/hint/own-solution SHA is pinned.

First run the ignored frozen-wave semantic gate for all68 units with complete
trace digests and canonical final costs equal. It binds the one compiled
release test binary, source/reference bytes and exact work plan. No timing may
start until this gate, source reconstruction, focused tests and strict Clippy
pass and the root gives a separate measurement GO.

Measurement uses that ONE test binary with exact old/new entrypoints,CPU16,
one test thread, all other builds/timers held. JSON parse and canonical input
preparation precede exact-search spans. The spans include fresh Data, route
state/population/search work, with no trace JSON allocation. High-resolution target-process CPU
nanoseconds and wall nanoseconds are recorded per unit; external /usr/bin/time also
retains ACTUAL whole-process CPU/wall/peakRSS including invocation/preparation
and reporting. Warm up both full cohorts symmetrically. Then three paired full
cohort repeats: old/new, new/old, old/new. No Cargo/build time is measured.

Conservative gate: BOTH median paired aggregate exact-search CPU ratio and
median actual whole-process CPU ratio new/old must be <=0.90, with identical
canonical/signature/legacy-phase counters for every unit/repeat. Reference
search CPU must be >=2s in every repeat, otherwise inconclusive; do not
choose new work or favorable subsets after viewing ratios. Retain per-unit
adverse CPU/wall results and all resource receipts. A failed or inconclusive
gate stops this branch and is preserved; no full native quality run follows.

Only a passed gate permits asking the root for a separately predeclared full
native original11 campaign with fresh05/HGS/release controls and unchanged
CPU16/1s nominal/3s epoch policy. It does not establish production acceptance,
quality superiority, or a reason to consume new confirmation days.

Measurement revision before any timing: a persistent Python sidecar calls
checked ctypes clock_getcpuclockid(targetPID) with c_int/POINTER(c_int) ABI
and direct error-code handling, then builtin clock_gettime_ns for the returned
process clock. Linux headers verify CLOCK_PROCESS_CPUTIME_ID=2 and clockid_t
__S32_TYPE; ctypes.c_int=4bytes and local resolution=1ns. Python exposes
pthread_getcpuclockid for thread identifiers, not a PID wrapper; it is not used.
Rust unsafe-code policy and Cargo manifests remain unchanged. GNUtime includes
sidecar overhead; the whole-process CPU gate therefore remains conservative.
Primary references: https://man7.org/linux/man-pages/man3/clock_getcpuclockid.3.html
and https://docs.python.org/3/library/time.html#time.pthread_getcpuclockid .

Per-unit process-clock CPU explicitly excludes the measurement sidecar; actual
whole-process GNUtime includes its reaped CPU and startup/teardown overhead.
Before declaration, the harness verifies CPU16/CPU21 affinity capability, exact
work/protocol values, all immutable fixture bytes and the union of actual Cargo
test/native source dependency closures. Every compiled source must be no newer
than the measured test executable. All closure files, generators/append inputs,
helper scripts, interpreter identities and fixture bytes are rehashed before
every warmup/repeat and after the last run.

Pre-measurement diagnostic revision: the first canonical input-loader run
failed before optimizer entry because the hint's unverified metadata was
retained. Canonicalized test starts now set complete-feasible/dispatchable
metadata only for scheduler-rebuilt routes which then pass the unchanged
global verifier, preserving original input bytes and complete job coverage.
The next full gate hit the unchanged60s per-backend watchdog on its first
unit (old20/36 offspring; total120.88s). This is retained separately as
FROZEN-WAVE-SEMANTICS-second-trace-watchdog-failure.log and establishes an
instrumentation limit, not search equivalence or a measured speed result.

Before any CPU measurement, mode2 state traces now hash a canonical typed
binary STALLSTATE-v1 encoding directly, avoiding serde Value/state trees.
The encoding starts with STALLSTATE plus version byte1. Tagged vectors carry
u64 little-endian lengths; indices, moves, stamps and IEEE754 float words are
u64 little-endian; booleans use one byte. It includes all State fields, all
forward/reversed cached Label fields and loads, raw Score fields, derived
penalized/feasible values, totals and weight words. Float to_bits preserves
signed zero, infinities and NaN payloads. An independent encoder reading the
full diagnostic_state schema checks the typed digest, exact schema keys and
redundant numeric/raw-bit agreement; mutation checks cover every cached word,
owner/position/job/stamp, vector lengths, weight and signed-zero distinction.
Mode1 retains full structured states. Per-pair winner events retain ordered
pair/stamps/descriptor/score bits and reference the immutable stall-entry
state: scoring borrows State and a scan returns on its first accepted attempt.
Pass/stall/prune/capture/generated/resume/per-offspring complete state evidence
remains. Both reference and candidate are explicitly instrumented identically;
native search policy,68 units,36 offspring,60s watchdog and mode0 trace-off
throughput work remain unchanged. No warmup or CPU timing preceded this fix.
