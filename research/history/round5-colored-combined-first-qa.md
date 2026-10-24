# Scalar memo plus subset DP: first combined correctness pass

2026-10-17. The combined implementation passes159 selected Rust tests and
five Python file checks. Codex session39527 is terminal/reaped exit0. This is
a component correctness pass; no ordinary solver or competitive dataset was
run in this scope.

The185-file package combines the previously tested per-preparation successful
scalar memo with the safe-domain colored subset-DP adapter. Both disjoint
source deltas reverse to the same176-file f5 parent, and the separately
assembled DP reference also reverses exactly. Every original100 selected
assertions remains unchanged. The only removed wrapper was already unused
after memo integration; no warning suppression was added. The actual Cargo
log contains no compiler warnings.

Actual full discovery is180 tests. The selected159 comprise153 localized
and six departure-cache tests. Nineteen other library tests and two explicitly
ignored timing entries were not run. Counts overlap earlier component suites;
they are not159 newly independent coverage cases. The pass includes the
original100,36 DP/reference tests,13 adapter tests and ten memo/checksum tests.

The actual release library-test ELF has46 Rust dependencies and SHA256
`224744a41e495ba377b6823b629d383291220b400a196c6b549a56472f2cf3c2`.
The source-derived ordinary CLI projection is33 Rust files,32 library plus
main. That projection has not yet been compiled as an ordinary CLI.

All11269 watched files, original/generated source inventories, tool aliases,
optional configuration and retained evidence remain unchanged. All eight
attempted private children were reaped with empty owned groups. Compilation
used one Cargo job on CPU5; the coordinator used CPU21. Correctness resource
ceilings are not competitive optimizer budgets.

| Actual record in large-colored-combined-finite01 | SHA256 |
| --- | --- |
| DECLARATION.json | 60906fbcfa5336a48f073abe0e2849d904db7da44e0cbef006d72942275ece67 |
| RECEIPT.json | e32366935714dc69195dfb02b8ec07dbe980e87d5ca633fbd096f8d854d2afd0 |
| TEST-COMPLETENESS.json | 16dd2888274b8e42e3dea5ad37ea7a70718c729ab058979c00db11fb06d9bc4d |
| BUILD-BINDING.json | 9ebe6e5a4207cae03b2e80bb03929c06c0633126da56c3f77346eae453e03b00 |
| APPLIED-PACKAGE.json | 803367e010ecb784ff804516d880f30e4c493ef9f3b94364e5e6290910fb8f17 |

No timing, useful outer-loop occurrence, full-engine speed improvement or
route-quality gain follows from this pass. The canonical OLD-route cache is
a separate proposal and is not included. The next steps are an ordinary build
and a separately frozen matched5k/10k screen. No default is promoted.
