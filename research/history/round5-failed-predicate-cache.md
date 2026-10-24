# Local failed-predicate reuse: source audit, not a measured candidate

The read-only FILO2 audit found a possible distinction from the rejected sparse
edge cache and route-version SWAP* cache. FILO2 retains move cost descriptors
separately from current feasibility: movegen/MoveGenerators.hpp:32,
localsearch/AbstractOperator.hpp:93 and :303, and
localsearch/OneZeroExchange.hpp:19 in the pinned third_party/filo2 checkout.
Its implementation has not been copied. No new optimizer or timing run follows
from this note.

An original trajectory-preserving experiment could remember only previously
false geometric improvement predicates in frozen4409 Search::improve_vertex.
Use immutable (anchor j, neighbor index) as the array address and exact current
boundary identities (before, after, kb, ka) as its key. The three possible bits
are relocation before k, relocation after k, and direct singleton exchange.
Their original expressions are at localized_cvrp.rs:805 and :832. Source-route
singleton state determines its fixed fee; that state is implied by both anchor
boundaries being NONE under the route bijection, or can be an explicit key bit.
Geometry, objective weights, demands and neighbor identities are immutable for
this Search. Matching identities therefore reproduce the same floating-point
expression and comparison, without reassociation. Store only observed false
predicates; a miss executes the original expression. A rollback returning the
same footprint is valid without route-stamp maintenance.

Current feasibility must still be evaluated. For example, removing a remote
demand3 can turn a destination load10 into7 and permit demand2, while all local
boundary IDs remain unchanged. A cached failed complete move would be unsafe.
Retain fits, all D-dimensional exchange-load checks, the original candidate
increment, every RNG draw including pick(32) following a failed direct exchange,
all route-wide best_without scans, all operator ordering and deadline checks.
Exclude tail feasibility: unchanged cut boundaries and totals do not fix prefix
loads. Exclude route-wide best-gap decisions because remote gaps can change.

This cache can still lose. A four-usize footprint plus flags for64 neighbors
per10,000 jobs approaches25.6MB and introduces comparisons and writes. A tiny
last-neighbor cache is also likely to miss when the unchanged scan cycles over
the full neighbor list. The next useful step, before implementing skipping, is
a test-only shadow census: always compute the original predicate, assert every
predicted rejection, compare full fixed-clock history, and report hits/misses
and avoided edge calls. Counts establish opportunities, not CPU savings.
Any subsequent native candidate requires an unchanged-policy differential gate,
constructor-inclusive paired CPU gate, and separate equal-budget quality gate.

This is a source-informed proposal. It is not compiled, benchmarked, selected
or promoted, and it does not establish any advantage over FILO2.
