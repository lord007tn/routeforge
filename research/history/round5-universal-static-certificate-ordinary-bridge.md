# Universal static certificate: ordinary executable

2026-10-17. Root session84078 finished and was reaped with exit0. The normal
release executable compiles from the same 178-file package tested by session7619.
Its actual compiler dependency lists contain 31 production Rust sources:
30 library sources plus main. The complete original 176-file byte map reverses
exactly, with 27 production originals unchanged, three changed and one helper
added. The public scheduler and all original tests stay unchanged.

All 11248 watched files, aliases, source/input inventories and implicit
configuration remain unchanged. The one compiler child is reaped with empty
owned groups. First failure is null and final check errors are empty. Cargo
reports ten retained warnings. No executable solve or timing experiment ran.

The source/runtime checks and actual ELF, rlib, flat/library/main dependencies,
compiler profiles/fingerprints and five raw evidence copies pass. This is an
observed compiler/source binding, not an independent clean rebuild or proof
that the shortcut executes in the full optimizer. The next gate is the frozen
matched FILO2/release comparison; route quality and speed remain unknown.

| Actual record under universal-static-certificate-ordinary01 | SHA256 |
| --- | --- |
|DECLARATION.json|6f82e7a77ba7022a47d951a9e49f6b3e98ab0087946b4f1633520ce3de07edd1|
|RECEIPT.json|697b7fa37144dcfdb6b71417aa4a17558e912cc755799544dec77d319c841c8e|
|NATIVE-BUILD-BINDING.json|c9f244e6d13df4852ce193a2090df2abce2ec62a2cc0d9040c67a32aadb358e1|
|cargo-native-RECEIPT.json|d68aa8d8dbc40f2e140809c082de8ccf1ee8c857f398385ed578adf1374c6cbd|
|cargo-native.log|bc0b50998830f86847325f72c71cb0be80c7b403cc45dff81bf390f5fa43682a|

Actual CLIb0e8c022066abff84a5f2ad9dac8ce04444d050fe6ae3c55d8e98b6e399af1a2
and library00dbb22244fdecbd0a2ccaa152af96e25fd3ee41ed76a5bf1ca0f86480f01199
are retained. Independent full source review and scoped cleanup preceded this
run. No default or deployment changes.
