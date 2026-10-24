# Exact integer occupancy domains for an incompatibility graph

Research derivation and reference source, 2026-10-18. This is an extension of
the model examined in [the constraint map](constraint-map-followup.md), not
a production feature or a routing benchmark. The accompanying
[reference module](passenger_conflict_domain.py) and
[finite tests](test_passenger_conflict_domain.py) pass in the retained
root execution (`compatibility-algebra-qa-attempt01.log`): nine test groups,
3.292s. An independent source/math peer also passes. No novelty claim is made.

For the narrow model below, arbitrary pairwise group incompatibilities do
**not** require enumerating a frontier of incoming loads. Lower bounds,
forced coordinates and a graph of two-literal floor clauses suffice exactly.
The older constraint map correctly states that the three-axis result alone
does not establish a general-graph summary; this derivation supplies a
separate result under explicit integer, aggregate-occupancy assumptions.

## Admitted model

Fix `G>=1` groups and one simple undirected incompatibility graph `E`.
An edge `(a,b)` prohibits positive quantities of both groups at any checked
boundary. Nonadjacent groups may coexist. Incoming group quantities
`x in Z^G` must be nonnegative. A fixed ordered segment has signed integer
event vectors `d_1,...,d_T`, prefixes `p(0)=0`,
`p(k)=sum_{t<=k} d_t`, and total change `D=p(T)`.

The exact occupancy predicate is

```text
Phi_S(x) = for every k=0..T:
             x_g+p_g(k) >= 0                         for every group g
             not (x_a+p_a(k)>0 and x_b+p_b(k)>0)     for every (a,b) in E
```

Departure is checked even for an empty segment. Each event is an atomic
boundary transition: a vector containing a drop and pickup checks the state
after both changes. If an operation exposes intermediate physical states,
those states must appear as additional boundaries.

This model can describe integer male/female/unspecified seat totals using
a complete conflict graph, or arbitrary cargo-group conflicts using a
different graph. It does not establish that either current solver accepts
a generic cargo graph; [current support](constraint-map-followup.md) remains
unchanged. It permits sequential sharing after unloading and is different
from a route-wide prohibition on using two classes anywhere on a route.

## Reduction to floor equalities

For each coordinate define

```text
m_g = min_{k=0..T} p_g(k) <= 0
l_g = -m_g >= 0
z_g = x_g-l_g
r_g(k) = p_g(k)-m_g >= 0
```

All nonnegative-load constraints are equivalent to `x>=l`, or `z>=0`.
At any boundary, `x_g+p_g(k)=z_g+r_g(k)`. Both summands are nonnegative,
so that load is zero exactly when **both** are zero:

```text
x_g+p_g(k)=0  iff  x_g=l_g and p_g(k)=m_g.
```

For one conflict edge `(a,b)` and one boundary, the complete case split is:

| Residual prefix quantities | Required condition on incoming load |
| --- | --- |
| `r_a>0` and `r_b>0` | Empty domain: both are positive for every `x>=l`. |
| `r_a>0` and `r_b=0` | Force `x_b=l_b`. |
| `r_a=0` and `r_b>0` | Force `x_a=l_a`. |
| `r_a=0` and `r_b=0` | Require `x_a=l_a OR x_b=l_b`. |

Intersect these conditions over all boundaries. A canonical summary stores
`D`, `l`, an empty flag, a set `F` of forced-floor coordinates and residual
edges `H subset E`. Delete a clause incident to `F`, since its forced
literal satisfies it. The resulting predicate is

```text
x>=l
and x_g=l_g                         for g in F
and (x_a=l_a OR x_b=l_b)            for (a,b) in H.
```

If no boundary has the impossible first case, `x=l` satisfies every clause;
there is no additional Boolean satisfiability search. Quantities above their
floors can occupy only a nonconflicting support outside `F`. The summary
uses `O(G+|E|)` space. This is a representation bound, not a measured speed
result; the simple reference builder retains prefixes and scans their edges.

Initial loads matter. For `E={(male,female)}`, events `male drop2`, then
`female pickup3` require exactly two incoming male seats and zero female
seats. A fixed vehicle whitelist cannot express this temporal condition by
itself. Conversely, a mixed departure is invalid even if the first drop
would immediately unload one of the groups.

## Exact ordered composition

For consecutive segments A and B under the same graph,

```text
D_AB = D_A+D_B
Phi_AB(x) = Phi_A(x) AND Phi_B(x+D_A)
l_AB,g = max(l_A,g, l_B,g-D_A,g).
```

A's floor literal has target `t=l_A,g`; B's shifted literal has target
`t=l_B,g-D_A,g`. Both targets are at most the new lower bound. Therefore a
literal `x_g=t` becomes:

- the new floor literal if `t=l_AB,g`;
- impossible if `t<l_AB,g`.

An impossible forced literal empties the domain. In a two-literal OR,
one impossible literal forces the other; two impossible literals empty the
domain. Merge the remaining forced coordinates and clauses, then remove
clauses already satisfied by a forced coordinate. This construction uses
only the two summaries, without replaying A or B or enumerating assignments.

As a concrete failure case, A picks up and drops one female passenger,
while B then drops one male passenger. A requires incoming male load zero;
B requires incoming male load at least one. Both segments have nonempty
individual domains, but their concatenation has none. Raising the lower
bound must invalidate A's older forced-floor equality.

The construction is exact predicate composition, hence semantically
associative. The reference also canonicalizes forced coordinates and
residual edges and retains the prefix-derived lower bound and total change
even for an empty domain; the finite tests compare both predicates and
these complete canonical summaries at every split and parenthesization.
An empty segment has zero change and graph clauses at departure, so it is
an identity on compatible incoming states, not on all nonnegative vectors.

## Separate constraints and verification limits

For one capacity measured by the sum of these group quantities, retain
`M_S=max_k sum_g p_g(k)` separately. Capacity admission is
`sum_g x_g+M_S<=Q`, with
`M_AB=max(M_A,sum_g D_A,g+M_B)`. Other resource vectors can retain their
own prefix extrema. The reference module intentionally tests occupancy
alone and imposes no capacity, vehicle eligibility or final-empty rule.

Aggregate group quantities do not identify individual jobs. A segment can
drop another job's seat and restore it later while passing this predicate.
Per-job nonnegativity, pickup/drop matching, precedence, whole-job owner
preservation, initially onboard obligations and any required final load
remain separate admission checks. The derivation also excludes production
f64/EPS semantics, route-wide class bans, compartments, cleaning or
temperature transitions, time windows, ride-time limits, fuel, traffic and
weather. A fixed graph is required for this composition API; a changing
policy needs its own explicitly defined boundary semantics.

The authored tests cover every simple graph through four groups under
declared finite unit-event/load bounds, every split and three-part
parenthesization, and all two-event `{-1,0,1}^3` vectors under every
three-group graph. They include nonzero incoming loads, sequential and
overlapping groups, empty segments, incompatible concatenations, fixed
floor translations, arbitrary nonclique graphs and strict integer guards.
All nine finite test groups pass. This does not establish solver integration,
a production numeric guard, runtime improvement or a FILO2 win. The source
cleanup review found no actionable issue; no production code changes here.
