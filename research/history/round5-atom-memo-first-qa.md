# Atom memo: first actual component verification

2026-10-17. PASS: five Python assembly groups and110 selected Rust tests,
including all100 unchanged parent tests and ten new memo regressions.
External session69684 was observed terminal/reaped exit0 at15:21:27UTC.

The actual library test ELF binds41 Rust sources and the complete180-file
package. Discovery contains131 tests:110 selected,19 other library tests
unexecuted, and two ignored timing entries explicitly skipped. These overlap
the parent tests; they are not110 additional unique cases. All11185 watched
files, source inventories, runtime aliases/configuration and optional base
config absence checks pass. All eight children were reaped with empty owned
groups; no first failure or postflight error occurred.

The source-only exact176-map reversal and fresh-output guards now pass actual
assembly tests. Native regressions pass identity/zero/collision eviction,
expiry/refusal ordering, fresh-borrow corruption, directed witness equivalence,
all tested preparation expiry cuts, actual departure-map restoration, canonical
installation/Search state parity and bounded fixed-request checksum parity.
The last is correctness evidence only; no ignored timing body ran.

Actual record SHA256 values in `results/competition-round5/large-colored-atom-memo-finite01`:

| Record | SHA256 |
| --- | --- |
| RECEIPT.json |867e809223909605e52203ecf85c1f6c7e5787ee2be274f4dc45a92aeb125188|
| BUILD-BINDING.json |3bc8d7b9b14b715b3744f12af81743f827fd0e82772e13de4206c014a64df7c1|
| DECLARATION.json |4962d5e9aec8b204dcc71fac3a540eef10b445e3eceffc8cd7a2a2db2f4094ba|
| TEST-COMPLETENESS.json |d83b89fd27e5a5ee5dec148bf7240c2fe6a21d3d1981635b2722e39b8ddbf8e7|
| APPLIED-PACKAGE.json |4b6f96b7684266ee11f563cfe3e952a49c23b88b397de3a5bfea0eddb25b853f|

The compiler retains one dead-code warning for the old private
`colored_route_value` wrapper. Actual compilation shows the generic provider
entry replaced its callers; the source proposal's claimed compatibility need
was unnecessary. Preserve this frozen first result and remove that wrapper in
a later code version. Strict Clippy is unrun. An ordinary CLI build, fixed-work
CPU experiment, phase occurrence and fresh route-quality comparison remain
separate unfinished checks. No default or quality claim changes.
