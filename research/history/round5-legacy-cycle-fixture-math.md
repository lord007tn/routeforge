# Source-derived legacy cycle fixture:80→74, distinct from free insertion80→72

This is a hand calculation from frozen source, with no execution, helper,
parser, compiler or test invocation. It diagnoses one mistaken expected value,
not a production algorithm failure or a whole-search optimum. Root retains the
first native scope and its original failure; a corrected source bundle requires
separate review, freeze and execution. No old file or failed artifact is edited.

## Exact source and fixture

- `results/competition-round5/large-colored-native-v1/native_tests.rs.in:28–42`
  builds the actual KdTree neighbors for this nine-job fixture; `:72–75` defines
  `cn_line()`. The failing legacy expectation is `:245–253`, specifically `:249`.
- `baselines/baseline-release-4409/source/src/spatial.rs:33–37,99–125` returns
  nearest neighbors ordered by distance then job index.
- `baselines/baseline-release-4409/source/src/localized_cvrp.rs:654–672` defines
  boundaries and the top-three deletion-saving outgoing list; `:674–733` scores
  rooted three-route old-position exchanges. Its strict best update is `:727`.
  Installation at `:750–752` replaces each outgoing at its original position;
  it does not find an insertion gap. Refresh and route cost are `:182–212`.
- The same mistaken legacy72 assertion appears in
  `results/competition-round5/large-colored-policy-v1/tests.rs.in:98–105`, at
  `:103`. That stopped policy source is not changed by this diagnosis.

Depot coordinate is0; the job IDs and coordinates are:

| Route | Job IDs | Coordinates | Initial route cost |
| --- | --- | --- | ---: |
| R, ID0 | [0,1,2] | [2,8,4] | 2+6+4+4=16 |
| S, ID1 | [3,4,5] | [1,22,24] | 1+21+2+24=48 |
| T, ID2 | [6,7,8] | [6,7,8] | 6+1+1+8=16 |

All demands are1, capacity is3, fixed fee is0, distance weight is1, and every
route stays nonempty. Replacing one job by another preserves feasibility in
every considered exchange. The sum is80. All distances and sums below are
small exact integers under the actual rounded line geometry.

## Neighbor and outgoing order

For seed job1 at8 the nearest list is `[8,7,6,2,0,3,4,5]`: distances are
`[0,1,2,4,6,7,14,16]`. Thus the candidate-route order is T then S. Every outgoing
job's neighbor list contains the remaining third route, so there are two route
orientations and3×3 outgoing pairs each: eighteen scored candidates.

T's deletion savings for jobs `[6,7,8]` are `[0,0,2]`, so8 is definitely first.
S's savings for `[3,4,5]` are `[0,0,4]`, so5 is definitely first. The equal-zero
order is not specified by `sort_unstable_by`; no conclusion below relies on
that order. The seed itself is fixed, not chosen from R's outgoing ranking.

## All eighteen old-position deltas

The source maps seed j to route s, outgoing k from s to third route t, and h
from t back to R. Rows and columns name jobs, not their positions. Entries are
complete new cost minus80. These tables enumerate the actual old-position
move family, independently of the free-insertion graph.

First orientation, j1→T, k→S, h→R:

| k from T \ h from S | h3 at1 | h4 at22 | h5 at24 |
| --- | ---: | ---: | ---: |
| k8 at8, uniquely first | −6 | +28 | +28 |
| k6 at6 | −4 | +30 | +30 |
| k7 at7 | −6 | +28 | +28 |

Second orientation, j1→S, k→T, h→R:

| k from S \ h from T | h6 at6 | h7 at7 | h8 at8 |
| --- | ---: | ---: | ---: |
| k5 at24, uniquely first | +26 | +26 | +28 |
| k3 at1 | −4 | +8 | −2 |
| k4 at22 | +26 | +26 | +28 |

The first minimum is therefore `(j,k,h)=(1,8,3)`, delta−6. Later `(1,7,3)` ties
−6 and cannot replace it because the original comparison requires strictly
smaller delta. Every candidate of the opposite orientation is at least−4.

For the winner, seed boundary is jobs0,2 and its old incident cost is10.
Job8's boundary is job7,depot with incident cost9; replacing it with job1 at
the same coordinate8 changes T by0. Job3's boundary is depot,job4 with incident
cost22; replacing it with job8 costs8+14=22, changing S by0. Replacing seed1
with job3 changes its incident cost from10 to1+3=4, so R changes by−6.

The exact installed routes, in physical route order, are:

| Route | New job IDs | Coordinates | New route cost |
| --- | --- | --- | ---: |
| R | [0,3,2] | [2,1,4] | 2+1+3+4=10 |
| S | [8,4,5] | [8,22,24] | 8+14+2+24=48 |
| T | [6,7,1] | [6,7,8] | 6+1+1+8=16 |

Thus the original call returns true and costs74. Its candidate count increases
by18, moves/cycles each by1, and it draws no RNG. It remembers routes in order
`[0,2,1]`; activation order is `[1,8,3,0,2,7,4]` after ignoring depot sentinels.
These are source-derived effects of this one valid manual Search fixture.

## Why72 is a different correct expectation

The separate free-insertion two-route test in `native_tests.rs.in:174–185`
exchanges jobs1 and3 and inserts incoming job3 before R's first job. It obtains
R job IDs `[3,0,2]`, coordinates `[1,2,4]`, cost8, S `[1,4,5]`, cost48, and the
unchanged T cost16: total72. That test's72 assertion is correct and should stay.
Legacy `cycle(1)` instead inserts at the old seed slot, yielding R cost10.

Correcting the two legacy-test expectations to the independently derived74
does not weaken the positive-legacy assertion, exact wrapper/full-state
comparison, canonical check, or the separate72 free-insertion test. It makes no
claim that other native moves cannot improve this state, that a complete loop
is trapped, or that any new component has a quality/performance advantage.
