# Dynamic pair-phase placement and observability

2026-10-17. This source audit follows the completed four-day
[development comparison](round5-empty-pair-quality-decision.md). It identifies
reachable control-flow and neighborhood differences; it does not assign the
observed costs or CPU time to a specific phase.

The exact ordinary candidate is fd17d4fe…aea57, bound by
`dynamic-empty-pair-ordinary01/BUILD-BINDING.json` SHA
43c5dd903ee95848a2b5feab3d8fdde9f58fb305236f58b19e691adadf4c7958.
References below are to that captured source's native kernel. The comparator
is the retained dynamic quickstart `baselines/hgs_vrptw`, ELF7ace54f0…f9361,
not HGS-CVRP. Its LocalSearch.cpp bytes match the completed screen's watched
runtime/source map.

Native `educate` first runs its cheap-job/near32 pass (1132–1185). The new
empty-pair phase is reached only after an entire pass accepts no move, outside
swap phase, with relocation enabled, after nomination replay and after every
nominated gap-complete singleton relocation is exhausted (1200–1251). An
accepted singleton relocation restarts cheap descent; earlier deadline expiry
returns. Ordinary children receive20ms education (3224–3233), and repairs
receive about11ms (3258–3266). The preceding relocate scan examines donor-job
and recipient-gap products for nominated pairs (889–921), after replaying near
edges (977–996). Accepted changes also rebuild quadratic route-label tables
(376–388,578–583). Late-phase starvation is therefore a concrete occurrence
hypothesis. No phase timing has yet tested it.

The pair helper itself (1037–1105) examines the first idle vehicle and every
consecutive forward donor pair, using two bounded fragment scores. It completes
the scan before committing; expiry discards a partial winner. It does not
consider reversing the pair or longer suffixes to an idle vehicle. Earlier
cheap two-job reversal requires a nearby customer anchor (605–633), which an
idle route lacks. That leaves a specific neighborhood gap even if the late
helper is reached.

Retained HGS LocalSearch.cpp337–385 considers ordinary and reversed two-client
moves to an idle route, plus TwoOptBetweenTrips, in its anchor loop after the
initial loop. Those precede later route-pair intensification (389–425), and
the loop runs at least twice (329–335). Genetic.cpp22 checks global time
outside local search; this retained LocalSearch.run has no internal global
time-limit check. Our native20ms education contract is different. Both
implementations still used the same nominal1s static allocation and recorded
whole-process CPU measurements; this source difference supplies no additional
budget or measured speed claim.

The existing11 focused tests cover the real helper, capacity/fixed-fee/warp
behavior,3480 independently checked helper states, and expiry. Their actual
educate fixtures allow60s. They do not establish phase occurrence with the
ordinary20ms education and adaptive weights. Native Stats has relocation
counters but no empty-pair entry/result counters. Aggregate accepted moves,
helper evaluation counts and the final quality difference cannot establish
that this phase ran or contributed to a published feasible best.

The smallest next check is a separately copied native observer at the actual
call site. Count entries and Accepted, Exhausted and Truncated outcomes, then
emit one summary after the ordinary improve call. Keep the existing helper,
placement, selection, time polls, RNG, budgets and Stats schema unchanged.
Require conservation of outcomes and retain non-occurrence without changing
seeds or inputs. Use an already seen cold-depot day; the original fd17 binary
remains the quality artifact. An observed run may perturb timing and establishes
occurrence only, with no inference about feasible capture or published gain.
