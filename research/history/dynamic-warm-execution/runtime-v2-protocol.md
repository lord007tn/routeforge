# Warm execution runtime v2

This is an explicit runtime-initialization change. It does not change the fd17
routing algorithm, dispatch policy, instance domain, native profile arguments or
time allowances. The original adapter path with `runtime=None` remains available
and retains its per-call fixed-source checks. Original preflight01/02 evidence
and their failed qualification remain intact. No passing runtime or world result
is asserted by this source protocol.

## Startup and lifetime

Both execution backends call `runtime_v2.prepare_runtime(binary)` before the first
observation. Startup is still charged in whole-process wall/CPU measurements.
Preparation takes no observation, floor, future request or route problem.

Preparation performs the original exact fd17 source/artifact binding, validates
and loads the same official and canonical checkers, and hashes the new runtime
module, tests and this protocol. It verifies that all fixed files remain unchanged
at the end of preparation. The resulting source map remains the cohort's pinned
closure; the runtime source is not silently trusted as an unrecorded dependency.

The native bytes must have the literal fd17 SHA256. They are copied into a Linux
memfd, made executable and sealed with all of `F_SEAL_WRITE`, `F_SEAL_GROW`,
`F_SEAL_SHRINK` and `F_SEAL_SEAL`. The written descriptor is read back and SHA256
verified before any execution. Unsupported memfd/seal/execute policy is a refusal,
never permission to use a mutable file or enlarge a budget. The actual executable
is `/proc/self/fd/<memfd>`, inherited only through `Popen(pass_fds=(memfd,))`.
The old frozen native CLI arguments and native configuration are unchanged.

The explicit handle belongs to its creator PID. Every borrow verifies that it
is open, its device/inode/size still match, all immutable seals remain, and the
recorded checker modules and directly used function objects have not been
rebound. Passing another process's handle, a closed/reused descriptor, an
arbitrary object or a concurrent `binary=` override fails. There is no lazy
startup initialization on the epoch clock. `close_runtime(handle)` must run in
the owner's `finally`, including full-postflight failure. It never closes an
unrelated descriptor that replaced its original numeric FD.

Only the native artifact bytes are kernel-sealed. Python checker objects are
bound in the current process; this is not a claim that the Python heap,
interpreter, OS or dynamically linked system libraries are immutable. Fixed
source files are verified at startup and in full at final postflight. No
metadata-only cache or per-epoch fixed-file drift proof is claimed; a transient
external file modification reverted before final hashing is outside that proof.

## Epoch work and truthful receipts

The call is `rust_routes.execute(..., runtime=handle)`; the original five
positional boundary arguments remain unchanged. In the explicit-runtime branch,
the per-epoch pin set contains only newly written instance, problem and hint
files. Both original input hash checks, original-to-selected node mapping,
normalization, conversion, supplied-floor replay, full canonical output replay,
fresh seed/worker/coverage/objective checks and both input postflight checks are
retained. No instance-dependent proof is precomputed at startup or omitted.

All of that work, encoding, child launch/search/publication, kill/reap/proc
absence, independent admission and receipt publication remain within the same
absolute2.65s execution deadline. The native grant still subtracts150ms for
native finalization and40ms for external cleanup/admission. Planning stays300ms
and submission stays3s. Normal late, cancelled/partial, invalid output, worse
incumbent and deadline-overrun behavior remain unchanged. A sealed descriptor
does not turn a late or infeasible result into a valid incumbent.

The native receipt keeps the old adapter schema and adds:

- `runtime`: schema `warm-execution-runtime-v2`, content `runtime_id`, pinned
  binary SHA256, creator PID, original binary path, exact memfd executable path,
  FD, actual/required seals and source-validation scope.
- `instance_postflight_passed:true` only after full instance pin/replay checks;
  `fixed_source_postflight:"pending"` and legacy `postflight_passed:false`.
  The old all-files postflight flag must not be reused to assert a check that
  was deferred.
- `phase_elapsed_s`: preparation through grant allocation, native wait, and
  admission/input postflight. These are descriptive intervals, not causal
  attribution of syscall/hash/replay cost. Failed receipts may contain a partial
  set. Receipt publication itself is still charged and may cause failure.

`runtime_identity(handle)` is the detached full startup record. Its content ID
hashes the schema, binary SHA and complete source map, without process-specific
FD/PID/timing values. The execution harness must save it outside the epoch clock
and bind every actual command and persistent ownership marker to its exact
creator PID, executable FD and runtime ID; an arbitrary `/proc` command is not
admitted. The original binary SHA remains separately required. Both backends
prepare the same runtime, even though HGS does not invoke this sealed executable.

## Final qualification

`verify_runtime(handle)` hashes the complete original fixed closure and new
runtime source files again. A successful record contains the runtime schema/ID,
`full_source_postflight_passed:true`, checked file count and elapsed time. This
occurs after the last epoch but before accepting whole-world completion. The
external cohort must also retain its existing full copied/original source/input/
binary postflight, including terminal-error paths where the controller cannot
publish its own final record. Any source failure invalidates the full outcome;
earlier instance receipts do not supersede it. Cleanup/unknown owned work remains
a stopping condition before another arm.

Qualification requires legacy tests unchanged, Linux seal/handle and repeated
instance tests, and a fresh actual fd17 child under the original2.65s allowance.
No worlds launch on the unit tests alone. The first real-child rerun must retain
phase receipts and full process resources; it can fail even after fixed hashing
is removed. No comparison inherits a success or timing result from preflight02.
