# Colored policy: frozen Ghent source eligibility and terminal route bounds

2026-10-17. Read-only source/data inspection while root's screen preflight is
live. No certificate, helper, optimizer, compiler, test, timer or Git command
was executed. PowerShell JSON parsing was restricted to the two specifically
authorized source inputs and four specifically authorized retained solutions.
No input, policy, profile, threshold, budget or stopped source was changed.

## Source conclusion

Both original Ghent inputs satisfy the inspected static eligibility conditions
of the actual `large-colored-policy-package01/src/large_colored_certificate.rs`.
There is no source-provable `Ineligible` refusal for either input. Conditional on
the normal validated native Search initializer being reached before expiry,
`colored_certify` should accept both profiles. This is an inference from source
and data, not an observed certificate return or phase occurrence.

The source identities remain:

- 5k: datasets/round2/canonical-schema1/holdout-ghent2-prefix-5000.json,
  SHA8e95a6741042dc79e47214ab017e4933d2c53bb5f449ffd12f074c724974f9b5.
- 10k: datasets/round2/canonical-schema1/holdout-ghent2-prefix-10000.json,
  SHAac040b432063859748080080c3acefb76f14cb85e7db5faaee88cff5d0178683.

`benchmarks/run.py:76–78` and `benchmarks/round3.py:24–25` apply the numerical
integer-static conversion only for that named derived profile. For original,
they deep-copy the source and update only seed/time_limit_ms/parallelism/
max_iterations. Original rounding, coordinates, demands, windows and shifts
are retained. There is no additional round-distances conversion in this path.

## Predicate and bound checks

The actual certificate begins at large_colored_certificate.rs:35; job limit
10000 is inclusive (:6,40), resources must number1..4 (:41), and native integer
geometry is required (:43). The initializer constructs job points plus depot
at localized_cvrp.rs:1013 and defines that integer fast path at:1024.

Both inputs have one resource named load,110 homogeneous depot0 vehicles,
capacity[170], and exactly one delivery/place/window per job. Every demand is
an integer1..3 with exact negative load_change. Vehicles contain only id/start/
end/capacity/shift; jobs contain only id/initial_load/activities. The absent rich
fields receive the original serde defaults: no locks/onboard/conditions/fuel/
eligibility restrictions, fixed_start=false and depot_loading_allowed=true.
The objective is omitted and defaults to distance weight1, duration/fuel/fixed
weights0 (model.rs:301). All customer locations are unique1..n. These satisfy
the inherited static_search::supports (:944), savings::supports (:9) and
localized_cvrp::supports (:46) profile predicates.

All services are0; every window and vehicle shift is[0,60000000] seconds.
The native time proof uses (n+1)*(hypot(dx,dy)+rounding)/speed+sum(service),
not the tighter external adapter's nearest-integer bound. Its actual inputs are:

| Quantity | 5k | 10k |
| --- | ---: | ---: |
| Coordinate x range | 2..1898 | 2..1905 |
| Coordinate y range | 4..1997 | 1..1997 |
| Squared bounding diagonal | 7566865 | 7605425 |
| Speed metres/second | 12 | 12 |
| distance_rounding_m | 1 | 1 |
| Native all-customers time upper bound, seconds | 1146809.9502422 | 2299224.48450785 |
| Window/shift horizon, seconds | 60000000 | 60000000 |
| Total demand | 8520 | 17002 |
| Certificate8*(total+cap+1) | 69528 | 137384 |
| Certificate raw L1 arc bound | 3889 | 3899 |
| Certificate8*(n+m+1) | 40888 | 80888 |
| Objective/raw intermediate bound | 159013432 | 315382312 |

Thus the native temporal predicate at localized_cvrp.rs:74–86 has ample slack.
All coordinates are integral and below1e6; both squared diagonals are below
2^40=1099511627776. Load/objective bounds at certificate:82–106 are well below
2^53−1=9007199254740991. The homogeneous fixed_start/capacity and exact delivery
checks at:49–79 also pass on the inspected fields. No finite-TW, rounding,
resource-count, load-bound or objective-bound refusal is implied by these data.

Expiry remains a real runtime refusal. The solver may also skip localized
search for an incomplete incumbent or exhausted deadline. If reached, the
caller enables cycles (solver.rs:2086–2105); each controller certifies once
(large_colored_policy.rs:56), runs the original cycle first (:103), and only
then may attempt the new bounded selection. These reads cannot establish that
the new phase was reached, selected enough eligible routes or installed a move.

## Retained terminal route lengths only

These are release4409 and the old v4 candidate from completed convergent-quality01
block1 rows1/2, seed42. They are not outputs of the new colored policy. Counts
use saved route.stops lengths; this delivery profile has one stop per job.
All four files contain zero unassigned jobs. Canonical verification was not
rerun by this inspection.

| Saved arm/size | Nonempty routes | Length min..max | Routes>128 | Jobs on routes>128 |
| --- | ---: | ---: | ---: | ---: |
| release4409/5k | 51 | 46..113 | 0 | 0 |
| old v4/5k | 51 | 54..110 | 0 | 0 |
| release4409/10k | 101 | 3..111 | 0 | 0 |
| old v4/10k | 102 | 46..116 | 0 | 0 |

Exact length:route-count distributions:

```text
release4409/5k: 46:1,66:1,84:1,88:1,89:1,92:1,93:2,94:1,95:3,96:2,97:3,98:7,99:2,100:3,101:5,102:1,103:3,104:1,105:5,106:2,107:1,108:2,110:1,113:1
old v4/5k: 54:1,73:1,83:1,88:1,89:2,90:1,91:2,92:2,93:1,95:1,96:5,97:1,98:3,99:2,100:4,101:2,102:1,103:6,104:4,105:2,106:2,107:1,108:2,109:2,110:1
release4409/10k: 3:1,89:1,91:2,92:4,93:3,94:9,95:5,96:3,97:5,98:7,99:7,100:12,101:4,102:4,103:6,104:6,105:7,106:5,107:2,108:2,109:4,110:1,111:1
old v4/10k: 46:1,53:1,61:1,69:1,80:1,85:1,86:1,88:1,90:2,91:2,92:1,94:4,95:5,96:6,97:8,98:6,99:9,100:6,101:12,102:5,103:7,104:3,105:3,106:5,107:4,108:1,109:1,111:1,112:2,116:1
```

All paths are under results/competition-round5/benchmark-lab. The exact files
are convergent-quality01-b01-r01/holdout-ghent2-prefix-5000--{arm}--seed42/
solution.json and corresponding b01-r02/10000 paths, with arm baseline-4409
or candidate. Their SHA256 values in the table order above are:

```text
60c59df78710cd7cab5dabe608d597c6b2e75da5258d1fa2804e0c61e2a34387
26f7bdf2b56159e0b72ab559505bff326b9e11c0affa21e907c411eabd80fcca
94dc629a4e67b40920694f29c87987794dd95c4a7cd4bdcb02280a252857bbfb
3830a198c7db8208bbf417cbaeaae244065dcc9cd6ef6d3b58d796ff111cda33
```

The128-job selector guard therefore excludes no route in these four terminal
plans. This says nothing about route sizes during the current search, the
first48-neighbor selection, legacy-first returns, deadline availability or
actual colored-phase reach. No threshold/profile or running screen is changed.
