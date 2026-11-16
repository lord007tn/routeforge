# Equal-work CPU gate: reject cache advancement

The frozen16-child run r5-predicate-cache01 completed: four warmups and twelve
measurements, three alternating old/new pairs on original Ghent5k/10k seed42.
Both modules are in the same pinned test executable, with32768iterations,
fixed test clock and common tiny temperature1e-300. This is a deterministic
work diagnostic, not native-temperature route-quality evidence.

All initial/final complete kernel signatures, floating/RNG state, old counters,
negative-tail counts, costs and independent complete canonical replay agree.
Every measured original child exceeds the2sresolution floor. All16children
exit0; source/fixture/helper/runtime identities remain unchanged. Root owning
session21013 is terminal/reaped, exit0. No other builds/tests/timers overlapped.

| Alternating measured pair | Original whole CPU,s | Cached whole CPU,s | New/old |
|---|---:|---:|---:|
|1 old/new|9.96|10.50|1.0542168675|
|2 new/old|9.94|10.29|1.0352112676|
|3 old/new|10.64|10.69|1.0046992481|

Median whole-cohort ratio1.0352112676056335 is3.52%slower, against the
predeclared<=0.95requirement. Per-size median ratios are1.0439814814814814
at5k and1.0284697508896796at10k, also failing each-size<=1.0. The final10k
pair's0.9967105263ratio remains alongside every other result; none is trimmed.

The scope includes constructor, search, final internal-state signature,
canonical validation and output. CPU4/one thread, outer21,600sexternal
wholeCPU/wall,8GiB and a nonbinding3600sinternal watchdog are unchanged.
Independent Python replay runs outside measured children. These facts do not
establish process RSS savings, exact skipped machine-instruction counts or
production performance. The earlier shadow census was opportunity evidence.

The cache is correct under its guarded scope but fails its computational gate.
No native route-quality screen, policy variant, confirmation or release
promotion follows this candidate. See [all16outcomes and pairs](r5-predicate-cache01/REPORT.json)
and [the process receipts](r5-predicate-cache01/RECEIPT.json).
