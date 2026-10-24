# Competitive static engine research

This round preserves the released v3 binaries and their evidence. The new static
backend is an original Rust implementation informed by published neighborhood
and route-label ideas; repository source was inspected, not translated into Rust.

## Pinned upstream material

Shallow clones taken from official upstream repositories on 16 October 2026:

| Repository | Commit | Licence file SHA256 |
|---|---|---|
| [PyVRP](https://github.com/PyVRP/PyVRP) | `abe53138ca43bce75ed95c99e37c7452f14e53d2` | `282aa058a5364f8f99a8f9e1c06217c08008299587c263a7f07c36425f72720f` |
| [HGS-CVRP](https://github.com/vidalt/HGS-CVRP) | `1a927955cd2861a29d978f0d359d6e647db9319c` | `440756efc10a92165199949f6c7c984998b0888fbb124c66abd5664f3975ef32` |

Both are MIT; their original notices remain intact under `third_party/`. No
AGENTS.md was present inside either clone. These are independent repositories,
not code linked into the Rust executable. Current upstream PyVRP uses iterated
local search: the inspected `IteratedLocalSearch.py` explicitly implements late
acceptance, penalties and restarts. Historical PyVRP HGS descriptions must not be
presented as descriptions of the current upstream algorithm.

Primary sources:

- [Vidal, HGS and SWAP*, 2022](https://arxiv.org/abs/2012.10384): exchanging two
  customers with independent reinsertion expands beyond an in-place swap.
- [PyVRP source](https://github.com/PyVRP/PyVRP/tree/abe53138ca43bce75ed95c99e37c7452f14e53d2/pyvrp): inspect
  `cpp/DurationSegment.h`, `cpp/search/LocalSearch.cpp`, and
  `IteratedLocalSearch.py` for concatenated labels, cached search and ILS.
- [HGS source](https://github.com/vidalt/HGS-CVRP/tree/1a927955cd2861a29d978f0d359d6e647db9319c/Program):
  `LocalSearch.cpp` has cached best insertion positions for SWAP*; `Split.cpp`
  separates customer order from route boundaries using shortest-path DP.

## Diagnosed deficiencies

The released granular module clones candidate vectors and rescans full routes
for nearly every move. It can evaluate a small fraction of the proposals a
compact concatenation kernel can examine. It has only single-customer relocate,
in-place swap, reversal and tail exchange; no independent reinsertion exchange,
block exchanges, or dedicated perturb-and-descend search.

The actual loss cases are profile-dependent: Loggi400/1000 and Homberger1000 are
eligible static targets. The 10,000-vehicle cold-start regression has fuel,
traffic/weather and passenger constraints and **does not qualify** for this
static backend. Root owns a separate rich-scheduler descent for that case.

Feasible-only search can remain trapped by full vehicle capacities and tight
windows. Adaptive infeasible penalties and giant-tour Split are worthwhile next
experiments, but the first implementation establishes a tested, fast feasible
kernel before adding those distinct algorithms. A new label kernel alone is
not evidence of superiority over mature engines.

## Original route algebra

For a fixed contiguous sequence, represent departure after the sequence as
`f(t) = max(t + D, E)` for an arrival `t` at the first location. Its feasible
arrival domain is `t <= L`, assuming internal feasibility. A service with start
window `[a,b]` and duration `s` has `(D,E,L)=(s,a+s,b)`.

For A followed by arc duration q and sequence B:

```
D = D_A + q + D_B
E = max(E_A + q + D_B, E_B)
L = min(L_A, L_B - q - D_A)
internal feasibility requires E_A + q <= L_B
```

The formula follows directly by composing two max-affine maps and intersecting
their domains. This composition is associative, including asymmetric travel.
Distance, nonnegative delivery loads and stop counts are additive. Start/end
depot windows encode the actual vehicle shift. A flexible departure uses the
latest feasible start L, giving minimum duration `max(D,E-L)`; fixed departure
uses the observed shift start. A multidimensional delivery-only route's maximum
load is its initial sum, so capacity needs no intermediate load scan.

The Rust kernel stores forward and reversed segment trees. A candidate is a
fixed stack array of at most five immutable route slices. Each slice costs
O(log route length) to retrieve; combining the bounded slices is O(1). Reversals
use reversed directed arcs, never symmetric-distance shortcuts. Accepted moves
alone materialize customer vectors and are transactionally replayed through the
existing rich scheduler. Final actual replay cost must improve the rescheduled
incumbent before anything is published.

## Guard and neighborhoods

`src/static_search.rs::improve(&Problem, &mut [Route], Instant) -> SearchStats`
receives full-fleet-indexed incumbent routes, conserves exactly the selected job
set, and therefore preserves required-job coverage and all unassigned penalties.
It accepts static atomic single-place, single-window deliveries/visits, at most
four capacity dimensions, no fuel/conditions/locks/history/onboard goods, no
seat mixing, and unrestricted site/skill eligibility. Heterogeneous endpoints,
capacities, shifts, distance/duration/stop limits and fixed departures are
evaluated per actual vehicle. Distinct-place counting requires unique customer
locations or provably nonbinding place limits. Unsupported features are refused,
not simplified.

Implemented neighborhoods: one-to-three customer relocate, 1/1, 2/1 and 2/2
exchanges, directed intra-route reversal, both tail-cut orientations, and bounded
SWAP* using the three best distance insertion gaps plus the new removal bridge.
All proposed gaps are checked for exact supported-profile time feasibility;
the three-gap restriction can miss other feasible windowed insertions. Feasible
random swap/reversal perturbations explore around retained best incumbents, with
increasing strength and periodic restarts. This is a heuristic neighborhood,
not exhaustive SWAP* over all time-window-feasible positions.

The follow-up adds transactional ruin/recreation of 6–18 nearby jobs. It searches
neighboring route profiles and up to four unused vehicles, with distinct-vehicle
regret insertion. Temporarily removed work cannot be published: every job must
be reinserted, every changed route must replay, or the complete state is restored.
A failed perturbation triggers a different reconstruction attempt rather than
ending a tight-window search early. This still explores feasible reconstructed
solutions; it does not yet implement penalized time-warp or overload descent.

Seven targeted tests pass. The algebra oracle independently enumerates integer
departure times for 1,536 directed/window/capacity/fixed-start/duration variants.
Separate tests check all forward/reverse tree ranges, route improvement and job
conservation, rich/multiple-window refusal, required-work coverage, and rollback
when nonmetric missing arcs make every intermediate singleton infeasible. The
new module and example pass Clippy with warnings denied.

`examples/static_probe.rs` is a standalone development harness. Its measurements
start from a retained v3 solution and spend **additional** search time; they
cannot be compared directly with an equal-budget cold competitor run. Raw
receipts are under `results/competitive-static/`, with immutable example binary,
source/input/seed/output hashes and independent Python replay.

## Developer measurements

All rows below retain complete coverage and independently replay successfully.
One CPU (logical core 0), seed 42, retained c9 incumbent; the budget is additional
search time after that incumbent was produced. No row is a matched cold-start
competitor comparison. Distances retain the shared canonical benchmark metric.

| Backend | Additional budget | Loggi400 | Loggi1000 | Homberger C1000 |
|---|---:|---:|---:|---:|
| Starting c9 incumbent | — | 3,520,510 | 3,106,950 | 47,546,202 / 112 vehicles |
| Initial segment/perturb kernel | 5s | 3,465,550 | 3,075,890 | 44,631,434 / 106 vehicles |
| Segment + ruin/regret reconstruction | 5s | 3,467,390 | 3,070,020 | 43,925,624 / 104 vehicles |
| Same ruin kernel, longer refinement | 30s | 3,442,250 | 3,021,380 | 42,483,478 / 100 vehicles |

The initial Homberger attempt stopped after 0.577s when feasible perturbation
failed, wasting most of its budget. Ruin/recreation fixes that failure mode and
uses 5.015s for the later row. Loggi400 is slightly worse in the later single run;
both artifacts remain recorded. No replay rejection occurred in these six runs.
The five-second kernel evaluates approximately 14–22 million bounded segment
candidates; these counters exclude some internal SWAP* gap ranking operations
and should not be interpreted as a normalized cross-solver work unit.

The additional-30-second Homberger result is close to the historical PyVRP
42,482,673 sample, but the Rust refinement starts from a previously computed
30-second incumbent. That is approximately 60 seconds of cumulative search and
cannot establish a matched 30-second win. Loggi still shows clear quality gaps.
All nine probe outputs pass the independent Python replay, with zero reported
accepted-move scheduler discrepancies. These developer results justify testing
the backend inside a single shared end-to-end budget; they do not replace that
measurement.

Initial example executable SHA256:
`f2027c8368f2f561e5e4297483c02c273df45fcbc8dc50b927948ad687ca3a5d`.
Ruin follow-up example executable:
`c296ed29426b4978ea37a9aa371905f4115f3733fd30ed1dd24d83fac2f9e4e1`.
Its static backend source SHA256 is
`d6ccb87bc7e7a11ba0f8334e595262d30132f553903ffaced21c29ec2a1bd1b3`.
The example binaries also link shared core code at build time; they are not the
released or subsequently integrated main CLI binaries.

## Controlled follow-up and promotion

The later isolated LAHC, wider-neighborhood, larger-ruin, capacity-penalty and
three-route experiments are documented with a rejection ledger in
`results/competition-round2/static-variants/README.md`. Only the general
500–2,000-job neighbor-count policy was approved for production: 48 instead of
32, retaining 32 at other sizes and leaving all other defaults intact.

Paired same-CPU cold 30-second samples improve Loggi1000 from 3,028,250 to
2,978,920 and Homberger C1000 from 42,483,508 to 42,482,673, with complete coverage.
A fresh Loggi500 five-second holdout also improves slightly; smaller fresh
Solomon holdouts regress or tie under 48, supporting preservation of 32 there.
These are recorded samples, not a theorem that this policy wins every instance.
The promoted source SHA256 is
`7b6442560e093f1873ae26335eae42d7b09a0ddf99c76e26c901e9013335d4f9`;
the final main-executable benchmark has its own build and execution identity.

Capacity penalties and three-route transfer remain standalone experiments.
The latter crosses a genuine multi-route local-search barrier and improves an
already-computed 30-second incumbent with additional warm search, but cold
results are mixed. It is not promoted or described as a matched-budget win.
