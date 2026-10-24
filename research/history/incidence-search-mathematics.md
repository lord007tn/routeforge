# Event-driven cross-route descent: the property to test

This is the mathematical contract for the new test-only incidence prototype,
following the failed [primitive rescan experiment](primitive-cache-findings.md).
It is not a measured speed or route-quality claim.

Let `D` be a fixed ordered registry of primitive block moves. A descriptor
identifies customer anchors, lengths and orientations, not mutable vector
positions. Its signed cost `delta_d(S)` is a function of the actual local
strings and cut/join arcs in state `S`. Its structural legality and capacity
feasibility are separate predicates. A negative cost can remain unchanged
while a distant load change makes the move feasible.

For distinct routes, relocating `i` from `(a,i,b)` to `(p,j)` has

```text
delta = c(a,b)-c(a,i)-c(i,b) + c(p,i)+c(i,j)-c(p,j).
```

For short oriented strings, the read set includes their actual customers,
boundary endpoints and anchors. The prototype must also retain dependencies
for a currently unavailable shape: all available partial-string nodes and
its anchors, including the last customer before an unavailable suffix.
Appending at that boundary can revive a previously too-short move. An
owner change can revive a currently same-route descriptor.

After a transaction, `C` contains customers whose predecessor, successor or
physical owner changed, using both old and new states. Customers in a moved
string count when their owner changes even if their internal neighbors do
not. Reverse read-set incidence locates affected descriptors. An unchanged
read set and unchanged relevant adjacency/ownership preserve the primitive
cost and structure; index shifts alone require fresh positions at selection,
not recomputation of an unchanged cost.

Maintain a heap ordered by `(signed_delta, original_descriptor_ordinal)`.
Generations discard stale heap and incidence entries. Refresh every dirty
descriptor before selecting another move. Negative but infeasible entries
remain recoverable through their current capacity dependencies. Wake the
relevant blocked entries after load changes **before** selecting the next
heap minimum. Nonimproving and structurally unavailable entries also retain
their invalidation paths.

The target invariant is then:

```text
selected(S) = argmin_(delta_d(S), ordinal_d)
              over d in D with current structure, capacity and delta_d(S)<0.
```

Selection rematerializes positions, owners and route versions. A descriptor
whose stamp unexpectedly changes is a diagnostic failure, not permission to
use its old cost. Checked application and original-metric replay still admit
the complete affected routes. Exact equality with a full registry scan must
hold after every accepted or adversarially forced edit.

SWAP* keeps conservative whole-route dependencies: its best insertion gap
can change after a remote edit. The experiment uses the same SWAP* scan and
cache work in every arm, rather than attributing that work to local block
incidence.

The potential saving is avoiding a full primitive scan on every iteration.
It is conditional: incidence construction, dirty-slot collection, blocked
wakeups and heap maintenance all cost time and memory. High incidence degree
or accumulated stale links can erase the saving. No worst-case subquadratic
bound is asserted. Measure setup, updates, selection, checked application and
final replay against the actual grouped implementation, including drained
frontiers and long cascades.

This property covers the fixed symmetric capacity profile only. Directed
reversal, time-dependent traffic, passenger occupancy, job precedence, fuel,
commitments and external policy revisions need their own dependencies and
feasibility state. The [rich constraint map](filo2-audit-2026-10-18/constraint-map-followup.md)
defines those boundaries; this cost heap cannot certify them by itself.
