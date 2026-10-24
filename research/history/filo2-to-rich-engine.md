# FILO2 mapped to a rich, dynamic routing engine

Source inspection: 2026-10-18. Official control source is
[`acco93/filo2` at 17b8f844](https://github.com/acco93/filo2/tree/17b8f844b4779832d673b59d6ba28aedee1cba52).
The [authors' paper](https://arxiv.org/abs/2306.14205) provides the research
context; the pinned source determines the implementation described here. Its
README also describes later implementation updates, so paper pseudocode and
current source should not be treated as identical versions.

The [current source audit and checked passenger mathematics](filo2-audit-2026-10-18/README.md)
refresh the comparison against routes-local/long-cross and the seed67 receipt.
It distinguishes within-operator delta reuse from heap persistence across calls,
maps the post-chain education difference, and checks a proposed integer
passenger-occupancy summary. It adds no routing benchmark or production feature.

Later work is recorded in the [introduced-edge placement and scheduling map](introduced-edge-blocks.md)
and [current constraint path map](../constraint-search-map.md). The experiment
comparisons below describe their stated historical versions; the
live status (`../../CURRENT_STATUS.md`) retains the newer adverse static screens
and mixed dynamic confirmation outcomes.

This map has three detailed companions:

- [Control loop, adaptation and acceptance](filo2-loop-map.md).
- [Neighborhoods, move descriptors and incremental storage](filo2-neighborhood-map.md).
- [Existing rich constraints, exact semantics and missing cargo support](../rich-constraint-search-map.md).

## What the comparison actually measures

FILO2 solves static homogeneous capacitated routing on symmetric geometric
instances. Our published Ghent comparisons certify that extra canonical
constraints are inactive before invoking either solver. A faster static kernel
does not establish traffic, passenger, fuel or live-fleet performance. Conversely,
the fact that our other engine supports rich constraints does not explain a
loss on a capacity-only case.

The latest completed seed-55 experiment before this map is still a loss:

| Stops | Our verified constructor | Our verified final | FILO2 verified final | Our gap |
| ---: | ---: | ---: | ---: | ---: |
| 5,000 | 150501 | 142322 | 134594 | +5.74% |
| 10,000 | 265303 | 258443 | 244161 | +5.85% |

These are both 30s, one CPU, 8GiB outcomes with complete feasible routes and
passing frozen identities. See the immutable
screen (`../../results/competition-round5/tour-search/global-tour-savings-chain-ghent2-55/summary.json`).
FILO2's logged initial costs, 147644/261331, have no retained initial routes and
are not independent replay evidence. Different starts and search trajectories
prevent assigning a causal percentage of the loss to an individual mechanism.

## The architectural difference

```mermaid
flowchart TD
  A[Original CVRP instance] --> B[Sparse savings construction]
  B --> C[Optional route minimization]
  C --> D[Accepted feasible basin]
  D --> E[Localized ruin and greedy recreate]
  E --> F[Recent-change vertex cache]
  F --> G[22 dedicated neighborhood variants]
  G --> H[Capacity-directed ejection chains]
  H --> I[Update separate feasible best]
  I --> J[Adapt search breadth and destruction]
  J --> K[Annealing acceptance]
  K --> D
```

The count of 22 is the installed ordinary RVND list, not a claim of 22 unrelated
mathematical move families. Ejection chains run in an additional tier. The map
explains the distinction between generator arcs, cached descriptors and actual
moves; counting their loop iterations as equivalent to ours would be misleading.

Our previous tour-search policy has singleton moves, capacity repair chains and
a bounded variable-depth edge path. It evaluates whole-fleet root passes, takes
strict improvements in `cost + penalty * excess`, and perturbs only after a
pass accepts nothing. In seed55 it kicked only 4/2 times. FILO2 repeatedly
perturbs localized regions and can accept a worse **feasible** local basin.
Its dedicated neighborhoods, selective work scheduling and cost caches are
additional concrete differences. Source inspection establishes these differences;
profiling or controlled ablations are needed to measure their contributions.

The new selectable `iterated` experiment addresses the rare-perturbation
controller first. It keeps separate accepted/floor/best states, performs bounded
route-walk destruction and capacity-feasible recreation after each complete
root pass, and uses annealing. Its epochs are whole-fleet bounded descents, not
local-optimality certificates. It has neither FILO2's SVC scheduling nor its full
operator portfolio. It remains certified geometric CVRP and makes no rich-search
or superiority claim. The v4 protocol and its eventual receipt must determine
whether this experiment is useful. The completed
v4 receipt (`../../results/competition-round5/tour-search/global-tour-iterated-ghent2-56/summary.json`)
is adverse: 5k at 146000 versus FILO2's 133549, and an invalid 10k timed outcome because
canonical admission/publication exceeds the outside deadline. FILO2's10k
result is 243682. The native 10k plan at 260192 passes a later diagnostic replay
but is not a valid timed/published result. All four outcomes are retained and
the profile stops before expansion. Both native traces record zero uphill
basin accepts. This is evidence against promoting this particular controller,
not evidence that its missing cache or block-move mechanisms are individually
responsible for the gap.

## Mathematics that must survive the extension

For vehicle v, let R_v be an ordered sequence of activities, not merely customer
coordinates. A job j can contain several pickups/deliveries, alternative places
and multiple service windows. All its activities must remain on its assigned
vehicle, subject to its precedence graph. A cross-route move must therefore
move a complete job or an explicitly proven equivalent transaction.

Static CVRP minimizes sum_v sum_(i,j in R_v) c_ij, with each customer served once
and sum_(j in R_v) q_j <= Q_v. A rich objective instead uses the configured
distance, duration, fuel and vehicle terms. Hard obligations and unassigned
jobs remain explicit; dropping work is not a route-quality improvement.

For each resource d and activity boundary k:

```
L[v,d,0] = sum(initial_load[j,d] for j assigned to v)
L[v,d,k+1] = L[v,d,k] + load_change[activity_k,d]
0 <= L[v,d,k] <= capacity[v,d]
```

The same nonnegativity is required per job: another job's load cannot justify
a delivery before that job's own pickup. All required activities occur once,
and the current schema requires conservation to an empty final load.

Vehicle eligibility and onboard mixing are distinct constraints:

```
assigned(v,j) => group(j) in allowed_passenger_groups[v]
G[v,g,k] = seats of group g onboard after boundary k
no_mixed_passengers[v] => count(g with G[v,g,k] > EPS) <= 1 for every k
```

A female-only vehicle rejects male and unspecified passengers. A vehicle
allowing all groups with no mixing may serve male pickup/drop followed by female
pickup/drop. It may not pick up the second group before unloading the first.
A union of all groups ever served would incorrectly reject the valid sequence.
The implementation's unspecified group is a third explicit group, not permission
to infer a passenger's gender.

For cargo, define a separate class-conflict graph H, not gender labels. If rule
{a,b} has **onboard** scope, active classes a and b may never overlap. If it has
**route** scope, they may not appear anywhere in the same assigned route, even
sequentially. These are different business rules. The existing schema does not
yet encode an arbitrary cargo graph. This is a missing feature, not an existing
capability under a different field name.

At chosen service place i, time feasibility requires:

```
arrival[k+1] = departure[k] + travel_time(i, next_i, departure[k], conditions)
service_start[k] in union(time_windows[k])
service_start[k] >= arrival[k]
departure[k] = service_start[k] + service_duration[k]
```

The travel model may also require waiting for a reopening. Fuel transitions
include travel consumption, load effects, idling and permitted refuelling,
with tank/reserve bounds at the relevant boundaries. A shorter geometric route
is not necessarily cheaper or feasible under these transitions. A static
two-edge reversal delta is also insufficient on directed roads because it
reverses internal arcs.

Live replanning begins with the observed vehicle position/time/fuel and onboard
jobs, preserves the accepted activity/place prefix, and optimizes the remaining
feasible future. A fresh-depot dispatch benchmark does not verify moving-vehicle
replanning with onboard loads and commitments.

## Incremental evaluation without weakening the rules

For a fixed resource and activity segment S, store total signed change D(S),
minimum prefix m(S) and maximum prefix M(S), including the empty prefix. Then:

```
D(A+B) = D(A) + D(B)
m(A+B) = min(m(A), D(A) + m(B))
M(A+B) = max(M(A), D(A) + M(B))
feasible at incoming load x iff x+m >= 0 and x+M <= capacity
```

This is an exact composable capacity check, not a complete pickup-delivery or
compatibility proof. Eligibility can use intersections of allowed-vehicle sets;
precedence and job completeness need their own information. For onboard class
conflicts, independent per-class maxima are not enough: they lose whether
occupancies occur simultaneously. Exact overlap checks need interval/event
information or a frontier of joint prefix values. Such frontiers can grow with
segment length; claiming constant-size exact summaries for arbitrary conflicts
would be false.

Time-window unions and departure-dependent travel similarly need transfer
functions or bounded labels and may grow in complexity. Any approximation must
remain a candidate filter; accepted transactions still require current full
rich scheduling and independent replay. The existing Rust verifier deliberately
does not call the search scheduler's load checker.

The scalable design is thus a shared transaction search over touched routes,
with specialized sound summaries for each admitted profile, and a rich
scheduler/verifier as the final guard. Cache keys must distinguish route topology,
vehicle policy, cost/condition version, observed state and commitments. A traffic
or policy update can invalidate costs/feasibility beyond the immediate edited
edges. Reusing a stale feasible flag because the route order is unchanged is
incorrect.

## What would establish an improvement

1. Static algorithm experiments use complete original-model replay and equal
   end-to-end budgets, preserving every failed and adverse outcome.
2. Common-start search diagnostics use identical independently validated routes
   and remaining budgets. A patched diagnostic FILO2 binary must be labeled
   separately from the unchanged official control.
3. Rich tests distinguish fixed eligibility, simultaneous mixing, cargo scope,
   precedence, directed travel, windows, fuel and committed live suffixes.
   FILO2 cannot serve as a full rich-feasibility comparator without an explicit
   extension; a projected CVRP score is not that evidence.
4. Dynamic experiments replay identical events and observations, charge update,
   scheduling and publication work, and report lateness/unassigned work,
   violations and route churn as well as cost.

No result in this map establishes a win against FILO2, HGS or PyVRP, nor 10,000
moving vehicles with arbitrary rich constraints. Those remain measured research
targets.
