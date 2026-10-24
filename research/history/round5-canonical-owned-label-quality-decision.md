# Consuming route histories: 5k–10k quality decision

2026-10-17. Root session6388 is terminal/reaped, exit0. All12 outcomes are
eligible, complete and independently validated, with zero unassigned jobs or
reported hard violations. All12490 watched files, aliases, configuration and
source/generated inventories are unchanged. All four row leaders/private groups
are reaped/empty, with no direct children, first failure or postflight errors.
Decision: **NoAdvance**. No default is promoted.

| Physical row | Candidate | Release4409 | FILO2 |
| --- | ---: | ---: | ---: |
|5k, block1|134956|134733|133904|
|10k, block1|247308|243752|242577|
|10k, block2|246621|245011|243023|
|5k, block2|135479|134853|133860|
|Total|764364|758349|753364|

The candidate records0/4 wins against each control: aggregate distance is1.460118%
higher than FILO2 and0.793170% higher than release. It fails the frozen requirement
for four strict wins and a lower aggregate against both controls. Every scheduled
row was completed despite earlier valid losses; no expansion or confirmation ran.

All arms use seed42, original source geometry/model, dense-cap1800, max iterations
1000000, CPU4 and one native thread,30 seconds nominal search,40 seconds external
wall/CPU and8GiB address space. Two blocks reverse case and arm order. Measured
whole-process GNU user+system ranges29.70–29.85 seconds; observed outer wall ranges
30.114–30.487 seconds. Used vehicles are51/101 for5k/10k. Physical host isolation
is not established. These two development keys are already seen.

Candidate outer iterations are101128/97200/85968/96312 in physical row order;
release reports158464/168128/129823/148440. Different candidate work prevents
using these counts as a speed ratio. This comparison has no interleaved f5
parent arm, allocation counters, isolated scheduler timing or causal attribution.
The separately frozen fixed-work public-scheduler replay remains unexecuted.

The earlier launcher session28376 failed and was reaped before output creation
or any solver call because its PATH omitted rustc/cargo. Its raw attempt01 log,
PREFLIGHT01 record and first staging/freeze remain. The corrected attempt02 uses
the unchanged source/candidate/protocol with the actual pinned Rust-bin PATH and
fresh truthful quiet/staging02/freeze02; it does not erase the failed launch.

| Actual record under canonical-owned-label-screen01 | SHA256 |
| --- | --- |
| COMPARISON.json |82ec3be44c0b46d6c4b2b13ee5ef00e2a2f75f040136c6cffabac13420b4a267|
| RECEIPT.json |37624acaa4c35cbb36e5488e4b174d524654f8e4b88f4471002c7bb48e646503|
| PLAN.json |e23329098be918118ca43cacb5e1d6425f9f5ba85691810e79ea0fce4f0d0059|

Actual candidate CLI7367864a8407aa3cb5d9093fb0229be52a49e7ffe62be6de785a309c7a1ea891
is the separately bound31-source ordinary build, with the full178-file source
pin and whole176 inverse. The complete131+5 finite pass remains a correctness
result. Raw inputs/solutions/results/resources, checks, snapshots and process
records are retained. Scoped cleanup and independent source review found no
additional change. This does not establish moving-route, rich-feature, road,
thousands-of-vehicles or production superiority.
