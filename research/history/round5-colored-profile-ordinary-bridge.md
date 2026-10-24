# Preparation profiler: ordinary CLI build

2026-10-17. Codex session42170 completed and reaped with exit0 at17:14:28UTC.
The ordinary CLI was compiled without executing it. Its actual ELF SHA256 is
`76a298c0dcc1a15658896cb536b35637c9e1e6143bd22324672ae7cb823449b5`.

The actual compiler closure contains31 Rust sources:30 library sources plus
main. Compared with the ordinary f5 control,28 sources are unchanged, two
contain the reviewed profiler wrappers and one is the observer. The178-file
package, whole176 inverse and the preceding107+5 component pass are bound.
Test-only sources remain outside the ordinary compiler closure. Actual Cargo
profiles/features, fingerprints, ELF/rlib and flat/library/bin dep-info were
checked using the existing binder.

All11251 watched files and source/input inventories remain unchanged. The one
Cargo child reaped with an empty owned group and no postflight errors. The
build retains ten unused-helper/field warnings; their message/code/file sets
match the retained f5 ordinary log exactly. There is no new observer warning.
The component test build had no warnings. Strict Clippy was not run.

| Actual record in large-colored-policy-profile-ordinary03 | SHA256 |
| --- | --- |
| DECLARATION.json | b5ddc6a82def0c2cbfaabaf00955f04b3860465b4bf98f6e417eea311c4ebf59 |
| RECEIPT.json | 99a74d9ced8bea26b49a33fbf582a3e65a545665b853db2b1480b9d325a86737 |
| NATIVE-BUILD-BINDING.json | 2387dc2a76a93d2959d626d0876677bc604cc2a1d8c7ff9f77705012c5031038 |
| cargo-native-RECEIPT.json | eaa507a0555bbd60407d67d1dff5663dfde21e76290c1fa6ade12c10dd1941bd |
| cargo-native.log | 2d1e0e3d54dc4f15ebb5def0c68b5bc5cf7b9f336dcd26750cf82789095ff4f1 |

The reused binder retains its historical ordinary-v4 label; the authoritative
new declaration states ordinary-colored-policy-profile-cli-compile-only.
This is one observed build, not an independent reproducibility experiment.
No timing, phase occurrence, bottleneck attribution or route-quality result
follows. The next scope is one declared seen Ghent5k/seed42 diagnostic at the
existing30s nominal/40s external budget. No default is promoted.
