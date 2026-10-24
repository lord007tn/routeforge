# Combined memo/DP: ordinary CLI build

2026-10-17. Codex session64407 completed and reaped with exit0, observed at
17:20:01UTC. The actual ordinary CLI SHA256 is
`6753947cc7dc544b686ebaf387bd14fd90474bbd28b271430af9603de4f4f8a5`.
The build did not execute that CLI on a dataset.

The actual closure has33 production Rust sources:32 library sources plus
main. It matches the previously tested185-file combined package and exact
176-file parent inverse. Compared with ordinary f5,27 sources are unchanged,
three contain the reviewed integration changes and three are added production
sources. Sixteen test-only/unused sources stay outside the ordinary closure.
Actual lib/bin profiles, features, fingerprints, ELF/rlib and all dep-info
relationships passed the existing binder.

The preceding component passed159 selected Rust tests and five file groups.
All11319 watched files and source/input inventories remain unchanged in this
ordinary scope. The one Cargo child reaped with empty owned groups and no
postflight errors. Eleven compiler warnings remain: the ten parent unused
helper/field messages plus the DP TABLE_CELLS constant used by component tests.
They are retained in the build log; strict Clippy was not run. No suppression
or silent modification of the tested sources was applied.

| Actual record in large-colored-combined-ordinary01 | SHA256 |
| --- | --- |
| DECLARATION.json | 915e4f934fb22f0f74bf6860d217f2d110e59d71056cafd3b42bb32a6cc2a8fc |
| RECEIPT.json | f5f4aee4ec597d7aa54bf67aeb06b2bbc9c9a16791ebfd5ac0cb8bef2c309eca |
| NATIVE-BUILD-BINDING.json | 99da18e2f3c0d3d646a2ded223180bfc2ace0383547bffd779972029e4719594 |
| cargo-native-RECEIPT.json | a7d59cd4a63abd0a6bd75432d94cdef7a011f3cac66c54ec0f69d129a0399d5e |
| cargo-native.log | 4c322bd38edcdec71df9cbeab03ea11635f290fee5578ccd5255d18736f67d31 |

The binder's historical ordinary-v4 label is preserved; the new authoritative
declaration states ordinary-colored-combined-memo-dp-cli-compile-only. This
is one observed build. No fresh route-quality, ordinary speed, useful phase
occurrence or superiority claim follows. The separate profile build measures
the losing f5 implementation; it is not this combined candidate. No default
is promoted.
