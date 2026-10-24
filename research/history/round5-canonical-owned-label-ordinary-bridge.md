# Consuming route histories: ordinary CLI build

2026-10-17. Root session26093 is terminal/reaped, exit0. The production CLI
compiles with31 actual Rust sources,30 library plus main, from the same178-file
package that passed all131 library tests and five file groups. The complete
176-file inverse passes:29 original production sources are unchanged, schedule
is modified and the owned-history helper is added. No cache, atom memo, subset
DP or diagnostic observer is composed.

All11244 watched files, source inventories, aliases and configuration remain
unchanged. The sole Cargo child is reaped with an empty owned group; first
failure is null and postflight errors are empty. Its actual compile ran from
18:58:36 to19:00:31 UTC. The complete Cargo log retains ten compiler warnings.
Strict Clippy has not run. This scope executed no solver, dataset or timing
experiment and establishes no route-quality or speed gain.

| Actual record under canonical-owned-label-ordinary01 | SHA256 |
| --- | --- |
| DECLARATION.json |92d657c171fac5f0bb61813c867c0d24f0adff55fcae8a285f8dc4327cb66aed|
| RECEIPT.json |81886bbb72aa78a35b845486c98f5b769bbbd0d4106149a7299e9d29a8b2b302|
| NATIVE-BUILD-BINDING.json |574595a60bb678dd230ec1cbf2d7e6ea4e795e2366ff000710ad1487a6663762|
| cargo-native-RECEIPT.json |d047cc2c302d184d2a491e848b98bd531ac3fd2f5fc14e9836b4c331ed279060|
| cargo-native.log |6c4b098f770dc7e1e24132200d12a4f489e32c6e2c379a4d106bc4a40c28cfc9|

The actual CLI is7367864a8407aa3cb5d9093fb0229be52a49e7ffe62be6de785a309c7a1ea891.
The actual librouteforge-2d34d70bc67a9085.rlib is
7b0bf6ae8cd91a7d1955bbeeab669c2c8054c7ed9468d3142af4d28494606668.
Dep-info, fingerprints, profiles, artifact bindings and complete logs are retained.
Scoped cleanup and independent source review found no additional actionable
simplification. The next gate is the separately frozen same-budget comparison.
No default is promoted.
