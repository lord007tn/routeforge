# Compact retained-dispatch shortlist v2: seed30 development registration

This registers a new opt-in whole policy before its first timed run. It does
not repair, rerank or rewrite earlier outcomes. The seed29/n458 39-unit parent
regression remains a failed gate. The default mean response retains its existing
19 fields and behavior; robust mode remains separately opt-in.

The preceding full-value transport preflights failed the observed .30s bound
at 312.526 ms and 351.719 ms. Those failures and their source/build snapshots remain
retained; no quality screen ran under v1. V2 changes only value transport and
proof placement: native still constructs the same full canonical rollouts before
projecting their costs, while independent full reconstruction moves offline.
Neither planning time nor the fixed optional allowance is increased.

The new native flag is `--trajectory-shortlist`, planning mode/artifact stem
`trajectory-shortlist`, planner status `native_trajectory_shortlist`, and envelope
schema `trajectory-shortlist-v2` with policy `mean_snapshots_prefix_value_v1`.
It retains complete mean-search dispatch snapshots, then evaluates the same
canonical current reconstruction and four nonanticipative prefix-policy worlds
as the prior offline diagnostic. This changes both current reconstruction and
future recourse relative to mean F. It is not a realized-value oracle or HGS
teacher. No actual future arrivals, realized day costs or world seed enter value
construction, sampling or retention.

## Fixed retention and selection

The protected initial and final mean dispatches are retained, plus at most six
complete intermediate accepted-transaction snapshots. Intermediate dispatches
equal to initial are omitted; repeated intermediate identities retain the lower
old-F snapshot. Each snapshot carries its truthful complete old19 output and
actual accepted-prefix counters. Initial has status `protected_initial_snapshot`
and zero prefix work; intermediates have status `checked_commit_snapshot`.
The nested final `mean` keeps its actual full-search result and counters even
when a different snapshot is selected. Neither a reversion nor a prior prefix
is relabeled as another accepted mean-F transaction.

For an overflow of seven distinct intermediate sets, compute each set's minimum
Hamming distance to initial and every other set in that pool. Evict the smallest
minimum distance, breaking ties by larger old scaled F, lexicographically larger
sorted dispatch, then later ordinal. This deterministic online rule has capacity
six; it does not guarantee retention of an archived parent's dispatch. Ordinals
are real accepted-transaction positions. All nomination/copy/diversity work is
inside the native planning allocation. The saved evidence can check retained
snapshots and source-bound rules; it cannot replay evictions of unretained states.

At export, deduplicate the retained pool together with initial and mean by exact
sorted dispatch identities, producing at most eight candidates. Preserve aliases
as `{source, ordinal, output}` objects, including separate initial and mean aliases
when their dispatch sets match. Preferred alias is mean, then initial, then earliest
intermediate ordinal. Candidate order follows that same priority. Candidate output
is exactly its preferred alias's truthful output. No minimum old F over historical
initial/mean aliases is substituted for these identities.

All distinct candidates must have complete admitted values before reranking.
Choose the smallest integer scaled canonical value, using candidate priority on
ties. The mean candidate is index0. A capture failure, incomplete/error value or
insufficient optional budget retains mean and preserves all statuses/errors.
Only `complete_values` may choose a non-mean candidate. A complete malformed
response is a hard error; it is not an optional-stage fallback.

## Fixed absolute deadlines and admission

The fixed optional value allowance is80ms and native publication reserve8ms,
inside the existing request allowance. If remaining native time is at most96ms,
skip optional capture/value work and run ordinary mean. Otherwise call mean with
an inner export deadline at D-88ms and its existing8ms search/export reserve, so
mean search stops no later than D-96ms. Start values only after the mean response
is complete; value stop is `min(D-8ms, value_start+80ms)`. There are no additional
threads, uncharged children or larger planning budgets. Completed values and
incomplete/error attempts remain visible even when all-or-mean selection falls
back. A whole response arriving late is discarded under the existing wrapper.

Each complete native value is a `trajectory-policy-value-summary-v1` object with
exactly eight fields: schema, policy `due_neighbor_035_prefix_v1`, dispatch,
current_cost, four world_costs, scaled_value, horizon and complete=true. Native
calls the unchanged full rollout evaluator first and only then projects this
summary. Live admission checks exact fields, strict integer bounds, dispatch,
horizon, completion and `4*current_cost+sum(world_costs)`. Its qualifier is
`native_complete_value_summary_offline_canonical_v1`: hypothetical route clocks,
prefix decisions and canonical gaps are independently checked offline, not
claimed as live proof from an eight-field summary.

Mean and every retained alias still receive original ten-cover admission with
exact request-local scalar proof reuse. The actual chosen executable cover has
full original directed feasibility/coverage admission and its selected dispatch
must match the submitted HGS action. HGS refines that set only, without adding
or deleting dispatched requests. Actual selected-set change, mean-search change
and selection away from mean are separate fields.

After each episode, outside all solver/planning clocks, the independent scalar
adapter `verification/shortlist_value_audit.py` constructs every expected full
rollout using only the frozen checker's canonical_rows_at, due_neighbor and
world_jobs primitives. It then re-admits that expected full output through the
original `admit_rollout`, independently repeating every canonical gap/tie decision,
and compares **every complete compact value actually emitted**, including complete
values in an optional-stage fallback. No native hypothetical rows or edited old-F
rows seed this reconstruction, and no second canonical algorithm is copied.

For each completed summary, write the expected **full** rollout artifact before
comparing scores, then retain its SHA and admission receipt. A forged-cost failure
therefore retains the independent expectation as well as raw native bytes.
Its failed admission receipt is saved, and reconstruction continues for every
remaining complete summary before the episode is marked invalid.
Each distinct dispatch is checked once per native response; all aliases and
incomplete/error attempts are retained. Episode validity requires postflight to
finish and admit every complete summary. Captured/current adapter source hashes,
request/stdout hashes, full reconstructions and per-epoch/candidate receipts bind
this proof. It is offline verification, not live latency evidence.
The trusted rollout-v1 checker SHA is
`bcd27385c22ae7d4fb068684ac8e57f5caab9027377313c5f34bf378845827d5`.
Postflight imports only that hash-checked current repository module, with the
same captured bytes, and never executes archived source. A future checker change
requires retaining a versioned trusted v1 module before updating historical
audit support; otherwise this check fails closed.

The Python wrapper retains the .040s response reserve and .010s launch headroom,
hashing before launch, synchronous cancellation/reaping and nine charged stage
clocks. Every observed planning epoch, including fallback and terminal, must be
finite, nonnegative and at most .30s. Every complete action must arrive within3s;
HGS retains its observation-relative2.65s deadline. No OS overrun is exempted.
The source-bound five-real-child preflight must pass on the changed wrapper
before any episode launches; that preflight uses fixture sampling/HGS and is
lifecycle evidence, not route-quality or live native performance evidence.

## Fixed six-outcome screen

Archive root: `trajectory-shortlist-v2-30`; case roots append `-258`
and `-458`. Profile `trajectory-shortlist-v2`, fresh world seed30, CPU16, one
worker, same original ORTEC road catalogues and official environment. These are
unlimited fresh-depot dispatch days, not active/onboard/committed-fleet repair.

| Catalogue | Ordered arms |
| --- | --- |
| ORTEC-VRPTW-ASYM-00c5356f-d1-n258-k12.txt | shortlist, cached mean, due-neighbor HGS |
| ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt | due-neighbor HGS, cached mean, shortlist |

Row labels are `lookahead`, `cache_parent`, `due_neighbor`. The first uses new
shortlist native; cached mean uses archived unchanged
`c8f1e5180da6f501a9e865278a959cd21f8254f2305d8eb329e7fda3a0619255`
under the same Python wrapper in actual default `trajectory` mode. Due-neighbor
uses unchanged HGS. All three binaries are copied, byte-checked and frozen before
work. Both seed27 summary literal pins bind the parent native/Python/official/input
closure. Those old records supply identities, not a substitute for fresh controls.
New source changes have explicit allowlists; Cargo and unrelated native/runtime
dependencies remain fixed. `shortlist-release-build.jsonl` starts with the exact
current Cargo/src SHA map under reason `shortlist-build-source-pins`, contains
the matching optimized non-test compiler artifact (opt level3, debug assertions
false), and ends in successful `build-finished`. Its stderr is captured too.

Retain all six declared outcomes, including complete quality losses, fallback,
invalid model/resource/validation outcomes and their exact bytes. Continue after
a terminal failed case; stop later work if owned-process termination is unknown.
Source, original input, copied dependencies and all binaries must pass postflight;
every action/day is independently replayed against the official revealed world.
The cohort requires identical executed dependency maps between cases, durable
eight-file supervision and proof of no surviving owned work before finalization.

Advancement requires all six valid outcomes, strict candidate wins against
due-neighbor in **both** cases, no candidate cost regression against cached mean
in **either** case, and an actual complete-value selection changing the submitted
dispatch away from that run's mean-final set in **each** case. Merely enabling the
mode, completing values or selecting a different alias does not exercise selection.
Failure retains its original gate; a pass is `review_only_no_automatic_confirmation`.

This compares whole policies, including reduced mean-search time, retention and
value criteria. It is not a causal isolation of reranking. No holdout accuracy,
general superiority,5k–10k dynamic,10k moving vehicles, gender/cargo constraints
or other rich-policy scale claim follows from two days on reused catalogues.
