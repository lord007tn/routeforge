# Finite route archive oracle protocol

Status: pre-cost source protocol. This document authorizes no execution. The
author is holding Python, tests, helpers, solvers, compilers, and profilers until
root explicitly releases the timing hold. Root owns Git staging and commits.

## Scope fixed before execution

Use the final construction in `research/round5-road-next-hypothesis.md`: 28
unit-demand customers, 14 two-customer groups, seven capacity-four vehicles,
the Fano offsets `{0,1,3}`, and the seven parents defined by
`f = [0,4,3,6,5,1,2]`. Do not substitute the earlier 12-job sketch. Use integer
symmetric distances 551 to the depot, 100 within a group, 1100 on diagonal
left/right group edges, 1101 on offsets one and three, and 1102 otherwise.
Use zero service, identical static durations, full-shift windows, and a shift
strictly longer than `29 * 1102`.

This is an independent finite mathematical oracle. It does not import native
solver code, use a comparator solution, implement a native archive, or measure
route quality on a road dataset. Its direct 28-job model is below the CLI road
kernel selection threshold of 300. Do not pad it to claim integration evidence.

## Required executable certificates

1. Validate the matrix shape, integer/nonnegative entries, symmetry, zero
   diagonal and positive distinct-node distances. Check every ordered triangle
   explicitly, including repeated vertices. Report the number checked.
2. Construct all seven parents from the permutation. Independently validate
   exact customer coverage, no repetitions, all route loads, route/fleet
   limits and exact objective. Report each ordered route, cost, load and route
   column identity. Confirm cost 16820 and seven distinct complete route sets.
3. Emulate the original fitness-only sorting/deduplication predicates, including
   its cost and excess tolerances. Confirm only one fitness class survives.
   Rust's unstable sort does not specify which tied parent survives; do not
   claim the Python representative reproduces that unspecified identity.
4. Harvest only routes from those parents and deduplicate exact route columns.
   Compute the number of unique columns instead of assuming 49 unique routes.
   Independently enumerate every disjoint exact cover with at most seven routes
   by branching on an uncovered customer. Do not prune by the expected target
   or assume a particular answer. Validate the returned cover separately and
   report all complete-cover cost frequencies, branch counts, and the optimum
   routes. The optimum must be 16814, strictly below each parent.
5. For each of the 21 route pairs in each of seven parents (147 pairs), run
   Held--Karp independently on its eight customers. Compute the shortest depot
   tour of every one of the 256 subsets, including an empty tour of cost zero.
   Enumerate all 256 ordered subset/complement partitions. Evaluate integer
   distance and exact rational normalized excess at penalty 80. Report every
   pair's original cost, minimum score, minimizing tours, subset/partition
   counts, DP state/relaxation counts, and the minimum sufficient penalty
   implied by all partitions. The minimum score must never be less than the
   original pair score. Each penalized score is nondecreasing in the penalty,
   so this certificate extends to every penalty at least 80.

The pair oracle allows arbitrary reorderings and assignments between the two
routes, empty routes, and capacity overload. It therefore covers a larger set
than the native two-route relocation, exchange, reversal, tail and SWAP* move
descriptors. It does not assert that the full stochastic algorithm is trapped:
ruin/reinsert, other candidate generation and whole-group multi-route moves can
escape. The single-customer assignment-cycle statement remains an algebraic
argument in the research note, outside this executable certificate.

## Negative checks fixed before execution

Use independent exhaustive permutation enumeration on small subset-tour
instances to check Held--Karp, and an independent subset-enumeration cover
check on a small column family to check the cover enumerator. Reject duplicate,
missing, out-of-range and overloaded published covers; a corrupted metric;
invalid penalty values; and model changes violating the stated unit-demand,
capacity/fleet or clock preconditions. Demonstrate that penalty zero permits a
strict two-route improvement somewhere in the same construction, so the
penalty-floor premise is material. Confirm the nearest-neighbor scale gives
base 400 and floor 80; do not hardcode the floor as its own proof.

## Execution and acceptance boundary

After root GO, run only the stdlib unittest suite and the small JSON oracle on
the CPUs root permits, outside all measured runs. Preserve the first failed
test or certificate and report it. Do not alter the construction to force a
pass. Source/math failures require root review before rerunning. A passing
finite oracle permits only a later diagnostic proposal: inspecting our own
road columns or a separately authorized fixed-work trace. It does not qualify
CPU, native quality, archive occurrence in Loggi, a benchmark, promotion, or a
claim of beating PyVRP, HGS or FILO2.
