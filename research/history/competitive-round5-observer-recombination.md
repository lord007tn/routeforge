# Recombination witnesses independent of evolutionary guidance

The frozen05 best-of crossover preselects OX/Split and overlap-aligned states
using current penalties. Its feasible guide is also a future ruin/recreate
parent. Capturing incoming states directly into that guide changes the search,
so publication-only retention and search guidance must be distinguished.

This experiment starts from frozen05, removes its three guide-entry capture
lines and obsolete counter, and retains all other guide/operator/selection
logic. A separate witness observes both completed crossover candidates before
preselection and ordinary main/repair entries. If an infeasible lower-penalized
child wins selection, a better feasible unselected child remains publishable.
The witness never influences parent selection, guide, archive, penalty updates,
late acceptance or RNG. A partial completed child is observed and follows the
original fallback; a missing child is not invented.

The structural reference is independently compiled frozen05 with entry-guide
capture removed, not frozen05's current trajectory. For a fixed work prefix,
publication memory is absent from the search transition's inputs. Bitwise
traces of that independent reference and the observer establish isolation for
the tested prefixes. Wall-clock truncation can still change from observation
and copying work, so timed behavior needs a fresh complete campaign.

After search, floor, guide and witness are independently canonicalized and
fully verified. Physical fleet slots and complete job coverage are retained.
The minimum actual feasible objective is chosen, with the untouched original
input retained when floor wins or floor replay unexpectedly fails. The floor's
canonical replay prevents tolerated supplied totals from becoming an inaccurate
physical comparison. Postsearch fields record canonical floor/guide/witness,
baseline, selected source and actual witness publication gain. These metrics
avoid publication-only01's count-only attribution limitation.

The Config and original stop/reserve stay inherited from05. Extra final replay
does not have a hard whole-CLI timer and can exceed nominal static allocation;
actual runtime will be retained. Native protocol remains original11 with fresh
three-backend controls and predeclared cyclic order; no new confirmation is used.

The completed frozen8792468 original11 campaign is negative against HGS:
3,822,521 versus3,802,893 (+0.51613%). Fresh0.3.3 costs3,830,373, so the
candidate gains0.20499% against release. Known7 loses1.15568% against HGS;
the previously seen4 gain0.56562%. Candidate wins7/11 days against HGS, but
327/day43 loses6.8303%, making that win count misleading as an aggregate claim.
All33 episodes pass independent world replay with full coverage and zero hard
violations. All epoch problem/hint bytes, dispatch sets, source/binary hashes,
revealed worlds, configured budgets and declared backend order pass audit.

Publication-specific attribution is now measured rather than inferred from
record counts. There are378 witness records across56 calls, yet only13
canonical objective units of final gain in one ordinary-entry call. Final guide
wins55 calls. No saved OX/aligned crossover witness improves the final canonical
guide in this cohort. This rules out missed unselected-child publication as a
material explanation of this particular remaining HGS gap. It does not prove
that retaining guide-entry capture or changing search guidance is unhelpful;
the observed search trajectories differ and were not a causal ablation.

The campaign processes27,049 offspring with19,155 best-of attempts and
1,147,995,378 label evaluations. These counters must not be compared causally
with historical runs to estimate observer overhead. Actual candidate CLI total
wall is999–1037ms (median1004.5ms); external improve-plus-validation is
1.0567–1.2374s. Full controller CPU is5.29–6.64s/day and wall6.8029–10.4167s.
The nominal one-second static timer does not include a hard final replay cap.

The initial system-Python launch failed on missing NumPy before any optimizer
ran and remains retained as no quality evidence. The valid complete restart
uses benchmarks/.venv and prefix r5-observer01-run2. Source, binary and policy
did not change. See observer-recombination/REPORT.md, SCORECARD.json, QA.md,
DECLARATION.json and LAUNCH-CORRECTION.md. This candidate is not promoted and
does not consume any new confirmation days.
