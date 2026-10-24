# Source-only proposal: regional feedback for ordinary ruin strength

Status: proposal only. No implementation, build, test, benchmark, timer or new
native outcome accompanies this note. The root owns the active frozen05
confirmation. Its watched files and the published0.3.3 engine remain unchanged.
Implementation requires a separate root decision after the active timing hold.

## Source gap and scope

The locally verified FILO2 research checkout is commit
`17b8f844b4779832d673b59d6ba28aedee1cba52`. Relevant primary-source locations:

- `third_party/filo2/main.cpp:180-181` allocates customer-specific perturbation
  strength; `opt/RuinAndRecreate.hpp:29-35` chooses its removal count from the
  selected seed's strength.
- `third_party/filo2/main.cpp:375-401` updates strengths of the ruined customers
  using the post-local objective relative to the current reference and its
  shaking bands. This is observed competitor behavior, not proof that this
  mechanism explains its measured advantage.
- Our `engines/routeforge-v3/src/localized_cvrp.rs:1105-1119` instead chooses
  ordinary walk removal count `8+U(16)` or `8+U(40)` using one global
  elite-stagnation threshold500. A difficult region and a productive region
  receive the same global width at that point in the search.
- Our string sizes and route selections are separate at lines367-404; cheap
  local width switches globally at lines938-959 and1141; original annealing
  and commit/rollback are lines1153-1166. These mechanisms are not changed.
- The existing transaction journal and route restoration are lines194-227.
  The working current objective is captured at1106; the post-local/cycle
  objective is available after1143, before acceptance.

`research/competitive-round5-large.md:11-15` already records this source
observation, but its retained experiment ledger changes operators, penalties,
pair scans and final scheduling. The dirty, best-first and cross-route sources
still contain the same global amount expression. This proposal does not repeat
reciprocal-KD, dirty01, bestfirst25, cached-edge, broad-recreate, assignment-cycle
or complete-pair experiments. It adds no move family or candidate sweep.

## One exact independent policy

Use an isolated clone of the frozen0.3.3 localized backend. Keep its actual
constructor, geometry/rounding, recipient reach, insertion/blinking, local and
cycle families, strings, whole-route cadence, repartition, annealing,
stagnation counters, transaction arithmetic and feasible-best publication.
Do not compose another experimental module. No GPL implementation, data
structure or source text is copied; the following normalized weighted feedback
formula is an independent design for our existing Rust kernel.

Allocate one floating strength `q[j]=16` for each job once per solver call.
Always keep `8 <= q[j] <= 40`. No state carries between instances, calls or
seeds. The seed remains uniformly selected by the original RNG.

For an ordinary random-walk ruin, replace only the old draw's width by

    b = clamp(floor(q[seed]+0.5), 8, 40)
    removal_count = 8 + original_rng.pick(b).

Thus count is8-47, within the old largest ordinary range; initial width16
matches the old unstagnated width. The lower width8 permits cheaper successful
regions to receive counts8-15. Keep the original `min(n/2).max(1)` cap.

Preserve the original number and positions of RNG calls. In particular, the
currently computed but unused amount draw on string iterations must still use
its old global width and consume its original RNG call. Whole-route and
repartition iterations retain their original amount expression. Only a draw
actually used by an ordinary non-whole walk uses `q[seed]`. No controller update
draws randomness. Subsequent RNG trajectories may nevertheless change because
different removal sets change the original reconstruction/local work.

After one fully reconstructed ordinary walk and the unchanged local/cycle
work, let `K` be that walk's unique removed job IDs, `k=|K|`, and let

    delta = post_local_working_cost - pre_ruin_current_working_cost
    mu = max(EPS, existing_initial_mean_arc).

`mu` is the same fixed weighted-objective scale already computed at1100. It
does not use a competitor objective or a future/global optimum. Scaling all
objective coefficients scales both delta and mu; the band is dimensionless
apart from the existing floating tolerance. Resource units do not enter the
weights below, so a volume unit change cannot silently change learning credit.

Use exactly this feedback table:

|Observed completed attempt|Signal s|Intended response|
|---|---:|---|
|delta < -EPS| -1 |A cheaper local result permits a smaller future disturbance.|
|abs(delta) <= EPS| +1 |A cost-neutral return motivates a larger disturbance.|
|delta > EPS and delta >= mu| -1 |A deterioration of at least one initial mean arc motivates a smaller disturbance.|
|EPS < delta < mu| 0 |Keep the current regional strength.|

A literal return to the same solution has zero delta and is covered by the
second row. Equal objective does not establish equal routes: this policy
deliberately also gives the same response to distinct cost-tied plans. Do not
report a cost-neutral counter as a same-solution or basin-return count. Exact
route identity detection is not required and no extra route scan is added.
This is a heuristic feedback signal; integer-distance ties may make it noisy.

For every `j` in `K`, use

    w[j] = (1 + indicator(j==seed)) / (k+1)
    q[j] = clamp(q[j] + 8*s*w[j], 8, 40).

The seed is present exactly once, receives twice an ordinary ruined job's
credit, and `sum(w)=1`. Without clipping, the total regional strength change is
exactly `8*s`, independent of destruction size. Each job outside `K` is
unchanged. This avoids assigning more total learning credit merely because a
larger ruin touched more jobs. Fractional q values accumulate deterministically;
round only when choosing a future draw width.

No update occurs for strings, whole-route/repartition attempts, an empty K,
failed reconstruction, nonfinite cost, or an attempt reaching its shared
deadline before feedback. Record those skipped outcomes explicitly. A failed
repair gives no reliable post-local objective; it is not assigned a fictitious
positive or negative reward. Existing repair-failure rollback is unchanged.

Learning observes a completed feasible working attempt before the unchanged
annealing decision. If annealing rejects it, restore routes through the original
rollback but retain the q update: it is evidence from the attempted region,
not a route edit. If annealing accepts it, commit routes normally. All saved
feasible-best capture and final canonical scheduling remain authoritative.
Do not change the global stagnation counter or its local-width behavior.

## Cost, correctness and interpretation

The new state is O(N) floating strengths. Sampling is O(1); feedback is O(k)
over the already available removed IDs. Keep that vector alive through feedback
instead of cloning all N jobs or scanning the full transaction snapshot. No
additional neighbor lists, pair tables or global scans are needed. Additional
bookkeeping consumes the same deadline, so elapsed trajectories can change.

The hypothesis is that global elite stagnation sends overly similar effort to
regions that need different perturbation strengths, and that bounded local
feedback can buy more useful reconstruction/local iterations. The source
difference and earlier work counters cannot identify this as the cause of the
5k/10k gap, establish phase CPU attribution, or predict a quality gain.

Risks include noisy cost ties, shrinking a successful large move too soon,
reinforcing a poor region, learning too slowly for a30s budget, and the fixed
mean-arc scale being a poor proxy for escape difficulty. Learning only ordinary
walks leaves string/whole-route interactions untreated deliberately. These
limits are reasons for the fixed experiment, not permission to tune per case.

## Verification map before pinning or quality

1. Independently tabulate the signal and rational weighted update for negative,
   zero, within-EPS, moderate positive and >=mu deltas. Include k1, multiple
   ruined jobs, both bound clips, repeated observations and an unchanged job.
   Check seed membership/unique IDs and total unclipped credit8*s. Exercise a
   literal same-route return and a distinct equal-cost plan; both must trigger
   cost-neutral feedback without a false identity claim.
2. Check draw support and exact RNG-call counts. With adaptation disabled, an
   independent frozen reference must match full route orders, loads, owner/
   position maps, snapshot state, physical objectives, annealing inputs,
   original counters and RNG at fixed prefixes. Also check width16/40 draws
   against the original corresponding branches, string unused draws, every16
   whole-route branch and every256 repartition branch.
3. Use an independent scripted feedback oracle to check q after every completed
   ordinary attempt, including an accepted worse candidate, rejected candidate,
   strict improvement and tied return. Verify rejected routes roll back exactly
   while learning persists; failures/expiry skip learning. q must never enter
   physical objective, feasibility, acceptance or canonical publication.
4. Replay small completed working transactions and final outputs through the
   canonical scheduler/verifier, checking unique complete coverage, every
   capacity resource, fleet indices, fixed-cost route opening/closure, objective
   floor and unsupported/zero-budget unchanged input. Preserve original move
   algebra; this does not require inventing new delta formulas.
5. For enabled fixed-work diagnostics, freeze8192 outer iterations, seed42,
   at both original Ghent sizes with the existing tiny-temperature-floor test
   profile and a distant nonbinding watchdog. Preserve every result and compare
   ordinary candidates, removal/repair counts, q distributions, complete output
   validity and actual process CPU/RSS. Enabled route/RNG equality is not
   expected. This altered cooling profile is computational/learning evidence,
   not a native30s quality ranking. No phase speed claim follows from counters.

Record regular/string/whole/repartition counts; sampled widths and removal
counts; signal histogram including exact cost ties; skipped update reasons;
clipped weights; q mean/range/width histogram; successful/failed reconstructions;
original local work, ILS iterations, accepted working transactions, elite gains,
and final verified objective. Identify maxima versus sums explicitly.

## Predeclared first matched screen

After implementation, independent review, tests and immutable executable/source
closure pinning, request a separate root timing cue. Freeze this single formula,
initialization, bounds, step and table across both original Ghent prefix cases:
5,000 and10,000 requests, seed42. Do not change source or knobs between rows.
Use CPU4, one thread, original30s nominal search,40s external wall/CPU ceilings
and8GiB, with exact original input/model/geometry bytes and fresh release0.3.3
and pinned FILO2 controls. No builds/tests/other native timers may overlap.

Predeclare backend order candidate/release/FILO2 at5k and FILO2/release/candidate
at10k. Cost ranking requires complete equal required coverage and zero hard
violations from both independent checks. Report every native outcome and actual
whole-process wall/CPU/RSS, including failures and overruns. A first-screen
advance requires strictly lower verified cost than both fresh controls at BOTH
sizes. Otherwise retain the negative screen without retuning this policy from
its results. Passing two rows is insufficient for promotion or superiority.

Only a separate root decision may advance the unchanged pin to the complete
eight-row development cohort and subsequent predeclared confirmation. Existing
confirmation seeds remain untouched by this proposal. No native quality claim,
production default change, provider action or release is authorized here.
