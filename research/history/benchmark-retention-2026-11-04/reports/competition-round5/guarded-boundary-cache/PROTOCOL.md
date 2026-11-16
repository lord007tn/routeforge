# Guarded boundary arrays and directed interior tables

Status: source construction only. No import, syntax check, formatter, generator,
test, compiler, profiler, helper or solver has run for this candidate. Root's
detour campaign has exclusive execution. No timing or quality gate is allocated
by this document.

The isolated package at `source/engines/routeforge-v3` was copied with ordinary
file operations from exact immutable fc716d4fddc3165349463bab69c1a1374955c4166e93cb91aafc15a766280153
source. `reference/stall_nomination_memetic.rs` is the unmodified original
module. Shared engines, their Cargo files, frozen artifacts, native defaults and
Git are outside this agent's ownership. No accepted5c52 or failed candidate is
composed into this source.

The candidate changes the private route-cache representation only, plus safe
borrow lifetimes and explicit staging of both accepted route caches. It retains
all Config/support checks, original Label::then, score/expression order outside
the cache, operator loops, RNG, and all original 67 Stats fields. These are
source intentions awaiting actual compiler and full semantic verification.

One root Data remains stack-owned per world. Each cache stores an immutable
borrow. The single private lifetime exploits Data's existing covariance: both
the root Data borrow and its Problem borrow can be shortened to the lifetime
of a State. No cache or State escapes the public invocation. There are no Arc
handles, Data copies, unsafe code, pointer lifetime tricks, self references,
new native Config flags or native instrumentation counters.

Eligibility is checked once on the actual constructed Data: all job/start/end
node fields, all four loads and every stored distance/time arc. Nonfinite,
negative, signed-zero or nonintegral atoms reject the representation. Node
warp and internal distance must be literal +0 and endpoints/dimensions must
match the immutable world. With B the maximum atom or 1 and K=N+2, checked
integer arithmetic must establish 8*K*B <= 2^53-1. A cache longer than K also
uses the fallback. JSON integrality and zero warp alone are insufficient.

The exact original eager constructor is the fallback. It keeps both original
square vectors, unused EMPTY cells, forward-left and reverse-right association,
score and lookup. No value is rounded or normalized to pass the guard.

Guarded empty routes store no Label cells and score original finish(EMPTY).
Guarded singletons store only their one original node, used directly for score
and both nonempty query orientations. Cached cardinality defines logical width
independently of storage shape; these are structural identity/singleton cases,
not a benchmark-selected cutoff. See BASE-CASE-REFINEMENT.md for the pre-cost
source review and proposed new tests. The eager fallback remains unchanged.

For cardinality>=2 the guarded representation stores four linear boundary
arrays and two eagerly built noncommutative disjoint sparse tables. PF/PR retain the old row0 folds;
SF/SR and table combinations use only the sufficient guarded associativity
domain established in the two research audits. Empty answers are literal EMPTY;
singleton answers are direct copies from the singleton cells already present
in the forward table (or PF[1] for the first singleton). Prefixes and suffixes
are direct array reads. A true interior uses one `then`, at the highest differing
endpoint bit, between disjoint ordered halves. A reverse interval [a,b) maps
to [m-b,m-a) in the independently built physical reverse table. Directed arcs
are preserved. No overlapping RMQ, prefix subtraction or orientation swap is
used. Short routes receive no benchmark-selected representation threshold.

Actual guarded raw storage differs from dense raw storage. Native guarded
caches leave their two legacy vectors empty and hold only the actual arrays
and tables. Test-only `logical_grid` materializes the complete old logical
range schema, including defined unused EMPTY cells, for comparison and the
existing trace encoder. `raw_storage` exposes the actual representation
separately. Neither observer mutates or warms a native cache. Trace mode0
retains the original no-observation closure boundary. The old dense-array
corruption diagnostic explicitly converts a test-only state to eager caches
after checking logical digest equality; new representation-specific raw
mutation tests must cover guarded storage. This conversion is not native
storage and is not a performance path.

Both newly accepted caches are constructed before publishing moves, routes,
positions or Stats.accepted. Rejections keep the original decision path. A
cache remains bound to its original Data and is replaced whenever jobs change.
World/matrix changes require newly constructed Data and caches.

Proposed verification, not run:

- Compile the actual native example and focused tests with existing pinned
  runtime, strict Clippy, and normal no-fast-math flags; bind all source/build
  inputs and retain first failures. Check all private lifetime callers.
- Independent eager expression oracle for every interval/direction and score;
  powers-of-two/clipped blocks, directed arcs, four loads, waiting/warp,
  proper reverse suffixes, empty/singleton, clone and immutable Data binding.
- Guard boundary and fallback adversaries: constructed fractional derived
  travel, every atom family, signed zero, infinities/NaN, missing arcs, integer
  magnitude boundary, large/fractional association traps, and overlong route.
- Independently retain actual raw storage and materialize all logical ranges;
  raw mutation coverage, no observer mutation and accepted/rejected/aborted
  transaction cases. No relaxed floating equality.
- Full fixed-work physical trajectory, every logical range answer, scores,
  owner/position/stamps, RNG/decisions/penalties and all 67 Stats comparisons
  with immutable fc and qualified accepted5c52 under a transparent nonbinding
  test clock. Raw layout is deliberately not equated.
- Root must separately freeze same-work CPU gates against BOTH controls, whole
  child/search boundaries, route lengths, constructor/clone/query work, memory,
  all slow/failed outcomes and eligibility before observation. Only a complete
  semantic pass plus both-control CPU advancement can permit a native quality
  proposal. No previous accepted-cache result is this candidate's result.

Build and query complexity remain a hypothesis: O(m log m) route storage/build
plus boundary arrays, but true interiors add a complete Label combination and
every query adds dispatch. Guard scanning, extra clones, peak staging and
short-route overhead can lose. The existing O(N^2) Data arc matrix is unchanged.
There is no speed, quality, warm-fleet, 5k/10k or 10k-vehicle scalability claim.

Cleanup will be reported only for the final owned source. Source review is not
a compiler/test pass and root's execution HOLD remains in force.
