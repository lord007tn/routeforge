# Exact 10k cold feasibility evidence

21 October 2026. This is source and small-metadata/receipt inspection of
historical evidence from 20 October, **not a fresh native replay**. No large
request/result, witness route order or warm hint payload was parsed for this
audit. No witness was supplied to a cold optimizer; no timed benchmark, input,
active engine or frozen source was changed.

The recorded chain supports full feasibility of the exact saved 10k
positive-cold operational residual: 4,853 required jobs and 10,000 remaining
activity stops. It does not establish cold discovery within budget, optimality,
live-provider correctness or feasibility of other workloads.

## Exact request and world binding

Request manifest (`../../datasets/fleet-quality-2026-10-19/requests-10000-attempt01/manifest.json`)
and frozen index (`../../results/fleet-quality-2026-10-19/indexes/final-priority14.json`)
identify revision 2, observed time 180 seconds, 300 vehicles, and:

- `positive-cold/request.json`: recorded byte SHA-256
  `a0f466b0f50ea1c5440f3c74334ee29ec2c2079debe9a8617cfdc4d6d10382c3`,
  with `hint_present=false`.
- `positive-warm/request.json`: recorded byte SHA-256
  `a25bff5c6c81328de7def1efda22ff661186f51dfd80073263576891fae4af96`,
  with a prior-solution hint.

The saved cold metrics (`../../results/fleet-quality-2026-10-19/runs/matched10b-all14/case-01/candidate/metrics.json`)
and warm metrics (`../../results/fleet-quality-2026-10-19/runs/matched10b-all14/case-02/candidate/metrics.json`)
record the same Rust canonical world hash, after removing `previous_solution`:
`69f1abac2099a985550f7928fabf55fa3585ba67f3e13a8fdc5b3a9d7de611ab`.
The index records Python sorted compact JSON world hash
`6594f5a2a5c57fb2f3e5af330c79ed8ee1f1ba5ff358bdf26a718163d21d5c9e`
for both arms. These are different named encodings; their differing values are
not an inconsistency. Compare hashes only within the same encoding. The large
request/result hashes here are recorded historical identities, not rehashed
large artifacts during this audit.

## Certificate chain

1. The complete warm output is
   `results/fleet-quality-2026-10-19/runs/matched10b-all14/case-02/candidate/result.json`,
   recorded result SHA
   `77f6a435b6f859b347c1ff7921889f1e0c1a01e8a376e9f61c62a00769b79e6c`.
   Its metrics record 4,853/4,853 jobs, 10,000/10,000 residual activities,
   dispatchable status and zero physical replay violations.
   Fresh replay receipt (`../../results/fleet-quality-2026-10-19/runs/matched10b-all14/case-02/candidate-replay.receipt.json`)
   records exit 0 and no outer timeout at 16:48:43-16:48:44 UTC on 20 October.
   Replay stdout (`../../results/fleet-quality-2026-10-19/runs/matched10b-all14/case-02/candidate-replay.stdout.log`)
   binds that replay to the warm request bytes above.
2. Residual proof manifest (`../../datasets/fleet-quality-2026-10-19/residual-10000-solved-proof10b/manifest.json`)
   binds the complete warm result to the cold result
   `341f7bc7292f606cfe5a7dbb589e1785e083f46fe265c293e0bf06b095a04dcf`,
   with `same_exact_residual=true` and source kind
   `separately_solved_identical_residual`. It records no cold witness consumption.
   The preparer refuses unequal residual objects before taking an order.
3. Residual native receipt (`../../results/fleet-quality-2026-10-19/checks/residual-solved-proof10b-10000.receipt.json`)
   records exit 0, no timeout, and fresh `witness` execution at
   17:08:36-17:08:37 UTC. Its stdout (`../../results/fleet-quality-2026-10-19/checks/residual-solved-proof10b-10000.stdout.log`)
   records freshly scheduled and replayed 10,000 activities, no optimization,
   exact residual fixture SHA
   `eb846b09615a5a525d0773215effedd65a3931835b042ed5306be5b55a12a0c3`,
   and saved solution SHA
   `513bcf866d53f537e65e2dcfa651a62ab36519b3c7738877d060f503304148ef`.
   This proof uses the original schedule beam 8, no last-window restriction and
   no separate verification-problem override.

This is a matching-world original-request replay plus exact-cold-residual
certificate chain. A standalone cold `verify_replan` invocation substituting
the complete warm solution/result was **not located**. In particular, copying
the entire warm ReplanResult into a cold replay is not interchangeable with
copying its physical solution: audit fields can depend on the hint. A later
untimed diagnostic could rebuild a cold result/audit around the already known
solution, but this audit did not execute one.

## Source authority and scope

The frozen 10b runner (`../../work/fleet-quality/candidate-quality10b-source/research/fleet-quality-2026-10-19/benchmark/runner/src/main.rs`)
implements `canonical_hashes:47`, `replay:210` (calls `verify_replan:231`), and
`witness:286` (rich-schedules every supplied route, verifies the complete
solution, saves it, then verifies saved bytes at lines 360-371).
Frozen dynamic code (`../../work/fleet-quality/candidate-quality10b-source/engines/routeforge-v3/src/dynamic.rs`)
validates the observed residual before building a prior-solution seed at
689-690; `verify_replan:870` reconstructs that residual and verifies its identity
and the emitted solution. [Proof preparer](../../tools/fleet/prove-fleet-residual.py),
`solved_seed:12`, rejects unequal residuals and incomplete/nondispatchable source
solutions, then checks exact residual activity coverage.

[Materializer](../fleet-quality-2026-10-19/scenarios/materialize.py):145-166
creates the same changed world/observations for both arms and removes only the
prior solution from cold. Its generated updated order explicitly requires native
replay. The separate updated full-world witness log (`../../results/fleet-quality-2026-10-19/checks/witness-updated-10000-attempt01.log`)
certifies 10,002 activities under the changed full problem from its original
starts. Alone, that witness would not prove the residual where unobserved
vehicles become available at time 180 and only explicit observations count as
completed. The exact residual chain above closes that distinction.

## Small-file identities verified during this audit

All values below are SHA-256 of the small metadata/source files read now.

| File | SHA-256 |
| --- | --- |
| Request `manifest.json` | `95945f8bf82471eb5d012df9196c1b7c19a4f7f126ea7bafe7286916a8658164` |
| `residual-10000-solved-proof10b/manifest.json` | `c1c83709caeeee73933ebc53292e29b1fb2f3f062f49934f5200477ad697acfd` |
| Residual native receipt | `c5ccc7fa811c79d50f74c7e3743478da2b822c6df07b1601b21be3f08a4d52bf` |
| Residual native stdout | `210f7774df44e32be5cc4f3dc80acbad690ec622c100415cbf4c2624a484c1e9` |
| Warm original-request replay receipt | `be31acf7e2fd7b8e3f4d2d56068629682e1340acaef52fc49038cde6dd26e024` |
| Warm original-request replay stdout | `f3ee581229f619869baf1f9eb5431130b9be3a88fbc04d351e8698873e02df36` |
| Cold metrics | `4b6a8cc42ddbe074ea979a108eb3406fdf7929b5a84db60b92f86ff7fa0bffcd` |
| Warm metrics | `a09d30e3b9d3295e10b363d355eed3f2d9915c4e5447e13df9ae4eb50870f89d` |
| Frozen index | `b0d9179d6bd714a02af87231b38378e67b32a6ec5de6f0cc79cafd12badcc5ec` |
| Frozen 10b runner source | `8da04bb5b8df953c3271688eca008b7783ba3ba37d2259fcb298e75f3434f2d8` |
| Frozen dynamic source | `aa5dcce9019bc0b1eb945761b31255036031006004a4168172228e1d95ff3c66` |
| Proof preparer | `c0c729ff6854a05da3aede0a79f13ee1d12627f38750997518af0d75aaf63c01` |
| Materializer | `6cf1333716a4f403c18b91e8c3266628307a16da303470f54bee57842cd939eb` |

Cold misses remain search failures for this certified operational model, not an
infeasibility conclusion. This evidence never authorizes feeding the reference
orders/owners into cold optimization, inferring history from plans, selecting
algorithm rules by fixture IDs or relaxing any constraint in the
[constraint contract](CONSTRAINT-CONTRACT.md).
