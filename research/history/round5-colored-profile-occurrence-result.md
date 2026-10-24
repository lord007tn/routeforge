# Preparation profiling on the seen Ghent5k case

2026-10-17. Session72379 is terminal/reaped with exit0. Exactly one ordinary
instrumented CLI solve ran on seen Ghent5k/seed42, original homogeneous CVRP,
CPU4/one worker,30s nominal search,40s external CPU/wall,8GiB. It served all5000
jobs with51 of110 available vehicles. Independent replay and the native CLI
validator pass; final objective/distance is136453. This is a diagnostic with
no comparator, not a route-quality or speed comparison.

| Instrumented scope | Calls | Inclusive wall seconds |
| --- | ---: | ---: |
| Complete exchange preparation |5475|23.140440586|
| Canonical route schedule replay |29205|18.812012602|
| Graph producer including DFS |5475|2.832190698|

Every entered scope returned; zero unwinds. Preparation returned1665 useful
plans,3809 empty results and one refusal. Producer calls all returned normally.
Logical complete-plan work reports49393474 arc requests,444867 feasible edges
and226342 top lists. Those counters describe logical work, not exclusive CPU
or a count of raw distance computations.

The timers are monotonic wall timers and overlap. Instrumentation can alter
deadline-limited work. In particular, the observation does not split OLD from
changed-route replay, measure a cache hit rate, or prove that removing a cost
will improve the final objective. It supports prioritizing positive OLD-route
certificate reuse while continuing canonical replay for every changed route.
Subset DP and scalar memo remain separate candidate improvements whose joint
ordinary benchmark is pending.

Actual process wall was30.230876416s; GNU time reported29.81s user/0.01s system,
30.20s elapsed and23108KiB peak RSS. The solution reports44416 iterations and
259959319 candidate evaluations. No timeout occurred. All11711 watched files,
runtime aliases, source inventories, configuration paths and benchmark
bytecode inventory remain unchanged. The only attempted group reaped; final
postflight errors are empty.

| Retained evidence | SHA256 |
| --- | --- |
| Occurrence DECLARATION.json |5671ef4996c0fee73f3e9917e12afba6a7c35b5ef382223ca925c6e4b2d4880d|
| Occurrence RECEIPT.json |9e11603c665919e87b474ca74b4bc5f55c81905406dd6fbb76dd01d757de4ae6|
| OBSERVATION.json |7d66db5863119dae73af131cacf5335cb69364477da54826b01b477ff4902ab7|
| Raw solver stderr.txt |b5ab5bfcd5e0bdcdf82b86e0f34f0ff1b9ba41e7aa34c9451d142489024d222f|
| Candidate result.json |bfd618f0a7d07358ba5cf8702b9c8294f035484f0c6110f14783bef07468becb|
| Candidate solution.json |b1016a235c8ab5636b2490a57b84c729f67ddd3d70c7e7eea40056a116da5b1e|

Metadata is under results/competition-round5/large-colored-policy-profile-occurrence01;
the unchanged harness artifacts are under benchmark-lab/large-colored-policy-profile-occurrence01.
The actual profile CLI is76a298c0dcc1a15658896cb536b35637c9e1e6143bd22324672ae7cb823449b5.
No unseen case, live traffic/weather, moving vehicle, locked prefix or default
promotion was tested. Source/report cleanup found no actionable simplification;
raw evidence and the diagnostic's scope are preserved.
