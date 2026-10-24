# Capacity-directed ejection: next untested hypothesis

This began as a source-backed proposal. The bounded sparse implementation now
exists in `../../engines/tour-search/src/chain.rs`, with exhaustive tiny
replay tests and measured seed55 outcomes. The complete bundle loses both fresh
FILO2 comparisons; see the retained report (`../../engines/tour-search/verification/RESULTS.md`).
The design below is not evidence of superiority.
The independent global tour kernel now performs substantial full-budget work,
but its first valid static comparisons still lose to FILO2. The old short
native-seed polishing design is not being revived.

FILO2 explicitly installs its ejection-chain neighborhood after ordinary moves
in `../../third_party/filo2/main.cpp`. Its
`../../third_party/filo2/localsearch/EjectionChain.hpp` starts an
improving relocation that overloads the destination (lines93–112), then searches
that overloaded route for demand sufficient to repair its deficit (120–139).
Further relocations can individually increase distance while their cumulative
chain remains improving (201–229). `EjectionChain<25>` in LocalSearch.hpp limits
generated tree nodes; it is not a25-relocation depth guarantee.

Our direct atomic probe accepts an overloaded working move only when its
distance reduction pays the current capacity penalty. Its generic bounded
path search ranks branches by penalized closure and has no demand-deficit
target. Some improving chains may still be found; there is no equivalent
capacity-directed enumeration or evidence that raising depth would supply it.

For relocating customer `u` from edge pair `(a,u),(u,b)` into gap `(c,d)`, use

`delta = d(a,b)-d(a,u)-d(u,b)+d(c,u)+d(u,d)-d(c,d)`.

An independent prototype could retain a sparse adjacency overlay, exact
changed-route loads, moved-customer owners and cumulative original distance
delta. Start only from a complete feasible tour. If inserting `u` overloads
route `r` by `h`, branch on customers in `r` whose demand is at least `h`, then
their sparse nearby insertion gaps in another route. Permit a locally positive
delta when cumulative delta remains negative. Commit only after every load is
repaired, the full cycle is materialized, every customer is covered once and
original replay proves lower feasible cost. Open chains never replace the best.

Before timing, require an actual geometric witness and a tiny exhaustive move
oracle. A hypothetical save8/overload6 followed by cost2/eject6 illustrates the
penalty barrier, but is not such a witness. Test changed-adjacency overlap,
repeated routes/customers, empty slots, arithmetic and deadline rollback.

One bounded experiment would allow24 generated states and depth4 per selected
root, record initiated/repaired/accepted chains and original gains, and retain
the unchanged constructor and30s whole-process resource contract. These limits
are an initial falsifiable policy, not tuned results. Rich and dynamic models
require their own exact state and feasibility rules; the static prototype must
continue refusing them.

The implementation now passes a geometric58→40(overload3)→42 witness and a
depth-four98→82 repair whose feasible closure must survive cheaper overloaded
branches. It uses24 generated states and sparse overlays; original cost, load,
owners and cycle coverage are replayed before admission. In the seed55 screen
it accepts360/398 chains at5k/10k but the complete engine still loses both pairs.
That result rejects a superiority claim for this bundle; a controlled search
comparison from identical starts is the next diagnostic.
