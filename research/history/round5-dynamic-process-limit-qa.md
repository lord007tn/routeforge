# Dynamic process-limit wrapper: focused QA result

2026-10-17. Root session30410 is terminal/reaped, exit0. All five QA groups
pass. The outer10196-file watch and the child's10195-file watch are unchanged;
all inventories, aliases, configuration and coordinator limits pass. The sole
QA child and its private group are reaped/empty. First failure is null and
postflight errors are empty. No compiler, optimizer or routing comparison ran.

The exact frozen dynamic wrapper was exercised through GNU time, taskset,
Python exec and a descendant. Both Python processes observed CPU120/121 seconds,
8GiB soft/hard address space and CPU16 affinity. The descendant's9GiB anonymous
mapping request failed with ENOMEM without touching pages. This is virtual
address-space enforcement evidence, not measured RSS or CPU-expiration evidence.

The real single attestation passes the unchanged parser. Thirteen synthetic
parser negatives and ten synthetic invalid fixed declarations refuse. Duplicate
attestation lines are tested; duplicate JSON member rejection is not claimed.
A separate real child lowered its hard address-space limit to2GiB, then the
exact callback's attempt to raise it to8GiB failed with the kernel-backed
ValueError "not allowed to raise maximum limit". The expected preexec failure
propagated to the parent. The QA parent's original limits stayed unchanged.

| Actual record under dynamic-process-limit-qa01 | SHA256 |
| --- | --- |
| DECLARATION.json |e824c4633cf1e201ade71c0766d9a31f77c0a6a954f5b9ed1bb32fea725e692b|
| RECEIPT.json |80ab8d97b279c01c5f0cbfb1fe16823b01412c9ac9b6f9a43da6f79b28172a97|
| QA-RESULT.json |e4ce30faf101062d34ebd91ce6a79b1e88e438348d59554dbdf14ae82ef8b6f4|
| limit-qa-RECEIPT.json |dc3b94f6c57a5503b3e4bccba875112921d94453746edd8346a79052515b6764|

Raw chain output, GNU time, kernel-refusal output and every synthetic case are
retained. The wrapper's limits are per process; they are not an aggregate
world/process-tree CPU or memory budget. The120-second CPU expiration signal
was deliberately not stress-tested. This result clears the focused prerequisite
for the separately frozen dynamic anchor comparison. It makes no route-quality,
speed, warm-replanning or promotion claim. Scoped source cleanup and independent
review required no additional change.
