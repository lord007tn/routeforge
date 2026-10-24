# Candidate 12f cold residual profile

Cold-only metadata diagnosis, 21 October 2026. Parsed saved candidate results and metrics, plus the fixture event manifest; no warm solution, witness order, native optimizer, test or build was read or run. Nominal continuity is a request-derived heuristic using each job's first and last listed activity at its first permitted window start, not a rich feasibility proof. Static eligible-owner counts mirror the inspected compatibility predicates; they are not available-route feasibility counts.

## Interpretation

The misses are dominated by ordinary future work rather than the observation
boundary: neither scale misses onboard/prefix jobs, transfer endpoints or the
redirected stop. Only one of 36 missing 10k jobs is the added live parcel. Nearly
all missing jobs have two activities and dozens of statically eligible owners.
This does not imply that those owners have a feasible remaining insertion.

The saved construction logs report 153/310 paths against 150/300 vehicles.
They do not separately record the uncut matching cover and cuts due to a whole
chain losing common owners or exceeding a cumulative distance cap. Therefore
the excess 3/10 cannot be attributed conclusively from these outputs. Additional
request-derived raw-cover/cut counters in the next experiment are needed.

Exactly `vehicle-0` has no emitted route at either scale. It has capacity
`[18kg, 0 seats, 3 pallets]`, sealed/certified refrigeration and a short remaining
distance cap of 17,681m. The other 149/299 vehicles have emitted work. An unused
eligible vehicle is not proof that an entire missing chain fits its physical
budget. A global whole-path owner-consistency search should preserve this
distinction rather than assigning an arbitrary missing job to it.

Some nominal boundaries cross assigned owners: the missing 5k four-activity
chemical job `mixed-002150` has a served predecessor on `vehicle-66` and a
served successor on `vehicle-121`. The 10k chemical hole `mixed-004296` has
served nominal boundary candidates on `vehicle-108`/`vehicle-169` before it and
`vehicle-50`/`vehicle-169` after it. The missing 5k refrigerated subsequence also
shares repeated nominal boundaries with served work on `vehicle-144`. These
are evidence of route fragmentation and plausible reassignment opportunities,
not certificates that a specific merge passes windows, exposure and distance.

No IDs or saved output order from this diagnostic may become hardcoded search
rules. The changed approach must operate on canonical request constraints and
continue to replay the original coupled world.

## 5,000 activities

Saved result: 2,402/2,428 required jobs; 26 missing; dispatchable `False`. Native physical replay violations in the saved metric: 0. This is a partial result, so its distance is not a qualifying quality gain.

- Missing classes: `{'chilled-food': 13, 'passenger-male': 4, 'parcel': 5, 'passenger-female': 2, 'chemical': 2}`.
- Missing jobs with more than two activities: 2; depot-starting missing jobs: 5.
- Missing onboard/prefix-frozen jobs: 0; missing transfer endpoints: 0.
- The redirected job `mixed-000183` is served; new job `live-additional-parcel` is served.
- Static eligible-owner count distribution (count: jobs): `{50: 11, 25: 10, 75: 5}`.
- Weak components of nominal missing-to-missing continuity, descending sizes: `[2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]`.

| Missing job | Class | Activities | Entry@nominal start | Exit@nominal finish | Static owners | Served nominal predecessors | Served nominal successors |
| --- | --- | ---: | --- | --- | ---: | --- | --- |
| mixed-000069 | passenger-male | 2 | (0, 25.0) | (572, 2951.008333) | 50 | - | mixed-000070(vehicle-64) |
| mixed-000079 | passenger-female | 2 | (936, 4893.1375) | (762, 5355.558333) | 50 | - | mixed-000080(vehicle-149) |
| mixed-000083 | passenger-female | 2 | (744, 5711.9625) | (288, 6168.058333) | 50 | - | mixed-000084(vehicle-87) |
| mixed-001008 | passenger-male | 2 | (0, 0.0) | (29, 2694.875) | 50 | - | - |
| mixed-002148 | chilled-food | 2 | (0, 0.0) | (490, 2941.916667) | 50 | - | - |
| mixed-002150 | chemical | 4 | (326, 3112.033333) | (92, 4170.55) | 50 | mixed-002149(vehicle-66) | mixed-002151(vehicle-121) |
| mixed-002152 | parcel | 2 | (92, 4215.55) | (484, 4646.1125) | 75 | - | - |
| mixed-002153 | chilled-food | 2 | (484, 4646.1125) | (303, 4895.6875) | 50 | - | - |
| mixed-002154 | parcel | 2 | (484, 4691.1125) | (112, 5085.833333) | 75 | - | mixed-002155(vehicle-66) |
| mixed-002156 | chemical | 2 | (112, 5130.833333) | (963, 5660.4875) | 50 | - | mixed-002157(vehicle-66) |
| mixed-002158 | parcel | 2 | (963, 5705.4875) | (388, 6218.275) | 75 | - | mixed-002159(vehicle-120) |
| mixed-002233 | passenger-male | 2 | (631, 1273.9625) | (876, 5044.2125) | 50 | mixed-002232(vehicle-11) | - |
| mixed-002244 | parcel | 2 | (408, 7689.358333) | (509, 8728.504167) | 75 | mixed-002243(vehicle-24) | - |
| mixed-002245 | parcel | 2 | (408, 7734.358333) | (699, 8971.358333) | 75 | - | - |
| mixed-002246 | chilled-food | 2 | (699, 8971.358333) | (406, 9907.195833) | 50 | - | - |
| mixed-002349 | chilled-food | 2 | (0, 0.0) | (576, 2221.920833) | 25 | - | - |
| mixed-002350 | chilled-food | 2 | (0, 45.0) | (334, 2381.495833) | 25 | - | mixed-000467(vehicle-144) |
| mixed-002351 | chilled-food | 4 | (334, 2381.495833) | (996, 2846.516667) | 25 | mixed-000466(vehicle-144) | mixed-000468(vehicle-144), mixed-002352(vehicle-25) |
| mixed-002356 | chilled-food | 2 | (918, 4067.508333) | (155, 4427.770833) | 25 | mixed-000471(vehicle-144), mixed-002355(vehicle-139) | - |
| mixed-002357 | chilled-food | 2 | (918, 4112.508333) | (63, 4720.170833) | 25 | - | mixed-000474(vehicle-144), mixed-002358(vehicle-133) |
| mixed-002359 | chilled-food | 2 | (63, 4765.170833) | (515, 5197.841667) | 25 | - | mixed-000476(vehicle-144) |
| mixed-002360 | chilled-food | 2 | (515, 5197.841667) | (784, 5520.154167) | 25 | mixed-000475(vehicle-144) | - |
| mixed-002361 | chilled-food | 2 | (515, 5242.841667) | (369, 5718.733333) | 25 | - | mixed-000478(vehicle-144) |
| mixed-002362 | chilled-food | 2 | (369, 5718.733333) | (646, 5986.229167) | 25 | mixed-000477(vehicle-144) | - |
| mixed-002363 | chilled-food | 2 | (369, 5763.733333) | (836, 6255.4375) | 25 | - | mixed-000480(vehicle-144) |
| mixed-002382 | passenger-male | 2 | (86, 265.745833) | (467, 1842.420833) | 50 | - | mixed-002383(vehicle-147) |

Nontrivial missing components and their served boundary owner sets:

- `['mixed-002152', 'mixed-002153']`; incoming owners `[]`; outgoing owners `[]`; 50 common static owners.
- `['mixed-002245', 'mixed-002246']`; incoming owners `[]`; outgoing owners `[]`; 50 common static owners.
- `['mixed-002350', 'mixed-002351']`; incoming owners `['vehicle-144']`; outgoing owners `['vehicle-144', 'vehicle-25']`; 25 common static owners.
- `['mixed-002359', 'mixed-002360']`; incoming owners `['vehicle-144']`; outgoing owners `['vehicle-144']`; 25 common static owners.
- `['mixed-002361', 'mixed-002362']`; incoming owners `['vehicle-144']`; outgoing owners `['vehicle-144']`; 25 common static owners.

Input/result SHA256 bindings:

- `results/fleet-coverage-2026-10-21/runs/pilot12f/case-00/candidate/request.json`: `4a57092d494e30df641233dfcad33a914ba56fd480b1fc13f225bdbee76749de`.
- `results/fleet-coverage-2026-10-21/runs/pilot12f/case-00/candidate/result.json`: `e5cef43bdf0ada81386cc579adec5ba206bbbb98f30465729c3e6f2915caccfc`.
- `results/fleet-coverage-2026-10-21/runs/pilot12f/case-00/candidate/metrics.json`: `abd0bd9cc817e295ac5afdcfef63f98183c94b52732fb2b67089df84acbfb253`.

## 10,000 activities

Saved result: 4,817/4,853 required jobs; 36 missing; dispatchable `False`. Native physical replay violations in the saved metric: 0. This is a partial result, so its distance is not a qualifying quality gain.

- Missing classes: `{'chilled-food': 17, 'passenger-male': 12, 'passenger-female': 3, 'parcel': 3, 'chemical': 1}`.
- Missing jobs with more than two activities: 1; depot-starting missing jobs: 11.
- Missing onboard/prefix-frozen jobs: 0; missing transfer endpoints: 0.
- The redirected job `mixed-000183` is served; new job `live-additional-parcel` is missing.
- Static eligible-owner count distribution (count: jobs): `{50: 17, 100: 16, 150: 3}`.
- Weak components of nominal missing-to-missing continuity, descending sizes: `[2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]`.

| Missing job | Class | Activities | Entry@nominal start | Exit@nominal finish | Static owners | Served nominal predecessors | Served nominal successors |
| --- | --- | ---: | --- | --- | ---: | --- | --- |
| live-additional-parcel | parcel | 2 | (146, 5552.2) | (146, 5687.2) | 150 | - | - |
| mixed-000174 | parcel | 2 | (164, 2964.3875) | (36, 3383.354167) | 150 | - | mixed-000175(vehicle-204) |
| mixed-000910 | passenger-male | 2 | (0, 25.0) | (486, 3648.866667) | 100 | - | mixed-000911(vehicle-261) |
| mixed-001702 | passenger-male | 2 | (0, 25.0) | (300, 3532.908333) | 100 | - | mixed-001703(vehicle-11) |
| mixed-003056 | chilled-food | 2 | (0, 45.0) | (638, 2241.291667) | 50 | - | mixed-003057(vehicle-67) |
| mixed-003064 | chilled-food | 2 | (608, 4083.454167) | (131, 4782.104167) | 50 | mixed-003063(vehicle-283) | - |
| mixed-003065 | chilled-food | 2 | (608, 4128.454167) | (109, 5056.583333) | 50 | - | - |
| mixed-003066 | chilled-food | 2 | (109, 5056.583333) | (597, 5409.466667) | 50 | - | - |
| mixed-003067 | chilled-food | 2 | (109, 5101.583333) | (104, 5728.220833) | 50 | - | - |
| mixed-003068 | chilled-food | 2 | (104, 5728.220833) | (353, 6072.670833) | 50 | - | - |
| mixed-003069 | chilled-food | 2 | (104, 5773.220833) | (116, 6206.945833) | 50 | - | - |
| mixed-003070 | chilled-food | 2 | (116, 6206.945833) | (336, 6558.05) | 50 | - | - |
| mixed-003253 | chilled-food | 2 | (0, 0.0) | (868, 3144.316667) | 50 | - | - |
| mixed-003328 | passenger-male | 2 | (86, 1113.429167) | (467, 2690.104167) | 100 | - | mixed-003329(vehicle-4) |
| mixed-003650 | chilled-food | 2 | (0, 45.0) | (375, 3970.125) | 50 | - | mixed-003651(vehicle-151) |
| mixed-003658 | chilled-food | 2 | (427, 6005.2) | (136, 6476.15) | 50 | mixed-003657(vehicle-223) | - |
| mixed-003659 | chilled-food | 2 | (427, 6050.2) | (810, 6673.675) | 50 | - | - |
| mixed-003660 | chilled-food | 2 | (810, 6673.675) | (679, 7095.079167) | 50 | - | - |
| mixed-003661 | chilled-food | 2 | (810, 6718.675) | (891, 7295.766667) | 50 | - | - |
| mixed-003662 | chilled-food | 2 | (891, 7295.766667) | (123, 7536.908333) | 50 | - | - |
| mixed-003663 | chilled-food | 2 | (891, 7340.766667) | (294, 7729.1625) | 50 | - | - |
| mixed-003664 | chilled-food | 2 | (294, 7729.1625) | (94, 7893.679167) | 50 | - | - |
| mixed-003813 | passenger-male | 2 | (0, 0.0) | (409, 2792.9125) | 100 | - | - |
| mixed-003814 | passenger-male | 2 | (0, 25.0) | (251, 2827.670833) | 100 | - | mixed-003815(vehicle-268) |
| mixed-003999 | passenger-male | 2 | (0, 0.0) | (415, 1992.8) | 100 | - | - |
| mixed-004000 | passenger-male | 2 | (0, 25.0) | (578, 2151.95) | 100 | - | mixed-004001(vehicle-88) |
| mixed-004008 | passenger-male | 2 | (921, 3435.883333) | (131, 4148.141667) | 100 | - | mixed-004009(vehicle-88) |
| mixed-004106 | passenger-female | 2 | (138, 1956.141667) | (924, 2234.866667) | 100 | mixed-004105(vehicle-135) | - |
| mixed-004107 | passenger-female | 2 | (138, 1981.141667) | (824, 2383.475) | 100 | - | - |
| mixed-004153 | passenger-male | 2 | (0, 0.0) | (585, 3257.8) | 100 | - | - |
| mixed-004296 | chemical | 4 | (115, 3692.879167) | (657, 5531.479167) | 100 | mixed-003353(vehicle-169), mixed-004295(vehicle-108) | mixed-003355(vehicle-169), mixed-004297(vehicle-50) |
| mixed-004298 | parcel | 2 | (657, 5576.479167) | (690, 6432.925) | 150 | - | mixed-003357(vehicle-169), mixed-004299(vehicle-228) |
| mixed-004743 | passenger-male | 2 | (0, 0.0) | (432, 2714.904167) | 100 | - | - |
| mixed-004847 | passenger-female | 2 | (380, 2133.204167) | (754, 2682.066667) | 100 | - | - |
| mixed-004848 | passenger-male | 2 | (754, 2682.066667) | (997, 4702.275) | 100 | - | - |
| mixed-004849 | passenger-male | 2 | (754, 2707.066667) | (252, 4796.066667) | 100 | - | mixed-004850(vehicle-245) |

Nontrivial missing components and their served boundary owner sets:

- `['mixed-003065', 'mixed-003066']`; incoming owners `[]`; outgoing owners `[]`; 50 common static owners.
- `['mixed-003067', 'mixed-003068']`; incoming owners `[]`; outgoing owners `[]`; 50 common static owners.
- `['mixed-003069', 'mixed-003070']`; incoming owners `[]`; outgoing owners `[]`; 50 common static owners.
- `['mixed-003659', 'mixed-003660']`; incoming owners `[]`; outgoing owners `[]`; 50 common static owners.
- `['mixed-003661', 'mixed-003662']`; incoming owners `[]`; outgoing owners `[]`; 50 common static owners.
- `['mixed-003663', 'mixed-003664']`; incoming owners `[]`; outgoing owners `[]`; 50 common static owners.
- `['mixed-004847', 'mixed-004848']`; incoming owners `[]`; outgoing owners `[]`; 50 common static owners.

Input/result SHA256 bindings:

- `results/fleet-coverage-2026-10-21/runs/pilot12f/case-01/candidate/request.json`: `a0f466b0f50ea1c5440f3c74334ee29ec2c2079debe9a8617cfdc4d6d10382c3`.
- `results/fleet-coverage-2026-10-21/runs/pilot12f/case-01/candidate/result.json`: `fa47d884b42f4a7a400b41f37257fc5379bfd032634512757cbcae823c015833`.
- `results/fleet-coverage-2026-10-21/runs/pilot12f/case-01/candidate/metrics.json`: `5761a402f18f64e7b7c74ab4e5007acfe8ddfe5ee965d10c2ac87e2887d654e6`.

