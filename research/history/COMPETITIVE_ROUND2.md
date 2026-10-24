# Competitive search round 2

The previous packaged engine `8d6c6a96` is frozen under
`baselines/baseline-release-8d`. New work is compared against that binary, not
against a moving source checkout. Existing release reports remain historical.
Experiments and failures live under `results/competition-round2`.

## Source study and mathematical direction

Official source repositories are shallow-cloned into `third_party/`, with
commit and licence receipts retained outside those ignored checkouts. Research
HEAD commits are distinct from the installed benchmark wheel identities.
The combined eight-repository checkout inventory, exact revisions and normalized
working-tree observations are in [SOURCES.json](SOURCES.json).

| Source | Main ideas being investigated |
|---|---|
| [PyVRP](https://github.com/PyVRP/PyVRP) | Current iterated local search, perturbation, adaptive penalties, cheap move evaluation and route segment summaries. Its 0.13 release replaced HGS with ILS; old HGS descriptions do not specify the current implementation. |
| [HGS-CVRP](https://github.com/vidalt/HGS-CVRP) | Giant-tour Split, population diversity, adaptive infeasibility penalties, and SWAP* reinsertion neighborhoods. |
| [VROOM](https://github.com/VROOM-Project/vroom) | Regret construction, heterogeneous vehicle choice, cached insertion positions, route bounds and changed-route invalidation. |
| [OR-Tools](https://github.com/google/or-tools) | Filtered construction and local search, incremental resource propagation, savings memory limits and diverse search operators. |
| [vrp](https://github.com/reinterpretcat/vrp) | Rich constraint modules, ruin/recreate hyperheuristics, insertion/route-state caching and practical input contracts. |
| [EURO/NeurIPS quickstart](https://github.com/ortec/euro-neurips-vrp-2022-quickstart) | Official online dispatch-wave environment and static-HGS baseline; useful independent dynamic evaluation, with a different execution model from our onboard fleets. |
| [ML-CO dynamic solver](https://arxiv.org/abs/2304.00789) | Anticipatory dispatch through a combinatorial optimization oracle and learned request values. Research context; no oracle future information may enter an evaluated online policy. |

Detailed source/paper-to-code derivations are in the static and dynamic research
notes. Algorithms are established research ideas; this project does not claim
new complexity results or renamed existing methods as novel mathematics.

## Implemented first experiment: rich distance screening

`rich_descent.rs` targets atomic single-place delivery jobs outside the guarded
static kernel, including fuel, time-dependent conditions, disjoint time windows
and vehicle eligibility. It conserves the selected job set and
uses sparse geographical neighbors for single-job relocate, exchange and
directed within-route reversal.

For moving customer x between predecessor a and successor b to the arc (c,d),
the customer-arc screening delta is:

`d(a,b) - d(a,x) - d(x,b) + d(c,x) + d(x,d) - d(c,d)`.

Empty-route endpoints and asymmetric reversal arcs are handled explicitly.
This is a **search screen**, not a feasibility or true-cost certificate: fuel
detours, time-dependent schedules and weighted duration can change actual cost.
Every promising proposal is rescheduled under the full canonical model. Both
touched routes must be feasible, and actual total configured cost must strictly
decrease before a transaction is accepted. Required coverage is unchanged.
Whole-solution replay remains the final publication check.

The guard currently excludes accepted prefixes, multi-activity jobs and
alternative places; it returns without changing those profiles. Geographic
candidate restriction can miss improvements. It does not prove optimality or
turn a rich instance into an unconstrained CVRP.

Independent tests exercise capacity/stop/place limits, required-job conservation,
fuel, traffic/rain, directed arcs, vehicle eligibility, deadline/lock guards and
the final verifier. It complements the new static segment backend rather than
replacing the rich scheduler.

## Rejected rich block experiment

Ordered blocks of one to three customers can escape a directed reversal local
optimum: an independently checked three-vehicle test improves three 228-cost
routes to at most three 182-cost routes while preserving hard eligibility and
binding first-customer windows. That does not imply better cold search.

Two cold 30-second New York multi-window experiments were worse than the frozen
release: interleaved blocks (`b8d4a456`) cost 358,086; variable-neighborhood order
(`6eca4213`) cost 361,671. The matched CPU4 control cost 357,330, and VROOM with
source geometry cost 348,940. All served the same 25 jobs with three vehicles and
passed independent validation. The earlier no-block `5e9bc6b6` observation cost
356,936 on CPU8; those different-affinity runs are not a paired speed comparison.
Raw receipts retain their actual binary and input hashes. Stronger local descent
changed the subsequent search trajectory and consumed shared search time; a
per-move cost floor alone cannot guarantee better cold search than another
algorithm. The block operator remains an explicitly experimental library entry
point `improve_with_blocks`; the default `improve` and CLI do not enable it.

An early static-backend integration also violated a zero-ruin regression test on
three required jobs: it ran static perturbations despite the tiny protected
problem. The integration now requires more than 16 jobs and a nonzero iteration
budget before using the static ILS path. Required-job safety tests were retained.

## Comparison discipline

- Freeze binary, input, source and adapter identities before each timed run.
- Compare full coverage/priority and hard feasibility before cost. Preserve
  partial plans, timeouts, unsupported adapters and failed hypotheses separately.
- Match configured total search time, exact CPU affinity and memory limits.
  Report external process latency and preparation time separately where possible.
- Warm refinement time must be added to construction time; a 30-second plan
  plus a five-second refinement is not a matched 30-second cold result.
- Use designated holdouts and multiple seeds. A tuning win is not universal
  dominance or production acceptance.
- Dynamic comparison requires the same observed world, owned onboard loads and
  committed prefix. Competition dispatch-wave results are a separate contract.
- Include stronger geometry-assisted competitor adapters without changing
  objective/time matrices, and retain their original adapter results separately.

Final accepted changes, failed variants and observed remaining gaps are recorded
in `../../RELEASE_ROUND2.md`, the
findings (`../../results/competition-round2/FINDINGS.md`) and their immutable receipts.
Old scores remain historical observations.
