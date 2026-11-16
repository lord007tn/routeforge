# Pure integer global-order finite operator — SOURCE ONLY / HOLD

No import, helper, syntax check, test, generator, compiler, formatter, solver,
profiler or Git command has run for these files. Root must freeze their exact
first bytes before any finite execution and owns every GO/resource/process
limit. Pure Python and standalone Rust sources are present; no native engine
adapter, archive, population, education or integration is included. The proposal
is `research/round5-large-global-population-audit.md`;
its prospective ring/cadence policy is separate from this finite mathematical
proof. Bridge-v1 and guarded-cache files remain untouched.

The complete proposed freeze contains five files:

| File | Source ownership and role |
|---|---|
| `linear_split.py` | Agent-owned pure Python operator/decoder. |
| `test_linear_split.py` | Agent-owned literal all-cut Python reference and finite tests. |
| `order_split.rs` | Root-owned independent standalone Rust kernel; reviewed read-only. |
| `test_order_split.rs` | Root-owned independent literal-cut Rust tests; reviewed read-only, including `zero_load_dimensions_and_early_load_refusals`. |
| `PROTOCOL.md` | This shared scope/evidence contract. |

All five remain unexecuted. Reading a source or reviewing a proposed test is
not a syntax, import, compile, test or cross-language validation. A Python test
pass would not validate the Rust kernel; a Rust pass would not validate Python.

## Exact scope

Both kernels export pure order crossover and fixed-order decoding. Their
successful mathematical domain now matches: 1..10000 dense integer job IDs
0..n−1, one complete permutation, 1..4 resource dimensions, nonnegative integer
demands/capacities,
nonnegative directed integer edge costs, nonnegative integer fixed charge per
nonempty route and a positive real fleet count. Here “real fleet” means the
actual supplied number of vehicles; its type is an exact integer. Zero
capacities are permitted in this mathematical operator when all assigned loads
fit; a later native profile may be narrower.

The Python API represents the depot by sentinel n and demands as exactly D
entries per job. Rust represents the depot by `None`, jobs by `Some(id)`, and
demands by four-entry arrays: unused demand entries must be zero. A future
comparison must explicitly zero-pad the D-entry Python vectors; no converter
is included here. Rust capacity entries beyond D are unrepresented dimensions.
The exact objective/tie result and required edge-query order are the common
contract, not identical result/error types or identical bookkeeping fields.

No coordinate, symmetry, metric/triangle, rich model, time-window, paired
pickup/drop, passenger, fuel, service or future-observation conversion is
claimed. Every **queried** edge is checked; unrelated graph edges are not read
or validated. A source/native model converter is absent.

All integer input atoms must be between0 and2^53−1 (positive fleet). Cumulative
demands must also fit that exact range. After the required edge reads, require
`8*(n+fleet+1)*B <= 2^53−1`, with B the largest required objective arc/fixed fee.
The factor covers up to n decoded routes before the fleet test and signed
factorized intermediates. Python integers are exact; the standalone Rust source
uses checked cumulative additions/u128 bound products before signed labels.
This certificate is deliberately conservative. A failed certificate is a
numeric-domain refusal (`NumericBound` in Rust), not routing infeasibility. It does
not establish canonical binary64 correspondence for a generic model: a later
native adapter must also certify raw distance/weight/fixed-charge arithmetic,
load cancellation, constraints and canonical publication independently.

## Mathematical behavior and ties

For order u[0..n), P[j] is the sum of adjacent order costs through u[j−1],
and Q[d,j] is the exact prefix demand. The feasible cut window for endpoint j
is `[L[j],j−1]`, where every `Q[d,j]-Q[d,i] <= capacity[d]`. Nonnegative loads
make L monotone. Singleton overloads refuse before edge acquisition. Python
returns `singleton_infeasible` with its job ID and complete prefix counters;
Rust returns the enum-only `SingletonCapacity` described below.

With nonempty-route fixed charge f:

    C(i,j) = depot_out[i] + P[j]-P[i+1] + depot_in[j-1] + f
    F[j] = P[j]+depot_in[j-1]+f
           + min_i {F[i]+depot_out[i]-P[i+1]}.

The monotone deque key is

    (F_cost[i]+depot_out[i]-P[i+1], F_route_count[i], i).

Thus objective ties prefer fewer routes, then the earliest predecessor,
recursively applying the same prefix rule. The independent literal oracle
compares `(total_cost, route_count, reversed_internal_cuts)` after enumerating
every possible cut subset and directly rebuilding/summing whole routes. It
does not reproduce the recurrence, prefixes, window or deque.

The output is the exact **unlimited-fleet** optimum of that fixed order in the
stated integer domain. If its route count exceeds the supplied fleet, Python
returns status `fleet_overflow`, and Rust returns
`Refusal::Fleet { unrestricted: Decoded }`. Both retain the complete unrestricted
partition, cost and their respective completed Work counters as a refusal
witness. No jobs/routes are discarded. There is no limited-fleet
fallback, and no claim that the order or original problem is infeasible.
`admissible` certifies only this pure partition's represented demands/fleet,
not native dispatchability or any unrepresented constraint.

OX preserves A[lo:hi], and fills all other positions from B after excluding
that interval's IDs. Parents must each be complete permutations of the same
dense IDs. Every cut `0<=lo<=hi<=n` is supported: an empty interval returns B,
the full interval returns A. Cut selection, RNG, retained parent history and
education are absent. No genetic-crossover correctness for rich requests is
claimed.

## Deterministic work and storage contract

Every supported singleton-feasible decode queries exactly3n−1 directed edges
on demand, in this order: n depot->job arcs, n job->depot arcs, then n−1
consecutive order arcs. There is no n-by-n matrix or per-segment edge scan.
Only the order/depot arcs and linear prefix/deque/predecessor arrays are stored.
Work is O(nD+n), memory O(nD+n), with D≤4.

The Python counters on a completed admissible or fleet-overflow decode obey:

| Counter | Bound |
|---|---:|
| edge_queries | exactly3n−1 |
| prefix_additions | exactly nD |
| capacity_tests | at most D(2n−1) |
| window_advances | at most n−1 |
| deque_pushes | exactly n |
| deque_pops_back + deque_pops_front | at most n−1 |
| deque_back_checks | at most2n−2 |
| deque_front_checks | at most2n−1 |
| minimum_reads | exactly n |
| reconstruction_steps | number of decoded routes, at most n |

The corresponding completed Rust Work contract is narrower:

| Counter | Bound |
|---|---:|
| edge_queries | exactly3n−1 |
| pushes | exactly n |
| front_pops + back_pops | at most n−1 |
| key_comparisons | at most2n−2 |
| eligibility_checks | at most2n−1 candidate-front feasibility predicates |
| peak_queue | at least1 and at most n |

Rust's feasibility predicate short-circuits across resource dimensions; its
`eligibility_checks` is not a count of individual dimension comparisons.
Rust does not expose Python's prefix-addition/window-advance/reconstruction
fields. No equality of the two Work structures is claimed.

## Explicitly narrower Rust failure evidence

Python domain/provider failures retain counters through the attempted failing
operation in `DomainError.work`; provider exceptions retain their cause.
Its singleton refusal retains the first overloaded job and all prefix work.

Rust `Domain`, `Coverage`, `NumericBound`, `UnavailableArc` and
`SingletonCapacity` are enum-only refusals. They do **not** return partial Work,
a failing job, the completed edge prefix or a partial partition. `None` from
the Rust edge callback becomes `UnavailableArc`; a callback panic is not
converted into a normal refusal. Only Rust Fleet refusal retains a complete
Decoded witness/Work. A future outer runner may retain its own callback/log
evidence, but such a runner is absent and is not inferred here.

Failure precedence and exact refusal payloads are not equivalent: for example,
Rust checks singleton capacity while building prefixes, whereas Python builds
all prefixes before returning the recorded singleton refusal. Therefore the
shared source contract covers completed admissible/unrestricted-Fleet results
and on-demand query order on supported calls; it does not promise identical
partial failure counters, labels or job witnesses across languages. No retry,
alternate edge source or coerced value is used. The operator sources do not
mutate their supplied order/demand/capacity/parent sequences.

## Written independent finite coverage (not executed)

| Suite | Literal/reference scope and explicit limits |
|---|---|
| Python | Every permutation/cut partition through n=5, resource counts1..4, two directed-cost families, two capacity settings and fixed fees0/3; the additional cases below. |
| Rust | Every permutation/cut partition through n=6, three directed-cost families, two capacity settings and fixed fees0/3, using dimensions4 with a zero fourth load. Separate dimensions1 fleet/domain/10k cases and dimensions4 zero-capacity/zero-load/singleton/cumulative-bound cases exist. It does not claim explicit dimensions2/3 entry coverage. |
| Both | Every pair of parent permutations through n=4 and every cut range; the63/82 fleet adversary with complete unrestricted witnesses; independent10k count-only cases. No test has run in either language. |

The Rust literal reference directly sums full routes and loads over cut subsets;
it does not use a prefix array, recurrence, feasibility window or deque. Its
unlimited comparisons supply fleet=n so no cut partition is excluded. Its
separate fleet2 adversary enumerates the constrained partition to demonstrate
that an admissible finite-fleet alternative exists. The Python literal reference
uses the same mathematical all-cut specification through its own enumeration,
without copying either optimized implementation.

The following detailed bullets describe the Python suite unless both are
explicitly stated; Rust's separate scope is the table above.

* Literal enumeration of all cuts for every permutation up to5 jobs; zero and
  directed asymmetric/nonmetric edge families; resource counts1..4; restrictive
  and full capacities; fixed costs0/3. Compare complete chosen route orders,
  exact objectives, route counts and ties, then independently recompute loads,
  coverage and fixed charges.
* Every pair of parent permutations up to4 jobs, every cut range including
  both endpoints, empty intervals and full inheritance. Check the retained
  interval and exact B-complement order independently.
* Fleet counterexample: depot0, ordered positions−10,+10,+10,−10, unit demands,
  capacity2, fixed fee1, fleet2. Unlimited optimum63 uses3 routes; the feasible
  two-route optimum is82. Retain fleet refusal rather than claim infeasibility.
* Historical-input/new-route example: two feasible82-cost parents can generate
  a42-cost two-route child at positions±10; a different historical parent gives
  an82-cost child under the same cut. Neither cheap child route is an unchanged
  parent route. **Old ILS can also reach42 by a feasible ordinary exchange**:
  this is no whole-ILS trap, occurrence, probability, quality or speed proof.
* Exact cost/route-count/predecessor ties; zero demands/capacities; nonzero
  fixed charges; four resource dimensions; asymmetric/nonmetric reversal;
  complete coverage; singleton infeasibility; malformed IDs/shapes/numbers;
  cumulative cancellation/oversized intermediates; provider failure counters;
  unchanged caller sequences and the exact required edge-query sequence.
* Each suite has one10000-job synthetic count test of deterministic linear work
  and coverage. Python uses four varying resource dimensions and directed
  costs; Rust uses unit demand/cost and checks the hand-known100-route cost10200.
  These are distinct inputs, not a cross-language comparison. No elapsed time
  is asserted or reported. Neither is a competitive input, quality run,
  performance measurement or new seed.

## First-execution gate and evidence boundaries

Before any import/test/compile, root freezes all five files listed above and
explicitly selects which Python/Rust checks belong to the first execution
scope. Root also freezes the selected test entry points, Python interpreter and
standard-library policy, Rust compiler/standard library/target, exact finite
scope, outer limits and output paths. Root retains the first full
stdout/stderr/return code and
source hashes before/after, including failure or incomplete output. No repair,
skip, subset, retry or larger scope is automatic. A source correction requires
a new reviewed identity and a separate root decision.

Passing these tests would establish only the tested pure operator/decoder
contract and complexity counts. It would not implement or validate a native
large-CVRP population, prove useful native historical parents, attribute the
FILO2 gap, reopen earlier road-column negatives, authorize a CPU/quality launch,
or justify promotion. Archive/retention/education/transaction/native-clock
integration must remain a later separate frozen policy.

Source-only cleanup reviewed the owned Python/operator/oracle/protocol and
their mathematical contract. It retained the independent literal-cut reference,
removed an unnecessary large argument expansion in the maximum-atom scan, and
checked the stated query/count bounds and recursive tie ordering by inspection.
No further actionable cleanup was identified. This is not a syntax, import,
test, cross-language or runtime validation. The final Rust source/test review
found no blocking recurrence, indexing, tie, reconstruction or literal-oracle
defect by inspection. Root corrected the `usize::MAX` invalid-fleet assertion
before execution: it runs only when that value exceeds the allowed 2^53−1
fleet range, so a 32-bit target does not assert an invalid refusal. The final
conditional was reviewed read-only. Rust files were not edited by this agent.
Nothing grants execution authority.
