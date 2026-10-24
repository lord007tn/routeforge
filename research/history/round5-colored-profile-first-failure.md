# Profile component: first result-check failure retained

2026-10-17. The first profile component scope is **failed**, not a107-test pass.
The Rust code compiled and its actual39-source test artifact discovered126
tests. All101 selected localized tests returned successfully. The coordinator
then rejected their result log before dispatching the six cache tests.

The public early-return fixture writes the real zero-occurrence observer JSON
directly to stderr. Because the existing child runner merges stderr/stdout,
the diagnostic appears between that test's `...` and its next-line `ok`.
The exact-name regex expects a contiguous status line and counts only100 names,
although the libtest footer reports101 passed and zero failures. This is a
result-parser failure; there is no recorded failing Rust assertion. Five
Python file checks had already passed. The six cache tests remain unrun in
this scope, and no complete TEST-COMPLETENESS record was written.

Codex session82630 was observed terminal/reaped exit1. The final receipt
retains the original exception, seven attempted/reaped children,11218
unchanged watched files, unchanged generated and original source inventories,
and no postflight errors. No ordinary binary or dataset solve was run.

| Retained file | SHA256 |
| --- | --- |
| finite01/RECEIPT.json | e654c041d8dc22ee5a3581f4d37609b041b4a1fb29cf620f703117089c2f7c81 |
| finite01/BUILD-BINDING.json | c87e0e999caa0aad39684e05b6917bf7dc68e321f319e46fad0fa4101e5c1f16 |
| finite01/localized-tests.log | 2ff385294c1663643c98abd76a1eb885f134c516e5c86c165c93bd270f62fdc3 |
| finite01/test-discovery.log | b6e6ef6faf1eb5955fdbe05729e4e057f867480495ce8ccac415861105ab8079 |
| finite01/APPLIED-PACKAGE.json | b9871ccbc1016253c98dff1ea289afd33b27b757ba6a30d9d8d3b3b41181b7b0 |

Here finite01 means `large-colored-policy-profile-finite01`. The actual test
ELF SHA256 is `c3246febe880617d4adfa557f8790dae5dac3916542284c78742604706464656`.

The fresh v2 coordinator preserved the Rust source and corrected that parser,
but stopped at the assembler's old exact output guard before compilation or
package creation. Its failed receipt is0537c450019789471e2b4c57d0f93903df24028212d0d1c8ff9a506ce18b2de3
and apply log374d3f6536c1b3890fefdda0d5001f8269ffd48e3a8f70ebce8a76f6a6462a0b.
All11047 watched files stayed unchanged and its three children reaped.

A third scope, with only that fresh output name corrected in the assembler,
now completes107+5. Its [separate QA](round5-colored-profile-first-qa.md)
binds both earlier failures and all raw diagnostic evidence. Original failed
logs/receipts remain unchanged. The successful pass belongs to that third
scope; neither historical failure is upgraded.
