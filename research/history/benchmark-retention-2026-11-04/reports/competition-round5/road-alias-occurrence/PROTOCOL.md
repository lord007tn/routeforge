# Original-road scalar-alias occurrence diagnostic

Status: source only. No Python import, syntax check, test, compiler, formatter,
generator, helper, profiler or solver has been run for this folder. Root owns
the actual Cargo binding, immutable closure, input lock, limits and execution GO.

This tests an observable precondition for a later structural-dedup proposal.
It does not change the population policy. The prior three-case two-parent
route-column census remains negative and stopped. A positive alias observation
is neither a useful-descendant certificate nor a PyVRP quality/speed win.

The original road source is copied from baseline-release-4409, SHA-256
`b4114f1e61aa9ab9a08c7a93b71ef1518aa3daad257a17682812752dfb6a8909`.
`original/` retains that original package source closure. `package/` is a
separate copied package with test-only diagnostic modules. Shared/default
source and all earlier artifacts are untouched. No competitor code or route
solution is an input.

## Fixed scope before observation

Exactly these original problem bytes, never their saved solutions:

| Jobs | Original path below results/competition-round5/benchmark-lab | SHA-256 |
| --- | --- | --- |
| 400 | r5-road-first01-1/cvrp-loggi-400--baseline-4409--seed42/input.json | bbf7015206d5181921d433d36e8412924410d61bb6a576b86d6c424e7204c621 |
| 600 | r5-road-first01-2/holdout-loggi-600--baseline-4409--seed42/input.json | fead91085a11a0a8660fbe522707ef6d9ff82371140b4d82a7f6ae844f70c03c |
| 1000 | r5-road-first01-3/cvrp-loggi-1000--baseline-4409--seed42/input.json | 9a2ad8739942d34e98fdff248739a4f9638472279edf98901868079b617b949a |

Each model uses seed42, one own zero-iteration constructor, original road
Config::default(), and exactly36 complete offspring in each of two arms.
The constructor is run once per model and its full canonical fleet-indexed
routes are cloned identically into both arms. Construction uses the same
original problem with only config.max_iterations=0, seed42, parallelism1 and
time_limit_ms=60000. All constructor changes are explicit diagnostic work
plumbing, not an alteration of the frozen input bytes.

Both road arms use a common test-only clock: original poll sites check the
actual60s abort deadline, then return a fixed logical Instant before their
supplied deadline. Abort panics and leaves a partial trace; it cannot return
a shortened successful search. The outer loop additionally checks the exact
36-offspring bound. Existing move, sorting, dedup, truncation, repair, penalty,
selection, crossover, late-acceptance and native replay expressions remain
unchanged. Original non-test road entrypoint remains byte-identical.
No native wall-clock trajectory or timing comparison follows from this fork.

Reference and observed arms share full raw physical/cache/Stats/RNG snapshots
at initialization, after original education and penalty update, sorted
pre-dedup, post-dedup, post-truncation, after original parent selection, after
crossover decision, after shake and terminal publication. Both record every
original commit to catch intermediate cache/state divergence. The observed
arm additionally records every actual scalar predicate call, with complete
own route witnesses and the exact original Boolean result **before removal**.
No observer calls RNG or mutates routes/caches/Stats. Observer counts are
separate from the original13-field Stats.

`Vec::dedup_by` passes the later candidate as its first argument and the
earlier retained item as its second; true removes the first. This is confirmed
by the [official Rust contract](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.dedup_by),
read2026-10-17. Native finite tests must independently lock this orientation
for the actual toolchain, including a nontransitive tolerance chain. Original
sort_unstable_by is retained: equal-score ordering has no portable stable
representative guarantee. The trace reports actual order; it never invents an
ID tie-break in the old arm. Python finite tests consume an explicit already
sorted order when exercising old dedup, avoiding a false Python/Rust sort tie
equivalence.

All events are JSONL, flushed as written, with a declared per-arm1GiB byte
bound and1,000,000-event bound. Exceeding either, a60s abort, malformed input,
invalid witness or I/O failure is a failed/incomplete diagnostic, never a
sample. Preserve raw/partial outputs. Root must separately lock process CPU,
affinity, address-space and outer-group limits; no executable authorization is
implied here. No skip, sampling, selected suffix, rerun or new model/seed may
rescue a zero or incomplete first observation.

## Independent finite and trace verification

The stdlib Python oracle validates complete unique coverage, fixed fleet size,
directed predecessor/successor keys, raw binary64 route/prefix/reversal/total
cache words, per-dimension load and normalized excess from the original matrix
and jobs. Its scalar-only transition model works on supplied sorted sequences;
it explicitly does not reproduce Rust's unstable sort. It checks all original
comparison calls and post-dedup/post-truncation pools, and compares every
common raw reference/observed state/Stats/RNG event and terminal exactly.

Finite cases cover the four-job scalar alias (equal cost6; directed distance
6/8), homogeneous route/empty-slot permutations, directed reversals, singleton
and boundary differences, bad coverage and cache corruption, nonfinite values,
tolerance chains and nonadjacent sorted near-aliases. The six-job41→33 case is
weak: the existing ordinary swap4↔5 also reaches33. Conditional crossover
repair is checked in both missing-job orders at penalty20. This is not a local
optimum, actual post-education occurrence or whole-solver trap. No changed
structural-dedup or diversity survivor is implemented here.

Every true scalar call is classified as exact same cost/excess float values
or tolerance-only, and structural clone or positive directed distance. Both
full witnesses remain in the raw event. Before/after complete pools lock the
actual transition. A complete scope with **zero positive-distance scalar
removals** stops before any native structural-dedup integration. Positive
occurrence permits only a separately proposed and gated source change.

## Pending gates

1. Root source review, actual toolchain/source/input manifest and limits.
2. Separate GO for finite Python/Rust tests and source-reversal proof; no tests
   have yet been run. Failures remain visible and require explicit source
   correction and fresh reviewed source identity before occurrence execution.
3. Separate root GO for the single three-model36-offspring occurrence scope.
4. Full independent trace/witness verification. Incomplete or unequal arms
   invalidate the occurrence claim; zero stops the hypothesis.

This source preparation does not promote an engine, alter a published default,
reopen the stopped archive branch, or establish matched native quality.
