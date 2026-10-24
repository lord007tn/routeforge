# Dynamic anchor loss: retained phase boundaries

2026-10-17. Read-only audit of the completed session14024 evidence; no new
solver, probe or timing experiment. The NoAdvance decision is unchanged.

Day458's first nonempty dispatch contains182 requests, with byte-identical
problem/hint inputs for the two Rust arms. Its candidate cost138216 versus
parent130952 accounts for7264 units of the day's7070-unit regression.

| Existing printed field | fd17 parent | New anchor |
| --- | ---: | ---: |
| construction_ms |76|480|
| library statistics.elapsed_ms |919|484|
| solution.statistics.elapsed_ms |997|997|
| total_ms |1001|1466|
| offspring |116|9|
| external_improve_and_validate_wall_s |1.059091599|1.571182662|

The example starts its main clock at line12 and establishes its absolute
deadline at line24. Clone/solve_seeded with a50ms constructor setting,
verification, Network creation and physical route derivation precede the
private improve call at line104. The library starts a separate timer at
src/stall_nomination_memetic.rs3117, reporting it at3435 after admission,
bootstrap, outer search and final canonical scheduling/verification. The
484ms field is therefore neither whole-CLI elapsed nor pure loop CPU.

Construction is404ms longer. The unisolated residual between the solution
timestamp and construction plus library intervals is2ms for the parent and
33ms for the candidate. Those differences account for the435ms shorter library
interval at the same997ms solution timestamp. This residual includes route
preparation, aggregation and rounding; it is not a separately measured phase.
The4/469ms difference between total and solution timestamps lies after that
stamp, across independent verification, serialization/output and record setup.
No phase CPU or mechanism causality is inferred from these wall fields.

Source inspection found no global stagnation/offspring-count early stop after
supported admission. The outer loop uses the original deadline minus4ms.
Failed child constructions can continue without incrementing offspring;
education's local stall/deadline/truncation exits return to that loop. Nine
offspring alone does not prove early abandonment of a fresh1000ms allocation.
The constructor's50ms setting is not a hard bound on its whole entry:
solver.rs2295 validates before starting its own timer, and seeded_state rebuilds
hints through public schedule with no deadline. That is a possible source of
pre-improve deadline consumption, not a measured cause of this particular loss.

The constructor cannot execute the new private anchor. The example imports that
kernel by path, calls the library's public solve_seeded first, and enters private
improve only at line104. The library has its separate dynamic_memetic module;
its improvement branches require max_iterations>0, while this constructor uses
zero and parallelism1. The constructor's example, library, solver, decomposition,
scheduler, travel and verifier buffers are identical between these two builds.
The480ms construction outlier therefore is not time spent executing the changed
anchor. Its internal cause remains unknown.

The other first nonempty dispatches show no comparable construction outlier:

| Day | Parent construction/library/solution/total ms | Candidate construction/library/solution/total ms |
| --- | --- | --- |
|258|31/964/997/1001|21/974/997/1001|
|327|24/972/997/1000|19/977/997/1002|
|313|17/978/996/999|12/983/996/999|

Raw day458 evidence is line3 of runs/seen-458/seed-17/split/due_neighbor/controller.stderr
and the corresponding alternate log under dynamic-empty-anchor-screen01.
Their SHA256 values are61a7fc79510fe0b71bc0441d925d14738721138cd5161308e016f719c7d26936
and9e07c1cd84695d1e18600c8659ac1cdbc4afba8cf5dba8af29eb4e3c5bd60000.
Each tmp/epoch-01/receipt.json retains the solution stamp and external wall
fields. Source references use the actual bound dynamic-empty-anchor-v2 ordinary
package. The comparison summary keeps statistics but omits these phase fields;
the original stderr retains them. They were not reconstructed from new runs.

Construction and publication overhead deserve targeted work. The anchor policy
is not established as the cause, and this audit permits neither selective
rerunning nor upgrading the failed comparison. Scoped review used existing
source/data only and found no artifact change.

The separate dynamic-owned-label-v1 source plan targets their shared public
scheduler over the fd17 parent alone. Its scheduler and model bytes match the
already tested owned-label prototype; the dynamic Network's called APIs were
also read for compatibility. The retained first dispatch has182 single-place,
single-window activities and no fuel vehicles, matching the local ownership
guard. This establishes a source-compatible experiment, not activity execution
counts, measured copying cost, a causal explanation or a dynamic speed gain.
Its unchanged library and example test targets must be tested separately before
an ordinary build or any new matched quality comparison.
