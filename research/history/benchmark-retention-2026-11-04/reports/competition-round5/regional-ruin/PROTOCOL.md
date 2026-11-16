# Regional ruin01 fixed policy before native cost

Implements research/round5-regional-ruin-proposal.md without formula changes.
Source derives from exact frozen4409 localized_cvrp.rs SHA256
31ec7cb6f2c2db808ccb0ed03525d8cce87ed3346065bca6e8622e002dfd3fec.
The original published source, main CLI/library and manifest remain unchanged.

q starts16 per job, stays8-40, and only determines an actual ordinary random
walk's amount width. The original raw RNG draw occurs at its old position;
after actual Split success/failure, only an ordinary walk uses its modulo q.
Unused string/Split draws, whole-route handling and all original subsequent
RNG call sites stay intact. Regional feedback adds no RNG calls.

Completed ordinary walk delta is post-local/cycle cost minus pre-ruin current
working cost, measured against existing initial mean_arc mu. Strict improvement
gives-1, cost tie within EPS gives+1, deterioration>=mu gives-1, moderate positive
delta holds0. Cost ties do not establish identical solutions. Each unique
removed job gets step8 times signal times(1+seed_indicator)/(k+1), clipped8-40.
Learning persists after an original annealing rejection; route rollback remains
unchanged. Strings/whole/Split, failed reconstruction, empty/nonfinite and
expired observations do not learn. No extra neighborhood evaluation is added.

Native released search settings are fixed: constructor default, neighbors12,
temperature3, strings on, repartition on, stronger strings off, cycles on.
ENVIRONMENT.json freezes LOCAL_REGIONAL_REFERENCE=0 for the candidate. No other environment knob
is consumed. Same-CLI reference mode is a diagnostic, not a fresh release
comparison. Entry problem validation/physical alignment/canonical floor checks
are separate safety work; their real cost remains inside the process budget.

Focused tests, strict Clippy, independent source review and observed actual
Cargo source/dependency closure pinning must precede any native cost. The
disabled equivalence oracle independently compiles immutable4409 source with
test-only observation hooks and uses the existing tiny-temperature floor;
this is an altered fixed-work profile, not native wall-budget evidence.
An additional test-only finite temperature1e300 adversary proves an actual
ordinary worse candidate is accepted and receives the same scripted credit.
Low-temperature real ordinary rejection checks exact restored route snapshots,
canonical loads/maps/objectives, and unchanged learned strengths after rollback
and at subsequent feedback. Original subtract/add rollback can drift by one
ULP; its native arithmetic remains unchanged. Disabled original/candidate
fixed-prefix state, cost bits, counters and RNG are still compared exactly.

NO fixed-work CPU measurement or native quality timer starts until root's
separate measurement GO and all builds/tests are held. The first two-row
screen uses unchanged benchmark-lab/run_pair_screen.py: original Ghent5k/10k,
seed42, CPU4, one thread,30s nominal search,40s external wall/CPU,8GiB.
Order candidate/release/FILO2 at5k, FILO2/release/candidate at10k. One immutable
pin and this one fixed configuration cover both. Exact models/checkers,
complete coverage and zero hard violations are prerequisites for ranking.
Record all adverse outcomes and actual wall/CPU/RSS; affinity is not host
isolation. No deployment/provider/customer acceptance is implied.

Advance from the screen only if candidate cost is strictly below BOTH fresh
release4409 and pinned FILO2 at BOTH sizes. Otherwise retain the negative result
without outcome-based tuning. A pass only permits requesting root's next
decision; it is not promotion or superiority. Complete-eight and confirmation
seeds remain separately gated. Final canonical replay retains the original
absence of a hard whole-CLI deadline.

FIXED-WORK-PLAN.json predeclares the separate8192-iteration diagnostic on the
original5k/10k input bytes, seed42, one compiled test executable with independent
frozen4409 and enabled candidate entrypoints. Its ordinary test excludes the
ignored large entrypoint. Both full route and feedback observers start disabled
and remain disabled, so no per-iteration JSON buffers grow. Backend order is
old/new at5k and new/old at10k, one pair per size with no warmup. Each backend
constructs the same deterministic initial plan, whose aligned route hash must
match within the pair. CPU4 and one thread, external600s wall/CPU and8GiB caps,
and a distant3600s internal deadline are diagnostic safeguards; exact8192
completion is mandatory. The external timeout kills and reaps the child process
group. Actual whole-process CPU/wall/maxRSS includes constructor, search,
canonical verification and serialization. Python's unchanged rich_check replay
is outside measured child CPU and validates complete original coverage.

The tiny-temperature-floor profile is identical in both diagnostic backends.
Record every original direct counter, candidate regional signal/skip/removal
counters, q range/mean/histogram, canonical costs and all failures/resources.
The enabled path may produce different routes/RNG/work; equal8192 iteration
counts do not imply equal local work. One pair per size establishes neither
statistical speed nor native30s quality and has no advance or promotion gate.
run_fixed_work.py --preflight-only checks files/closure without executing the
test binary or creating a completion plan. Its execution remains separately
root gated. freeze_fixed_work.py saves the measured binary and actual Cargo
test plus native dependency union before any cost is incurred.

FILO2's pinned source motivated the feedback question. Its GPL code/data
structures/objects are neither copied nor linked into this independent module.
