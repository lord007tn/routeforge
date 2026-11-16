# Full-gap penalized SWAP* decision: default remains off

All nine paired native episodes pass independent world/coverage/constraint replay. Same unchanged due-neighbor policy and one-second search allocation on CPU 16. No parameter retuning.

The controls separate the frozen 08 method from a recompiled default-off binary with the new optional operator present in the source. Correctness of the independent gap minimization is checked against a Cartesian position oracle in 24 directed time-window/job-pair cases; the operator is exercised by an integration test. Correctness does not imply a quality gain.

| Context/day | Frozen08 | Recompiled off | Full-gap on |
|---|---:|---:|---:|
| ORTEC-VRPTW-ASYM-0bdff870-d1-n458-k35.txt/17 | 450837 | 453133 | 452125 |
| ORTEC-VRPTW-ASYM-02182cf8-d1-n327-k20.txt/23 | 412787 | 412123 | 412424 |
| ORTEC-VRPTW-ASYM-0797afaf-d1-n313-k20.txt/11 | 338656 | 342010 | 342129 |
| TOTAL | 1202280 | 1207266 | 1206678 |

On is 0.366% worse than frozen08 and -0.049% relative to the recompiled off control. It loses to the latter on two of three days. The small, mixed differences do not justify promotion. `PopulationConfig.swap_star` defaults to false.

Full-gap scoring consumes roughly 0.5–3.4 million insertion evaluations per observed epoch, for 0–16 accepted exchanges in the inspected first day. It reduces offspring throughput. No new parameter has been selected from this observation. Future acceleration needs separate evidence, including eliminating symmetric duplicate pairs or caching gap scores without changing window semantics.

Binaries: frozen08 08f4de21eb53f2215e6601c9c226c0fd8a6e18cd601e7f19b2a72d775088da55; recompiled off ca0c2fb69b251e0d9eefd287fb4226db52613f413ff89e6f94c6e5016a9f82ed; on e418a599b3d99209b2bdef8b48069324fe6dc4f52a43a2ca0001f4ba8d09e1ea. All snapshots and raw paired runs are retained in this directory.
