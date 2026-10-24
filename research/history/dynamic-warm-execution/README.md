# Independent Rust warm execution adapter

[rust_routes.py](rust_routes.py) replaces only the routing refinement boundary
after an existing cached c8 dispatch decision. The native engine is the original
fd17 Rust memetic example; HGS is absent from this adapter. Current product and
dispatch engine files are unchanged. The [protocol](protocol.md) declares a
fresh four-world comparison; no new run or improvement is claimed here.

Public API:

```python
routes, receipt = execute(instance_full, initial_routes, directory,
                          absolute_execution_deadline, solver_seed)
identity = native_identity()
```

The Linux harness sets safety-only `DYNAMIC_WARM_PROCESS_LOG` to an existing
absolute arm-owned persistent directory. Every real child writes its PID/PGID,
session/start-ticks and parent identity there before waiting, as well as to
scratch. This is mandatory so outer failure cannot hide a native private group.
The configured grant subtracts150ms from remaining allocation to pay for fd17's
final canonical publication. Serialization, launch and input overhead shift the
child's timer origin; the parent's observed cutoff remains authoritative. That
cutoff is40ms before the absolute execution deadline for parent cleanup/admission.
Both reserves are charged inside the same allowance, with explicit receipts.
Both controller backends preload the same fixed `rust_routes._checkers()` modules
before the first observation. This initializes validator code/dependencies only;
startup still counts toward whole-process CPU and wall time. Per-instance
conversion, floor/result replay, source/binary checks and optimization remain
charged inside the absolute2.65s execution allowance.

`routes` and `initial_routes` use original epoch-local node IDs. `request_idx`
supplies stable global request IDs; `customer_idx` supplies physical catalogue
IDs and may repeat. Jobs are selected delivery requests, not activities or
physical places. The native supports at most256 selected requests and one
potential homogeneous depot vehicle per selected request. A1500-request public
observation limit does not make the native capable of1500 or5k/10k requests.

The top receipt retains the balanced-boundary keys `initial_cost`, `cost`,
`selected_original_nodes`, `native` and `skipped`, plus schema/backend,
original-input SHA, elapsed time and `resource_valid`. Nested fields include
`status`, supplied local `initial_routes`, global/catalogue IDs, selected count,
depot vehicle slots, binary/command/search allocation, PID/PGID/exit/reaping,
deadline cancellation/group absence, postflight and admission proof. Status is
`verified_native_complete`, `verified_floor_owned_deadline`,
`verified_floor_no_launch_budget`, `verified_floor_small_instance`, or `failed`.
`observed_late_complete_floor` records a normal exit0 observed after the internal
cutoff: its complete result is checked, the cancellation flag remains false,
and it cannot replace the supplied floor. Only `verified_native_complete`
establishes a timely admitted native completion; every fallback
keeps the same checked supplied floor and is reported explicitly.

Files retained per execution:

- `original-instance.json`, `selected-mapping.json`, and `receipt.json` at the
  public boundary.
- `native/original-instance.json`, `problem.json`, `hint.json`, `native.stdout`,
  `native.stderr`, `native-process.json`, `solution.json` when produced, and
  `receipt.json` or `failure.json` inside the native boundary. No-child paths
  naturally omit child artifacts.

The input has exactly the ten original cold EURO fields. Extra rich or future
state refuses. Directed seconds remain objective-proxy weights, not road metres.
All windows, services, capacity, departure floor and request identity are kept.
This does not implement live positions, onboard work, locked prefixes,
passenger/cargo mixing, fuel, weather or traffic updates.

Source-only authored tests cover a literal asymmetric schedule15 versus a
supplied24-cost floor, original departure3 and service quantities, exact warm
order, subset/global/catalogue mapping, repeated physical identity, unsupported
fields/types, bad complete/late output, input drift, and owned cutoff/reaping.
Root alone runs tests and the real-child preflight. The current-checker source
pins and historical fd17 build evidence are explicit; no new native build or
compiler reproducibility claim is made.
